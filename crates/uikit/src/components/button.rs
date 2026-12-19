//! Gravity [`Button`] — the workhorse control of the design system.
//!
//! Ported from `@gravity-ui/uikit`'s `Button` (`Button.tsx` + `Button.scss`, v8.3.0): the same
//! 22 views, 5 sizes, 14 pin combinations, selected/disabled/loading states, start/end icons and
//! auto/max widths. Visual properties come from the generated Gravity design tokens.
//! The face, label, and built-in icons follow Gravity’s 96% press and 100 ms return.
//! Custom icon elements use their own drawing size.

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, AnyView, App, BoxShadow, ClickEvent, DefiniteLength, DispatchPhase, Edges,
    ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement, MouseButton, MouseExitEvent,
    MouseUpEvent, ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, Window, canvas, div, prelude::FluentBuilder, px, relative,
};

use gpui_base::A11yDisabledExt;

use crate::components::loading::LoadingStripes;
use crate::components::overlay::OverlayEasing;
use crate::icons::{Icon, IconName};
use crate::selectable_text::is_link_activation;
use crate::styling::{
    ClickHandler, ColorMotion, CornerRadii, RoundCorners as _, keyboard_focus_ring_scaled,
    keyboard_focus_visible, keyed_focus_handle, pointer_focus, scale_from_center,
};
use crate::theme::{ActiveTheme, Direction, Theme, control_heights, direction};
use crate::typography::{TextVariant, ellipsized_text};

use super::rounded_face::{FocusOutline, RoundedFace};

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

