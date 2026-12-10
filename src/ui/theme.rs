//! Hệ thống giao diện và bảng màu chủ đề cho Zalux (GPUI).
//!
//! Hỗ trợ đầy đủ 2 bảng màu **Obsidian Dark** và **Light**, chuyển đổi tức thì
//! cùng với đồng bộ `gpui_component::ThemeMode`.

use gpui::{App, Hsla, Window};
use gpui_component::{Theme, ThemeMode};

/// Chuyển mã màu RGB 24-bit (vd `0x070a10`) thành `gpui::Hsla` (alpha = 1.0).
#[inline]
pub fn hex(v: u32) -> Hsla {
    gpui::rgb(v).into()
}

/// Chuyển mã màu RGB 24-bit kèm độ mờ `a` (`0.0..=1.0`) thành `gpui::Hsla`.
#[inline]
pub fn hexa(v: u32, a: f32) -> Hsla {
    let mut c = gpui::rgb(v);
    c.a = a.clamp(0.0, 1.0);
    c.into()
}

/// Bảng màu toàn cục Zalux (Obsidian Dark & Light).
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub is_dark: bool,
    pub bg: Hsla,
    pub bg2: Hsla,
    pub rail: Hsla,
    pub rail_fg: Hsla,
    pub rail_hover: Hsla,
    pub rail_active: Hsla,
    pub panel2: Hsla,
    pub chat_bg: Hsla,
    pub surface: Hsla,
    pub surface2: Hsla,
    pub surface3: Hsla,
    pub glass: Hsla,
    pub border: Hsla,
    pub line_soft: Hsla,
    pub border_strong: Hsla,
    pub pinned_bg: Hsla,
    pub composer_bg: Hsla,
    pub hover_subtle: Hsla,
    pub text: Hsla,
    pub text2: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub accent: Hsla,
    pub accent2: Hsla,
    pub accent_fg: Hsla,
    pub accent_soft: Hsla,
    pub accent_ink: Hsla,
    pub badge: Hsla,
    pub green: Hsla,
    pub mine: Hsla,
    pub mine_border: Hsla,
    pub danger: Hsla,
    pub star: Hsla,
    pub amber: Hsla,
    pub overlay: Hsla,
}

/// Alias tương thích cho các module tham chiếu `ThemePalette`.
#[allow(dead_code)]
pub type ThemePalette = Palette;

/// Kiểm tra chuỗi cấu hình theme có đang là chế độ sáng (`"light"`) hay không.
#[inline]
pub fn is_light_theme(theme: &str) -> bool {
    theme.trim().eq_ignore_ascii_case("light")
}

/// Bảng màu Obsidian Dark (mặc định, hỗ trợ Liquid Glass qua `WindowBackgroundAppearance::Blurred`).
pub fn dark_palette() -> Palette {
    palette_with("dark", "subtle", "zalo")
}

/// Bảng màu giao diện Sáng (Light Theme, hỗ trợ Liquid Glass mờ nhẹ thanh lịch).
pub fn light_palette() -> Palette {
    palette_with("light", "subtle", "zalo")
}

