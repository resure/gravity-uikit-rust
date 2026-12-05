//! Gravity [`Button`] — the workhorse control of the design system.
//!
//! Ported from `@gravity-ui/uikit`'s `Button` (`Button.tsx` + `Button.scss`, v8.3.0): the same
//! 22 views, 5 sizes, 14 pin combinations, selected/disabled/loading states, start/end icons and
//! auto/max widths. Visual properties come from the generated Gravity design tokens.

use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, App, BoxShadow, ClickEvent, Div, ElementId, FocusHandle, Hsla,
    InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::components::loading::LoadingStripes;
use crate::icons::{Icon, IconName};
use crate::styling::{CornerRadii, RoundCorners as _, keyed_focus_handle};
use crate::theme::{ActiveTheme, Theme, control_heights};

/// The visual style of a button, mirroring Gravity's `view` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonView {
    /// Grey background, no border. The default.
    #[default]
    Normal,
    /// Branded (yellow) background, no border.
    Action,
    /// Contrasting background for the current theme.
    Contrast,
    /// Inverted contrasting background.
    ContrastInverted,
    /// Light background in both themes.
    ContrastLight,
    /// Dark background in both themes.
    ContrastDark,
    /// No background, grey border.
    Outlined,
    /// No background, info-type border.
    OutlinedInfo,
    /// No background, success-type border.
    OutlinedSuccess,
    /// No background, warning-type border.
    OutlinedWarning,
    /// No background, danger-type border.
    OutlinedDanger,
    /// No background, utility-type border.
    OutlinedUtility,
    /// No background, brand-type border.
    OutlinedAction,
    /// White background and shadow.
    Raised,
    /// No background, no border.
    Flat,
    /// No background, no border, secondary text colour.
    FlatSecondary,
    /// No background, no border, info text colour.
    FlatInfo,
    /// No background, no border, success text colour.
    FlatSuccess,
    /// No background, no border, warning text colour.
    FlatWarning,
    /// No background, no border, danger text colour.
    FlatDanger,
    /// No background, no border, utility text colour.
    FlatUtility,
    /// No background, no border, brand text colour.
    FlatAction,
}

impl ButtonView {
    pub const ALL: [ButtonView; 22] = [
        Self::Normal,
        Self::Action,
        Self::Contrast,
        Self::ContrastInverted,
        Self::ContrastLight,
        Self::ContrastDark,
        Self::Outlined,
        Self::OutlinedInfo,
        Self::OutlinedSuccess,
        Self::OutlinedWarning,
        Self::OutlinedDanger,
        Self::OutlinedUtility,
        Self::OutlinedAction,
        Self::Raised,
        Self::Flat,
        Self::FlatSecondary,
        Self::FlatInfo,
        Self::FlatSuccess,
        Self::FlatWarning,
        Self::FlatDanger,
        Self::FlatUtility,
        Self::FlatAction,
    ];

    /// The Gravity CSS name, e.g. `"flat-secondary"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Action => "action",
            Self::Contrast => "contrast",
            Self::ContrastInverted => "contrast-inverted",
            Self::ContrastLight => "contrast-light",
            Self::ContrastDark => "contrast-dark",
            Self::Outlined => "outlined",
            Self::OutlinedInfo => "outlined-info",
            Self::OutlinedSuccess => "outlined-success",
            Self::OutlinedWarning => "outlined-warning",
            Self::OutlinedDanger => "outlined-danger",
            Self::OutlinedUtility => "outlined-utility",
            Self::OutlinedAction => "outlined-action",
            Self::Raised => "raised",
            Self::Flat => "flat",
            Self::FlatSecondary => "flat-secondary",
            Self::FlatInfo => "flat-info",
            Self::FlatSuccess => "flat-success",
            Self::FlatWarning => "flat-warning",
            Self::FlatDanger => "flat-danger",
            Self::FlatUtility => "flat-utility",
            Self::FlatAction => "flat-action",
        }
    }
}

