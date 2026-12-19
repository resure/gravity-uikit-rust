//! Gravity UI design tokens and theme management for GPUI.
//!
//! The theme is stored as a GPUI global. Install it once at start-up with [`Theme::init`];
//! afterwards read it anywhere with [`ActiveTheme::theme`] on `App` (or `cx.theme()` inside a
//! component after importing [`ActiveTheme`]).
//!
//! ```no_run
//! # use gpui::{App, Hsla, prelude::*};
//! # use gravity_uikit::theme::{self, ActiveTheme, ThemeMode};
//! # let application = gpui_platform::application();
//! application.run(|cx: &mut App| {
//!     theme::init(cx, ThemeMode::Light);
//!     // …
//! });
//! ```
//!
//! Every token mirrors a Gravity UI CSS custom property. See [`tokens`] for the generated
//! colour, typography and radius tables.

mod provider;
pub mod tokens;

pub use provider::{ThemeProvider, direction, is_mobile};
pub(crate) use provider::{ThemeScope, capture_theme_scope, with_theme_scope};
pub use tokens::{
    ACCENT_WEIGHTS, AccentWeights, Colors, FONT_FAMILY_MONO, FONT_FAMILY_SANS, FontFamily, Radius,
    TextMetrics, Typography,
};

use std::collections::HashMap;

use gpui::{
    App, BoxShadow, Global, Hsla, Pixels, Point, Rgba, SharedString, Size, Window,
    WindowAppearance, px,
};

pub(crate) const DEFAULT_SCROLLBAR_WIDTH: Pixels = px(12.0);
pub(crate) const DEFAULT_POPUP_BORDER_RADIUS: Pixels = px(4.0);
const DEFAULT_POPUP_BORDER_WIDTH: Pixels = px(1.0);
pub(crate) const DEFAULT_MODAL_MARGIN: Pixels = px(20.0);
pub(crate) const DEFAULT_MODAL_BORDER_RADIUS: Pixels = px(5.0);

use crate::components::button::ButtonStyleOverrides;
use crate::components::text_input::TextInputStyleOverrides;
use crate::typography::TextVariant;

/// Inline direction inherited by Gravity UI components in a theme scope.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Inline start is the left edge.
    #[default]
    Ltr,
    /// Inline start is the right edge.
    Rtl,
}

impl Direction {
    /// Whether inline start is the right edge.
    pub fn is_rtl(self) -> bool {
        self == Self::Rtl
    }
}

/// Built-in appearances matching Gravity's `g-root_theme_*` classes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeMode {
    /// `.g-root_theme_light`
    #[default]
    Light,
    /// `.g-root_theme_dark`
    Dark,
    /// `.g-root_theme_light-hc`
    LightHighContrast,
    /// `.g-root_theme_dark-hc`
    DarkHighContrast,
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
        matches!(self, Self::Dark | Self::DarkHighContrast)
    }

    pub fn is_light(self) -> bool {
        !self.is_dark()
    }

    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
            Self::LightHighContrast => Self::DarkHighContrast,
            Self::DarkHighContrast => Self::LightHighContrast,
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
            inset: false,
            color,
            offset: Point::new(px(0.0), px(offset_y)),
            blur_radius: px(blur),
            spread_radius: px(spread),
        };
        let ring = |color: Hsla, width: f32, offset: f32| BoxShadow {
            inset: false,
            color,
            offset: Point::new(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(width + offset),
        };

        Self {
            float: vec![shadow(1.0, 5.0, 0.0, sfx)],
            float_hover: vec![shadow(3.0, 10.0, 0.0, sfx)],
            // GPUI takes the Gaussian standard deviation, half the CSS blur radius.
            popup: Self::popup_border_and_shadow(line, DEFAULT_POPUP_BORDER_WIDTH, sfx),
            toast: vec![shadow(0.0, 7.5, 0.0, sfx)],
            modal: vec![shadow(2.0, 10.0, 0.0, sfx)],
            focus_ring: vec![ring(focus, 2.0, 0.0)],
            focus_ring_brand: vec![ring(brand, 2.0, 1.0)],
            focus_ring_danger: vec![ring(danger, 2.0, 0.0)],
        }
    }

    fn popup_border_and_shadow(border: Hsla, width: Pixels, shadow: Hsla) -> Vec<BoxShadow> {
        let mut shadows = Vec::with_capacity(2);
        if width > Pixels::ZERO {
            shadows.push(BoxShadow {
                inset: false,
                color: border,
                offset: Point::default(),
                blur_radius: Pixels::ZERO,
                spread_radius: width,
            });
        }
        shadows.push(BoxShadow {
            inset: false,
            color: shadow,
            offset: Point::new(Pixels::ZERO, px(8.0)),
            blur_radius: px(10.0),
            spread_radius: width,
        });
        shadows
    }
}

