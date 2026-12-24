// Copyright 2026 EditCOSMIC Contributors
// SPDX-License-Identifier: MPL-2.0

use std::sync::atomic::{AtomicU8, Ordering};

use cosmic::iced::widget::text_editor;
use cosmic::iced::{Background, Border, Color, Radius, Vector};
use cosmic::widget::button;
use cosmic::widget::container;
use cosmic::Theme;

use crate::settings::EditorTheme;

static ACTIVE_EDITOR_THEME: AtomicU8 = AtomicU8::new(0);

pub fn set_active_theme(theme: EditorTheme) {
    ACTIVE_EDITOR_THEME.store(theme.index(), Ordering::Relaxed);
}

pub fn active_editor_theme() -> EditorTheme {
    EditorTheme::from_index(ACTIVE_EDITOR_THEME.load(Ordering::Relaxed))
}

/// Complete CotEditor paper surface & hairline palette for the currently selected `EditorTheme`.
#[derive(Clone, Copy)]
pub struct PaperPalette {
    pub canvas: Color,
    pub chrome: Color,
    pub chrome_inactive: Color,
    pub inspector: Color,
    pub hairline: Color,
    pub text: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub selection: Color,
    pub hover: Color,
    pub pressed: Color,
    pub is_dark: bool,
}

impl PaperPalette {
    pub fn from_theme(theme: &Theme) -> Self {
        let editor_theme = active_editor_theme();
        let system_is_dark = theme.theme_type.is_dark();

        match editor_theme {
            EditorTheme::System => Self::from_cosmic(theme, system_is_dark),
            EditorTheme::PaperLight => Self::light(
                Color::from_rgb8(0xFC, 0xFC, 0xFD),
                Color::from_rgb8(0x24, 0x29, 0x2F),
                Color::from_rgb8(0x00, 0x7A, 0xA8),
            ),
            EditorTheme::Sepia => Self::light(
                Color::from_rgb8(0xF5, 0xEE, 0xDC),
                Color::from_rgb8(0x3B, 0x31, 0x25),
                Color::from_rgb8(0x9C, 0x5A, 0x25),
            ),
            EditorTheme::SolarizedLight => Self::light(
                Color::from_rgb8(0xFD, 0xF6, 0xE3),
                Color::from_rgb8(0x58, 0x6E, 0x75),
                Color::from_rgb8(0x26, 0x8B, 0xD2),
            ),
            EditorTheme::GruvboxLight => Self::light(
                Color::from_rgb8(0xFB, 0xF1, 0xC7),
                Color::from_rgb8(0x3C, 0x38, 0x36),
                Color::from_rgb8(0xAF, 0x3A, 0x03),
            ),
            EditorTheme::OneHalfLight => Self::light(
                Color::from_rgb8(0xFA, 0xFA, 0xFA),
                Color::from_rgb8(0x38, 0x3A, 0x42),
                Color::from_rgb8(0x01, 0x84, 0xBC),
            ),
            EditorTheme::GraphiteDark => Self::dark(
                Color::from_rgb8(0x1E, 0x22, 0x28),
                Color::from_rgb8(0xD8, 0xDE, 0xE9),
                Color::from_rgb8(0x52, 0xB8, 0xD4),
            ),
            EditorTheme::Nord => Self::dark(
                Color::from_rgb8(0x2E, 0x34, 0x40),
                Color::from_rgb8(0xEC, 0xEF, 0xF4),
                Color::from_rgb8(0x88, 0xC0, 0xD0),
            ),
            EditorTheme::Dracula => Self::dark(
                Color::from_rgb8(0x28, 0x2A, 0x36),
                Color::from_rgb8(0xF8, 0xF8, 0xF2),
                Color::from_rgb8(0xBD, 0x93, 0xF9),
            ),
            EditorTheme::GruvboxDark => Self::dark(
                Color::from_rgb8(0x28, 0x28, 0x28),
                Color::from_rgb8(0xEB, 0xDB, 0xB2),
                Color::from_rgb8(0xFE, 0x80, 0x19),
            ),
            EditorTheme::SolarizedDark => Self::dark(
                Color::from_rgb8(0x00, 0x2B, 0x36),
                Color::from_rgb8(0x93, 0xA1, 0xA1),
                Color::from_rgb8(0x2A, 0xA1, 0x98),
            ),
            EditorTheme::Monokai => Self::dark(
                Color::from_rgb8(0x27, 0x28, 0x22),
                Color::from_rgb8(0xF8, 0xF8, 0xF2),
                Color::from_rgb8(0xA6, 0xE2, 0x2E),
            ),
        }
    }