/// The size of a button, mirroring Gravity's `size` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonSize {
    /// 20px tall (`xs`).
    Xs,
    /// 24px tall (`s`).
    S,
    /// 28px tall (`m`). The default.
    #[default]
    M,
    /// 36px tall (`l`).
    L,
    /// 44px tall (`xl`).
    Xl,
}

impl ButtonSize {
    pub fn height(self) -> Pixels {
        match self {
            Self::Xs => control_heights::XS,
            Self::S => control_heights::S,
            Self::M => control_heights::M,
            Self::L => control_heights::L,
            Self::Xl => control_heights::XL,
        }
    }

    pub fn radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::Xs => theme.radius.xs,
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
    }

    /// Inner horizontal padding (Gravity `--_--padding`).
    pub fn padding(self) -> Pixels {
        match self {
            Self::Xs => px(6.0),
            Self::S => px(8.0),
            Self::M => px(12.0),
            Self::L => px(16.0),
            Self::Xl => px(24.0),
        }
    }

    /// The gap-reserving icon space (Gravity `--_--icon-space`).
    pub fn icon_space(self) -> Pixels {
        match self {
            Self::Xs => px(12.0),
            Self::S | Self::M | Self::L => px(16.0),
            Self::Xl => px(20.0),
        }
    }

    /// The gap between an icon and the label (Gravity `--_--icon-offset`).
    pub fn icon_offset(self) -> Pixels {
        match self {
            Self::Xs | Self::S => px(4.0),
            Self::M | Self::L => px(8.0),
            Self::Xl => px(12.0),
        }
    }

    /// The icon size Gravity assigns to icons inside the button (`BUTTON_ICON_SIZE_MAP`).
    pub fn icon_size(self) -> Pixels {
        match self {
            Self::Xs => px(12.0),
            Self::S => px(14.0),
            Self::M | Self::L => px(16.0),
            Self::Xl => px(20.0),
        }
    }

    /// The root font size of the button (`body-1`, or `body-2` for `xl`).
    pub fn font_size(self, theme: &Theme) -> Pixels {
        match self {
            Self::Xl => theme.typography.body_2.font_size,
            _ => theme.typography.body_1.font_size,
        }
    }
}

/// How much horizontal space a button takes, mirroring Gravity's `width` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonWidth {
    /// Fit the content (default).
    #[default]
    Auto,
    /// Take all available width.
    Max,
}

/// Corner treatment of the two sides of a button, mirroring Gravity's `pin` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonPin {
    /// Both sides rounded with the size radius. The default.
    #[default]
    RoundRound,
    /// Both sides square.
    BrickBrick,
    /// Both sides square with the side borders removed.
    ClearClear,
    /// Both sides fully round (pill).
    CircleCircle,
    RoundBrick,
    BrickRound,
    RoundClear,
    ClearRound,
    BrickClear,
    ClearBrick,
    CircleBrick,
    BrickCircle,
    CircleClear,
    ClearCircle,
}

impl ButtonPin {
    pub const ALL: [ButtonPin; 14] = [
        Self::RoundRound,
        Self::BrickBrick,
        Self::ClearClear,
        Self::CircleCircle,
        Self::RoundBrick,
        Self::BrickRound,
        Self::RoundClear,
        Self::ClearRound,
        Self::BrickClear,
        Self::ClearBrick,
        Self::CircleBrick,
        Self::BrickCircle,
        Self::CircleClear,
        Self::ClearCircle,
    ];

