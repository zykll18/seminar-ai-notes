# Seminar

Seminar 是一个面向网课学习的 macOS 原生技术原型：它在后台监听系统课程音频，允许学生通过应用内按钮或全局快捷键捕获当前屏幕，并把这些上下文汇入后续的 AI 对话与笔记生成流程。

## 当前已实现

- macOS 系统音频捕获（ScreenCaptureKit）
- 应用内快照按钮
- 全局快照快捷键 `⌘ ⇧ 2`
- 原生状态、音频缓冲数量和快照事件回传到网页界面
- Tauri 2 + Vite 的可打包 macOS 应用

目前的快照会捕获主显示器。下一阶段应改为只捕获当前前台课程窗口，避免把无关窗口带进学习上下文。

## 本地开发

```bash
npm install
npm run tauri dev
```

首次使用系统音频或截图时，需要在 macOS 的“系统设置 → 隐私与安全性 → 屏幕与系统音频录制”中允许 Seminar。

## 构建

```bash
npm run tauri build
```

构建产物位于 `src-tauri/target/release/bundle/macos/Seminar.app`。