/// Tạo bảng màu theo `theme` (`"light"` | `"dark"`), `glass_intensity` (`"subtle"` | `"clear"` | `"solid"`),
/// và `accent_preset` (`"zalo"` | `"ocean"` | `"emerald"` | `"slate"`).
pub fn palette_with(theme: &str, glass_intensity: &str, accent_preset: &str) -> Palette {
    let is_light = is_light_theme(theme);
    let (a_chrome, a_chat, a_glass, a_surf) = match glass_intensity.trim().to_ascii_lowercase().as_str() {
        "clear" => (0.64_f32, 0.80_f32, 0.72_f32, 0.78_f32),
        "solid" => (1.00_f32, 1.00_f32, 0.98_f32, 1.00_f32),
        _ => (0.80_f32, 0.91_f32, 0.85_f32, 0.90_f32),
    };
    let (acc_d, acc2_d, acc_fg_d, mine_d, acc_l, acc2_l, acc_fg_l, rail_l, mine_l) =
        match accent_preset.trim().to_ascii_lowercase().as_str() {
            "ocean" => (
                0x0ea5e9, 0x38bdf8, 0x7dd3fc, 0x12455e, 0x0284c7, 0x0ea5e9, 0x0369a1, 0x0369a1,
                0xe0f2fe,
            ),
            "emerald" => (
                0x10b981, 0x34d399, 0x6ee7b7, 0x104735, 0x059669, 0x10b981, 0x047857, 0x047857,
                0xd1fae5,
            ),
            "slate" => (
                0x64748b, 0x94a3b8, 0xcbd5e1, 0x263142, 0x334155, 0x475569, 0x1e293b, 0x1e293b,
                0xe2e8f0,
            ),
            _ => (
                0x0b7cff, 0x3f9bff, 0x7cb9ff, 0x173e73, 0x0068ff, 0x1877ff, 0x005ae0, 0x0068ff,
                0xe5f1ff,
            ),
        };

    if is_light {
        Palette {
            is_dark: false,
            bg: hexa(0xf2f5f9, a_chrome),
            bg2: hexa(0xffffff, a_chrome),
            rail: hexa(rail_l, (a_chrome + 0.10).min(1.0)),
            rail_fg: hexa(0xffffff, 0.88),
            rail_hover: hexa(0xffffff, 0.16),
            rail_active: hexa(0xffffff, 0.24),
            panel2: hexa(0xf8fafc, a_surf),
            chat_bg: hexa(0xeaf0f6, a_chat),
            surface: hexa(0xffffff, (a_surf + 0.04).min(1.0)),
            surface2: hexa(0xf3f6fa, a_surf),
            surface3: hexa(0xe6ebf2, (a_surf + 0.02).min(1.0)),
            glass: hexa(0xffffff, a_glass),
            border: hexa(0x0f172a, 0.09),
            line_soft: hexa(0x0f172a, 0.06),
            border_strong: hexa(0x0f172a, 0.15),
            pinned_bg: hexa(0xf8fafc, a_glass),
            composer_bg: hexa(0xffffff, (a_surf + 0.02).min(1.0)),
            hover_subtle: hexa(0x0f172a, 0.055),
            text: hex(0x111827),
            text2: hex(0x374151),
            muted: hex(0x6b7280),
            faint: hex(0x8c95a3),
            accent: hex(acc_l),
            accent2: hex(acc2_l),
            accent_fg: hex(acc_fg_l),
            accent_soft: hexa(acc_l, 0.11),
            accent_ink: hex(0xffffff),
            badge: hex(0xff3b3b),
            green: hex(0x16a34a),
            mine: hex(mine_l),
            mine_border: hexa(acc_l, 0.20),
            danger: hex(0xd92d20),
            star: hex(0xd97706),
            amber: hex(0xd97706),
            overlay: hexa(0x0f172a, 0.40),
        }
    } else {
        Palette {
            is_dark: true,
            bg: hexa(0x070a10, a_chrome),
            bg2: hexa(0x0b101b, a_chrome),
            rail: hexa(0x070a12, a_chrome),
            rail_fg: hex(0x8a97ad),
            rail_hover: hexa(0xffffff, 0.08),
            rail_active: hexa(acc_d, 0.18),
            panel2: hexa(0x121826, a_surf),
            chat_bg: hexa(0x090d16, a_chat),
            surface: hexa(0x111724, a_surf),
            surface2: hexa(0x161f30, a_surf),
            surface3: hexa(0x1e283b, (a_surf + 0.04).min(1.0)),
            glass: hexa(0x0f1728, a_glass),
            border: hexa(0xffffff, 0.11),
            line_soft: hexa(0xffffff, 0.065),
            border_strong: hexa(0xffffff, 0.18),
            pinned_bg: hexa(0x101828, a_glass),
            composer_bg: hexa(0x0e1524, (a_surf + 0.02).min(1.0)),
            hover_subtle: hexa(0xffffff, 0.065),
            text: hex(0xeef3fb),
            text2: hex(0xbcc7d9),
            muted: hex(0x8a97ad),
            faint: hex(0x6f7c93),
            accent: hex(acc_d),
            accent2: hex(acc2_d),
            accent_fg: hex(acc_fg_d),
            accent_soft: hexa(acc_d, 0.16),
            accent_ink: hex(0xffffff),
            badge: hex(0xff3b3b),
            green: hex(0x22c55e),
            mine: hex(mine_d),
            mine_border: hexa(acc2_d, 0.30),
            danger: hex(0xf05d67),
            star: hex(0xeab954),
            amber: hex(0xf59e0b),
            overlay: hexa(0x03060c, 0.64),
        }
    }
}