/// Theme tokens for Popup surfaces, including Popover and dropdown menus.
#[derive(Clone, Debug, PartialEq)]
pub struct PopupStyle {
    pub background: Option<Rgba>,
    pub border_color: Option<Rgba>,
    pub border_radius: Pixels,
    pub border_width: Pixels,
}

impl Default for PopupStyle {
    fn default() -> Self {
        Self {
            background: None,
            border_color: None,
            border_radius: DEFAULT_POPUP_BORDER_RADIUS,
            border_width: DEFAULT_POPUP_BORDER_WIDTH,
        }
    }
}

/// A layout length with absolute pixels and optional fractions of the viewport or available axis.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewportLength {
    pub pixels: Pixels,
    pub available_fraction: f32,
    pub viewport_width_fraction: f32,
    pub viewport_height_fraction: f32,
}

impl From<Pixels> for ViewportLength {
    fn from(pixels: Pixels) -> Self {
        Self {
            pixels,
            ..Self::default()
        }
    }
}

impl ViewportLength {
    pub(crate) fn resolve(self, viewport: Size<Pixels>, available: Pixels) -> Pixels {
        (self.pixels
            + available * self.available_fraction
            + viewport.width * self.viewport_width_fraction
            + viewport.height * self.viewport_height_fraction)
            .max(Pixels::ZERO)
    }
}

pub type ModalLength = ViewportLength;

/// Theme values for the `--g-toaster-*` sizing tokens.
#[derive(Clone, Debug, PartialEq)]
pub struct ToasterStyle {
    pub width: Option<ViewportLength>,
    pub item_padding: Pixels,
    pub item_gap: Pixels,
}

impl Default for ToasterStyle {
    fn default() -> Self {
        Self {
            width: None,
            item_padding: px(16.0),
            item_gap: px(10.0),
        }
    }
}

/// Theme values for the `--g-modal-*` sizing tokens.
#[derive(Clone, Debug, PartialEq)]
pub struct ModalStyle {
    pub margin: Pixels,
    pub border_radius: Pixels,
    pub width: Option<ModalLength>,
    pub min_width: Option<ModalLength>,
    pub max_width: Option<ModalLength>,
    pub height: Option<ModalLength>,
    pub min_height: Option<ModalLength>,
    pub max_height: Option<ModalLength>,
}

impl Default for ModalStyle {
    fn default() -> Self {
        Self {
            margin: DEFAULT_MODAL_MARGIN,
            border_radius: DEFAULT_MODAL_BORDER_RADIUS,
            width: None,
            min_width: None,
            max_width: None,
            height: None,
            min_height: None,
            max_height: None,
        }
    }
}

