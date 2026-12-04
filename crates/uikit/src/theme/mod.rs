//! Gravity UI design tokens and theme management for GPUI.
//!
//! The theme is stored as a GPUI global. Install it once at start-up with [`Theme::init`];
//! afterwards read it anywhere with [`ActiveTheme::theme`] on `App` (or `cx.theme()` inside a
//! component after importing [`ActiveTheme`]).
//!
//! ```no_run
//! # use gpui::{App, Application, Hsla, prelude::*};
//! # use gravity_uikit::theme::{self, ActiveTheme, ThemeMode};
//! # let application = Application::new();
//! application.run(|cx: &mut App| {
//!     theme::init(cx, ThemeMode::Light);
//!     // …
//! });
//! ```
//!
//! Every token mirrors a Gravity UI CSS custom property. See [`tokens`] for the generated
//! colour, typography and radius tables.

pub mod tokens;

pub use tokens::{
    ACCENT_WEIGHTS, Colors, FONT_FAMILY_MONO, FONT_FAMILY_SANS, FontFamily, Radius, TextMetrics,
    Typography,
};

use gpui::{
    App, BoxShadow, Global, Hsla, Pixels, Point, Rgba, Window, WindowAppearance, px, size,
};

/// Light or dark appearance, matching Gravity's `g-root_theme_*` classes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeMode {
    /// `.g-root_theme_light`
    #[default]
    Light,
    /// `.g-root_theme_dark`
    Dark,
}

impl ThemeMode {
    /// The mode matching the operating-system appearance of `window`.
    pub fn for_window(window: &Window) -> Self {
        match window.appearance() {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::Light,
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
        }
    }

    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    pub fn is_light(self) -> bool {
        matches!(self, Self::Light)
    }

    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

/// Baseline spacing scale of Gravity UI (`--g-spacing-*`, based on a 4px unit).
pub mod spacing {
    use gpui::{Pixels, px};

    /// The base unit (`--g-spacing-base`).
    pub const BASE: Pixels = px(4.0);
    /// `--g-spacing-half`
    pub const HALF: Pixels = px(2.0);
    /// `--g-spacing-1`
    pub const X1: Pixels = px(4.0);
    /// `--g-spacing-2`
    pub const X2: Pixels = px(8.0);
    /// `--g-spacing-3`
    pub const X3: Pixels = px(12.0);
    /// `--g-spacing-4`
    pub const X4: Pixels = px(16.0);
    /// `--g-spacing-5`
    pub const X5: Pixels = px(20.0);
    /// `--g-spacing-6`
    pub const X6: Pixels = px(24.0);
    /// `--g-spacing-7`
    pub const X7: Pixels = px(28.0);
    /// `--g-spacing-8`
    pub const X8: Pixels = px(32.0);
    /// `--g-spacing-9`
    pub const X9: Pixels = px(36.0);
    /// `--g-spacing-10`
    pub const X10: Pixels = px(40.0);
}

/// Control heights shared by buttons, inputs and other interactive controls
/// (Gravity's `$height-*` SCSS variables).
pub mod control_heights {
    use gpui::{Pixels, px};

    /// 18px — `$height-2xs`
    pub const X2S: Pixels = px(18.0);
    /// 20px — `$height-xs`
    pub const XS: Pixels = px(20.0);
    /// 24px — `$height-s`
    pub const S: Pixels = px(24.0);
    /// 28px — `$height-m`
    pub const M: Pixels = px(28.0);
    /// 36px — `$height-l`
    pub const L: Pixels = px(36.0);
    /// 44px — `$height-xl`
    pub const XL: Pixels = px(44.0);
}

/// Box shadow presets used by Gravity components. All values reference theme colour tokens,
/// exactly like the original SCSS.
#[derive(Clone, Debug, PartialEq)]
pub struct Shadows {
    /// `0 1px 5px 0 var(--g-color-sfx-shadow)` — tooltips, cards, dropdowns.
    pub float: Vec<BoxShadow>,
    /// `0 3px 10px var(--g-color-sfx-shadow)` — hovered action cards.
    pub float_hover: Vec<BoxShadow>,
    /// `0 8px 20px 1px var(--g-color-sfx-shadow)` + a hairline border — popups.
    pub popup: Vec<BoxShadow>,
    /// `0 0 15px var(--g-color-sfx-shadow)` — toasts.
    pub toast: Vec<BoxShadow>,
    /// `0 2px 10px var(--g-color-sfx-shadow)` — modals.
    pub modal: Vec<BoxShadow>,
    /// The 2px keyboard-focus ring Gravity paints with `outline: 2px solid
    /// var(--g-color-line-focus)`.
    pub focus_ring: Vec<BoxShadow>,
    /// Like [`Shadows::focus_ring`] but for brand-coloured (action) controls.
    pub focus_ring_brand: Vec<BoxShadow>,
    /// Like [`Shadows::focus_ring`] but danger-coloured.
    pub focus_ring_danger: Vec<BoxShadow>,
}

impl Shadows {
    pub fn new(colors: &Colors) -> Self {
        let sfx: Hsla = colors.sfx_shadow.into();
        let line: Hsla = colors.line_generic_solid.into();
        let focus: Hsla = colors.line_focus.into();
        let brand: Hsla = colors.base_brand.into();
        let danger: Hsla = colors.text_danger.into();

        let shadow = |offset_y: f32, blur: f32, spread: f32, color: Hsla| BoxShadow {
            color,
            offset: Point::new(px(0.0), px(offset_y)),
            blur_radius: px(blur),
            spread_radius: px(spread),
        };
        let ring = |color: Hsla, width: f32, offset: f32| BoxShadow {
            color,
            offset: Point::new(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(width + offset),
        };

        Self {
            float: vec![shadow(1.0, 5.0, 0.0, sfx)],
            float_hover: vec![shadow(3.0, 10.0, 0.0, sfx)],
            popup: vec![
                ring(line, 1.0, 0.0),
                shadow(8.0, 20.0, 1.0, sfx),
            ],
            toast: vec![shadow(0.0, 15.0, 0.0, sfx)],
            modal: vec![shadow(2.0, 10.0, 0.0, sfx)],
            focus_ring: vec![ring(focus, 2.0, 0.0)],
            focus_ring_brand: vec![ring(brand, 2.0, 1.0)],
            focus_ring_danger: vec![ring(danger, 2.0, 0.0)],
        }
    }
}

/// The active Gravity UI theme: colours, typography, radii, fonts and shadows.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Light or dark variant.
    pub mode: ThemeMode,
    /// All colour tokens.
    pub color: Colors,
    /// The typography scale.
    pub typography: Typography,
    /// Border radii.
    pub radius: Radius,
    /// Box shadow presets.
    pub shadows: Shadows,
    /// Font family for regular UI text (`Inter` is bundled and registered by
    /// [`crate::init`]).
    pub font_sans: &'static str,
    /// Font family for monospace/code text.
    pub font_mono: &'static str,
}

impl Theme {
    /// The Gravity light theme.
    pub fn light() -> Self {
        let color = Colors::light();
        Self::from_colors(ThemeMode::Light, color)
    }

