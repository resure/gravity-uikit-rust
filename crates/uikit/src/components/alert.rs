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
//! * `title`, `message` and action texts are plain [`SharedString`]s (the web component accepts
//!   arbitrary React nodes); pass a custom [`Alert::actions_element`] for rich action content.
//! * `align: baseline` is approximated: GPUI/Taffy does not compute text baselines, so the
//!   content block is offset from the padding edge to sit where the browser's baseline alignment
//!   puts it (3/4/5 px for `s`/`m`/`l` when a close button is present).
//! * `icon` accepts a custom element or [`Alert::no_icon`]; the icon size the web component
//!   derives from the alert size (16/18/22 px) applies to the built-in theme icon.
//! * DOM passthroughs (`className`, `style`, `qa`, `role`) have no GPUI equivalent.
//! * `box-shadow`/transitions are not part of the Alert SCSS; hover states exist only on the
//!   action and close buttons (ported `Button`).

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Styled,
    Window, div, prelude::*, px,
};

use crate::components::button::{Button, ButtonSize, ButtonView};
use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, v_flex};
use crate::theme::{ActiveTheme, Theme};
use crate::typography::TextStyled;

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

    /// The content offset reproducing CSS `align-items: baseline` with the icon/close button
    /// (`baseline` alignment is not computed by Taffy, see the module docs).
    fn baseline_lift(self, has_close_button: bool, has_icon: bool) -> Pixels {
        match (self, has_close_button, has_icon) {
            (Self::S, true, _) => px(3.0),
            (Self::M, true, _) => px(4.0),
            (Self::L, true, _) => px(5.0),
            (Self::S | Self::M, false, true) => px(2.5),
            (Self::L, false, true) => px(4.0),
            _ => px(0.0),
        }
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
    /// Content left, actions right (`g-alert__main_layout_horizontal`).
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

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// One action button of an [`Alert`] (Gravity's `AlertAction`/`{text, handler}` item).
#[derive(Clone)]
pub struct AlertAction {
    text: SharedString,
    handler: Option<ClickHandler>,
}

impl AlertAction {
    /// An action labelled `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            handler: None,
        }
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
    title: Option<SharedString>,
    message: Option<SharedString>,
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
        self.title = Some(title.into());
        self
    }

    /// The message under the title (Gravity `message`).
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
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

impl RenderOnce for Alert {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let size = self.size;
        let (pad_y, pad_x) = size.padding();
        let radius = match self.corners {
            AlertCorners::Rounded => size.radius(theme),
            AlertCorners::Square => px(0.0),
        };
        let colors = self.theme.colors(theme);
        let (background, border) = match (self.theme, self.view) {
            (AlertTheme::Clear, _) => (Hsla::transparent_black(), None),
            (_, AlertView::Filled) => (colors.expect("non-clear theme").0, None),
            (_, AlertView::Outlined) => (Hsla::transparent_black(), Some(colors.expect("non-clear theme").1)),
        };
        let has_close = self.on_close.is_some();
        let auto_icon = builtin_icon(self.theme, self.view);
        let has_icon = match self.icon {
            AlertIconContent::Hidden => false,
            AlertIconContent::Custom(_) => true,
            AlertIconContent::Auto => auto_icon.is_some(),
        };

        // `g-alert`: flex row with the card surface.
        let mut root = div()
            .flex()
            .flex_row()
            .w_full()
            .py(pad_y)
            .px(pad_x)
            .rounded(radius)
            .bg(background)
            .text_color(theme.color.text_primary)
            .text_metrics(theme.typography.body_1, theme);
        root = match self.align {
            AlertAlign::Baseline => root.items_start(),
            AlertAlign::Center => root.items_center(),
        };
        if let Some(border) = border {
            root = root.border_1().border_color(border);
        }