/// The active Gravity UI theme: colours, typography, radii, fonts and shadows.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Built-in appearance.
    pub mode: ThemeMode,
    /// All colour tokens.
    pub color: Colors,
    /// The typography scale.
    pub typography: Typography,
    /// Accent font weights by typography group.
    pub accent_weights: AccentWeights,
    /// Border radii.
    pub radius: Radius,
    /// The size of either scrollbar rail (`--g-scrollbar-width`).
    pub scrollbar_width: Pixels,
    pub popup: PopupStyle,
    pub modal: ModalStyle,
    pub toaster: ToasterStyle,
    pub help_mark_size: Option<Pixels>,
    pub button: ButtonStyleOverrides,
    pub text_input: TextInputStyleOverrides,
    pub text_area: TextInputStyleOverrides,
    /// Box shadow presets.
    pub shadows: Shadows,
    /// Font family for regular UI text (`Inter` is bundled and registered by
    /// [`crate::init`]).
    pub font_sans: &'static str,
    /// Font family for monospace/code text.
    pub font_mono: &'static str,
    font_sans_override: Option<SharedString>,
    font_mono_override: Option<SharedString>,
    text_font_overrides: HashMap<&'static str, SharedString>,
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
            ThemeMode::LightHighContrast => Self::from_colors(mode, Colors::light_high_contrast()),
            ThemeMode::DarkHighContrast => Self::from_colors(mode, Colors::dark_high_contrast()),
        }
    }

    /// Build a theme around a (possibly customised) colour table.
    pub fn from_colors(mode: ThemeMode, color: Colors) -> Self {
        Self {
            mode,
            color,
            typography: Typography::new(),
            accent_weights: ACCENT_WEIGHTS,
            radius: Radius::new(),
            scrollbar_width: DEFAULT_SCROLLBAR_WIDTH,
            popup: PopupStyle::default(),
            modal: ModalStyle::default(),
            toaster: ToasterStyle::default(),
            help_mark_size: None,
            button: ButtonStyleOverrides::default(),
            text_input: TextInputStyleOverrides::default(),
            text_area: TextInputStyleOverrides::default(),
            shadows: Shadows::new(&color),
            font_sans: FONT_FAMILY_SANS,
            font_mono: FONT_FAMILY_MONO,
            font_sans_override: None,
            font_mono_override: None,
            text_font_overrides: HashMap::new(),
        }
    }

    pub fn set_font_family(&mut self, family: FontFamily, name: impl Into<SharedString>) {
        let slot = match family {
            FontFamily::Sans => &mut self.font_sans_override,
            FontFamily::Mono => &mut self.font_mono_override,
        };
        *slot = Some(name.into());
    }

    pub fn font_family(&self, family: FontFamily) -> SharedString {
        let (name, override_name) = match family {
            FontFamily::Sans => (self.font_sans, &self.font_sans_override),
            FontFamily::Mono => (self.font_mono, &self.font_mono_override),
        };
        override_name.clone().unwrap_or_else(|| name.into())
    }

    /// Set the font family for the Gravity typography group of `variant`.
    pub fn set_text_font_family(&mut self, variant: TextVariant, family: impl Into<SharedString>) {
        self.text_font_overrides
            .insert(variant.font_group(), family.into());
    }

    /// Resolve the font family of a Gravity typography variant in this theme.
    pub fn text_font_family(&self, variant: TextVariant) -> SharedString {
        self.text_font_overrides
            .get(variant.font_group())
            .cloned()
            .unwrap_or_else(|| self.font_family(variant.metrics(self).font_family))
    }

    pub(crate) fn body_font(&self) -> SharedString {
        self.text_font_family(TextVariant::Body1)
    }

    pub(crate) fn popup_background(&self) -> Rgba {
        self.popup.background.unwrap_or(self.color.base_float)
    }

    pub(crate) fn popup_border(&self) -> Rgba {
        self.popup
            .border_color
            .unwrap_or(self.color.line_generic_solid)
    }

    pub(crate) fn popup_shadows(&self) -> Vec<BoxShadow> {
        if self.popup.border_color.is_none()
            && self.popup.border_width == DEFAULT_POPUP_BORDER_WIDTH
        {
            return self.shadows.popup.clone();
        }
        Shadows::popup_border_and_shadow(
            self.popup_border().into(),
            self.popup.border_width,
            self.color.sfx_shadow.into(),
        )
    }

    /// Install the theme as the process-wide GPUI global.
    pub fn init(cx: &mut App, mode: ThemeMode) {
        cx.set_global(Self::mode(mode));
    }

    /// Switch this theme value to another mode, discarding colour customisations.
    pub fn set(&mut self, mode: ThemeMode) {
        *self = Self::mode(mode);
    }
}