    /// The Gravity CSS name, e.g. `"round-brick"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::RoundRound => "round-round",
            Self::BrickBrick => "brick-brick",
            Self::ClearClear => "clear-clear",
            Self::CircleCircle => "circle-circle",
            Self::RoundBrick => "round-brick",
            Self::BrickRound => "brick-round",
            Self::RoundClear => "round-clear",
            Self::ClearRound => "clear-round",
            Self::BrickClear => "brick-clear",
            Self::ClearBrick => "clear-brick",
            Self::CircleBrick => "circle-brick",
            Self::BrickCircle => "brick-circle",
            Self::CircleClear => "circle-clear",
            Self::ClearCircle => "clear-circle",
        }
    }

    fn corners(self, size: ButtonSize, theme: &Theme) -> (CornerRadii, bool, bool) {
        // (corner radii, remove left border, remove right border)
        let round = size.radius(theme);
        let pill = px(100.0);
        match self {
            Self::RoundRound => (CornerRadii::all(round), false, false),
            Self::BrickBrick => (CornerRadii::none(), false, false),
            Self::ClearClear => (CornerRadii::none(), true, true),
            Self::CircleCircle => (CornerRadii::all(pill), false, false),
            Self::RoundBrick => (
                CornerRadii {
                    top_left: round,
                    top_right: px(0.0),
                    bottom_right: px(0.0),
                    bottom_left: round,
                },
                false,
                false,
            ),
            Self::BrickRound => (
                CornerRadii {
                    top_left: px(0.0),
                    top_right: round,
                    bottom_right: round,
                    bottom_left: px(0.0),
                },
                false,
                false,
            ),
            Self::RoundClear => (
                CornerRadii {
                    top_left: round,
                    top_right: px(0.0),
                    bottom_right: px(0.0),
                    bottom_left: round,
                },
                false,
                true,
            ),
            Self::ClearRound => (
                CornerRadii {
                    top_left: px(0.0),
                    top_right: round,
                    bottom_right: round,
                    bottom_left: px(0.0),
                },
                true,
                false,
            ),
            Self::BrickClear => (CornerRadii::none(), false, true),
            Self::ClearBrick => (CornerRadii::none(), true, false),
            Self::CircleBrick => (
                CornerRadii {
                    top_left: pill,
                    top_right: px(0.0),
                    bottom_right: px(0.0),
                    bottom_left: pill,
                },
                false,
                false,
            ),
            Self::BrickCircle => (
                CornerRadii {
                    top_left: px(0.0),
                    top_right: pill,
                    bottom_right: pill,
                    bottom_left: px(0.0),
                },
                false,
                false,
            ),
            Self::CircleClear => (
                CornerRadii {
                    top_left: pill,
                    top_right: px(0.0),
                    bottom_right: px(0.0),
                    bottom_left: pill,
                },
                false,
                true,
            ),
            Self::ClearCircle => (
                CornerRadii {
                    top_left: px(0.0),
                    top_right: pill,
                    bottom_right: pill,
                    bottom_left: px(0.0),
                },
                true,
                false,
            ),
        }
    }
}

/// An icon shown before or after the button label.
///
/// `IconName` and [`Icon`] convert into this type automatically, in which case the button sizes
/// the icon per its own size exactly like Gravity does.
pub enum ButtonIcon {
    /// A Gravity icon, auto-sized and tinted by the button.
    Name(IconName),
    /// A custom element, rendered as-is.
    Element(AnyElement),
}

impl ButtonIcon {
    fn render(self, size: Pixels, color: Hsla) -> AnyElement {
        match self {
            Self::Name(name) => Icon::new(name).size(size).color(color).into_any_element(),
            Self::Element(element) => element,
        }
    }
}

impl From<IconName> for ButtonIcon {
    fn from(name: IconName) -> Self {
        Self::Name(name)
    }
}

impl From<Icon> for ButtonIcon {
    fn from(icon: Icon) -> Self {
        Self::Element(icon.into_any_element())
    }
}

impl From<IconName> for Box<ButtonIcon> {
    fn from(name: IconName) -> Self {
        Box::new(ButtonIcon::from(name))
    }
}

impl From<Icon> for Box<ButtonIcon> {
    fn from(icon: Icon) -> Self {
        Box::new(ButtonIcon::from(icon))
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type TooltipBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyView + 'static>;

/// A button.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Button, IconName};
/// # fn build() -> impl gpui::IntoElement {
/// Button::new("save")
///     .label("Save")
///     .view(gravity_uikit::ButtonView::Action)
///     .start_icon(IconName::FloppyDisk)
/// # }
/// ```
#[derive(IntoElement)]
pub struct Button {
    id: SharedString,
    label: Option<SharedString>,
    start_icon: Option<ButtonIcon>,
    end_icon: Option<ButtonIcon>,
    view: ButtonView,
    size: ButtonSize,
    pin: ButtonPin,
    width: ButtonWidth,
    selected: bool,
    disabled: bool,
    loading: bool,
    focusable: bool,
    tab_stop: bool,
    tooltip: Option<TooltipBuilder>,
    on_click: Option<ClickHandler>,
}

impl Button {
    /// A button with `id` (used for focus tracking and as element id).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: None,
            start_icon: None,
            end_icon: None,
            view: ButtonView::Normal,
            size: ButtonSize::M,
            pin: ButtonPin::RoundRound,
            width: ButtonWidth::Auto,
            selected: false,
            disabled: false,
            loading: false,
            focusable: true,
            tab_stop: true,
            tooltip: None,
            on_click: None,
        }
    }