    fn from_cosmic(theme: &Theme, is_dark: bool) -> Self {
        let c = theme.cosmic();
        let bg_c = c.background(false);
        let base = Color::from(bg_c.base);
        let fg = Color::from(bg_c.on);
        let accent = Color::from(c.accent_color());
        if is_dark {
            Self::dark(base, fg, accent)
        } else {
            Self::light(mix(base, Color::WHITE, 0.45), fg, accent)
        }
    }

    fn light(canvas: Color, text: Color, accent: Color) -> Self {
        Self {
            canvas,
            chrome: mix(canvas, Color::BLACK, 0.035),
            chrome_inactive: mix(canvas, Color::BLACK, 0.065),
            inspector: mix(canvas, Color::BLACK, 0.025),
            hairline: Color::from_rgba(0.0, 0.0, 0.0, 0.09),
            text,
            text_muted: text.scale_alpha(0.55),
            accent,
            selection: accent.scale_alpha(0.24),
            hover: Color::from_rgba(0.0, 0.0, 0.0, 0.055),
            pressed: Color::from_rgba(0.0, 0.0, 0.0, 0.10),
            is_dark: false,
        }
    }

    fn dark(canvas: Color, text: Color, accent: Color) -> Self {
        Self {
            canvas,
            chrome: mix(canvas, Color::BLACK, 0.18),
            chrome_inactive: mix(canvas, Color::BLACK, 0.28),
            inspector: mix(canvas, Color::BLACK, 0.12),
            hairline: Color::from_rgba(1.0, 1.0, 1.0, 0.09),
            text,
            text_muted: text.scale_alpha(0.56),
            accent,
            selection: accent.scale_alpha(0.30),
            hover: Color::from_rgba(1.0, 1.0, 1.0, 0.07),
            pressed: Color::from_rgba(1.0, 1.0, 1.0, 0.12),
            is_dark: true,
        }
    }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let inv = 1.0 - t;
    Color::from_rgba(
        a.r * inv + b.r * t,
        a.g * inv + b.g * t,
        a.b * inv + b.b * t,
        a.a * inv + b.a * t,
    )
}

/// Seamless, borderless CotEditor paper canvas styling.
pub fn editor_style(theme: &Theme, _status: text_editor::Status) -> text_editor::Style {
    let p = PaperPalette::from_theme(theme);
    text_editor::Style {
        background: Background::Color(p.canvas),
        border: Border::default(),
        placeholder: p.text.scale_alpha(0.32),
        value: p.text,
        selection: p.selection,
    }
}

/// Seamless editor surface background.
pub fn editor_surface_style(theme: &Theme) -> container::Style {
    let p = PaperPalette::from_theme(theme);
    container::Style {
        icon_color: None,
        background: Some(Background::Color(p.canvas)),
        text_color: Some(p.text),
        border: Border::default(),
        shadow: Default::default(),
        snap: true,
    }
}

/// Quiet unified chrome bar (top find bar / bottom status bar).
pub fn chrome_bar_style(theme: &Theme) -> container::Style {
    let p = PaperPalette::from_theme(theme);
    container::Style {
        icon_color: Some(p.text_muted),
        background: Some(Background::Color(p.chrome)),
        text_color: Some(p.text),
        border: Border::default(),
        shadow: Default::default(),
        snap: true,
    }
}

/// Slim recessed tab strip background.
pub fn tab_strip_style(theme: &Theme) -> container::Style {
    let p = PaperPalette::from_theme(theme);
    container::Style {
        icon_color: Some(p.text_muted),
        background: Some(Background::Color(p.chrome_inactive)),
        text_color: Some(p.text),
        border: Border::default(),
        shadow: Default::default(),
        snap: true,
    }
}