/// Viền sáng specular mảnh ở mép trên các bề mặt kính Liquid Glass.
#[inline]
pub fn specular_rim(pal: Palette) -> Hsla {
    if pal.is_dark {
        hexa(0xffffff, 0.16)
    } else {
        hexa(0xffffff, 0.65)
    }
}

/// Trả về bảng màu ứng với `shell_settings.theme`, đồng thời áp `glass_intensity` & `accent_preset`.
pub fn palette(theme: &str) -> Palette {
    #[cfg(test)]
    {
        palette_with(theme, "subtle", "zalo")
    }
    #[cfg(not(test))]
    {
        let cfg = crate::system::window_state::settings();
        palette_with(theme, &cfg.glass_intensity, &cfg.accent_preset)
    }
}

/// Cỡ chữ tin nhắn (px) theo `shell_settings.font_size` (`"small"` | `"medium"` | `"large"`).
#[inline]
pub fn msg_font_px(size: &str) -> f32 {
    match size.trim().to_ascii_lowercase().as_str() {
        "sm" | "small" => 13.0,
        "lg" | "large" => 16.0,
        _ => 14.0,
    }
}

/// Đồng bộ chế độ sáng/tối của `gpui_component::Theme` khớp với `shell_settings.theme`.
///
/// An toàn để gọi nhiều lần: chỉ gọi `Theme::change` khi `mode` thực sự thay đổi
/// nhằm tránh làm mới cửa sổ thừa mỗi frame.
pub fn sync_gpui_component_theme(theme: &str, window: Option<&mut Window>, cx: &mut App) {
    let target = if is_light_theme(theme) {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    };
    let needs_change = cx
        .try_global::<Theme>()
        .map(|t| t.mode != target)
        .unwrap_or(true);
    if needs_change {
        Theme::change(target, window, cx);
    }
    #[cfg(target_os = "linux")]
    if cx.has_global::<Theme>() {
        let th = gpui_component::Theme::global_mut(cx);
        if th.font_family.as_ref() != "Inter" {
            th.font_family = "Inter".into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_switches_dark_and_light() {
        let d = palette("dark");
        let l = palette("light");
        assert!(d.is_dark);
        assert!(!l.is_dark);
        assert_ne!(d.bg, l.bg);
        assert_ne!(d.chat_bg, l.chat_bg);
        assert_ne!(d.mine, l.mine);
    }

    #[test]
    fn msg_font_px_maps_sizes() {
        assert_eq!(msg_font_px("small"), 13.0);
        assert_eq!(msg_font_px("medium"), 14.0);
        assert_eq!(msg_font_px("large"), 16.0);
        assert_eq!(msg_font_px(""), 14.0);
    }

    #[test]
    fn hex_and_hexa_preserve_alpha() {
        let opaque = hex(0x0b7cff);
        assert!((opaque.a - 1.0).abs() < 1e-4);
        let soft = hexa(0x0b7cff, 0.16);
        assert!((soft.a - 0.16).abs() < 1e-4);
    }
}
