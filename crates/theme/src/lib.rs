//! Native design tokens transcribed from the current dark storefront palette.
//! Note: the web storefront moved to a cream/orange palette in Dec 2026; the app
//! intentionally keeps this dark SIGNAL + kicks volt palette until owner sign-off.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// Packs this RGB token with `alpha` in Makepad's `RRGGBBAA` color format.
    pub const fn with_alpha(self, alpha: u8) -> u32 {
        ((self.0 as u32) << 24) | ((self.1 as u32) << 16) | ((self.2 as u32) << 8) | (alpha as u32)
    }

    /// Packs this opaque RGB token in Makepad's `RRGGBBAA` color format.
    pub const fn to_rgba_u32(self) -> u32 {
        self.with_alpha(0xff)
    }

    pub fn contrast_ratio(self, other: Self) -> f32 {
        let luminance = |rgb: Self| {
            let linear = |channel: u8| {
                let value = f32::from(channel) / 255.0;
                if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(rgb.0) + 0.7152 * linear(rgb.1) + 0.0722 * linear(rgb.2)
        };
        let first = luminance(self);
        let second = luminance(other);
        (first.max(second) + 0.05) / (first.min(second) + 0.05)
    }
}

pub const VOID: Rgb = Rgb(0x0b, 0x0b, 0x0e);
pub const PANEL: Rgb = Rgb(0x17, 0x18, 0x1c);
pub const PAPER: Rgb = Rgb(0xed, 0xed, 0xe8);
pub const STEEL: Rgb = Rgb(0x9d, 0xa3, 0xb4);
pub const SIGNAL: Rgb = Rgb(0xff, 0x2e, 0x43);
pub const SIGNAL_DIM: Rgb = Rgb(0x7a, 0x14, 0x20);
pub const PANEL_SUBTLE: Rgb = Rgb(0x1b, 0x1c, 0x21);
pub const PANEL_RAISED: Rgb = Rgb(0x24, 0x25, 0x2a);
pub const PANEL_HOVER: Rgb = Rgb(0x30, 0x31, 0x37);
pub const PANEL_BORDER_SOFT: Rgb = Rgb(0x38, 0x39, 0x41);
pub const PANEL_BORDER: Rgb = Rgb(0x41, 0x42, 0x49);
pub const SIGNAL_PRESSED: Rgb = Rgb(0x9f, 0x1f, 0x2e);
pub const SIGNAL_HOVER: Rgb = Rgb(0xff, 0x50, 0x63);
pub const SIGNAL_PRICE: Rgb = Rgb(0xff, 0x59, 0x69);
pub const IMAGE_SURFACE: Rgb = Rgb(0xf3, 0xf2, 0xef);
pub const GLASS_TINT: Rgb = Rgb(0x16, 0x17, 0x1b);
pub const GLASS_SURFACE: Rgb = Rgb(0x1c, 0x1c, 0x1e);
pub const GLASS_RAISED: Rgb = Rgb(0x2c, 0x2c, 0x2e);
pub const GLASS_EDGE_LIGHT: Rgb = Rgb(0xf5, 0xf5, 0xf7);
pub const GLASS_TAB_INACTIVE: Rgb = Rgb(0xd6, 0xd9, 0xe2);
pub const GLASS_SHADOW: Rgb = Rgb(0x00, 0x00, 0x00);
pub const SIGNAL_APPLE_CTA: Rgb = Rgb(0xd1, 0x1e, 0x35);
pub const SIGNAL_APPLE_CTA_HOVER: Rgb = Rgb(0xe0, 0x28, 0x40);
pub const SIGNAL_APPLE_CTA_DOWN: Rgb = Rgb(0xa8, 0x17, 0x2a);

// Cyber Streetwear / Kicks section tokens
pub const KICKS_VOID: Rgb = Rgb(0x0a, 0x0c, 0x10);
pub const KICKS_SURFACE: Rgb = Rgb(0x13, 0x16, 0x1e);
pub const KICKS_RAISED: Rgb = Rgb(0x1c, 0x21, 0x2c);
pub const KICKS_STUDIO: Rgb = Rgb(0xf4, 0xf6, 0xf9);
pub const KICKS_VOLT: Rgb = Rgb(0xb8, 0xff, 0x1a);
pub const KICKS_VOLT_DIM: Rgb = Rgb(0x28, 0x48, 0x10);
pub const KICKS_MINT: Rgb = Rgb(0x2c, 0xe6, 0xa8);
pub const KICKS_VIOLET: Rgb = Rgb(0x8b, 0x5c, 0xf6);
pub const KICKS_MAGENTA: Rgb = Rgb(0xff, 0x2e, 0x93);

// Semantic colour roles (Phase 6 design system)
pub const SURFACE: Rgb = PANEL;
pub const SURFACE_RAISED: Rgb = PANEL_RAISED;
pub const ON_SURFACE: Rgb = PAPER;
pub const ON_SURFACE_MUTED: Rgb = STEEL;
pub const OUTLINE: Rgb = PANEL_BORDER_SOFT;
pub const ACCENT: Rgb = SIGNAL;
pub const ACCENT_PRESSED: Rgb = SIGNAL_PRESSED;
pub const SUCCESS: Rgb = KICKS_MINT;
pub const WARNING: Rgb = KICKS_VOLT;