    /// A compact icon-only button.
    pub fn icon(id: impl Into<SharedString>, icon: impl Into<ButtonIcon>) -> Self {
        Self::new(id).start_icon(icon)
    }

    /// The button label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The visual style (Gravity `view`).
    pub fn view(mut self, view: ButtonView) -> Self {
        self.view = view;
        self
    }

    /// Shorthand for [`Button::view`] with [`ButtonView::Action`].
    pub fn action(self) -> Self {
        self.view(ButtonView::Action)
    }

    /// Shorthand for [`Button::view`] with [`ButtonView::Outlined`].
    pub fn outlined(self) -> Self {
        self.view(ButtonView::Outlined)
    }

    /// Shorthand for [`Button::view`] with [`ButtonView::Flat`].
    pub fn flat(self) -> Self {
        self.view(ButtonView::Flat)
    }

    /// Shorthand for [`Button::view`] with [`ButtonView::Raised`].
    pub fn raised(self) -> Self {
        self.view(ButtonView::Raised)
    }

    /// The button size.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// The corner treatment of the two button sides.
    pub fn pin(mut self, pin: ButtonPin) -> Self {
        self.pin = pin;
        self
    }

    /// Auto width (default) or full available width.
    pub fn width(mut self, width: ButtonWidth) -> Self {
        self.width = width;
        self
    }

