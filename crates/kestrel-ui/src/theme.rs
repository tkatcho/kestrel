//! Exact Rust port of Kestrel's approved design system (`docs/design-reference/kestrel-native-ui.html`).
//!
//! Default baseline locked by user:
//! - Theme: `ThemeId::HostSync` (dark charcoal fallback)
//! - Accent: `AccentId::Copper` (`#e07b47`)
//! - Radius: `RadiusPreset::Sharp` (`4px` chrome corners)
//! - Density: `Density::Cozy` (`12px` category headers, `13.5px` channels, `14.5px` body)
//! - Rail: Always-open `212px` `All | Chat | Servers` rail with `34px` pictorial server icons

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbaHex(pub u32);

impl RgbaHex {
    #[must_use]
    pub const fn rgb(hex: u32) -> Self {
        Self((hex << 8) | 0xFF)
    }

    #[must_use]
    pub const fn rgba(hex: u32) -> Self {
        Self(hex)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeId {
    HostSync,
    Charcoal,
    Paper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccentId {
    Copper,
    Slate,
    Sage,
    Rose,
    Sand,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RadiusPreset {
    Sharp,
    Studio,
    Soft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Density {
    Cozy,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutMetrics {
    pub rail_width_px: f32,
    pub sidebar_width_px: f32,
    pub inspector_width_px: f32,
    pub server_icon_px: f32,
    pub message_avatar_px: f32,
    pub vc_avatar_px: f32,
    pub dm_avatar_px: f32,
    pub speaking_ring_px: f32,
    pub category_font_px: f32,
    pub channel_font_px: f32,
    pub body_font_px: f32,
    pub body_line_height_px: f32,
    pub radius_panel_px: f32,
    pub radius_control_px: f32,
    pub radius_server_icon_px: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeTokens {
    pub bg: RgbaHex,
    pub bg_sidebar: RgbaHex,
    pub bg_rail: RgbaHex,
    pub bg_surface: RgbaHex,
    pub bg_elevated: RgbaHex,
    pub bg_hover: RgbaHex,
    pub bg_active: RgbaHex,
    pub text: RgbaHex,
    pub text_secondary: RgbaHex,
    pub text_muted: RgbaHex,
    pub border: RgbaHex,
    pub border_strong: RgbaHex,
    pub accent: RgbaHex,
    pub accent_fg: RgbaHex,
    pub success: RgbaHex,
    pub warning: RgbaHex,
    pub danger: RgbaHex,
    pub metrics: LayoutMetrics,
}

impl ThemeTokens {
    /// Kestrel default locked theme: Host Sync Dark + Copper + Sharp (4px) + Cozy.
    #[must_use]
    pub const fn kestrel_default() -> Self {
        Self::resolve(
            ThemeId::HostSync,
            AccentId::Copper,
            RadiusPreset::Sharp,
            Density::Cozy,
        )
    }

    #[must_use]
    pub const fn resolve(
        theme: ThemeId,
        accent: AccentId,
        radius: RadiusPreset,
        density: Density,
    ) -> Self {
        let (
            bg,
            bg_sidebar,
            bg_rail,
            bg_surface,
            bg_elevated,
            bg_hover,
            bg_active,
            text,
            text_secondary,
            text_muted,
            border,
            border_strong,
        ) = match theme {
            ThemeId::HostSync | ThemeId::Charcoal => (
                RgbaHex::rgb(0x1B1C20),
                RgbaHex::rgb(0x16171A),
                RgbaHex::rgb(0x111215),
                RgbaHex::rgb(0x22242A),
                RgbaHex::rgb(0x292C33),
                RgbaHex::rgba(0xFFFFFF0F),
                RgbaHex::rgba(0xFFFFFF18),
                RgbaHex::rgb(0xEDEDEF),
                RgbaHex::rgb(0xB8BCC6),
                RgbaHex::rgb(0x7D828F),
                RgbaHex::rgba(0xFFFFFF14),
                RgbaHex::rgba(0xFFFFFF24),
            ),
            ThemeId::Paper => (
                RgbaHex::rgb(0xFAF9F7),
                RgbaHex::rgb(0xF3F1ED),
                RgbaHex::rgb(0xEAE7E1),
                RgbaHex::rgb(0xFFFFFF),
                RgbaHex::rgb(0xFFFFFF),
                RgbaHex::rgba(0x0000000A),
                RgbaHex::rgba(0x00000012),
                RgbaHex::rgb(0x18191C),
                RgbaHex::rgb(0x454852),
                RgbaHex::rgb(0x717582),
                RgbaHex::rgba(0x00000014),
                RgbaHex::rgba(0x00000024),
            ),
        };

        let is_light = matches!(theme, ThemeId::Paper);

        let (accent_hex, accent_fg) = if is_light {
            // WCAG 2.1 AA light-mode contrast overrides matching docs/design-reference/kestrel-native-ui.html
            match accent {
                AccentId::Copper => (RgbaHex::rgb(0xB84D1E), RgbaHex::rgb(0xFFFFFF)),
                AccentId::Slate => (RgbaHex::rgb(0x2558CC), RgbaHex::rgb(0xFFFFFF)),
                AccentId::Sage => (RgbaHex::rgb(0x1F734D), RgbaHex::rgb(0xFFFFFF)),
                AccentId::Rose => (RgbaHex::rgb(0xBE294B), RgbaHex::rgb(0xFFFFFF)),
                AccentId::Sand => (RgbaHex::rgb(0x8A5D10), RgbaHex::rgb(0xFFFFFF)),
            }
        } else {
            match accent {
                AccentId::Copper => (RgbaHex::rgb(0xE07B47), RgbaHex::rgb(0x14110F)),
                AccentId::Slate => (RgbaHex::rgb(0x6D9DF0), RgbaHex::rgb(0x0E131D)),
                AccentId::Sage => (RgbaHex::rgb(0x52B788), RgbaHex::rgb(0x0C1712)),
                AccentId::Rose => (RgbaHex::rgb(0xDF647D), RgbaHex::rgb(0x1A0C10)),
                AccentId::Sand => (RgbaHex::rgb(0xD9A84E), RgbaHex::rgb(0x19140A)),
            }
        };

        let (success, warning, danger) = if is_light {
            (
                RgbaHex::rgb(0x126B34),
                RgbaHex::rgb(0x8F4906),
                RgbaHex::rgb(0xB52222),
            )
        } else {
            (
                RgbaHex::rgb(0x4CC38A),
                RgbaHex::rgb(0xE5A94C),
                RgbaHex::rgb(0xE55B64),
            )
        };

        let (radius_panel_px, radius_control_px, radius_server_icon_px) = match radius {
            RadiusPreset::Sharp => (4.0, 4.0, 6.0),
            RadiusPreset::Studio => (14.0, 8.0, 9.0),
            RadiusPreset::Soft => (18.0, 10.0, 11.0),
        };

        let (message_avatar_px, body_font_px, body_line_height_px) = match density {
            Density::Cozy => (42.0, 14.5, 21.0),
            Density::Compact => (28.0, 14.0, 20.0),
        };

        Self {
            bg,
            bg_sidebar,
            bg_rail,
            bg_surface,
            bg_elevated,
            bg_hover,
            bg_active,
            text,
            text_secondary,
            text_muted,
            border,
            border_strong,
            accent: accent_hex,
            accent_fg,
            success,
            warning,
            danger,
            metrics: LayoutMetrics {
                rail_width_px: 212.0,
                sidebar_width_px: 232.0,
                inspector_width_px: 280.0,
                server_icon_px: 34.0,
                message_avatar_px,
                vc_avatar_px: 26.0,
                dm_avatar_px: 28.0,
                speaking_ring_px: 2.0,
                category_font_px: 12.0,
                channel_font_px: 13.5,
                body_font_px,
                body_line_height_px,
                radius_panel_px,
                radius_control_px,
                radius_server_icon_px,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_theme_matches_locked_kestrel_spec() {
        let t = ThemeTokens::kestrel_default();
        assert_eq!(t.metrics.rail_width_px, 212.0);
        assert_eq!(t.metrics.server_icon_px, 34.0);
        assert_eq!(t.metrics.category_font_px, 12.0);
        assert_eq!(t.metrics.channel_font_px, 13.5);
        assert_eq!(t.metrics.radius_control_px, 4.0);
        assert_eq!(t.metrics.speaking_ring_px, 2.0);
        assert_eq!(t.accent, RgbaHex::rgb(0xE07B47));
    }

    #[test]
    fn paper_theme_uses_wcag_light_contrast_overrides() {
        let paper = ThemeTokens::resolve(
            ThemeId::Paper,
            AccentId::Copper,
            RadiusPreset::Sharp,
            Density::Cozy,
        );
        assert_eq!(paper.accent, RgbaHex::rgb(0xB84D1E));
        assert_eq!(paper.accent_fg, RgbaHex::rgb(0xFFFFFF));
        assert_eq!(paper.success, RgbaHex::rgb(0x126B34));
        assert_eq!(paper.danger, RgbaHex::rgb(0xB52222));
    }
}
