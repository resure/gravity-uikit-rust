//! Gravity [`Alert`] — a block-level message with an icon, title, text, actions and a close
//! button.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `Alert/` (`Alert.tsx`, `Alert.scss`, `AlertIcon.tsx`,
//! `AlertActions.tsx`, `AlertAction.tsx`) plus the `Card` styles it is built on
//! (`Card/Card.scss`): themes `normal`/`info`/`success`/`warning`/`danger`/`utility`/`clear`,
//! views `filled`/`outlined`, sizes `s`/`m`/`l`, vertical/horizontal layout, rounded/square
//! corners, baseline/center alignment, optional custom icon, auto icons per theme, action
//! buttons and an optional close button.
//!
//! Sizes (`g-alert_size_*`): `s` = 11px/12px padding, 6px radius, `subheader-1` title;
//! `m` = 16px/20px padding, 8px radius, `subheader-2` title; `l` = 24px padding, 12px radius,
//! `subheader-3` title and `body-2` message.
//!
//! # Deviations from the web component
//!
//! * Baseline alignment uses font metrics and the built-in control heights. Custom nodes
//!   follow the baseline of their slot.
//! * `icon` accepts a custom element or [`Alert::no_icon`]; the icon size the web component
//!   derives from the alert size (16/18/22 px) applies to the built-in theme icon.
//! * DOM passthroughs (`className`, `style`, `qa`, `role`) have no GPUI equivalent.
//! * `box-shadow`/transitions are not part of the Alert SCSS; hover states exist only on the
//!   action and close buttons (ported `Button`).

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Div, FontWeight, Hsla, IntoElement, Pixels, RenderOnce,
    SharedString, Styled, TextAlign, Window, div, font, prelude::*, px,
};

use crate::components::button::{Button, ButtonSize, ButtonView, ButtonWidth};
use crate::icons::{Icon, IconName};
use crate::selectable_text::selectable_plain_text;
use crate::styling::{h_flex, v_flex};
use crate::theme::{ActiveTheme, Theme, direction};
use crate::typography::{TextStyled, TextVariant};

/// The semantic theme of an [`Alert`], mirroring Gravity's `theme` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertTheme {
    /// Neutral grey (`base-generic` on `line-generic`). The default.
    #[default]
    Normal,
    /// Informational blue (`base-info-light` on `line-info`).
    Info,
    /// Positive green (`base-positive-light` on `line-positive`).
    Success,
    /// Warning yellow (`base-warning-light` on `line-warning`).
    Warning,
    /// Danger red (`base-danger-light` on `line-danger`).
    Danger,
    /// Utility purple (`base-utility-light` on `line-utility`).
    Utility,
    /// No background and no border.
    Clear,
}

impl AlertTheme {
    /// All themes, in the order Gravity's tests document them.
    pub const ALL: [Self; 7] = [
        Self::Normal,
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Utility,
        Self::Clear,
    ];

    /// The Gravity CSS modifier name, e.g. `"info"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Utility => "utility",
            Self::Clear => "clear",
        }
    }

    /// For non-`clear` themes: `(filled background, outlined border, icon colour)`.
    fn colors(self, theme: &Theme) -> Option<(Hsla, Hsla, Hsla)> {
        let color = &theme.color;
        let colors = match self {
            Self::Normal => (
                color.base_generic.into(),
                color.line_generic.into(),
                color.text_primary.into(),
            ),
            Self::Info => (
                color.base_info_light.into(),
                color.line_info.into(),
                color.text_info.into(),
            ),
            Self::Success => (
                color.base_positive_light.into(),
                color.line_positive.into(),
                color.text_positive.into(),
            ),
            Self::Warning => (
                color.base_warning_light.into(),
                color.line_warning.into(),
                color.text_warning.into(),
            ),
            Self::Danger => (
                color.base_danger_light.into(),
                color.line_danger.into(),
                color.text_danger.into(),
            ),
            Self::Utility => (
                color.base_utility_light.into(),
                color.line_utility.into(),
                color.text_utility.into(),
            ),
            Self::Clear => return None,
        };
        Some(colors)
    }
}