    /// Selected state (Gravity `selected`).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Disabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Loading state: the button keeps its size and shows Gravity's animated stripes.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Whether the button participates in keyboard focus (default `true`).
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Whether the button participates in tab navigation (default `true`).
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// An icon before the label.
    pub fn start_icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.start_icon = Some(icon.into());
        self
    }

    /// An icon after the label.
    pub fn end_icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.end_icon = Some(icon.into());
        self
    }

    /// The click handler. Keyboard activation (Enter/Space) is wired automatically whenever the
    /// button is focused.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// A tooltip shown on hover.
    pub fn tooltip(mut self, build: impl Fn(&mut Window, &mut App) -> AnyView + 'static) -> Self {
        self.tooltip = Some(Rc::new(build));
        self
    }

    fn view_style(view: ButtonView, theme: &Theme) -> ViewStyle {
        let c = &theme.color;
        let mut style = ViewStyle {
            text: c.text_primary.into(),
            text_hover: c.text_primary.into(),
            text_disabled: c.text_hint.into(),
            background: Hsla::transparent_black(),
            background_hover: c.base_simple_hover.into(),
            background_disabled: c.base_generic_accent_disabled.into(),
            border: None,
            focus: c.line_focus.into(),
            focus_offset: px(0.0),
            shadow: Vec::new(),
            shadow_active: Vec::new(),
        };

        match view {
            ButtonView::Normal => {
                style.background = c.base_generic.into();
                style.background_hover = c.base_generic_hover.into();
            }
            ButtonView::Action => {
                style.text = c.text_brand_contrast.into();
                style.text_hover = c.text_brand_contrast.into();
                style.background = c.base_brand.into();
                style.background_hover = c.base_brand_hover.into();
                style.focus = c.base_brand.into();
                style.focus_offset = px(1.0);
            }
            ButtonView::Contrast => {
                style.text = c.text_inverted_primary.into();
                style.text_hover = c.text_inverted_primary.into();
                style.background = c.base_contrast.into();
                style.background_hover = c.base_contrast_hover.into();
                style.background_disabled = c.base_contrast_accent_disabled.into();
                style.focus = c.base_contrast.into();
                style.focus_offset = px(1.0);
            }
            ButtonView::ContrastInverted => {
                style.text = c.text_primary.into();
                style.text_disabled = c.text_inverted_hint.into();
                style.background = c.base_contrast_inverted.into();
                style.background_hover = c.base_contrast_inverted_hover.into();
                style.background_disabled = c.base_contrast_inverted_accent_disabled.into();
                style.focus = c.base_contrast_inverted.into();
                style.focus_offset = px(1.0);
            }
            ButtonView::ContrastLight => {
                style.text = c.text_dark_primary.into();
                style.text_disabled = c.text_light_hint.into();
                style.background = c.base_contrast_light.into();
                style.background_hover = c.base_contrast_light_hover.into();
                style.background_disabled = c.base_contrast_light_accent_disabled.into();
                style.focus = c.base_contrast_light.into();
                style.focus_offset = px(1.0);
            }
            ButtonView::ContrastDark => {
                style.text = c.text_light_primary.into();
                style.text_disabled = c.text_dark_hint.into();
                style.background = c.base_contrast_dark.into();
                style.background_hover = c.base_contrast_dark_hover.into();
                style.background_disabled = c.base_contrast_dark_accent_disabled.into();
                style.focus = c.base_contrast_dark.into();
                style.focus_offset = px(1.0);
            }
            ButtonView::Outlined => style.border = Some(c.line_generic.into()),
            ButtonView::OutlinedInfo => {
                style.text = c.text_info.into();
                style.border = Some(c.line_info.into());
            }
            ButtonView::OutlinedSuccess => {
                style.text = c.text_positive.into();
                style.border = Some(c.line_positive.into());
            }
            ButtonView::OutlinedWarning => {
                style.text = c.text_warning.into();
                style.border = Some(c.line_warning.into());
            }
            ButtonView::OutlinedDanger => {
                style.text = c.text_danger.into();
                style.border = Some(c.line_danger.into());
            }
            ButtonView::OutlinedUtility => {
                style.text = c.text_utility.into();
                style.border = Some(c.line_utility.into());
            }
            ButtonView::OutlinedAction => {
                style.text = c.text_brand.into();
                style.border = Some(c.line_brand.into());
            }
            ButtonView::Raised => {
                style.background = c.base_float.into();
                style.background_hover = c.base_float_hover.into();
                style.shadow = theme.shadows.float.clone();
                style.shadow_active = theme.shadows.float.clone();
            }
            ButtonView::Flat => {}
            ButtonView::FlatSecondary => {
                style.text = c.text_secondary.into();
                style.text_hover = c.text_primary.into();
            }
            ButtonView::FlatInfo => style.text = c.text_info.into(),
            ButtonView::FlatSuccess => style.text = c.text_positive.into(),
            ButtonView::FlatWarning => style.text = c.text_warning.into(),
            ButtonView::FlatDanger => style.text = c.text_danger.into(),
            ButtonView::FlatUtility => style.text = c.text_utility.into(),
            ButtonView::FlatAction => style.text = c.text_brand.into(),
        }
        style
    }

    fn selected_style(view: ButtonView, style: &mut ViewStyle, theme: &Theme) {
        let c = &theme.color;
        // `.g-button_selected` base rules.
        style.border = None;
        style.text = c.text_brand_heavy.into();
        style.text_hover = c.text_brand_heavy.into();
        style.background = c.base_selection.into();
        style.background_hover = c.base_selection_hover.into();
        style.shadow = Vec::new();
        style.shadow_active = Vec::new();

        // `.g-button_selected.g-button_view_*` overrides.
        let (text, text_hover, bg, bg_hover) = match view {
            ButtonView::FlatSecondary => (
                c.text_brand_heavy,
                c.text_brand_heavy,
                c.base_selection,
                c.base_selection_hover,
            ),
            ButtonView::OutlinedInfo | ButtonView::FlatInfo => (
                c.text_info_heavy,
                c.text_info_heavy,
                c.base_info_light,
                c.base_info_light_hover,
            ),
            ButtonView::OutlinedSuccess | ButtonView::FlatSuccess => (
                c.text_positive_heavy,
                c.text_positive_heavy,
                c.base_positive_light,
                c.base_positive_light_hover,
            ),
            ButtonView::OutlinedWarning | ButtonView::FlatWarning => (
                c.text_warning_heavy,
                c.text_warning_heavy,
                c.base_warning_light,
                c.base_warning_light_hover,
            ),
            ButtonView::OutlinedDanger | ButtonView::FlatDanger => (
                c.text_danger_heavy,
                c.text_danger_heavy,
                c.base_danger_light,
                c.base_danger_light_hover,
            ),
            ButtonView::OutlinedUtility | ButtonView::FlatUtility => (
                c.text_utility_heavy,
                c.text_utility_heavy,
                c.base_utility_light,
                c.base_utility_light_hover,
            ),
            _ => return,
        };
        style.text = text.into();
        style.text_hover = text_hover.into();
        style.background = bg.into();
        style.background_hover = bg_hover.into();
    }

    fn disabled_style(view: ButtonView, style: &mut ViewStyle) {
        let flat = matches!(
            view,
            ButtonView::Flat
                | ButtonView::FlatSecondary
                | ButtonView::FlatInfo
                | ButtonView::FlatSuccess
                | ButtonView::FlatWarning
                | ButtonView::FlatDanger
                | ButtonView::FlatUtility
                | ButtonView::FlatAction
        );
        style.text = style.text_disabled;
        style.text_hover = style.text_disabled;
        style.border = None;
        style.background = if flat {
            style.background_disabled = Hsla::transparent_black();
            Hsla::transparent_black()
        } else {
            style.background_disabled
        };
        style.background_hover = style.background;
        style.shadow = Vec::new();
        style.shadow_active = Vec::new();
    }
}