/// Right-side Document Inspector & Settings sidebar surface.
pub fn inspector_style(theme: &Theme) -> container::Style {
    let p = PaperPalette::from_theme(theme);
    container::Style {
        icon_color: Some(p.text_muted),
        background: Some(Background::Color(p.inspector)),
        text_color: Some(p.text),
        border: Border::default(),
        shadow: Default::default(),
        snap: true,
    }
}

/// Razor-thin 1px hairline divider.
pub fn hairline_style(theme: &Theme) -> container::Style {
    let p = PaperPalette::from_theme(theme);
    container::Style {
        icon_color: None,
        background: Some(Background::Color(p.hairline)),
        ..Default::default()
    }
}

/// Dimmed backdrop for the centered CotEditor Settings sheet.
pub fn modal_backdrop_style(theme: &Theme) -> container::Style {
    let p = PaperPalette::from_theme(theme);
    container::Style {
        icon_color: None,
        background: Some(Background::Color(if p.is_dark {
            Color::from_rgba(0.0, 0.0, 0.0, 0.42)
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, 0.16)
        })),
        text_color: Some(p.text),
        border: Border::default(),
        shadow: Default::default(),
        snap: true,
    }
}

/// Crisp rounded Settings card container.
pub fn settings_card_style(theme: &Theme) -> container::Style {
    let p = PaperPalette::from_theme(theme);
    container::Style {
        icon_color: Some(p.text_muted),
        background: Some(Background::Color(p.canvas)),
        text_color: Some(p.text),
        border: Border {
            color: p.hairline,
            width: 1.0,
            radius: Radius::from(12.0),
        },
        shadow: cosmic::iced::Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if p.is_dark { 0.45 } else { 0.16 }),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 28.0,
        },
        snap: true,
    }
}

/// Miniature swatch card preview inside the Settings theme grid.
pub fn swatch_box_style(canvas: Color, border: Color) -> container::Style {
    container::Style {
        icon_color: None,
        background: Some(Background::Color(canvas)),
        border: Border {
            color: border,
            width: 1.0,
            radius: Radius::from(6.0),
        },
        ..Default::default()
    }
}

