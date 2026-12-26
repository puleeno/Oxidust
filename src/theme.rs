use iced::{Border, Color, Theme, widget::container};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        }
    }

    pub fn to_iced_theme(self) -> Theme {
        match self {
            ThemeMode::Light => Theme::Light,
            ThemeMode::Dark => Theme::Dark,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub surface_alt: Color,
    pub border: Color,
    pub text: Color,
    pub text_muted: Color,
    pub blue: Color,
    pub blue_bg: Color,
    pub green: Color,
    pub green_bg: Color,
    pub amber: Color,
    pub amber_bg: Color,
    pub red: Color,
    pub red_bg: Color,
}

impl Palette {
    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self {
                bg: Color::from_rgb8(0xee, 0xf2, 0xf6),
                surface: Color::WHITE,
                surface_alt: Color::from_rgb8(0xf5, 0xf8, 0xfb),
                border: Color::from_rgb8(0xd9, 0xe2, 0xec),
                text: Color::from_rgb8(0x1c, 0x28, 0x38),
                text_muted: Color::from_rgb8(0x4e, 0x61, 0x7a),
                blue: Color::from_rgb8(0x00, 0x72, 0xc6),
                blue_bg: Color::from_rgb8(0xe8, 0xf3, 0xfc),
                green: Color::from_rgb8(0x2f, 0xa8, 0x49),
                green_bg: Color::from_rgb8(0xe9, 0xf7, 0xec),
                amber: Color::from_rgb8(0xe6, 0x8a, 0x19),
                amber_bg: Color::from_rgb8(0xfd, 0xf3, 0xe7),
                red: Color::from_rgb8(0xd9, 0x3b, 0x38),
                red_bg: Color::from_rgb8(0xfc, 0xec, 0xec),
            },
            ThemeMode::Dark => Self {
                bg: Color::from_rgb8(0x0f, 0x17, 0x23),
                surface: Color::from_rgb8(0x15, 0x20, 0x30),
                surface_alt: Color::from_rgb8(0x11, 0x1b, 0x29),
                border: Color::from_rgb8(0x24, 0x34, 0x49),
                text: Color::from_rgb8(0xe6, 0xed, 0xf5),
                text_muted: Color::from_rgb8(0x9c, 0xb0, 0xc8),
                blue: Color::from_rgb8(0x4a, 0xa3, 0xe8),
                blue_bg: Color::from_rgb8(0x18, 0x2c, 0x44),
                green: Color::from_rgb8(0x66, 0xd9, 0x7e),
                green_bg: Color::from_rgb8(0x19, 0x33, 0x22),
                amber: Color::from_rgb8(0xf5, 0xa6, 0x23),
                amber_bg: Color::from_rgb8(0x36, 0x28, 0x14),
                red: Color::from_rgb8(0xf0, 0x62, 0x5f),
                red_bg: Color::from_rgb8(0x38, 0x1a, 0x1a),
            },
        }
    }
}

pub fn card_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(p.surface.into()),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 8.0.into(),
        },
        text_color: Some(p.text),
        ..Default::default()
    }
}

pub fn surface_alt_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(p.surface_alt.into()),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 6.0.into(),
        },
        text_color: Some(p.text),
        ..Default::default()
    }
}

pub fn badge_style(bg: Color, fg: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(bg.into()),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 6.0.into(),
        },
        text_color: Some(fg),
        ..Default::default()
    }
}