#[derive(Clone)]
struct ViewStyle {
    text: Hsla,
    text_hover: Hsla,
    text_disabled: Hsla,
    background: Hsla,
    background_hover: Hsla,
    background_disabled: Hsla,
    border: Option<Hsla>,
    focus: Hsla,
    focus_offset: Pixels,
    shadow: Vec<BoxShadow>,
    shadow_active: Vec<BoxShadow>,
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            start_icon,
            end_icon,
            view,
            size,
            pin,
            width,
            selected,
            disabled,
            loading,
            focusable,
            tab_stop,
            tooltip,
            on_click,
        } = self;

        let theme = cx.theme();
        let enabled = !disabled && !loading;
        let mut style = Self::view_style(view, theme);
        if selected {
            Self::selected_style(view, &mut style, theme);
        }
        // Gravity keeps the enabled appearance while a button is loading (`:not(loading)` in the
        // disabled rules); only a real `disabled` flag switches to disabled colours.
        if disabled && !loading {
            Self::disabled_style(view, &mut style);
        }
        let text_color = if disabled {
            style.text_disabled
        } else {
            style.text
        };

        let (corners, remove_left, remove_right) = pin.corners(size, theme);
        let font_family = theme.font_sans;
        let font_size = size.font_size(theme);
        let icon_size = size.icon_size();
        let icon_offset = size.icon_offset();
        let icon_box = size.height();
        // Gravity gives the icon a square box as wide as the button is high and cancels the
        // overhang with negative horizontal margins. Negative margins confuse GPUI's layout of
        // the following label, so the equivalent geometry is expressed by reducing the button's
        // inline padding on the side that has an icon.
        let icon_inset = (icon_box - size.icon_space()) / 2.0;

        let element_id = ElementId::Name(id.clone());
        // Focus is tracked through keyed window state so the element stays stateless.
        let focus_handle: Option<FocusHandle> = if focusable && enabled {
            Some(keyed_focus_handle(element_id.clone(), window, cx).0)
        } else {
            None
        };

        let icon_only = label.is_none() && (start_icon.is_some() || end_icon.is_some());
        let has_icon = start_icon.is_some() || end_icon.is_some();
        let text_hover = style.text_hover;
        let background = style.background;
        let background_hover = style.background_hover;
        let border = style.border;
        let focus_color = style.focus;
        let focus_offset = style.focus_offset;
        let base_shadow = style.shadow.clone();
        let mut focus_shadow = Vec::with_capacity(base_shadow.len() + 1);
        focus_shadow.push(BoxShadow {
            color: focus_color,
            offset: gpui::point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(2.0) + focus_offset,
        });
        focus_shadow.extend(base_shadow.iter().cloned());

        let mut root = div()
            .id(element_id)
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .h(size.height())
            .font_family(font_family)
            .text_size(font_size)
            .line_height(size.height())
            .font_weight(gpui::FontWeight::NORMAL)
            .text_color(text_color)
            .bg(background)
            .border_1()
            .border_color(border.unwrap_or_else(crate::styling::invisible_border))
            .shadow(base_shadow)
            .corners(corners)
            .cursor_pointer();

        if icon_only {
            root = root.w(size.height()).px(px(0.0));
        } else {
            let inner_padding = size.padding() - px(1.0);
            let padding_start = if start_icon.is_some() {
                (inner_padding - icon_inset).max(px(0.0))
            } else {
                inner_padding
            };
            let padding_end = if end_icon.is_some() {
                (inner_padding - icon_inset).max(px(0.0))
            } else {
                inner_padding
            };
            root = root.pl(padding_start).pr(padding_end);
        }
        if width == ButtonWidth::Max {
            root = root.w_full();
        }
        if remove_left {
            root = root.border_l_0();
        }
        if remove_right {
            root = root.border_r_0();
        }
        if tab_stop {
            if let Some(focus_handle) = focus_handle.as_ref() {
                root = root.track_focus(focus_handle);
            }
        }
        if let Some(tooltip) = tooltip {
            root = root.tooltip(move |window, cx| tooltip(window, cx));
        }
        if let Some(handler) = on_click {
            root = root.on_click(move |event, window, cx| handler(event, window, cx));
        }
        if enabled {
            root = root.hover(move |style| style.bg(background_hover).text_color(text_hover));
        } else {
            root = root.cursor_default();
        }
        root = root.focus(move |style| style.shadow(focus_shadow.clone()));

        if loading {
            // Gravity's loading pattern: background-color stays the view's background, and
            // the diagonal stripes are painted in the view's *hover* background.
            root = root.child(
                LoadingStripes::new(background)
                    .stripe(background_hover)
                    .id(ElementId::Name(format!("{id}-loading").into())),
            );
        }

        // Icons are laid out in square boxes with negative horizontal margins, exactly like
        // Gravity's `.g-button__icon` (the box is as wide as the button is high, the icon is
        // centred inside it, and the negative margins cancel the button padding).
        let icon_color = text_color;
        let icon = |icon: ButtonIcon| -> Div {
            div()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .w(icon_box)
                .h(icon_box - px(2.0))
                .child(icon.render(icon_size, icon_color))
        };

        if let Some(icon_element) = start_icon {
            root = root.child(icon(icon_element));
        }
        if let Some(label) = label {
            let mut label_element = div()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(label);
            if width == ButtonWidth::Max {
                label_element = label_element.flex_1().min_w_0();
            }
            root = root.child(label_element);
        }
        if let Some(icon_element) = end_icon {
            root = root.child(icon(icon_element));
        }
        if has_icon && !icon_only {
            root = root.gap(icon_offset);
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_views_have_css_names() {
        for view in ButtonView::ALL {
            assert!(!view.name().is_empty());
        }
        assert_eq!(ButtonView::FlatSecondary.name(), "flat-secondary");
    }

    #[test]
    fn pin_maps_to_corner_radii() {
        let theme = Theme::light();
        let (radii, left, right) = ButtonPin::ClearRound.corners(ButtonSize::M, &theme);
        assert!(left);
        assert!(!right);
        assert_eq!(radii.top_left, px(0.0));
        assert_eq!(radii.top_right, theme.radius.m);
        let (radii, _, _) = ButtonPin::CircleCircle.corners(ButtonSize::M, &theme);
        assert_eq!(radii.top_left, px(100.0));
    }
}