        // Built-in or custom icon (`g-alert__icon-wrapper`).
        match self.icon {
            AlertIconContent::Hidden => {}
            AlertIconContent::Custom(icon) => {
                let mut wrapper = div().flex_shrink_0().mr(size.icon_margin()).child(icon);
                if self.align == AlertAlign::Baseline {
                    // `g-alert__icon-wrapper_align_baseline { inset-block-start: -1px }`.
                    wrapper = wrapper.top(px(-1.0));
                }
                root = root.child(wrapper);
            }
            AlertIconContent::Auto => {
                if let Some(icon) = auto_icon {
                    let icon_size = size.icon_size();
                    let icon_color = colors.expect("built-in icons only exist for non-clear").2;
                    let mut wrapper = div()
                        .flex()
                        .items_center()
                        .flex_shrink_0()
                        .mr(size.icon_margin())
                        .child(Icon::new(icon).size(icon_size).color(icon_color));
                    if self.align == AlertAlign::Baseline {
                        wrapper = wrapper.top(px(-1.0));
                    }
                    root = root.child(wrapper);
                }
            }
        }

        // The content + actions block (`g-alert__main`).
        let actions_layout = self.actions_layout.unwrap_or(match self.layout {
            AlertLayout::Vertical => AlertLayout::Horizontal,
            AlertLayout::Horizontal => AlertLayout::Vertical,
        });
        let mut main = match self.layout {
            AlertLayout::Vertical => v_flex(),
            AlertLayout::Horizontal => h_flex()
                .items_start()
                .justify_between(),
        };
        main = main
            .flex_grow()
            .flex_shrink()
            .min_w(px(0.0))
            .gap(size.content_gap());
        if self.align == AlertAlign::Baseline {
            main = main.mt(size.baseline_lift(has_close, has_icon));
        }

        // `g-alert__content`: title + message.
        let has_title = self.title.is_some();
        let title_metrics = size.title_metrics(theme);
        let message_metrics = size.message_metrics(theme);
        let mut content = v_flex().flex_grow().flex_shrink().min_w(px(0.0));
        if let Some(title) = self.title {
            content = content.child(
                div()
                    .text_size(title_metrics.0)
                    .line_height(title_metrics.1)
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.color.text_primary)
                    .child(title),
            );
        }
        if let Some(message) = self.message {
            let mut message_element = div()
                .text_size(message_metrics.0)
                .line_height(message_metrics.1)
                .text_color(theme.color.text_primary)
                .child(message);
            if has_title {
                message_element = message_element.mt(size.message_indent());
            }
            content = content.child(message_element);
        }
        main = main.child(content);

        // `g-alert__actions`.
        match self.actions {
            Some(AlertActionsContent::Buttons(actions)) => {
                let mut actions_row = match actions_layout {
                    AlertLayout::Horizontal => h_flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(12.0)),
                    AlertLayout::Vertical => v_flex()
                        .items_start()
                        .justify_center()
                        .gap(px(12.0)),
                };
                let view = match self.view {
                    AlertView::Filled => ButtonView::ContrastLight,
                    AlertView::Outlined => ButtonView::Normal,
                };
                for (index, action) in actions.into_iter().enumerate() {
                    let mut button = Button::new(format!("{}-action-{index}", self.id))
                        .label(action.text)
                        .view(view)
                        .size(size.action_button_size());
                    if let Some(handler) = action.handler {
                        button = button.on_click(move |event, window, cx| handler(event, window, cx));
                    }
                    actions_row = actions_row.child(button);
                }
                main = main.child(actions_row);
            }
            Some(AlertActionsContent::Custom(element)) => {
                main = main.child(element);
            }
            None => {}
        }
        root = root.child(main);

        // `g-alert__close-btn`.
        if let Some(handler) = self.on_close {
            let close = Button::icon(
                format!("{}-close", self.id),
                Icon::new(IconName::Xmark)
                    .size(px(18.0))
                    .color(theme.color.text_secondary),
            )
            .view(ButtonView::Flat)
            .size(size.close_button_size())
            .on_click(move |event, window, cx| handler(event, window, cx));
            root = root.child(div().flex_shrink_0().ml(size.close_margin()).child(close));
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
        assert_eq!(
            builtin_icon(AlertTheme::Normal, AlertView::Filled),
            None
        );
        assert_eq!(
            builtin_icon(AlertTheme::Clear, AlertView::Outlined),
            None
        );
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