/// The surface style of an [`Alert`], mirroring Gravity's `view` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertView {
    /// Tinted background, no border. The default.
    #[default]
    Filled,
    /// Transparent background with a 1px themed border.
    Outlined,
}

impl AlertView {
    /// All views.
    pub const ALL: [Self; 2] = [Self::Filled, Self::Outlined];

    /// The Gravity CSS modifier name, e.g. `"outlined"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Filled => "filled",
            Self::Outlined => "outlined",
        }
    }
}

/// The size of an [`Alert`], mirroring Gravity's `size` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertSize {
    /// Compact (`g-alert_size_s`).
    S,
    /// Medium (`g-alert_size_m`). The default.
    #[default]
    M,
    /// Large (`g-alert_size_l`).
    L,
}

impl AlertSize {
    /// All sizes, smallest first.
    pub const ALL: [Self; 3] = [Self::S, Self::M, Self::L];

    /// The Gravity CSS modifier name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
        }
    }

    /// The padding (`--_--padding`): s 11/12, m 16/20, l 24/24.
    fn padding(self) -> (Pixels, Pixels) {
        match self {
            Self::S => (px(11.0), px(12.0)),
            Self::M => (px(16.0), px(20.0)),
            Self::L => (px(24.0), px(24.0)),
        }
    }

    /// The card border radius (`--g-alert-border-radius` / `--_--border-radius`).
    ///
    /// `s`/`m` use `border-radius-m`/`l`; `l` is `12px`, hardcoded in Gravity's `Alert.scss`.
    fn radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::S => theme.radius.m,
            Self::M => theme.radius.l,
            Self::L => px(12.0),
        }
    }

    /// The built-in theme icon size (`alertSizeToIconSize`).
    fn icon_size(self) -> Pixels {
        match self {
            Self::S => px(16.0),
            Self::M => px(18.0),
            Self::L => px(22.0),
        }
    }

    /// The icon-to-content margin (`--_--icon-margin-inline-end`).
    fn icon_margin(self) -> Pixels {
        match self {
            Self::S => px(8.0),
            Self::M => px(12.0),
            Self::L => px(16.0),
        }
    }

    /// The gap between the content block and the actions (`--_--content-gap`).
    fn content_gap(self) -> Pixels {
        match self {
            Self::S => px(8.0),
            Self::M | Self::L => px(20.0),
        }
    }

    /// The close button's leading margin (`--_--close-btn-margin`).
    fn close_margin(self) -> Pixels {
        match self {
            Self::S => px(20.0),
            Self::M => px(12.0),
            Self::L => px(6.0),
        }
    }

    /// The margin above the message when a title is present
    /// (`--_--alert-message-title-indent`).
    fn message_indent(self) -> Pixels {
        match self {
            Self::S => px(0.0),
            Self::M => px(4.0),
            Self::L => px(8.0),
        }
    }

    /// The title font size/line height (`--_--title-font-size`/`--_--title-line-height`).
    fn title_metrics(self, theme: &Theme) -> (Pixels, Pixels) {
        let metrics = match self {
            Self::S => theme.typography.subheader_1,
            Self::M => theme.typography.subheader_2,
            Self::L => theme.typography.subheader_3,
        };
        (metrics.font_size, metrics.line_height)
    }

    /// The message font size/line height (`--_--message-font-size`/`--_--message-line-height`).
    fn message_metrics(self, theme: &Theme) -> (Pixels, Pixels) {
        let metrics = match self {
            Self::S | Self::M => theme.typography.body_1,
            Self::L => theme.typography.body_2,
        };
        (metrics.font_size, metrics.line_height)
    }

    /// The Gravity button size for action buttons (`alertSizeToButtonSize`).
    fn action_button_size(self) -> ButtonSize {
        match self {
            Self::S | Self::M => ButtonSize::M,
            Self::L => ButtonSize::L,
        }
    }

    /// The Gravity button size for the close button (Gravity reuses the alert size).
    fn close_button_size(self) -> ButtonSize {
        match self {
            Self::S => ButtonSize::S,
            Self::M => ButtonSize::M,
            Self::L => ButtonSize::L,
        }
    }
}

