//! Theme tokens (ADR-0017 as amended, ADR-0100): the colours of the
//! light, dark and night palettes as data, and System, which is the OS
//! appearance answered at paint time.
//!
//! The web's CSS custom properties, the TUI's ratatui colours and the
//! native apps' colour sets all derive from these numbers. The values are
//! the web stylesheet's (crates/web/index.html); a change here is a change
//! the stylesheet must follow, and the web crate's tests hold the two
//! together until the stylesheet is generated from the model.

/// One sRGB colour, the token's value with no platform type attached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Rgb { r, g, b }
    }

    /// The colour as a CSS hex literal, `#rrggbb`: what the stylesheet
    /// carries and what an exported document writes.
    pub fn hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// WCAG relative luminance (1.4.3's formula).
    fn luminance(&self) -> f64 {
        fn channel(c: u8) -> f64 {
            let c = f64::from(c) / 255.0;
            if c <= 0.039_28 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }
}

/// The contrast between two colours as WCAG measures it, 1.0 to 21.0:
/// the number docs/accessibility.md records per token pair.
pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (a.luminance(), b.luminance());
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// The theme setting: light, dark, night, or System for "follow the OS".
/// The TUI hosts only the first three (ADR-0017 amendment): its colours
/// are the terminal's, so it has no OS appearance to follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
    Night,
    System,
}

impl Theme {
    /// The four themes, in the order the Settings menus list them.
    pub const ALL: [Theme; 4] = [Theme::Light, Theme::Dark, Theme::Night, Theme::System];

    /// The name a setting stores and a stylesheet attribute carries.
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::Night => "night",
            Theme::System => "system",
        }
    }

    /// A stored setting's theme, `None` for anything else.
    pub fn from_str(name: &str) -> Option<Self> {
        match name {
            "light" => Some(Theme::Light),
            "dark" => Some(Theme::Dark),
            "night" => Some(Theme::Night),
            "system" => Some(Theme::System),
            _ => None,
        }
    }

    /// The theme this one paints as: System is the OS appearance, every
    /// other theme is itself.
    pub fn resolved(self, appearance: SystemAppearance) -> Theme {
        match self {
            Theme::System => match appearance {
                SystemAppearance::Light => Theme::Light,
                SystemAppearance::Dark => Theme::Dark,
            },
            fixed => fixed,
        }
    }

    /// The token set this theme paints, with System resolved through the
    /// OS appearance first.
    pub fn palette(self, appearance: SystemAppearance) -> &'static ThemeColors {
        match self.resolved(appearance) {
            Theme::Light => &LIGHT,
            Theme::Night => &NIGHT,
            Theme::Dark | Theme::System => &DARK,
        }
    }
}

/// What the OS reports its appearance as: the only question System asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemAppearance {
    Light,
    Dark,
}

/// One theme's tokens. The names are the web's CSS custom properties, so
/// a frontend can map them one to one; `curves` is `--curve-1` to
/// `--curve-3` (curve 0 is the accent).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeColors {
    pub bg: Rgb,
    pub panel: Rgb,
    pub border: Rgb,
    pub text: Rgb,
    pub muted: Rgb,
    pub accent: Rgb,
    pub danger: Rgb,
    pub on_accent: Rgb,
    pub curves: [Rgb; 3],
}

/// Night: long-wavelength reds on near-black, for dark-adapted eyes. The
/// curve palette stays inside warm hues so no blue light leaks in
/// (ADR-0017); the dash patterns still tell the curves apart.
pub const NIGHT: ThemeColors = ThemeColors {
    bg: Rgb::new(0x0d, 0x00, 0x00),
    panel: Rgb::new(0x17, 0x04, 0x04),
    border: Rgb::new(0xaa, 0x40, 0x33),
    text: Rgb::new(0xff, 0xb3, 0xa8),
    muted: Rgb::new(0xd9, 0x88, 0x78),
    accent: Rgb::new(0xff, 0x6b, 0x5a),
    danger: Rgb::new(0xff, 0xb3, 0xa8),
    on_accent: Rgb::new(0x1a, 0x00, 0x00),
    curves: [
        Rgb::new(0xff, 0xb3, 0x40),
        Rgb::new(0xff, 0x9e, 0x8a),
        Rgb::new(0xe0, 0x48, 0x3e),
    ],
};

/// Light: near-white canvas, darker teal accent and darker curve colours
/// (ADR-0017). Every value clears WCAG 1.4.3 (text 4.5:1) and 1.4.11
/// (non-text 3:1) against the canvas it sits on.
pub const LIGHT: ThemeColors = ThemeColors {
    bg: Rgb::new(0xf7, 0xf8, 0xf8),
    panel: Rgb::new(0xff, 0xff, 0xff),
    border: Rgb::new(0x80, 0x85, 0x8a),
    text: Rgb::new(0x1b, 0x1d, 0x1f),
    muted: Rgb::new(0x56, 0x5d, 0x63),
    accent: Rgb::new(0x0e, 0x80, 0x74),
    danger: Rgb::new(0xa3, 0x23, 0x1a),
    on_accent: Rgb::new(0xff, 0xff, 0xff),
    curves: [
        Rgb::new(0x1e, 0x66, 0xc8),
        Rgb::new(0x9a, 0x5b, 0x00),
        Rgb::new(0x7a, 0x4b, 0xd6),
    ],
};

/// Dark: the existing palette, unchanged (ADR-0017). It is also the
/// stylesheet's fallback, so the first painted frame never flashes.
pub const DARK: ThemeColors = ThemeColors {
    bg: Rgb::new(0x14, 0x14, 0x16),
    panel: Rgb::new(0x1d, 0x1f, 0x22),
    border: Rgb::new(0x6a, 0x6b, 0x70),
    text: Rgb::new(0xf5, 0xf6, 0xf7),
    muted: Rgb::new(0x9a, 0x9b, 0xa2),
    accent: Rgb::new(0x2d, 0xd4, 0xbf),
    danger: Rgb::new(0xff, 0x7b, 0x72),
    on_accent: Rgb::new(0x0b, 0x15, 0x12),
    curves: [
        Rgb::new(0x4d, 0xa3, 0xff),
        Rgb::new(0xff, 0xb3, 0x40),
        Rgb::new(0xc3, 0x9d, 0xff),
    ],
};