    /// The Gravity dark theme.
    pub fn dark() -> Self {
        let color = Colors::dark();
        Self::from_colors(ThemeMode::Dark, color)
    }

    /// A theme for the given mode.
    pub fn mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark => Self::dark(),
        }
    }

    /// Build a theme around a (possibly customised) colour table.
    pub fn from_colors(mode: ThemeMode, color: Colors) -> Self {
        Self {
            mode,
            color,
            typography: Typography::new(),
            radius: Radius::new(),
            shadows: Shadows::new(&color),
            font_sans: FONT_FAMILY_SANS,
            font_mono: FONT_FAMILY_MONO,
        }
    }

    /// Install the theme as the process-wide GPUI global.
    pub fn init(cx: &mut App, mode: ThemeMode) {
        cx.set_global(Self::mode(mode));
    }

    /// Replace the process-wide theme, keeping the current colour customisations of the old
    /// theme only if `reuse_colors` is set.
    pub fn set(&mut self, mode: ThemeMode) {
        let colors = match mode {
            ThemeMode::Light => Colors::light(),
            ThemeMode::Dark => Colors::dark(),
        };
        *self = Self::from_colors(mode, colors);
    }
}

impl Global for Theme {}

/// Read the active theme from `App`, `Context<T>` or `Window`.
pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    #[inline]
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}

impl<T> ActiveTheme for gpui::Context<'_, T> {
    #[inline]
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}

/// Install the Gravity theme, then follow the system light/dark appearance of the window.
///
/// Call this once inside `Application::run`'s callback for every window, or use
/// [`theme::init`] and switch manually.
pub fn init(cx: &mut App, mode: ThemeMode) {
    Theme::init(cx, mode);
}

/// Keep the theme in sync with the OS appearance of `window`.
///
/// Returns a [`gpui::Subscription`] that must be kept alive (e.g. with `.detach()` or stored on
/// the view) for the updates to continue.
pub fn follow_system_appearance(window: &mut Window, cx: &mut App) -> gpui::Subscription {
    let mode = ThemeMode::for_window(window);
    if let Some(theme) = cx.try_global::<Theme>() {
        if theme.mode != mode {
            Theme::init(cx, mode);
        }
    } else {
        Theme::init(cx, mode);
    }
    let subscription = window.observe_window_appearance(|window, cx| {
        let mode = ThemeMode::for_window(window);
        if cx.try_global::<Theme>().is_some_and(|theme| theme.mode != mode) {
            Theme::init(cx, mode);
            cx.refresh_windows();
        }
    });
    subscription
}

/// Window options that make the native window chrome match the Gravity theme.
pub fn window_appearance(mode: ThemeMode) -> gpui::WindowBackgroundAppearance {
    match mode {
        ThemeMode::Light => gpui::WindowBackgroundAppearance::Opaque,
        ThemeMode::Dark => gpui::WindowBackgroundAppearance::Opaque,
    }
}

/// The default window background colour for the current theme
/// (`--g-color-base-background`).
pub fn background_color(cx: &App) -> Rgba {
    cx.theme().color.base_background
}

/// Convenience: the default window bounds used by the examples and gallery.
pub fn default_window_size() -> gpui::Size<Pixels> {
    size(px(1200.0), px(800.0))
}