impl Global for Theme {}

/// Read the active theme from `App` or `Context<T>`.
pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    #[inline]
    fn theme(&self) -> &Theme {
        provider::scoped_theme(self).map_or_else(|| self.global::<Theme>(), AsRef::as_ref)
    }
}

impl<T> ActiveTheme for gpui::Context<'_, T> {
    #[inline]
    fn theme(&self) -> &Theme {
        (**self).theme()
    }
}

/// Install the Gravity theme, then follow the system light/dark appearance of the window.
///
/// Call this once inside `Application::run`'s callback for every window, or use
/// [`init`] and switch manually.
pub fn init(cx: &mut App, mode: ThemeMode) {
    Theme::init(cx, mode);
}

/// Set the theme to the OS appearance of `window` and keep it in sync with later OS changes.
///
/// Returns a [`gpui::Subscription`] that must be kept alive (e.g. stored on the root view or
/// `.detach()`ed) for the updates to continue. Applications that offer a manual theme switch
/// should drop the subscription when the user overrides the theme.
pub fn follow_system_appearance(window: &mut Window, cx: &mut App) -> gpui::Subscription {
    Theme::init(cx, ThemeMode::for_window(window));
    window.observe_window_appearance(|window, cx| {
        let mode = ThemeMode::for_window(window);
        if cx
            .try_global::<Theme>()
            .is_some_and(|theme| theme.mode != mode)
        {
            Theme::init(cx, mode);
            cx.refresh_windows();
        }
    })
}

/// Follow the system window appearance using the supplied light and dark themes.
///
/// The themes may use custom palettes or the built-in high-contrast modes. Keep
/// the subscription alive for appearance updates, and drop it for manual overrides.
pub fn follow_system_appearance_with(
    window: &mut Window,
    cx: &mut App,
    light: Theme,
    dark: Theme,
) -> gpui::Subscription {
    let resolve = move |window: &mut Window, cx: &mut App| {
        let theme = if ThemeMode::for_window(window).is_dark() {
            &dark
        } else {
            &light
        };
        if cx.try_global::<Theme>() != Some(theme) {
            cx.set_global(theme.clone());
            cx.refresh_windows();
        }
    };
    resolve(window, cx);
    window.observe_window_appearance(resolve)
}

/// The window background colour for the current theme (`--g-color-base-background`).
pub fn background_color(cx: &App) -> Rgba {
    cx.theme().color.base_background
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{rgb, rgba};

    #[test]
    fn high_contrast_modes_resolve_upstream_colors() {
        let light = Theme::mode(ThemeMode::LightHighContrast);
        let dark = Theme::mode(ThemeMode::DarkHighContrast);

        assert_eq!(light.color.text_primary, rgb(0x000000));
        assert_eq!(light.color.line_generic, rgba(0x00000033));
        assert_eq!(dark.color.text_primary, rgb(0xffffff));
        let background = dark.color.base_background;
        let expected = rgb(0x121112);
        for (actual, expected) in [
            (background.r, expected.r),
            (background.g, expected.g),
            (background.b, expected.b),
        ] {
            assert!((actual - expected).abs() < 1e-6);
        }
        assert_eq!(light.mode.toggled(), dark.mode);
        assert_eq!(dark.mode.toggled(), light.mode);
        assert_eq!(light.typography, Theme::light().typography);
        assert_eq!(dark.radius, Theme::dark().radius);
    }
}
