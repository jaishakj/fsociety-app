//! Native design tokens transcribed from the current web palette.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

pub const VOID: Rgb = Rgb(0x0b, 0x0b, 0x0e);
pub const PANEL: Rgb = Rgb(0x17, 0x18, 0x1c);
pub const PAPER: Rgb = Rgb(0xed, 0xed, 0xe8);
pub const STEEL: Rgb = Rgb(0x9d, 0xa3, 0xb4);
pub const SIGNAL: Rgb = Rgb(0xff, 0x2e, 0x43);
pub const SIGNAL_DIM: Rgb = Rgb(0x7a, 0x14, 0x20);

pub const FONT_DISPLAY: &str = "Clash Display";
pub const FONT_BODY: &str = "General Sans";
pub const FONT_MONO: &str = "JetBrains Mono";
pub const EASE_OUT_SOFT: [f32; 4] = [0.16, 1.0, 0.3, 1.0];