/// Where the action buttons sit, mirroring Gravity's `layout`/`actionsLayout` props.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertLayout {
    /// Content above, actions below (`g-alert__main_layout_vertical`). The default.
    #[default]
    Vertical,
    /// Content at the inline start, actions at the inline end (`g-alert__main_layout_horizontal`).
    Horizontal,
}

impl AlertLayout {
    /// The Gravity CSS modifier name, e.g. `"horizontal"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
        }
    }
}

/// The corner treatment of an [`Alert`], mirroring Gravity's `corners` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertCorners {
    /// Rounded per size. The default.
    #[default]
    Rounded,
    /// Square corners (`g-alert_corners_square`).
    Square,
}

/// How the icon, content and close button line up vertically, mirroring Gravity's `align` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertAlign {
    /// Align to the first text baseline. The default.
    #[default]
    Baseline,
    /// Centre everything vertically (`g-alert_align_center`).
    Center,
}

/// Overrides for Gravity's alert text style variables.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AlertTextStyle {
    /// The text foreground color.
    pub color: Option<Hsla>,
    /// The font size.
    pub font_size: Option<Pixels>,
    /// The line height.
    pub line_height: Option<Pixels>,
    /// The font weight.
    pub weight: Option<FontWeight>,
}

/// Overrides for Gravity's alert spacing, border radius, and text variables.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AlertStyle {
    /// The vertical and horizontal padding.
    pub padding: Option<(Pixels, Pixels)>,
    /// The corner radius when the alert uses rounded corners.
    pub border_radius: Option<Pixels>,
    /// The horizontal space after the icon.
    pub icon_gap: Option<Pixels>,
    /// The space between the content and the actions.
    pub actions_margin: Option<Pixels>,
    /// The space between individual action buttons.
    pub actions_gap: Option<Pixels>,
    /// The horizontal space before the close button.
    pub close_margin: Option<Pixels>,
    /// The vertical space between a title and its message.
    pub message_indent: Option<Pixels>,
    /// Title typography.
    pub title: AlertTextStyle,
    /// Message typography.
    pub message: AlertTextStyle,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// One action button of an [`Alert`] (Gravity's `AlertAction`/`{text, handler}` item).
#[derive(Clone)]
pub struct AlertAction {
    text: SharedString,
    view: Option<ButtonView>,
    width: ButtonWidth,
    disabled: bool,
    handler: Option<ClickHandler>,
}

impl AlertAction {
    /// An action labelled `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            view: None,
            width: ButtonWidth::Auto,
            disabled: false,
            handler: None,
        }
    }

    /// Overrides the default button view inherited from the alert.
    pub fn view(mut self, view: ButtonView) -> Self {
        self.view = Some(view);
        self
    }

    /// Sets the action button's width mode.
    pub fn width(mut self, width: ButtonWidth) -> Self {
        self.width = width;
        self
    }

    /// Disables the action button.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The click handler; keyboard activation is handled by the ported [`Button`].
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handler = Some(Rc::new(handler));
        self
    }
}

/// What is rendered instead of the built-in theme icon.
enum AlertIconContent {
    /// Gravity's per-theme filled/outlined icon.
    Auto,
    /// A caller-provided element.
    Custom(AnyElement),
    /// No icon.
    Hidden,
}

/// What is rendered as the alert's actions.
enum AlertActionsContent {
    /// Gravity's action buttons (`AlertActions` with `AlertAction` items).
    Buttons(Vec<AlertAction>),
    /// A caller-provided element in place of the actions block.
    Custom(AnyElement),
}

