//! Maps [`AppTheme`] tokens into GPUI Kit's component theme and exposes
//! flat-color helpers for custom-drawn surfaces.

use cs_ui::{AppTheme, ThemeStore, parse_hex};
use gpui_kit::component::{Theme as KitTheme, ThemeMode};
use gpui_kit::{App, Hsla, Rgba, px, rgb};

/// Resolve the saved app theme by name.
pub fn load_theme(name: &str) -> AppTheme {
    match ThemeStore::platform() {
        Ok(store) => store.resolve(name),
        Err(_) => AppTheme::builtin_by_name(name).unwrap_or_else(AppTheme::paper),
    }
}

/// Convert `#RRGGBB` into a GPUI color.
pub fn color(hex: &str) -> Rgba {
    match parse_hex(hex) {
        Ok([r, g, b]) => rgb((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)),
        Err(_) => rgb(0x000000),
    }
}

/// Convert `#RRGGBB` into an `Hsla` for GPUI Kit components.
pub fn hsla(hex: &str) -> Hsla {
    color(hex).into()
}

/// Flat color palette snapshot used during rendering (all `Copy`).
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub canvas: Rgba,
    pub surface: Rgba,
    pub surface_alt: Rgba,
    pub field: Rgba,
    pub hover: Rgba,
    pub selection: Rgba,
    pub text: Rgba,
    pub text_muted: Rgba,
    pub text_faint: Rgba,
    pub accent: Rgba,
    pub accent_hover: Rgba,
    pub accent_text: Rgba,
    pub success: Rgba,
    pub warning: Rgba,
    pub danger: Rgba,
    pub info: Rgba,
    pub radius: f32,
}

impl Palette {
    pub fn from_theme(theme: &AppTheme) -> Self {
        let c = &theme.colors;
        Self {
            canvas: color(&c.canvas),
            surface: color(&c.surface),
            surface_alt: color(&c.surface_alt),
            field: color(&c.field),
            hover: color(&c.hover),
            selection: color(&c.selection),
            text: color(&c.text),
            text_muted: color(&c.text_muted),
            text_faint: color(&c.text_faint),
            accent: color(&c.accent),
            accent_hover: color(&c.accent_hover),
            accent_text: color(&c.accent_text),
            success: color(&c.success),
            warning: color(&c.warning),
            danger: color(&c.danger),
            info: color(&c.info),
            radius: f32::from(theme.radius),
        }
    }
}

/// Apply our theme tokens to the GPUI Kit component layer.
pub fn apply_kit_theme(cx: &mut App, theme: &AppTheme) {
    let mode = if theme.dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    KitTheme::change(mode, None, cx);

    let c = theme.colors.clone();
    let radius = f32::from(theme.radius);
    let shadow = false;
    KitTheme::update(cx, move |t| {
        t.shadow = shadow;
        t.radius = px(radius);
        t.radius_lg = px(radius + 2.0);
        t.window_radius = px(0.0);

        t.background = hsla(&c.canvas);
        t.foreground = hsla(&c.text);
        t.border = hsla(&c.surface_alt);
        t.window_border = hsla(&c.canvas);
        t.input = hsla(&c.field);
        t.muted = hsla(&c.surface_alt);
        t.muted_foreground = hsla(&c.text_muted);
        t.accent = hsla(&c.selection);
        t.accent_foreground = hsla(&c.text);
        t.selection = hsla(&c.selection);
        t.caret = hsla(&c.text);
        t.ring = hsla(&c.focus);
        t.link = hsla(&c.accent);
        t.link_hover = hsla(&c.accent_hover);
        t.link_active = hsla(&c.accent_hover);

        t.primary = hsla(&c.accent);
        t.primary_foreground = hsla(&c.accent_text);
        t.primary_hover = hsla(&c.accent_hover);
        t.primary_active = hsla(&c.accent_hover);
        t.secondary = hsla(&c.surface_alt);
        t.secondary_foreground = hsla(&c.text);
        t.secondary_hover = hsla(&c.hover);
        t.secondary_active = hsla(&c.selection);

        t.popover = hsla(&c.surface);
        t.popover_foreground = hsla(&c.text);
        t.sidebar = hsla(&c.surface);
        t.sidebar_foreground = hsla(&c.text);
        t.sidebar_accent = hsla(&c.selection);
        t.sidebar_accent_foreground = hsla(&c.text);
        t.sidebar_border = hsla(&c.surface);
        t.title_bar = hsla(&c.surface);
        t.title_bar_border = hsla(&c.surface);
        t.status_bar = hsla(&c.surface);
        t.status_bar_border = hsla(&c.surface_alt);

        t.colors.list = hsla(&c.surface);
        t.colors.list_hover = hsla(&c.hover);
        t.colors.list_active = hsla(&c.selection);
        t.colors.list_active_border = hsla(&c.selection);
        t.colors.list_highlight_foreground = hsla(&c.text);
        t.colors.list_head = hsla(&c.surface_alt);
        t.colors.list_even = hsla(&c.surface);

        t.scrollbar = hsla(&c.canvas);
        t.scrollbar_thumb = hsla(&c.surface_alt);
        t.scrollbar_thumb_hover = hsla(&c.hover);

        t.success = hsla(&c.success);
        t.success_foreground = hsla(&c.accent_text);
        t.warning = hsla(&c.warning);
        t.warning_foreground = hsla(&c.accent_text);
        t.danger = hsla(&c.danger);
        t.danger_foreground = hsla(&c.accent_text);
        t.info = hsla(&c.info);
        t.info_foreground = hsla(&c.accent_text);
    });
}
