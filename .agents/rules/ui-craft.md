---
description: UI Craft standards, GPUI Liquid Glass layering, concentric radius system, and anti-AI-slop rules for zalux-r.
---

# UI Craft & Liquid Glass Rules (`zalux-r`)

Every UI change in `src/ui/` must follow these visual engineering standards, synthesized from `gpui-liquid-glass`, `gpui-kit`, `ui-ux-pro-max`, `taste-skill`, and `make-interfaces-feel-better`.

## 1. Anti-AI-Slop Rules (No Generic Rounded-Everything UI)
- **No pill navigation tabs:** Primary list tabs (`Ưu tiên` / `Khác`, `Tất cả` / `Liên hệ` / `Nhóm` / `Tin nhắn`) MUST be flat docked tabs with a `2px` bottom underline indicator (`h(px(2.0)).bg(pal.accent)`), never `.rounded_full()` pill badges.
- **No floating card composer:** Keep the message composer docked flush to the bottom (`0px` outer radius, `border_t_1()`) like native Zalo Desktop rather than a floating card with heavy drop shadows.
- **No decorative neon glows or pure black:** Never use `#000000` for dark canvas backgrounds and never add glowing neon purple/blue outer shadows on static containers.
- **No cluttered CRM chrome:** Keep the main interface focused on messaging and calls. Future AI helpers (e.g. Groq summarization/drafting) must be explicit, on-demand actions tucked cleanly inside existing toolbars/menus rather than adding extra dashboards or sidebars.

## 2. Concentric Radius Hierarchy
Use a strict 4-tier radius scale across all GPUI elements:
- **`0px`**: Full-bleed docked containers (`main-rail`, `chat-header`, `composer-shell`, underline tabs, section dividers).
- **`6px`**: Interactive controls, inputs, filter buttons, small badges (`sidebar-search-box`, header icon buttons, toolbar buttons, action buttons).
- **`8px`**: Content cards, message bubbles, pinned bar, dropdown menus, popovers, modal dialogs (`bubble_box`, `modal_card`, `pinned_bar`).
- **`rounded_full()`**: **ONLY** for user/group avatars, online indicator dots, and circular unread count badges.

## 3. Native Liquid Glass Layering (GPUI + Windows/macOS/Linux)
- Main window enables `WindowBackgroundAppearance::Blurred` in `src/main.rs` (`WindowOptions`) so the OS compositor blurs content behind the app.
- **Translucent Docked Chrome (`alpha 0.78–0.90`)**: `rail`, `bg2` (sidebar/header), `composer_bg`, and `glass` (popovers/modals) use calibrated alpha channels (`hexa(..., a)`) paired with a crisp `1px` edge (`border` / `border_strong`) and optional subtle top specular highlight (`pal.glass_highlight`).
- **High-Contrast Reading Canvas**: The chat stream (`chat_bg`) and message bubbles must maintain at least **4.5:1** text contrast on both Dark and Light themes regardless of the desktop wallpaper behind the window. Never reduce text opacity below readable contrast for glass aesthetics.

## 4. Optical Alignment & Micro-Details
- **Neutral Image Outlines**: Photos, video thumbnails, and media cards should carry a subtle `1px` neutral border (`hexa(0xffffff, 0.10)` in dark / `hexa(0x0f172a, 0.08)` in light) so bright or dark media edges do not bleed into translucent surfaces.
- **Spacing Grid**: Use multiples of `4px` (`4`, `8`, `12`, `16`) for padding and gaps.
- **Performance Guardrail**: Keep `architecture.md` intact—no heavy per-frame gradient allocations inside large virtualized message lists when a flat `Hsla` or cached token suffices, and keep animations fast (`<= 210ms`) on overlays/drawers only.