/// Corner treatment at inline start and end, mirroring Gravity's `pin` prop.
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

    fn corners(
        self,
        size: ButtonSize,
        theme: &Theme,
        direction: Direction,
    ) -> (CornerRadii, bool, bool) {
        let round = theme
            .button
            .corners
            .unwrap_or_else(|| CornerRadii::all(size.radius(theme)));
        let pill = px(100.0);
        let (mut radii, mut remove_left, mut remove_right) = match self {
            Self::RoundRound => (round, false, false),
            Self::BrickBrick => (CornerRadii::none(), false, false),
            Self::ClearClear => (CornerRadii::none(), true, true),
            Self::CircleCircle => (CornerRadii::all(pill), false, false),
            Self::RoundBrick => (
                CornerRadii {
                    top_left: round.top_left,
                    top_right: px(0.0),
                    bottom_right: px(0.0),
                    bottom_left: round.bottom_left,
                },
                false,
                false,
            ),
            Self::BrickRound => (
                CornerRadii {
                    top_left: px(0.0),
                    top_right: round.top_right,
                    bottom_right: round.bottom_right,
                    bottom_left: px(0.0),
                },
                false,
                false,
            ),
            Self::RoundClear => (
                CornerRadii {
                    top_left: round.top_left,
                    top_right: px(0.0),
                    bottom_right: px(0.0),
                    bottom_left: round.bottom_left,
                },
                false,
                true,
            ),
            Self::ClearRound => (
                CornerRadii {
                    top_left: px(0.0),
                    top_right: round.top_right,
                    bottom_right: round.bottom_right,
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
        };
        if direction.is_rtl() && self != Self::RoundRound {
            std::mem::swap(&mut radii.top_left, &mut radii.top_right);
            std::mem::swap(&mut radii.bottom_left, &mut radii.bottom_right);
            std::mem::swap(&mut remove_left, &mut remove_right);
        }
        (radii, remove_left, remove_right)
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

type TooltipBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyView + 'static>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonBorderStyle {
    #[default]
    Solid,
    Dotted,
    Dashed,
    None,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ButtonStyleOverrides {
    pub background: Option<Hsla>,
    pub background_hover: Option<Hsla>,
    pub text: Option<Hsla>,
    pub text_hover: Option<Hsla>,
    pub height: Option<Pixels>,
    pub padding: Option<Pixels>,
    pub font_size: Option<Pixels>,
    pub icon_offset: Option<Pixels>,
    pub corners: Option<CornerRadii>,
    pub border_color: Option<Hsla>,
    pub border_width: Option<Pixels>,
    pub border_style: Option<ButtonBorderStyle>,
    pub dotted_border_width: Option<Pixels>,
    pub focus_color: Option<Hsla>,
    pub focus_offset: Option<Pixels>,
    pub focus_width: Option<Pixels>,
    pub focus_style: Option<ButtonBorderStyle>,
}

impl ButtonStyleOverrides {
    fn inherit(self, theme: Self) -> Self {
        Self {
            background: self.background.or(theme.background),
            background_hover: self.background_hover.or(theme.background_hover),
            text: self.text.or(theme.text),
            text_hover: self.text_hover.or(theme.text_hover),
            height: self.height.or(theme.height),
            padding: self.padding.or(theme.padding),
            font_size: self.font_size.or(theme.font_size),
            icon_offset: self.icon_offset.or(theme.icon_offset),
            corners: self.corners,
            border_color: self.border_color.or(theme.border_color),
            border_width: self.border_width.or(theme.border_width),
            border_style: self.border_style.or(theme.border_style),
            dotted_border_width: self.dotted_border_width.or_else(|| {
                (self.border_width.is_none() && self.border_style.is_none())
                    .then_some(theme.dotted_border_width)
                    .flatten()
            }),
            focus_color: self.focus_color.or(theme.focus_color),
            focus_offset: self.focus_offset.or(theme.focus_offset),
            focus_width: self.focus_width.or(theme.focus_width),
            focus_style: self.focus_style.or(theme.focus_style),
        }
    }
}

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
    label_variant: Option<TextVariant>,
    start_icon: Option<ButtonIcon>,
    end_icon: Option<ButtonIcon>,
    view: ButtonView,
    size: ButtonSize,
    pin: ButtonPin,
    width: ButtonWidth,
    max_width: Option<DefiniteLength>,
    border_color: Option<Hsla>,
    style_overrides: Option<Box<ButtonStyleOverrides>>,
    shadow: bool,
    selected: Option<bool>,
    accessibility_label: Option<SharedString>,
    expanded: Option<bool>,
    popup: Option<gpui::accesskit::HasPopup>,
    disabled: bool,
    loading: bool,
    focusable: bool,
    focus_handle: Option<FocusHandle>,
    tab_stop: bool,
    tooltip: Option<TooltipBuilder>,
    href: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl Button {
    /// A button with `id` (used for focus tracking and as element id).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: None,
            label_variant: None,
            start_icon: None,
            end_icon: None,
            view: ButtonView::Normal,
            size: ButtonSize::M,
            pin: ButtonPin::RoundRound,
            width: ButtonWidth::Auto,
            max_width: None,
            border_color: None,
            style_overrides: None,
            shadow: true,
            selected: None,
            accessibility_label: None,
            expanded: None,
            popup: None,
            disabled: false,
            loading: false,
            focusable: true,
            focus_handle: None,
            tab_stop: true,
            tooltip: None,
            href: None,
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

    /// Applies a Gravity typography variant to the label without changing the button height.
    pub fn label_variant(mut self, variant: TextVariant) -> Self {
        self.label_variant = Some(variant);
        self
    }

    /// The visual style (Gravity `view`).
    pub fn view(mut self, view: ButtonView) -> Self {
        self.view = view;
        self
    }

    pub fn style_overrides(mut self, overrides: ButtonStyleOverrides) -> Self {
        self.style_overrides = Some(Box::new(overrides));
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

    /// Caps the button width and truncates long labels.
    pub fn max_width(mut self, width: Pixels) -> Self {
        self.max_width = Some(width.into());
        self
    }

    pub fn max_width_full(mut self) -> Self {
        self.max_width = Some(relative(1.0));
        self
    }

    pub(crate) fn border_color(mut self, color: impl Into<Hsla>) -> Self {
        self.border_color = Some(color.into());
        self
    }

    pub(crate) fn without_shadow(mut self) -> Self {
        self.shadow = false;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub(crate) fn popup_trigger(mut self, kind: gpui::accesskit::HasPopup, open: bool) -> Self {
        self.popup = Some(kind);
        self.expanded(open)
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Selected state (Gravity `selected`).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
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

    pub(crate) fn can_take_focus(&self) -> bool {
        self.focusable && !self.is_inactive()
    }

    pub(crate) fn is_inactive(&self) -> bool {
        self.disabled || self.loading
    }

    /// Track a supplied focus handle so a parent can focus the button.
    pub fn with_focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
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

    /// Opens a URL with pointer activation or Enter. The click handler can prevent navigation.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// The click handler. Enter activates a focused button. Space also activates buttons without a URL.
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
                let shadow = |offset, deviation| BoxShadow {
                    inset: false,
                    color: c.sfx_shadow.into(),
                    offset: gpui::point(px(0.0), px(offset)),
                    blur_radius: px(deviation),
                    spread_radius: px(0.0),
                };
                style.shadow = vec![shadow(3.0, 2.5)];
                style.shadow_active = vec![shadow(1.0, 1.0)];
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

    fn resolved_style(&self, theme: &Theme) -> (ViewStyle, ButtonStyleOverrides) {
        let view = self.view;
        let mut style = Self::view_style(view, theme);
        if self.selected == Some(true) {
            Self::selected_style(view, &mut style, theme);
        }
        if self.disabled && !self.loading {
            Self::disabled_style(view, &mut style);
        } else if let Some(border) = self.border_color {
            style.border = Some(border);
        }
        if !self.shadow {
            style.shadow.clear();
            style.shadow_active.clear();
        }
        let overrides = self
            .style_overrides
            .as_deref()
            .copied()
            .unwrap_or_default()
            .inherit(theme.button);
        style.background = overrides.background.unwrap_or(style.background);
        style.background_hover = overrides.background_hover.unwrap_or(style.background_hover);
        style.text = overrides.text.unwrap_or(style.text);
        style.text_hover = overrides.text_hover.unwrap_or(style.text_hover);
        (style, overrides)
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

const COLOR_TRANSITION: Duration = Duration::from_millis(150);
const RELEASE_TRANSITION: Duration = Duration::from_millis(100);
const PRESSED_SCALE: f32 = 0.96;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PressSource {
    Pointer,
    Keyboard,
}

#[derive(Default)]
struct ButtonMotion {
    focus_reveal: crate::styling::FocusReveal,
    hovered: bool,
    background: ColorMotion,
    text: ColorMotion,
    held: Option<PressSource>,
    release: Option<Instant>,
}

impl ButtonMotion {
    fn press(&mut self, source: PressSource) -> bool {
        if self.held == Some(source) {
            return false;
        }
        self.held = Some(source);
        self.release = None;
        true
    }

    fn release(&mut self, source: PressSource, now: Instant) -> bool {
        if self.held != Some(source) {
            return false;
        }
        self.held = None;
        self.release = Some(now);
        true
    }

    fn scale(&mut self, now: Instant) -> f32 {
        if self.held.is_some() {
            return PRESSED_SCALE;
        }
        let Some(release) = self.release else {
            return 1.0;
        };
        let elapsed = now.saturating_duration_since(release);
        if elapsed >= RELEASE_TRANSITION {
            self.release = None;
            return 1.0;
        }
        let time = elapsed.as_secs_f32() / RELEASE_TRANSITION.as_secs_f32();
        PRESSED_SCALE + (1.0 - PRESSED_SCALE) * OverlayEasing::EaseOut.at(time)
    }
}

struct ButtonContents {
    label: Option<SharedString>,
    start: Option<ButtonIcon>,
    end: Option<ButtonIcon>,
    truncate: bool,
    rtl: bool,
    icon_size: Pixels,
    icon_width: Pixels,
    icon_height: Pixels,
}

impl ButtonContents {
    fn append<E: ParentElement>(self, mut root: E, color: Hsla, scale: f32, measure: bool) -> E {
        let icon_slot = |icon: ButtonIcon| {
            let slot = div()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .w(self.icon_width * scale)
                .h(self.icon_height * scale);
            if measure {
                slot
            } else {
                slot.child(crate::selectable_text::without_text_selection(
                    icon.render(self.icon_size * scale, color),
                ))
            }
        };

        if let Some(start) = self.start {
            root = root.child(icon_slot(start));
        }
        if let Some(label) = self.label {
            let text = div().overflow_hidden();
            let text = if self.truncate || self.rtl {
                text.when(self.truncate, |text| text.min_w_0())
                    .child(ellipsized_text(label))
            } else {
                text.whitespace_nowrap().text_ellipsis().child(label)
            };
            root = root.child(if measure { text.opacity(0.0) } else { text });
        }
        if let Some(end) = self.end {
            root = root.child(icon_slot(end));
        }
        root
    }

    fn measurement(&self) -> Self {
        let placeholder = |_| ButtonIcon::Element(div().into_any_element());
        Self {
            label: self.label.clone(),
            start: self.start.as_ref().map(placeholder),
            end: self.end.as_ref().map(placeholder),
            truncate: self.truncate,
            rtl: self.rtl,
            icon_size: self.icon_size,
            icon_width: self.icon_width,
            icon_height: self.icon_height,
        }
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let can_take_focus = self.can_take_focus();
        let theme = cx.theme();
        let (style, overrides) = self.resolved_style(theme);
        let Self {
            id,
            label,
            accessibility_label,
            expanded,
            popup,
            selected,
            label_variant,
            start_icon,
            end_icon,
            view,
            size,
            pin,
            width,
            max_width,
            border_color,
            disabled,
            loading,
            focus_handle,
            tab_stop,
            tooltip,
            href,
            on_click,
            ..
        } = self;

        let enabled = !disabled && !loading;
        let direction = direction(cx);
        let rtl = direction.is_rtl();
        let (corners, remove_left, remove_right) = pin.corners(size, theme, direction);
        let custom_shape = (pin == ButtonPin::RoundRound && theme.button.corners.is_some())
            || overrides.corners.is_some()
            || overrides.dotted_border_width.is_some()
            || overrides.border_width.is_some()
            || overrides.border_style.is_some();
        let corners = overrides.corners.unwrap_or(corners);
        let height = overrides.height.unwrap_or_else(|| size.height());
        let padding =
            (overrides.padding.unwrap_or_else(|| size.padding()) - px(1.0)).max(Pixels::ZERO);
        let typography = label_variant.map(|variant| variant.metrics(theme));
        let font_family = label_variant.map_or_else(
            || theme.body_font(),
            |variant| theme.text_font_family(variant),
        );
        let font_weight = typography.unwrap_or(theme.typography.body_1).font_weight;
        let label_size =
            typography.map_or_else(|| size.font_size(theme), |metrics| metrics.font_size);
        let font_size = overrides.font_size.unwrap_or(label_size);
        let icon_size = size.icon_size();
        let icon_offset = overrides.icon_offset.unwrap_or_else(|| size.icon_offset());
        let element_id = ElementId::Name(id.clone());
        let loading_color = overrides.background.unwrap_or_else(|| match view {
            ButtonView::Contrast => theme.color.line_contrast_inverted.into(),
            ButtonView::ContrastInverted => theme.color.line_contrast.into(),
            ButtonView::ContrastLight => theme.color.line_contrast_dark.into(),
            ButtonView::ContrastDark => theme.color.line_contrast_light.into(),
            _ => style.background,
        });
        // Focus is tracked through keyed window state so the element stays stateless.
        let focus_handle: Option<FocusHandle> =
            if can_take_focus && (tab_stop || focus_handle.is_some()) {
                Some(
                    focus_handle
                        .unwrap_or_else(|| keyed_focus_handle(element_id.clone(), window, cx).0)
                        .tab_stop(tab_stop),
                )
            } else {
                None
            };

        let icon_only = label.is_none() && (start_icon.is_some() || end_icon.is_some());
        let has_icon = start_icon.is_some() || end_icon.is_some();
        let background = style.background;
        let background_hover = style.background_hover;
        let motion = window.use_keyed_state(element_id.clone(), cx, |_, _| ButtonMotion::default());
        let (background_color, text_color, scale, pressed, animating) =
            motion.update(cx, |motion, cx| {
                motion.hovered &= enabled;
                let (background, text) =
                    if motion.hovered || (enabled && popup.is_some() && expanded == Some(true)) {
                        (background_hover, style.text_hover)
                    } else {
                        (background, style.text)
                    };
                let now = cx.background_executor().now();
                let animate = !loading && !disabled;
                if !enabled {
                    motion.held = None;
                    motion.release = None;
                } else if !focus_handle
                    .as_ref()
                    .is_some_and(|handle| handle.is_focused(window))
                {
                    motion.release(PressSource::Keyboard, now);
                }
                let scale = motion.scale(now);
                let (background, background_moving) =
                    motion
                        .background
                        .color(background, now, COLOR_TRANSITION, animate);
                let (text, text_moving) = motion.text.color(text, now, COLOR_TRANSITION, animate);
                (
                    background,
                    text,
                    scale,
                    motion.held.is_some(),
                    background_moving || text_moving || motion.release.is_some(),
                )
            });
        let border_style = if overrides.dotted_border_width.is_some() {
            ButtonBorderStyle::Dotted
        } else {
            overrides.border_style.unwrap_or_default()
        };
        let paint_width = overrides
            .dotted_border_width
            .or(overrides.border_width)
            .unwrap_or_else(|| {
                if style.border.is_some() {
                    px(1.0)
                } else {
                    Pixels::ZERO
                }
            });
        let border =
            (paint_width > Pixels::ZERO && border_style != ButtonBorderStyle::None).then(|| {
                border_color
                    .filter(|_| !disabled || loading)
                    .or(overrides.border_color)
                    .or(style.border)
                    .unwrap_or(text_color)
            });
        // CSS paints the border on a pseudo-element, so its width does not change label layout.
        let layout_border = Edges {
            top: px(1.0),
            bottom: px(1.0),
            left: if remove_left { Pixels::ZERO } else { px(1.0) },
            right: if remove_right { Pixels::ZERO } else { px(1.0) },
        };
        let focus_color = overrides.focus_color.unwrap_or(style.focus);
        let focus_offset = overrides.focus_offset.unwrap_or(style.focus_offset);
        let styled_focus =
            custom_shape || overrides.focus_width.is_some() || overrides.focus_style.is_some();
        let focus_width = overrides.focus_width.unwrap_or(px(2.0));
        let focus_style = overrides.focus_style.unwrap_or_default();
        let outline = focus_handle
            .as_ref()
            .filter(|focus| {
                styled_focus
                    && focus_width > Pixels::ZERO
                    && focus_style != ButtonBorderStyle::None
                    && keyboard_focus_visible(focus, window, cx)
            })
            .map(|_| {
                FocusOutline {
                    color: focus_color,
                    width: focus_width,
                    offset: focus_offset,
                    style: focus_style,
                }
                .element(layout_border, corners, scale)
            });
        let standard_size = scale == 1.0;
        let custom_face = custom_shape.then(|| RoundedFace {
            background: background_color,
            corners,
            border,
        });
        let mut root = div()
            .id(element_id)
            .debug_selector(|| format!("button-{id}"))
            .when(animating, crate::styling::animate_visible)
            .role(if href.is_some() {
                gpui::Role::Link
            } else {
                gpui::Role::Button
            })
            .when_some(
                accessibility_label.or_else(|| label.clone()),
                |button, name| button.aria_label(name),
            )
            .when_some(expanded, |button, open| button.aria_expanded(open))
            .when_some(popup, |button, kind| {
                button.a11y_synthetic_children(move |tree| tree.parent_node().set_has_popup(kind))
            })
            .when_some(selected.filter(|_| href.is_none()), |button, pressed| {
                button.aria_toggled(if pressed {
                    gpui::accesskit::Toggled::True
                } else {
                    gpui::accesskit::Toggled::False
                })
            })
            .flex()
            .flex_row()
            .when(rtl, |root| root.flex_row_reverse())
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .h(height)
            .when_some(max_width, |root, width| root.max_w(width))
            .font_family(font_family)
            .text_size(font_size)
            .line_height(height)
            .font_weight(font_weight)
            .text_color(text_color)
            .border_1()
            .border_color(crate::styling::invisible_border())
            .when(standard_size, |root| root.shadow(style.shadow.clone()))
            .when(standard_size && !custom_shape, |root| {
                root.bg(background_color)
                    .border_color(border.unwrap_or_else(crate::styling::invisible_border))
            })
            .corners(corners)
            .cursor_pointer()
            .when_some(custom_face.filter(|_| standard_size), |root, face| {
                root.child(face.element_with_edges(layout_border, paint_width, border_style, 1.0))
            });

        if icon_only {
            root = root.w(height).px(px(0.0));
        } else {
            root = root.px(padding);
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
        root = motion
            .read(cx)
            .focus_reveal
            .reveal(root, focus_handle.as_ref(), window, cx);
        if let Some(focus_handle) = focus_handle.as_ref() {
            root = root.track_focus(focus_handle);
            root = if styled_focus {
                root.capture_any_mouse_down(|_, window, cx| pointer_focus(window, cx))
            } else {
                keyboard_focus_ring_scaled(
                    root,
                    focus_handle,
                    focus_color,
                    focus_offset,
                    scale,
                    window,
                    cx,
                )
            };
            if href.is_some() {
                root = root.key_context(super::link::LINK_CONTEXT);
            } else {
                let state = motion.clone();
                let handle = focus_handle.clone();
                root = root.on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "space"
                        && !event.keystroke.modifiers.modified()
                        && handle.is_focused(window)
                    {
                        state.update(cx, |motion, cx| {
                            if motion.press(PressSource::Keyboard) {
                                cx.notify();
                            }
                        });
                    }
                });
                let state = motion.clone();
                root = root.capture_key_up(move |event, window, cx| {
                    if event.keystroke.key == "space" {
                        if state.read(cx).held != Some(PressSource::Keyboard) {
                            window.prevent_default();
                            return;
                        }
                        state.update(cx, |motion, cx| {
                            if motion.release(PressSource::Keyboard, cx.background_executor().now())
                            {
                                cx.notify();
                            }
                        });
                    }
                });
            }
        }
        if let Some(tooltip) = tooltip {
            root = root.tooltip(move |window, cx| tooltip(window, cx));
        }
        if enabled {
            let hover_state = motion.clone();
            root = root.on_hover(move |hovered, _, cx| {
                hover_state.update(cx, |motion, cx| {
                    if motion.hovered != *hovered {
                        motion.hovered = *hovered;
                        cx.notify();
                    }
                });
            });
            let press_state = motion.clone();
            root = root.capture_any_mouse_down(move |event, _, cx| {
                if event.button == MouseButton::Left {
                    press_state.update(cx, |motion, cx| {
                        if motion.press(PressSource::Pointer) {
                            cx.notify();
                        }
                    });
                }
            });
            root = root.child(
                canvas(
                    |_, _, _| (),
                    move |_, (), window, _| {
                        let released = motion.clone();
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase == DispatchPhase::Capture
                                && event.button == MouseButton::Left
                                && released.read(cx).held == Some(PressSource::Pointer)
                            {
                                released.update(cx, |motion, cx| {
                                    if motion.release(
                                        PressSource::Pointer,
                                        cx.background_executor().now(),
                                    ) {
                                        cx.notify();
                                    }
                                });
                            }
                        });
                        window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                            if phase == DispatchPhase::Capture
                                && motion.read(cx).held == Some(PressSource::Pointer)
                            {
                                motion.update(cx, |motion, cx| {
                                    if motion.release(
                                        PressSource::Pointer,
                                        cx.background_executor().now(),
                                    ) {
                                        cx.notify();
                                    }
                                });
                            }
                        });
                    },
                )
                .absolute()
                .size_0(),
            );
            let activate: Option<ClickHandler> = if let Some(href) = href {
                Some(Rc::new(move |event, window, cx| {
                    if !is_link_activation(event, window, cx) {
                        return;
                    }
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                    if !window.default_prevented() && !href.is_empty() {
                        cx.open_url(href.as_ref());
                    }
                }))
            } else {
                on_click
            };
            if let Some(handler) = activate {
                root = crate::styling::on_activation(
                    root,
                    focus_handle.as_ref(),
                    layout_border,
                    window,
                    handler,
                );
            }
        } else {
            root = root.cursor_default();
        }

        if loading {
            let paint_border = if border.is_some() {
                layout_border.map(|edge| {
                    if *edge > Pixels::ZERO {
                        paint_width
                    } else {
                        Pixels::ZERO
                    }
                })
            } else {
                Edges::default()
            };
            let stripes = LoadingStripes::new(loading_color)
                .stripe(background_hover)
                .rounded(corners, layout_border, paint_border)
                .id(ElementId::Name(format!("{id}-loading").into()));
            root = if crate::prefers_reduced_motion(cx) {
                root.child(stripes)
            } else {
                root.child(stripes.animated())
            };
        }

        let content = ButtonContents {
            label,
            start: start_icon,
            end: end_icon,
            truncate: width == ButtonWidth::Max || max_width.is_some(),
            rtl,
            icon_size,
            icon_width: if icon_only { height } else { size.icon_space() },
            icon_height: height - px(2.0),
        };
        if has_icon && !icon_only {
            root = root.gap(icon_offset);
        }
        if standard_size {
            return content
                .append(root, text_color, 1.0, false)
                .children(outline)
                .a11y_disabled(!enabled);
        }
        root = content.measurement().append(root, text_color, 1.0, true);
        let shadows = if pressed && !style.shadow_active.is_empty() {
            style.shadow_active
        } else {
            style.shadow
        };
        let face = canvas(
            move |bounds, window, cx| {
                let bounds = scale_from_center(bounds, scale);
                let mut face = div()
                    .debug_selector(|| format!("pressed-face-{id}"))
                    .flex()
                    .when(rtl, |face| face.flex_row_reverse())
                    .items_center()
                    .justify_center()
                    .w(bounds.size.width)
                    .h(bounds.size.height)
                    .when(!custom_shape, |face| face.bg(background_color))
                    .text_color(text_color)
                    .text_size(font_size * scale)
                    .line_height(height * scale)
                    .px(if icon_only { px(0.0) } else { padding * scale })
                    .gap(if has_icon && !icon_only {
                        icon_offset * scale
                    } else {
                        px(0.0)
                    })
                    .corners(CornerRadii {
                        top_left: corners.top_left * scale,
                        top_right: corners.top_right * scale,
                        bottom_right: corners.bottom_right * scale,
                        bottom_left: corners.bottom_left * scale,
                    })
                    .shadow(
                        shadows
                            .into_iter()
                            .map(|shadow| BoxShadow {
                                offset: gpui::point(
                                    shadow.offset.x * scale,
                                    shadow.offset.y * scale,
                                ),
                                blur_radius: shadow.blur_radius * scale,
                                spread_radius: shadow.spread_radius * scale,
                                ..shadow
                            })
                            .collect(),
                    )
                    .when(!custom_shape, |face| {
                        face.border_color(border.unwrap_or_else(crate::styling::invisible_border))
                    })
                    .when_some(custom_face, |face, paint| {
                        face.child(paint.element_with_edges(
                            layout_border,
                            paint_width,
                            border_style,
                            scale,
                        ))
                    });
                let scaled_border = px(scale);
                face.style().border_widths.top = Some(scaled_border.into());
                face.style().border_widths.bottom = Some(scaled_border.into());
                face.style().border_widths.left = Some((layout_border.left * scale).into());
                face.style().border_widths.right = Some((layout_border.right * scale).into());
                let mut face = content
                    .append(face, text_color, scale, false)
                    .into_any_element();
                face.prepaint_as_root(bounds.origin, bounds.size.into(), window, cx);
                face
            },
            |_, mut face, window, cx| face.paint(window, cx),
        )
        .absolute()
        .top(-px(1.0))
        .bottom(-px(1.0))
        .left(-layout_border.left)
        .right(-layout_border.right);
        root.child(face).children(outline).a11y_disabled(!enabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn accessibility_distinguishes_link_toggle_and_disclosure(cx: &mut gpui::TestAppContext) {
        struct Actions;
        impl gpui::Render for Actions {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .child(Button::new("link").label("Docs").href(""))
                    .child(
                        Button::new("toggle")
                            .accessibility_label("Pin")
                            .selected(false),
                    )
                    .child(
                        crate::Disclosure::new("more")
                            .summary_button(Button::new("details").label("Details"))
                            .expanded(true)
                            .child("Extra"),
                    )
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Actions);
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        for property in [
            r#""role": "Link""#,
            r#""label": "Docs""#,
            r#""label": "Pin""#,
            r#""toggled": "False""#,
            r#""expanded": true"#,
            r#""label": "Details""#,
        ] {
            assert!(tree.contains(property), "{tree}");
        }
        assert_eq!(tree.matches(r#""toggled":"#).count(), 1);
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn release_outside_restores_face_without_clicking(cx: &mut gpui::TestAppContext) {
        struct Form;
        impl gpui::Render for Form {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(200.)).child(
                    Button::new("save")
                        .label("Save")
                        .width(ButtonWidth::Max)
                        .on_click(|_, _, _| panic!("released outside")),
                )
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Form);
        cx.run_until_parked();
        let point = gpui::point(px(50.), px(10.));
        let outside = gpui::point(px(250.), px(50.));
        cx.simulate_mouse_down(point, MouseButton::Left, Default::default());
        cx.run_until_parked();
        let face = |cx: &mut gpui::VisualTestContext, ms| {
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
            cx.debug_bounds("pressed-face-save")
                .map(|bounds| bounds.size.width)
        };
        let pressed = face(cx, 0).unwrap();
        assert!((pressed - px(192.)).abs() <= px(1.));
        cx.simulate_mouse_move(outside, MouseButton::Left, Default::default());
        cx.simulate_mouse_up(outside, MouseButton::Left, Default::default());
        cx.run_until_parked();
        let mid = face(cx, 50).unwrap();
        assert!(mid > pressed && mid < px(200.));
        assert!(face(cx, 50).is_none());
    }

    #[gpui::test]
    fn button_keyboard_activation_follows_focus_and_link_semantics(cx: &mut gpui::TestAppContext) {
        struct Actions(gpui::ScrollHandle, Rc<std::cell::Cell<usize>>);

        impl gpui::Render for Actions {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let button = |id| {
                    let clicks = self.1.clone();
                    Button::new(id)
                        .label(id)
                        .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
                };
                crate::ScrollContainer::new("panel")
                    .height(px(100.0))
                    .with_scroll_handle(self.0.clone())
                    .child(button("First"))
                    .child(button("Second"))
                    .child(button("Link").href(""))
                    .child(div().h(px(300.0)).flex_none())
            }
        }

        cx.update(crate::init);
        let scroll = gpui::ScrollHandle::new();
        let clicks = Rc::new(std::cell::Cell::new(0));
        let (_, cx) = cx.add_window_view(|_, _| Actions(scroll.clone(), clicks.clone()));
        let tab = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
        };
        let release = |cx: &mut gpui::VisualTestContext, key| {
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse(key).unwrap(),
            });
        };
        tab(cx);
        tab(cx);
        cx.simulate_keystrokes("space");
        tab(cx);
        release(cx, "space");
        assert_eq!(clicks.get(), 0);
        cx.simulate_keystrokes("space");
        assert_eq!(clicks.get(), 0);
        release(cx, "space");
        assert_eq!(clicks.get(), 1);
        assert_eq!(scroll.offset().y, px(0.0));
        tab(cx);
        cx.simulate_keystrokes("space");
        release(cx, "space");
        assert_eq!(clicks.get(), 1);
        assert_eq!(scroll.offset().y, px(-87.5));
        cx.simulate_keystrokes("enter");
        assert_eq!(clicks.get(), 2);
        release(cx, "enter");
        assert_eq!(clicks.get(), 2);
    }

    #[gpui::test]
    fn tab_and_click_skip_inactive_buttons(cx: &mut gpui::TestAppContext) {
        struct Buttons(FocusHandle, Rc<std::cell::Cell<usize>>);

        impl gpui::Render for Buttons {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                crate::v_flex().children((0..4).map(|index| {
                    let clicks = self.1.clone();
                    Button::new(format!("button-{index}"))
                        .label("Save")
                        .disabled(index == 0 || index == 2)
                        .loading(index == 1 || index == 2)
                        .when(index == 3, |button| {
                            button.with_focus_handle(self.0.clone())
                        })
                        .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
                }))
            }
        }

        cx.update(|cx| {
            crate::init(cx);
            crate::set_motion_preference(cx, crate::MotionPreference::Reduced);
        });
        let clicks = Rc::new(std::cell::Cell::new(0));
        let (buttons, cx) = cx.add_window_view(|_, cx| Buttons(cx.focus_handle(), clicks.clone()));
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.update(|window, cx| assert!(buttons.read(cx).0.is_focused(window)));
        for index in 0..4 {
            let y = ButtonSize::M.height() * (index as f32 + 0.5);
            cx.simulate_click(gpui::point(px(12.0), y), gpui::Modifiers::default());
            assert_eq!(clicks.get(), usize::from(index == 3));
        }
    }

    #[test]
    fn loading_keeps_the_active_palette_even_when_disabled() {
        for theme in [Theme::light(), Theme::dark()] {
            for view in ButtonView::ALL {
                for selected in [false, true] {
                    let button = || Button::new("save").view(view).selected(selected);
                    let active = button().resolved_style(&theme).0;
                    let disabled = button().disabled(true).resolved_style(&theme).0;
                    assert_eq!(disabled.text, active.text_disabled);
                    for disabled in [false, true] {
                        let loading = button().disabled(disabled).loading(true);
                        assert!(!loading.can_take_focus());
                        let style = loading.resolved_style(&theme).0;
                        assert_eq!(style.text, active.text);
                        assert_eq!(style.background, active.background);
                        assert_eq!(style.border, active.border);
                    }
                }
            }
        }
    }

    #[test]
    fn disabled_button_respects_local_text_color() {
        let theme = Theme::light();
        let text = theme.color.text_link.into();
        let button = Button::new("save")
            .disabled(true)
            .style_overrides(ButtonStyleOverrides {
                text: Some(text),
                ..Default::default()
            });
        assert_eq!(button.resolved_style(&theme).0.text, text);
        assert!(!button.can_take_focus());
    }

    #[test]
    fn press_snaps_to_the_shrunk_face_and_release_eases_back() {
        let mut motion = ButtonMotion::default();
        let now = Instant::now();
        assert_eq!(motion.scale(now), 1.0);
        assert!(motion.press(PressSource::Pointer));
        assert_eq!(motion.scale(now), PRESSED_SCALE);
        assert!(!motion.release(PressSource::Keyboard, now));
        assert!(motion.release(PressSource::Pointer, now));
        assert_eq!(motion.scale(now), PRESSED_SCALE);
        let mid = motion.scale(now + RELEASE_TRANSITION / 2);
        assert!(mid > (PRESSED_SCALE + 1.0) / 2.0 && mid < 1.0);
        assert_eq!(motion.scale(now + RELEASE_TRANSITION), 1.0);

        assert!(motion.press(PressSource::Keyboard));
        assert_eq!(motion.scale(now), PRESSED_SCALE);
    }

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
        let (radii, left, right) =
            ButtonPin::ClearRound.corners(ButtonSize::M, &theme, Direction::Ltr);
        assert!(left);
        assert!(!right);
        assert_eq!(radii.top_left, px(0.0));
        assert_eq!(radii.top_right, theme.radius.m);
        let (radii, _, _) = ButtonPin::CircleCircle.corners(ButtonSize::M, &theme, Direction::Ltr);
        assert_eq!(radii.top_left, px(100.0));
    }

    #[test]
    fn right_to_left_mirrors_corner_radii_and_border_edges() {
        let theme = Theme::light();
        for pin in ButtonPin::ALL {
            let (ltr, left, right) = pin.corners(ButtonSize::M, &theme, Direction::Ltr);
            let (rtl, mirrored_left, mirrored_right) =
                pin.corners(ButtonSize::M, &theme, Direction::Rtl);
            assert_eq!(
                rtl,
                CornerRadii {
                    top_left: ltr.top_right,
                    top_right: ltr.top_left,
                    bottom_right: ltr.bottom_left,
                    bottom_left: ltr.bottom_right,
                }
            );
            assert_eq!((mirrored_left, mirrored_right), (right, left));
        }
    }
}