/// A block-level status message.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Alert, AlertTheme, AlertView};
/// # fn build() -> impl gpui::IntoElement {
/// Alert::new("draft-warning")
///     .theme(AlertTheme::Warning)
///     .view(AlertView::Outlined)
///     .title("Draft is not published")
///     .message("Only you can see this version.")
///     .on_close(|_, _, _| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct Alert {
    id: SharedString,
    theme: AlertTheme,
    view: AlertView,
    size: AlertSize,
    layout: AlertLayout,
    actions_layout: Option<AlertLayout>,
    corners: AlertCorners,
    align: AlertAlign,
    title: Option<AnyElement>,
    message: Option<AnyElement>,
    style: AlertStyle,
    icon: AlertIconContent,
    actions: Option<AlertActionsContent>,
    on_close: Option<ClickHandler>,
}

impl Alert {
    /// An alert with a stable `id` (used for its focus/action element ids).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            theme: AlertTheme::Normal,
            view: AlertView::Filled,
            size: AlertSize::M,
            layout: AlertLayout::Vertical,
            actions_layout: None,
            corners: AlertCorners::Rounded,
            align: AlertAlign::Baseline,
            title: None,
            message: None,
            style: AlertStyle::default(),
            icon: AlertIconContent::Auto,
            actions: None,
            on_close: None,
        }
    }

    /// The semantic theme (Gravity `theme`, default `normal`).
    pub fn theme(mut self, theme: AlertTheme) -> Self {
        self.theme = theme;
        self
    }

    /// The surface style (Gravity `view`, default `filled`).
    pub fn view(mut self, view: AlertView) -> Self {
        self.view = view;
        self
    }

    /// The size (Gravity `size`, default `m`).
    pub fn size(mut self, size: AlertSize) -> Self {
        self.size = size;
        self
    }

    /// The content/actions layout (Gravity `layout`, default `vertical`).
    pub fn layout(mut self, layout: AlertLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Overrides where the actions sit (Gravity `actionsLayout`; by default horizontal actions
    /// for a vertical layout and vertical actions for a horizontal layout).
    pub fn actions_layout(mut self, layout: AlertLayout) -> Self {
        self.actions_layout = Some(layout);
        self
    }

    /// The corners (Gravity `corners`, default `rounded`).
    pub fn corners(mut self, corners: AlertCorners) -> Self {
        self.corners = corners;
        self
    }

    /// The vertical alignment (Gravity `align`, default `baseline`).
    pub fn align(mut self, align: AlertAlign) -> Self {
        self.align = align;
        self
    }

    /// The bold title line (Gravity `title`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        let title = title.into();
        self.title = (!title.is_empty()).then(|| {
            selectable_plain_text(SharedString::from(format!("{}-title", self.id)), title)
                .into_any_element()
        });
        self
    }

    /// The title slot as a custom element.
    pub fn title_element(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// The message under the title (Gravity `message`).
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        let message = message.into();
        self.message = (!message.is_empty()).then(|| {
            selectable_plain_text(SharedString::from(format!("{}-message", self.id)), message)
                .into_any_element()
        });
        self
    }

    /// The message slot as a custom element.
    pub fn message_element(mut self, message: impl IntoElement) -> Self {
        self.message = Some(message.into_any_element());
        self
    }

    /// Overrides Gravity's alert spacing and typography.
    pub fn style(mut self, style: AlertStyle) -> Self {
        self.style = style;
        self
    }

    /// Replaces the built-in theme icon with a custom element (Gravity `icon`).
    pub fn icon(mut self, icon: impl IntoElement + 'static) -> Self {
        self.icon = AlertIconContent::Custom(icon.into_any_element());
        self
    }

    /// Hides the built-in theme icon (Gravity `icon={null}`).
    pub fn no_icon(mut self) -> Self {
        self.icon = AlertIconContent::Hidden;
        self
    }

    /// Adds Gravity's action buttons below (or beside) the content.
    pub fn actions(mut self, actions: impl IntoIterator<Item = AlertAction>) -> Self {
        self.actions = Some(AlertActionsContent::Buttons(actions.into_iter().collect()));
        self
    }

    /// Replaces the actions block with a custom element (Gravity's custom `actions` node).
    pub fn actions_element(mut self, element: impl IntoElement + 'static) -> Self {
        self.actions = Some(AlertActionsContent::Custom(element.into_any_element()));
        self
    }

    /// Adds the close button (Gravity `onClose`).
    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

struct ResolvedAlertText {
    font_size: Pixels,
    line_height: Pixels,
    weight: FontWeight,
    color: Hsla,
}

impl ResolvedAlertText {
    fn new(
        style: AlertTextStyle,
        metrics: (Pixels, Pixels),
        weight: FontWeight,
        theme: &Theme,
    ) -> Self {
        Self {
            font_size: style.font_size.unwrap_or(metrics.0),
            line_height: style.line_height.unwrap_or(metrics.1),
            weight: style.weight.unwrap_or(weight),
            color: style
                .color
                .unwrap_or_else(|| theme.color.text_primary.into()),
        }
    }

    fn baseline(&self, window: &Window, theme: &Theme) -> Pixels {
        let system = window.text_system();
        let mut typeface = font(theme.body_font());
        typeface.weight = self.weight;
        let id = system.resolve_font(&typeface);
        let ascent = system.ascent(id, self.font_size);
        let descent = px(f32::from(system.descent(id, self.font_size)).abs());
        let offset = (self.line_height + ascent - descent) / 2.0;
        px(f32::from(offset).round())
    }

    fn render(&self, node: AnyElement) -> Div {
        div()
            .text_size(self.font_size)
            .line_height(self.line_height)
            .font_weight(self.weight)
            .text_color(self.color)
            .child(node)
    }
}

#[derive(Default)]
struct AlertAlignment {
    main: Pixels,
    content: Pixels,
    actions: Pixels,
    icon: Pixels,
    close: Pixels,
}

impl AlertAlignment {
    fn baseline(
        text: Pixels,
        actions: Option<Pixels>,
        icon: Option<Pixels>,
        close: Option<Pixels>,
    ) -> Self {
        let main = text.max(actions.unwrap_or_default());
        let line = main
            .max(icon.unwrap_or_default())
            .max(close.unwrap_or_default());
        Self {
            main: line - main,
            content: main - text,
            actions: actions.map_or(Pixels::ZERO, |actions| main - actions),
            icon: icon.map_or(Pixels::ZERO, |icon| line - icon - px(1.0)),
            close: close.map_or(Pixels::ZERO, |close| line - close),
        }
    }
}

impl RenderOnce for Alert {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let rtl = direction(cx).is_rtl();
        let size = self.size;
        let style = self.style;
        let (pad_y, pad_x) = style.padding.unwrap_or_else(|| size.padding());
        let radius = match self.corners {
            AlertCorners::Rounded => style.border_radius.unwrap_or_else(|| size.radius(theme)),
            AlertCorners::Square => Pixels::ZERO,
        };
        let colors = self.theme.colors(theme);
        let (background, border) = match (colors, self.view) {
            (None, _) => (Hsla::transparent_black(), None),
            (Some((fill, _, _)), AlertView::Filled) => (fill, None),
            (Some((_, border, _)), AlertView::Outlined) => {
                (Hsla::transparent_black(), Some(border))
            }
        };
        let icon = match self.icon {
            AlertIconContent::Hidden => None,
            AlertIconContent::Custom(icon) => Some(icon),
            AlertIconContent::Auto => {
                builtin_icon(self.theme, self.view)
                    .zip(colors)
                    .map(|(icon, (_, _, color))| {
                        Icon::new(icon)
                            .size(size.icon_size())
                            .color(color)
                            .into_any_element()
                    })
            }
        };
        let has_title = self.title.is_some();
        let horizontal = self.layout == AlertLayout::Horizontal;
        let title = ResolvedAlertText::new(
            style.title,
            size.title_metrics(theme),
            FontWeight::SEMIBOLD,
            theme,
        );
        let message = ResolvedAlertText::new(
            style.message,
            size.message_metrics(theme),
            FontWeight::NORMAL,
            theme,
        );
        let center = self.align == AlertAlign::Center;
        let alignment = if center {
            AlertAlignment::default()
        } else {
            let text = if has_title { &title } else { &message };
            let icon = icon.as_ref().map(|_| {
                let body = theme.typography.body_1;
                ResolvedAlertText::new(
                    AlertTextStyle::default(),
                    (body.font_size, body.line_height),
                    FontWeight::NORMAL,
                    theme,
                )
                .baseline(window, theme)
            });
            AlertAlignment::baseline(
                text.baseline(window, theme),
                (horizontal && self.actions.is_some())
                    .then(|| size.action_button_size().height() / 2.0 + px(5.0)),
                icon,
                self.on_close
                    .as_ref()
                    .map(|_| size.close_button_size().height() / 2.0 + px(5.0)),
            )
        };
        let mut root = h_flex()
            .w_full()
            .py(pad_y)
            .px(pad_x)
            .rounded(radius)
            .bg(background)
            .text_color(theme.color.text_primary)
            .text_variant(TextVariant::Body1, theme)
            .when(rtl, |root| root.flex_row_reverse())
            .when(center, |root| root.items_center())
            .when(!center, |root| root.items_start())
            .when_some(border, |root, color| root.border_1().border_color(color));

        if let Some(icon) = icon {
            let gap = style.icon_gap.unwrap_or_else(|| size.icon_margin());
            root = root.child(
                div()
                    .flex_shrink_0()
                    .when_else(rtl, |icon| icon.ml(gap), |icon| icon.mr(gap))
                    .mt(alignment.icon)
                    .child(icon),
            );
        }

        let content = v_flex()
            .debug_selector(|| format!("alert-content-{}", self.id))
            .when(horizontal && self.actions.is_some(), |content| {
                content.flex_basis(message.font_size * 12.)
            })
            .flex_grow_1()
            .flex_shrink(1.0)
            .min_w_0()
            .mt(alignment.content)
            .when(rtl, |content| content.text_align(TextAlign::Right))
            .when_some(self.title, |content, node| {
                content.child(title.render(node))
            })
            .when_some(self.message, |content, node| {
                content.child(message.render(node).when(has_title, |message| {
                    message.mt(style
                        .message_indent
                        .unwrap_or_else(|| size.message_indent()))
                }))
            });

        let actions_layout = self.actions_layout.unwrap_or(if horizontal {
            AlertLayout::Vertical
        } else {
            AlertLayout::Horizontal
        });
        let mut main = if horizontal {
            h_flex()
                .flex_wrap()
                .when(rtl, |main| main.flex_row_reverse())
                .justify_between()
                .when(center, |main| main.items_center())
                .when(!center, |main| main.items_start())
        } else {
            v_flex()
        };
        main = main
            .flex_grow_1()
            .flex_shrink(1.0)
            .min_w_0()
            .mt(alignment.main)
            .gap(style.actions_margin.unwrap_or_else(|| size.content_gap()))
            .child(content);

        match self.actions {
            Some(AlertActionsContent::Buttons(actions)) => {
                let row = match actions_layout {
                    AlertLayout::Horizontal => h_flex()
                        .when(rtl, |row| row.flex_row_reverse())
                        .flex_wrap()
                        .items_center(),
                    AlertLayout::Vertical => v_flex()
                        .when_else(rtl, |row| row.items_end(), |row| row.items_start())
                        .justify_center(),
                };
                let view = match self.view {
                    AlertView::Filled => ButtonView::ContrastLight,
                    AlertView::Outlined => ButtonView::Normal,
                };
                main = main.child(
                    row.min_w_0()
                        .max_w_full()
                        .mt(alignment.actions)
                        .gap(style.actions_gap.unwrap_or(px(12.0)))
                        .children(actions.into_iter().enumerate().map(|(index, action)| {
                            Button::new(format!("{}-action-{index}", self.id))
                                .label(action.text)
                                .view(action.view.unwrap_or(view))
                                .width(action.width)
                                .max_width_full()
                                .size(size.action_button_size())
                                .disabled(action.disabled)
                                .when_some(action.handler, |button, handler| {
                                    button.on_click(move |event, window, cx| {
                                        handler(event, window, cx)
                                    })
                                })
                        })),
                );
            }
            Some(AlertActionsContent::Custom(element)) => {
                main = main.child(
                    div()
                        .min_w_0()
                        .max_w_full()
                        .mt(alignment.actions)
                        .when(rtl && !horizontal, |actions| {
                            // A reversed cross axis keeps auto-width actions stretched.
                            actions.flex().flex_col().flex_wrap_reverse()
                        })
                        .child(element),
                );
            }
            None => {}
        }
        root = root.child(main);

        if let Some(handler) = self.on_close {
            let gap = style.close_margin.unwrap_or_else(|| size.close_margin());
            let close = Button::icon(
                format!("{}-close", self.id),
                Icon::new(IconName::Xmark)
                    .size(px(18.0))
                    .color(theme.color.text_secondary),
            )
            .accessibility_label("Close")
            .view(ButtonView::Flat)
            .size(size.close_button_size())
            .on_click(move |event, window, cx| handler(event, window, cx));
            root = root.child(
                div()
                    .flex_shrink_0()
                    .when_else(rtl, |close| close.mr(gap), |close| close.ml(gap))
                    .mt(alignment.close)
                    .child(close),
            );
        }

        root
    }
}

