use serde::Serialize;
use std::{
    path::PathBuf,
    process::Command,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc, Arc, Mutex,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[derive(Clone, Default)]
struct CaptureRuntime {
    running: Arc<AtomicBool>,
    audio_buffers: Arc<AtomicU64>,
    last_error: Arc<Mutex<Option<String>>>,
    stop_tx: Arc<Mutex<Option<mpsc::Sender<()>>>>,
    worker: Arc<Mutex<Option<thread::JoinHandle<()>>>>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct CaptureStatus {
    phase: String,
    running: bool,
    audio_buffers: u64,
    last_error: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SnapshotResult {
    path: String,
    captured_at_ms: u128,
    source: String,
}

impl CaptureRuntime {
    fn status(&self) -> CaptureStatus {
        let running = self.running.load(Ordering::Relaxed);
        let last_error = self.last_error.lock().ok().and_then(|value| value.clone());
        let phase = if running {
            "listening"
        } else if last_error.is_some() {
            "error"
        } else {
            "idle"
        };

        CaptureStatus {
            phase: phase.into(),
            running,
            audio_buffers: self.audio_buffers.load(Ordering::Relaxed),
            last_error,
        }
    }

    fn set_error(&self, message: impl Into<String>) {
        if let Ok(mut error) = self.last_error.lock() {
            *error = Some(message.into());
        }
        self.running.store(false, Ordering::Relaxed);
    }

    fn clear_error(&self) {
        if let Ok(mut error) = self.last_error.lock() {
            *error = None;
        }
    }
}

fn emit_capture_status(app: &AppHandle, runtime: &CaptureRuntime) {
    let _ = app.emit("capture-status", runtime.status());
}

#[tauri::command]
fn get_capture_status(runtime: State<'_, CaptureRuntime>) -> CaptureStatus {
    runtime.status()
}

#[tauri::command]
fn start_audio_capture(
    app: AppHandle,
    runtime: State<'_, CaptureRuntime>,
) -> Result<CaptureStatus, String> {
    let runtime = runtime.inner().clone();

    {
        let mut worker = runtime
            .worker
            .lock()
            .map_err(|_| "无法读取音频线程状态".to_string())?;
        if let Some(handle) = worker.as_ref() {
            if handle.is_finished() {
                if let Some(handle) = worker.take() {
                    let _ = handle.join();
                }
            } else {
                return Ok(runtime.status());
            }
        }
    }

    runtime.clear_error();
    runtime.audio_buffers.store(0, Ordering::Relaxed);
    let (stop_tx, stop_rx) = mpsc::channel();
    *runtime
        .stop_tx
        .lock()
        .map_err(|_| "无法创建停止信号".to_string())? = Some(stop_tx);

    let worker_runtime = runtime.clone();
    let worker_app = app.clone();
    let handle = thread::spawn(move || {
        if let Err(error) = run_audio_capture(worker_app.clone(), worker_runtime.clone(), stop_rx) {
            worker_runtime.set_error(error);
        }
        worker_runtime.running.store(false, Ordering::Relaxed);
        emit_capture_status(&worker_app, &worker_runtime);
    });
    *runtime
        .worker
        .lock()
        .map_err(|_| "无法保存音频线程".to_string())? = Some(handle);

    Ok(CaptureStatus {
        phase: "requesting".into(),
        running: false,
        audio_buffers: 0,
        last_error: None,
    })
}

#[tauri::command]
fn stop_audio_capture(
    app: AppHandle,
    runtime: State<'_, CaptureRuntime>,
) -> Result<CaptureStatus, String> {
    let runtime = runtime.inner().clone();
    if let Ok(mut tx) = runtime.stop_tx.lock() {
        if let Some(tx) = tx.take() {
            let _ = tx.send(());
        }
    }
    if let Ok(mut worker) = runtime.worker.lock() {
        if let Some(handle) = worker.take() {
            let _ = handle.join();
        }
    }
    runtime.running.store(false, Ordering::Relaxed);
    emit_capture_status(&app, &runtime);
    Ok(runtime.status())
}

#[cfg(target_os = "macos")]
fn run_audio_capture(
    app: AppHandle,
    runtime: CaptureRuntime,
    stop_rx: mpsc::Receiver<()>,
) -> Result<(), String> {
    use screencapturekit::prelude::*;

    let content = SCShareableContent::get().map_err(|error| {
        format!("无法读取屏幕内容，请在系统设置中允许屏幕与系统音频录制：{error}")
    })?;
    let displays = content.displays();
    let display = displays
        .first()
        .ok_or_else(|| "没有找到可捕获的显示器".to_string())?;
    let filter = SCContentFilter::create()
        .with_display(display)
        .with_excluding_windows(&[])
        .build();
    let config = SCStreamConfiguration::new()
        .with_width(2)
        .with_height(2)
        .with_shows_cursor(false)
        .with_captures_audio(true)
        .with_excludes_current_process_audio(true)
        .with_sample_rate(48_000)
        .with_channel_count(2);

    let callback_runtime = runtime.clone();
    let callback_app = app.clone();
    let mut stream = SCStream::new(&filter, &config);
    stream.add_output_handler(
        move |_sample: CMSampleBuffer, output_type: SCStreamOutputType| {
            if output_type == SCStreamOutputType::Audio {
                let count = callback_runtime
                    .audio_buffers
                    .fetch_add(1, Ordering::Relaxed)
                    + 1;
                if count % 24 == 0 {
                    emit_capture_status(&callback_app, &callback_runtime);
                }
            }
        },
        SCStreamOutputType::Audio,
    );
    stream
        .start_capture()
        .map_err(|error| format!("系统音频捕获启动失败：{error}"))?;

    runtime.running.store(true, Ordering::Relaxed);
    emit_capture_status(&app, &runtime);
    loop {
        match stop_rx.recv_timeout(Duration::from_millis(120)) {
            Ok(_) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }

    stream
        .stop_capture()
        .map_err(|error| format!("系统音频捕获停止失败：{error}"))?;
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn run_audio_capture(
    _app: AppHandle,
    _runtime: CaptureRuntime,
    _stop_rx: mpsc::Receiver<()>,
) -> Result<(), String> {
    Err("系统音频捕获技术验证目前只支持 macOS".into())
}

fn snapshots_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("无法读取应用数据目录：{error}"))?
        .join("snapshots");
    std::fs::create_dir_all(&directory).map_err(|error| format!("无法创建快照目录：{error}"))?;
    Ok(directory)
}

fn capture_snapshot_sync(app: &AppHandle, source: &str) -> Result<SnapshotResult, String> {
    let captured_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("系统时间异常：{error}"))?
        .as_millis();
    let path = snapshots_dir(app)?.join(format!("snapshot-{captured_at_ms}.png"));
    let status = Command::new("/usr/sbin/screencapture")
        .args(["-x", "-m", "-t", "png"])
        .arg(&path)
        .status()
        .map_err(|error| format!("无法启动系统快照工具：{error}"))?;
    if !status.success() {
        return Err("应用快照失败，请检查屏幕录制权限".into());
    }

    Ok(SnapshotResult {
        path: path.to_string_lossy().into_owned(),
        captured_at_ms,
        source: source.into(),
    })
}

#[tauri::command]
fn capture_snapshot(app: AppHandle) -> Result<SnapshotResult, String> {
    let result = capture_snapshot_sync(&app, "button")?;
    let _ = app.emit("snapshot-captured", result.clone());
    Ok(result)
}

pub fn run() {
    let runtime = CaptureRuntime::default();
    tauri::Builder::default()
        .manage(runtime)
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        let app = app.clone();
                        thread::spawn(move || match capture_snapshot_sync(&app, "shortcut") {
                            Ok(result) => {
                                let _ = app.emit("snapshot-captured", result);
                            }
                            Err(error) => {
                                let _ = app.emit("snapshot-error", error);
                            }
                        });
                    }
                })
                .build(),
        )
        .setup(|app| {
            app.global_shortcut()
                .register("CmdOrCtrl+Shift+2")
                .map_err(|error| format!("无法注册应用快照快捷键：{error}"))?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_capture_status,
            start_audio_capture,
            stop_audio_capture,
            capture_snapshot
        ])
        .run(tauri::generate_context!())
        .expect("error while running Seminar");
}