// Water-drop Liquid Glass material tokens (single source of truth; blur = 0.0)
pub const GLASS_REFRACTION: f32 = 6.5;
pub const GLASS_EDGE_THICKNESS: f32 = 26.0;
pub const GLASS_COLOUR_SPLIT: f32 = 0.030;
pub const GLASS_BLUR: f32 = 0.0;
pub const GLASS_TINT_ALPHA: f32 = 0.0;
pub const GLASS_SATURATION: f32 = 1.16;

// iOS-exact toggle & destructive colour tokens (swap TOGGLE_ON to switch accent)
pub const TOGGLE_ON: Rgb = Rgb(0x34, 0xc7, 0x59);
pub const TOGGLE_OFF: Rgb = Rgb(0x39, 0x39, 0x3d);
pub const DESTRUCTIVE: Rgb = Rgb(0xff, 0x45, 0x3a);

// Bundled open-licensed fonts (SIL OFL 1.1; see apps/mobile/resources/Inter-OFL.txt)
pub const FONT_DISPLAY: &str = "Inter";
pub const FONT_BODY: &str = "Inter";
pub const FONT_MONO: &str = "JetBrains Mono";
pub const EASE_OUT_SOFT: [f32; 4] = [0.16, 1.0, 0.3, 1.0];

// Type scale tokens (sp) — minimum readable size is 11.0 sp.
pub const TYPE_DISPLAY: f32 = 34.0;
pub const TYPE_HEADLINE_LG: f32 = 30.0;
pub const TYPE_HEADLINE: f32 = 22.0;
pub const TYPE_TITLE_LG: f32 = 20.0;
pub const TYPE_TITLE: f32 = 16.0;
pub const TYPE_BODY_LG: f32 = 16.0;
pub const TYPE_BODY: f32 = 14.0;
pub const TYPE_LABEL: f32 = 12.0;
pub const TYPE_LABEL_MIN: f32 = 11.0;
pub const TYPE_MIN_READABLE: f32 = 11.0;

// 4dp spacing grid & shared shape tokens
pub const SPACE_1: f32 = 4.0;
pub const SPACE_2: f32 = 8.0;
pub const SPACE_3: f32 = 12.0;
pub const SPACE_4: f32 = 16.0;
pub const SPACE_5: f32 = 20.0;
pub const SPACE_6: f32 = 24.0;
pub const PAGE_GUTTER: f32 = SPACE_4;

pub const RADIUS_CARD: f32 = 16.0;
pub const RADIUS_THUMBNAIL: f32 = 12.0;
pub const RADIUS_SHEET_TOP: f32 = 26.0;
pub const RADIUS_PILL: f32 = 999.0;
pub const HAIRLINE: f32 = 0.5;
pub const MIN_TOUCH_TARGET: f32 = 48.0;

#[cfg(test)]
mod tests {
    use super::{
        Rgb, ACCENT, KICKS_SURFACE, KICKS_VOID, KICKS_VOLT, KICKS_VOLT_DIM, MIN_TOUCH_TARGET,
        ON_SURFACE, ON_SURFACE_MUTED, PAGE_GUTTER, PANEL, PAPER, RADIUS_CARD, RADIUS_SHEET_TOP,
        RADIUS_THUMBNAIL, SIGNAL, SIGNAL_APPLE_CTA, SIGNAL_DIM, SPACE_1, STEEL, SURFACE,
        TYPE_MIN_READABLE, VOID,
    };

    #[test]
    fn makepad_color_packing_is_rgba() {
        assert_eq!(Rgb(0x12, 0x34, 0x56).to_rgba_u32(), 0x1234_56ff);
        assert_eq!(Rgb(0x12, 0x34, 0x56).with_alpha(0x80), 0x1234_5680);
        assert_eq!(SIGNAL.to_rgba_u32(), 0xff2e_43ff);
    }

    #[test]
    fn storefront_text_and_button_pairs_meet_wcag_aa_contrast() {
        for (foreground, background) in [
            (PAPER, VOID),
            (STEEL, VOID),
            (SIGNAL, VOID),
            (VOID, SIGNAL),
            (PAPER, SIGNAL_APPLE_CTA),
            (PAPER, SIGNAL_DIM),
            (STEEL, PANEL),
            (KICKS_VOLT, KICKS_VOID),
            (KICKS_VOLT, KICKS_SURFACE),
            (PAPER, KICKS_VOLT_DIM),
            (ON_SURFACE, SURFACE),
            (ON_SURFACE_MUTED, SURFACE),
            (ACCENT, VOID),
        ] {
            assert!(
                foreground.contrast_ratio(background) >= 4.5,
                "contrast {}:1 is too low",
                foreground.contrast_ratio(background)
            );
        }
    }

    #[test]
    fn design_system_metrics_meet_floor_and_grid() {
        const {
            assert!(TYPE_MIN_READABLE >= 11.0);
            assert!(MIN_TOUCH_TARGET >= 48.0);
        }
        assert_eq!(SPACE_1, 4.0);
        assert_eq!(PAGE_GUTTER, 16.0);
        assert_eq!(RADIUS_CARD, 16.0);
        assert_eq!(RADIUS_THUMBNAIL, 12.0);
        assert_eq!(RADIUS_SHEET_TOP, 26.0);
    }

    #[test]
    fn water_drop_glass_tokens_match_spec() {
        const {
            assert!(super::GLASS_BLUR == 0.0);
            assert!(super::GLASS_TINT_ALPHA == 0.0);
            assert!(super::GLASS_REFRACTION > 0.0);
            assert!(super::GLASS_EDGE_THICKNESS == 26.0);
            assert!(super::GLASS_COLOUR_SPLIT == 0.030);
        }
    }
}