/// Gravity's `typeToIcon` table: the filled/outlined icon of a themed alert.
fn builtin_icon(theme: AlertTheme, view: AlertView) -> Option<IconName> {
    let filled = matches!(view, AlertView::Filled);
    let icon = match theme {
        AlertTheme::Normal | AlertTheme::Clear => return None,
        AlertTheme::Info => {
            if filled {
                IconName::CircleInfoFill
            } else {
                IconName::CircleInfo
            }
        }
        AlertTheme::Success => {
            if filled {
                IconName::CircleCheckFill
            } else {
                IconName::CircleCheck
            }
        }
        AlertTheme::Warning => {
            if filled {
                IconName::TriangleExclamationFill
            } else {
                IconName::TriangleExclamation
            }
        }
        AlertTheme::Danger => {
            if filled {
                IconName::CircleXmarkFill
            } else {
                IconName::CircleXmark
            }
        }
        AlertTheme::Utility => {
            if filled {
                IconName::ThunderboltFill
            } else {
                IconName::Thunderbolt
            }
        }
    };
    Some(icon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn horizontal_actions_wrap_before_the_message_is_squeezed(cx: &mut gpui::TestAppContext) {
        struct Page(bool);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                Alert::new("notice")
                    .layout(AlertLayout::Horizontal)
                    .title("Where will you go, hero?")
                    .message("Choose wisely: the end of the fairy tale depends on your decision")
                    .actions([
                        AlertAction::new("First action"),
                        AlertAction::new("Second action"),
                    ])
                    .on_close(cx.listener(|page, _, _, _| page.0 = true))
            }
        }
        cx.update(crate::init);
        let (page, cx) = cx.add_window_view(|_, _| Page(false));
        cx.simulate_accessibility_activation();
        for width in [620., 264., 620., 216.] {
            cx.simulate_resize(gpui::size(px(width), px(500.)));
            cx.run_until_parked();
            let content = cx.debug_bounds("alert-content-notice").unwrap();
            let action = cx.debug_bounds("button-notice-action-0").unwrap();
            let close = cx.debug_bounds("button-notice-close").unwrap();
            assert!(close.right() <= px(width));
            assert!(action.right() <= close.left());
            if width < 300. {
                assert!(action.top() >= content.bottom(), "{action:?} {content:?}");
                assert!(content.size.width >= px(width - 100.));
            } else {
                assert!(action.left() >= content.right());
            }
        }
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert!(tree.contains(r#""label": "Close""#), "{tree}");
        let close = cx.debug_bounds("button-notice-close").unwrap();
        cx.simulate_click(close.center(), Default::default());
        cx.run_until_parked();
        cx.update(|_, cx| assert!(page.read(cx).0));
    }

    #[test]
    fn baseline_aligns_the_title_to_the_first_action_and_close_button() {
        let align =
            AlertAlignment::baseline(px(15.0), Some(px(19.0)), Some(px(14.0)), Some(px(19.0)));
        assert_eq!(align.main, Pixels::ZERO);
        assert_eq!(align.content, px(4.0));
        assert_eq!(align.actions, Pixels::ZERO);
        assert_eq!(align.icon, px(4.0));
        assert_eq!(align.close, Pixels::ZERO);
    }
    use crate::theme::Theme;

    #[test]
    fn sizes_match_gravity() {
        assert_eq!(AlertSize::S.padding(), (px(11.0), px(12.0)));
        assert_eq!(AlertSize::M.padding(), (px(16.0), px(20.0)));
        assert_eq!(AlertSize::L.padding(), (px(24.0), px(24.0)));
        assert_eq!(AlertSize::S.icon_size(), px(16.0));
        assert_eq!(AlertSize::M.icon_size(), px(18.0));
        assert_eq!(AlertSize::L.icon_size(), px(22.0));
        assert_eq!(AlertSize::S.icon_margin(), px(8.0));
        assert_eq!(AlertSize::M.icon_margin(), px(12.0));
        assert_eq!(AlertSize::L.icon_margin(), px(16.0));
        assert_eq!(AlertSize::S.message_indent(), px(0.0));
        assert_eq!(AlertSize::M.message_indent(), px(4.0));
        assert_eq!(AlertSize::L.message_indent(), px(8.0));
        assert_eq!(AlertSize::S.close_margin(), px(20.0));
        assert_eq!(AlertSize::M.close_margin(), px(12.0));
        assert_eq!(AlertSize::L.close_margin(), px(6.0));
        assert_eq!(AlertSize::M.action_button_size(), ButtonSize::M);
        assert_eq!(AlertSize::L.action_button_size(), ButtonSize::L);
        assert_eq!(AlertSize::default(), AlertSize::M);
        assert_eq!(AlertSize::ALL.len(), 3);
    }

    #[test]
    fn theme_names_and_icons_match_gravity() {
        let theme = Theme::light();
        for alert_theme in AlertTheme::ALL {
            assert!(!alert_theme.name().is_empty());
            let _ = alert_theme.colors(&theme);
            for view in AlertView::ALL {
                let _ = builtin_icon(alert_theme, view);
                assert!(!view.name().is_empty());
            }
        }
        assert_eq!(builtin_icon(AlertTheme::Normal, AlertView::Filled), None);
        assert_eq!(builtin_icon(AlertTheme::Clear, AlertView::Outlined), None);
        assert_eq!(
            builtin_icon(AlertTheme::Danger, AlertView::Filled),
            Some(IconName::CircleXmarkFill)
        );
        assert_eq!(
            builtin_icon(AlertTheme::Danger, AlertView::Outlined),
            Some(IconName::CircleXmark)
        );
        assert_eq!(AlertTheme::default(), AlertTheme::Normal);
        assert_eq!(AlertTheme::ALL.len(), 7);
    }

    #[test]
    fn layout_names_match_gravity() {
        assert_eq!(AlertLayout::Vertical.name(), "vertical");
        assert_eq!(AlertLayout::Horizontal.name(), "horizontal");
        assert_eq!(AlertView::Filled.name(), "filled");
        assert_eq!(AlertView::Outlined.name(), "outlined");
    }
}