/// Tiny colored bar inside a theme swatch preview.
pub fn swatch_bar_style(color: Color) -> container::Style {
    container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            radius: Radius::from(2.0),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Selectable theme card button style in Settings.
pub fn theme_card_class(selected: bool) -> cosmic::theme::Button {
    cosmic::theme::Button::Custom {
        active: Box::new(move |_focused, theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: Some(Background::Color(if selected {
                    p.accent.scale_alpha(0.14)
                } else {
                    p.chrome
                })),
                text_color: Some(if selected { p.text } else { p.text_muted }),
                icon_color: Some(p.accent),
                border_radius: Radius::from(8.0),
                border_width: if selected { 2.0 } else { 1.0 },
                border_color: if selected { p.accent } else { p.hairline },
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
        hovered: Box::new(move |_focused, theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: Some(Background::Color(if selected {
                    p.accent.scale_alpha(0.18)
                } else {
                    p.hover
                })),
                text_color: Some(p.text),
                icon_color: Some(p.accent),
                border_radius: Radius::from(8.0),
                border_width: if selected { 2.0 } else { 1.0 },
                border_color: if selected {
                    p.accent
                } else {
                    p.text_muted.scale_alpha(0.35)
                },
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
        pressed: Box::new(move |_focused, theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: Some(Background::Color(p.accent.scale_alpha(0.24))),
                text_color: Some(p.text),
                icon_color: Some(p.accent),
                border_radius: Radius::from(8.0),
                border_width: 2.0,
                border_color: p.accent,
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
        disabled: Box::new(move |theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: None,
                text_color: Some(p.text_muted),
                icon_color: Some(p.text_muted),
                border_radius: Radius::from(8.0),
                border_width: 1.0,
                border_color: p.hairline,
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
    }
}

/// Flat subtle tab button style matching CotEditor's slim tab strip.
pub fn tab_button_class(active: bool) -> cosmic::theme::Button {
    cosmic::theme::Button::Custom {
        active: Box::new(move |_focused, theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: Some(Background::Color(if active {
                    p.canvas
                } else {
                    Color::TRANSPARENT
                })),
                text_color: Some(if active { p.text } else { p.text_muted }),
                icon_color: Some(if active {
                    p.text_muted
                } else {
                    p.text_muted.scale_alpha(0.65)
                }),
                border_radius: Radius::from(0.0),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
        hovered: Box::new(move |_focused, theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: Some(Background::Color(if active { p.canvas } else { p.hover })),
                text_color: Some(p.text),
                icon_color: Some(p.text),
                border_radius: Radius::from(0.0),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
        pressed: Box::new(move |_focused, theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: Some(Background::Color(if active { p.canvas } else { p.pressed })),
                text_color: Some(p.text),
                icon_color: Some(p.text),
                border_radius: Radius::from(0.0),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
        disabled: Box::new(move |theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: None,
                text_color: Some(p.text_muted.scale_alpha(0.5)),
                icon_color: Some(p.text_muted.scale_alpha(0.5)),
                border_radius: Radius::from(0.0),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
    }
}

/// Feather-light flat button used in the slim 24px status bar, find toggles, and inspector.
pub fn quiet_pill_class(active: bool, radius: f32) -> cosmic::theme::Button {
    cosmic::theme::Button::Custom {
        active: Box::new(move |_focused, theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: if active {
                    Some(Background::Color(p.accent.scale_alpha(0.20)))
                } else {
                    None
                },
                text_color: Some(if active { p.accent } else { p.text_muted }),
                icon_color: Some(if active { p.accent } else { p.text_muted }),
                border_radius: Radius::from(radius),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
        hovered: Box::new(move |_focused, theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: Some(Background::Color(if active {
                    p.accent.scale_alpha(0.26)
                } else {
                    p.hover
                })),
                text_color: Some(if active { p.accent } else { p.text }),
                icon_color: Some(if active { p.accent } else { p.text }),
                border_radius: Radius::from(radius),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
        pressed: Box::new(move |_focused, theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: Some(Background::Color(if active {
                    p.accent.scale_alpha(0.34)
                } else {
                    p.pressed
                })),
                text_color: Some(p.text),
                icon_color: Some(p.text),
                border_radius: Radius::from(radius),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
        disabled: Box::new(move |theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: None,
                text_color: Some(p.text_muted.scale_alpha(0.4)),
                icon_color: Some(p.text_muted.scale_alpha(0.4)),
                border_radius: Radius::from(radius),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
    }
}

/// Subtle pill button with hairline border (used for Replace / Replace All & Settings segmented controls).
pub fn subtle_outlined_class() -> cosmic::theme::Button {
    cosmic::theme::Button::Custom {
        active: Box::new(|_focused, theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: Some(Background::Color(p.canvas)),
                text_color: Some(p.text),
                icon_color: Some(p.text),
                border_radius: Radius::from(5.0),
                border_width: 1.0,
                border_color: p.hairline,
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
        hovered: Box::new(|_focused, theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: Some(Background::Color(p.hover)),
                text_color: Some(p.text),
                icon_color: Some(p.text),
                border_radius: Radius::from(5.0),
                border_width: 1.0,
                border_color: p.text_muted.scale_alpha(0.35),
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
        pressed: Box::new(|_focused, theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: Some(Background::Color(p.pressed)),
                text_color: Some(p.text),
                icon_color: Some(p.text),
                border_radius: Radius::from(5.0),
                border_width: 1.0,
                border_color: p.text_muted.scale_alpha(0.45),
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
        disabled: Box::new(|theme| {
            let p = PaperPalette::from_theme(theme);
            button::Style {
                background: None,
                text_color: Some(p.text_muted.scale_alpha(0.4)),
                icon_color: Some(p.text_muted.scale_alpha(0.4)),
                border_radius: Radius::from(5.0),
                border_width: 1.0,
                border_color: p.hairline,
                outline_width: 0.0,
                outline_color: Color::TRANSPARENT,
                overlay: None,
                shadow_offset: Vector::ZERO,
            }
        }),
    }
}

/// Active toolbar toggle icon style (clean monochrome, gentle accent tint when toggled ON).
pub fn toolbar_icon_class(active: bool) -> cosmic::theme::Button {
    quiet_pill_class(active, 6.0)
}
