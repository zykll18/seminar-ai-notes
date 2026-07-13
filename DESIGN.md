---
name: Seminar — Conversational Study Workspace
colors:
  canvas: "#171614"
  surface: "#201f1c"
  surfaceElevated: "#292723"
  border: "#3a3731"
  textPrimary: "#f3eee5"
  textSecondary: "#aaa49a"
  accent: "#d88963"
  accentSoft: "#3b2921"
  notePaper: "#eee7da"
  noteInk: "#28231e"
typography:
  ui:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, sans-serif"
    fontSize: "14px"
    fontWeight: 400
  title:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Display, sans-serif"
    fontSize: "24px"
    fontWeight: 600
  noteTitle:
    fontFamily: "Songti SC, STSong, serif"
    fontSize: "28px"
    fontWeight: 600
components:
  primaryAction:
    backgroundColor: "{colors.accent}"
    textColor: "#20150f"
    rounded: "10px"
  panel:
    backgroundColor: "{colors.surface}"
    borderColor: "{colors.border}"
    rounded: "12px"
---

## Overview

Seminar is a macOS conversational study workspace. The interface stays quiet while listening, gives the conversation the largest visual area, and generates a separate personal visual notebook only after the learner asks for it.

## Layout

- The product has three ordered workspaces: course analysis, listening conversation, and visual notes.
- Never place the original slide deck and generated notebook side by side during listening.
- The listening workspace reserves the main column for conversation and a narrow rail for confirmed knowledge units.
- The visual notebook is a separate, freely expanding canvas.
- At narrow widths, supporting rails collapse before the main conversation.

## Components

- Listening status is compact and textual; it must not compete with the conversation.
- App snapshots appear as source attachments inside conversation turns.
- Transcript data remains hidden by default and is revealed only as evidence for a note.
- Draft knowledge units require learner confirmation before listening begins.
- Generated notes combine clear digital typography with restrained hand-drawn circles, underlines, arrows, and highlights.

## Motion

- Motion clarifies state changes; it never competes with the course content.
- GSAP coordinates workspace transitions, staggered message entry, and the layered notebook reveal.
- Animate transforms and opacity/`autoAlpha`; do not animate layout dimensions for movement.
- Keep transitions between 140–420ms with restrained stagger and `power1`–`power3` easing.
- Respect `prefers-reduced-motion`; use a native Web Animations fallback if GSAP is unavailable.

## Do's and Don'ts

- Do use one warm terracotta accent against neutral charcoal surfaces.
- Do use hairline borders and negative space instead of excessive cards.
- Do preserve keyboard shortcuts and visible focus states.
- Do label every unavailable image with the exact asset that belongs there.
- Don't use AI-purple gradients, neon glows, gamification, dashboards, progress metrics, or course-library home screens.
- Don't show raw transcripts as a permanent panel.
- Don't generate the personal notebook directly on top of the teacher's slides.
