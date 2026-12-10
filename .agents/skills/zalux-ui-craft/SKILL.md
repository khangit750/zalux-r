---
name: zalux-ui-craft
description: Design review and implementation workflow for zalux-r GPUI interfaces — enforces native Liquid Glass layering, concentric radii, Zalo-sharp layout, and contrast verification.
---

# Zalux UI Craft Workflow

Use this skill before modifying any file in `src/ui/` or `src/main.rs` (`WindowOptions`).

## Pre-Edit Audit Checklist
Before writing UI code, inspect the target component for these 5 anti-patterns:
1. **Pill Abuse**: Are rectangular tabs, filter buttons, or bars using `.rounded_full()`? Replace tabs with flat `2px` bottom underline indicators (`h(px(2.0)).bg(pal.accent)`) and buttons with `.rounded(px(6.0))`.
2. **Radius Drift**: Are nested cards using mismatched radii (`10px`, `11px`, `12px`, `14px`, `16px`)? Snap controls to `6.0`, cards/bubbles/modals to `8.0`, and docked panels to `0.0`.
3. **Opaque Wall / Fake Glass**: Are docked panels (`rail`, `bg2`, `glass`, `composer_bg`) fully opaque `hex(...)` when `WindowBackgroundAppearance::Blurred` is enabled? Use calibrated `hexa(..., 0.78..0.90)` in `src/ui/theme.rs`.
4. **Low Contrast on Glass**: Does text or muted metadata drop below 4.5:1 on translucent surfaces? Keep `chat_bg` around `0.88–0.92` alpha and text colors crisp (`#EEF3FB` dark / `#111827` light).
5. **Media Bleed**: Do image/video cards lack a `1px` neutral border (`border_1().border_color(...)`) against the glass canvas?

## Verification Checklist
- Confirm no `serde`, `tokio`, or blocking I/O runs inside GPUI `render`.
- Confirm all modified Rust files compile cleanly and pass `cargo test --release --bin zalux-r -- --skip live` on CI.
- Visually verify both **Light** and **Dark** themes over a colorful desktop wallpaper.
