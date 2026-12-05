//! Gravity [`Label`] — the tag/badge component of the design system (not a form label).
//!
//! Ported from `@gravity-ui/uikit`'s `Label` (`Label.tsx` + `Label.scss`, v8.3.0): four sizes
//! (`2xs`/`xs`/`s`/`m`), eight themes (`normal`, `info`, `success`, `warning`, `danger`,
//! `utility`, `unknown`, `clear`), four types (`default`, `copy`, `close`, `info`), the optional
//! start icon, the optional `value` suffix (`Key : value`), the interactive/disabled/loading
//! states and the copy/close action add-ons. CSS class block: `.g-label`.
//!
//! Geometry is taken 1:1 from the SCSS: the root is `inline-flex`, exactly as tall as the size,
//! with absolutely positioned square add-ons at the start (2px inset) and end of the label and a
//! text area whose inline margins account for the add-ons.
//!
//! Deviations from the web component:
//! * Gravity has no `id` prop; the builder requires one because GPUI tracks keyboard focus by
//!   element id (the main button and the close/copy add-ons are focusable).
//! * The `copy` type writes the text to the system clipboard on click, but the animated
//!   pending → success/error icon swap (which needs a 1s timer) is not reproduced: the icon stays
//!   the clipboard glyph and [`Label::on_copy`] reports the result immediately.
//! * A hovered label with a copy add-on does not suppress the root hover highlight (`:has()`
//!   selector in the SCSS); GPUI cannot detect that a child is hovered from the parent.
//! * The loading state reproduces Gravity's masked gradient sweep (`.g-label__animation-container`)
//!   with an animated canvas gradient; it is only visible on the `clear` theme, exactly like the
//!   original (where the gradient colour equals the background colour on all other themes).
//! * `title` (the browser tooltip attribute) is not exposed: GPUI tooltips are separate views and
//!   the port uses the dedicated tooltip/popover components for that.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Label, LabelSize, LabelTheme};
//! # fn build() -> impl gpui::IntoElement {
//! Label::new("env")
//!     .content("production")
//!     .size(LabelSize::S)
//!     .theme(LabelTheme::Info)
//! # }
//! ```

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, ClickEvent, ElementId, FocusHandle, Hsla,
    InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, canvas, div, linear_color_stop, linear_gradient,
    point, px, quad, size,
};

use crate::icons::{Icon, IconName};
use crate::styling::keyed_focus_handle;
use crate::theme::{ActiveTheme, Theme, control_heights};
use crate::typography::TextStyled;

/// The colour scheme of a label, mirroring Gravity's `theme` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LabelTheme {
    /// Grey (`normal`). The default.
    #[default]
    Normal,
    /// Blue info tint.
    Info,
    /// Green success tint.
    Success,
    /// Yellow warning tint.
    Warning,
    /// Red danger tint.
    Danger,
    /// Purple utility tint.
    Utility,
    /// Neutral tint with complementary text.
    Unknown,
    /// Transparent with a 1px generic border.
    Clear,
}

impl LabelTheme {
    /// All themes in Gravity's showcase order.
    pub const ALL: [LabelTheme; 8] = [
        Self::Normal,
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Utility,
        Self::Unknown,
        Self::Clear,
    ];

    /// The Gravity CSS name, e.g. `"info"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Utility => "utility",
            Self::Unknown => "unknown",
            Self::Clear => "clear",
        }
    }

    /// The color tokens of the theme: `(background, hover background, text, loading gradient)`.
    fn colors(self, theme: &Theme) -> (Hsla, Hsla, Hsla, Hsla) {
        let c = &theme.color;
        match self {
            Self::Normal => (
                c.base_misc_light.into(),
                c.base_misc_light_hover.into(),
                c.text_misc_heavy.into(),
                c.base_misc_light.into(),
            ),
            Self::Info => (
                c.base_info_light.into(),
                c.base_info_light_hover.into(),
                c.text_info_heavy.into(),
                c.base_info_light.into(),
            ),
            Self::Success => (
                c.base_positive_light.into(),
                c.base_positive_light_hover.into(),
                c.text_positive_heavy.into(),
                c.base_positive_light.into(),
            ),
            Self::Warning => (
                c.base_warning_light.into(),
                c.base_warning_light_hover.into(),
                c.text_warning_heavy.into(),
                c.base_warning_light.into(),
            ),
            Self::Danger => (
                c.base_danger_light.into(),
                c.base_danger_light_hover.into(),
                c.text_danger_heavy.into(),
                c.base_danger_light.into(),
            ),
            Self::Utility => (
                c.base_utility_light.into(),
                c.base_utility_light_hover.into(),
                c.text_utility_heavy.into(),
                c.base_utility_light.into(),
            ),
            Self::Unknown => (
                c.base_neutral_light.into(),
                c.base_neutral_light_hover.into(),
                c.text_complementary.into(),
                c.base_neutral_light.into(),
            ),
            Self::Clear => (
                Hsla::transparent_black(),
                c.base_simple_hover.into(),
                c.text_complementary.into(),
                c.base_neutral_light.into(),
            ),
        }
    }
}

/// The type of a label, mirroring Gravity's `type` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LabelType {
    /// Plain label (default).
    #[default]
    Default,
    /// Label with a copy-to-clipboard add-on at the end.
    Copy,
    /// Label with a close add-on at the end.
    Close,
    /// Label with an info icon at the end.
    Info,
}

impl LabelType {
    /// The Gravity CSS name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Copy => "copy",
            Self::Close => "close",
            Self::Info => "info",
        }
    }
}

/// The size of a label, mirroring Gravity's `size` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LabelSize {
    /// 18px tall (`2xs`).
    X2s,
    /// 20px tall (`xs`). The default.
    #[default]
    Xs,
    /// 24px tall (`s`).
    S,
    /// 28px tall (`m`).
    M,
}

impl LabelSize {
    /// The Gravity CSS name, e.g. `"2xs"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::X2s => "2xs",
            Self::Xs => "xs",
            Self::S => "s",
            Self::M => "m",
        }
    }

    /// The fixed height of the label (`--_--height`).
    pub fn height(self) -> Pixels {
        match self {
            Self::X2s => control_heights::X2S,
            Self::Xs => control_heights::XS,
            Self::S => control_heights::S,
            Self::M => control_heights::M,
        }
    }

    /// The corner radius (`--_--border-radius`).
    pub fn radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::X2s | Self::Xs => theme.radius.xs,
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
        }
    }

    /// The inline margin of the text area (`--_--margin-inline`).
    pub fn margin_inline(self) -> Pixels {
        match self {
            Self::X2s => px(6.0),
            Self::Xs => px(8.0),
            Self::S => px(10.0),
            Self::M => px(12.0),
        }
    }

    /// The start margin of the text area when a start add-on exists (`--_--margin-addon-start`).
    pub fn margin_addon_start(self) -> Pixels {
        match self {
            Self::X2s => px(22.0),
            Self::Xs => px(24.0),
            Self::S => px(28.0),
            Self::M => px(32.0),
        }
    }

    /// The end margin of the text area when an end add-on exists (`--_--margin-addon-end`).
    pub fn margin_addon_end(self) -> Pixels {
        match self {
            Self::X2s => px(20.0),
            Self::Xs => px(22.0),
            Self::S => px(26.0),
            Self::M => px(32.0),
        }
    }

    /// The icon size Gravity assigns inside the label (`iconSizeMap`).
    pub fn icon_size(self) -> Pixels {
        match self {
            Self::X2s | Self::Xs => px(12.0),
            Self::S => px(14.0),
            Self::M => px(16.0),
        }
    }
}

/// An icon shown at the start of the label (Gravity's `icon` prop).
///
/// [`IconName`] and [`Icon`] convert into this automatically; the label sizes a bare [`IconName`]
/// exactly like Gravity does and renders a custom element as-is.
pub enum LabelIcon {
    /// A Gravity icon, auto-sized and tinted by the label.
    Name(IconName),
    /// A custom element, rendered as-is.
    Element(AnyElement),
}

impl LabelIcon {
    fn render(self, size: Pixels, color: Hsla) -> AnyElement {
        match self {
            Self::Name(name) => Icon::new(name).size(size).color(color).into_any_element(),
            Self::Element(element) => element,
        }
    }
}

impl From<IconName> for LabelIcon {
    fn from(name: IconName) -> Self {
        Self::Name(name)
    }
}

impl From<Icon> for LabelIcon {
    fn from(icon: Icon) -> Self {
        Self::Element(icon.into_any_element())
    }
}

impl From<IconName> for Box<LabelIcon> {
    fn from(name: IconName) -> Self {
        Box::new(LabelIcon::from(name))
    }
}

impl From<Icon> for Box<LabelIcon> {
    fn from(icon: Icon) -> Self {
        Box::new(LabelIcon::from(icon))
    }
}

/// The masked gradient sweep of `.g-label__animation-container`.
#[derive(IntoElement)]
struct LabelShimmer {
    id: ElementId,
    color: Hsla,
    radius: Pixels,
    progress: f32,
}

impl LabelShimmer {
    fn animated(self) -> impl IntoElement {
        let id = self.id.clone();
        self.with_animation(
            id,
            Animation::new(Duration::from_millis(2000)).repeat(),
            |this, delta| this.progress(delta),
        )
    }

    fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }
}

impl RenderOnce for LabelShimmer {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let color = self.color;
        let radius = self.radius;
        let progress = self.progress;
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                // The animated layer is a full-width overlay translated from -100% to +100%,
                // masked by a transparency ramp. Only the ramp is visible inside the label, so
                // paint a gradient band spanning the ramped region, left-to-right.
                let width = bounds.size.width;
                let height = bounds.size.height;
                let left = (width * (2.0 * progress - 1.0)).max(px(0.0));
                let right = (width * (2.0 * progress)).min(width);
                if right <= left {
                    return;
                }
                let band = Bounds::new(
                    bounds.origin + point(left, px(0.0)),
                    size(right - left, height),
                );
                let background = linear_gradient(
                    90.0,
                    linear_color_stop(Hsla::transparent_black(), 0.0),
                    linear_color_stop(color, 1.0),
                );
                window.paint_quad(quad(
                    band,
                    radius,
                    background,
                    px(0.0),
                    Hsla::transparent_black(),
                    gpui::BorderStyle::Solid,
                ));
            },
        )
        .absolute()
        .inset_0()
        .overflow_hidden()
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type CopyHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;

/// A Gravity label (tag/badge).
#[derive(IntoElement)]
pub struct Label {
    id: SharedString,
    children: Vec<AnyElement>,
    value: Option<SharedString>,
    icon: Option<LabelIcon>,
    theme: LabelTheme,
    label_type: LabelType,
    size: LabelSize,
    disabled: bool,
    interactive: bool,
    loading: bool,
    copy_text: Option<SharedString>,
    on_click: Option<ClickHandler>,
    on_copy: Option<CopyHandler>,
    on_close_click: Option<ClickHandler>,
}

impl Label {
    /// A label with the given id (used for focus tracking) and no content yet.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            value: None,
            icon: None,
            theme: LabelTheme::Normal,
            label_type: LabelType::Default,
            size: LabelSize::Xs,
            disabled: false,
            interactive: false,
            loading: false,
            copy_text: None,
            on_click: None,
            on_copy: None,
            on_close_click: None,
        }
    }

    /// The label content (Gravity `children`).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.extend(std::iter::once(content.into_any_element()));
        self
    }

    /// A value shown after the content as `Content : value` (Gravity `value`).
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// An icon at the start of the label (Gravity `icon`).
    pub fn icon(mut self, icon: impl Into<LabelIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The colour scheme (Gravity `theme`).
    pub fn theme(mut self, theme: LabelTheme) -> Self {
        self.theme = theme;
        self
    }

    /// The label type (Gravity `type`).
    pub fn label_type(mut self, label_type: LabelType) -> Self {
        self.label_type = label_type;
        self
    }

    /// The label size.
    pub fn size(mut self, size: LabelSize) -> Self {
        self.size = size;
        self
    }

    /// Disables the label: muted, no hover and no callbacks (Gravity `disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the hover highlight even without a click/copy/info add-on (Gravity `interactive`).
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Shows the animated loading shimmer (Gravity `loading`).
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The text copied by the `copy` type (Gravity `copyText`).
    pub fn copy_text(mut self, copy_text: impl Into<SharedString>) -> Self {
        self.copy_text = Some(copy_text.into());
        self
    }

    /// The click handler for the label body (Gravity `onClick`).
    ///
    /// On the web the label body becomes a `<button>`; here the text area is clickable and
    /// focusable.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Called after the copy add-on wrote the text to the clipboard (Gravity `onCopy`). The
    /// boolean result of the web API is omitted because a GPUI clipboard write cannot fail.
    pub fn on_copy(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_copy = Some(Rc::new(handler));
        self
    }

    /// The close add-on click handler (Gravity `onCloseClick`).
    pub fn on_close_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close_click = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Label {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Label {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            children,
            value,
            icon,
            theme: label_theme,
            label_type,
            size,
            disabled,
            interactive,
            loading,
            copy_text,
            on_click,
            on_copy,
            on_close_click,
        } = self;

        // Clone the theme so the `&mut App` focus-handle lookups below do not conflict with the
        // immutable theme borrow.
        let theme = cx.theme().clone();
        let theme = &theme;
        let (background, background_hover, text_color, gradient_color) = label_theme.colors(theme);
        let height = size.height();
        let radius = size.radius(theme);
        let icon_size = size.icon_size();
        let has_content = !children.is_empty();
        let is_clear = label_theme == LabelTheme::Clear;
        let margin_inline = size.margin_inline();

        // `.g-label` interaction rules from the SCSS: `typeClose`/`typeCopy`/`typeInfo` decide
        // whether the end add-on exists, `disabled` only disables its button.
        let type_copy = label_type == LabelType::Copy && has_content;
        let type_close = label_type == LabelType::Close && has_content;
        let type_info = label_type == LabelType::Info;
        let has_end_addon = type_copy || type_close || type_info;
        let has_copy = type_copy && copy_text.is_some();
        let has_on_click = on_click.is_some() && !disabled;
        let is_interactive = !disabled && (has_on_click || has_copy || type_info || interactive);

        let element_id = ElementId::Name(id.clone());
        let focus_ring = theme.shadows.focus_ring.clone();
        // The copy add-on reuses the label's click handler (Gravity runs both handlers).
        let on_click_for_addon = on_click.clone();

        let mut root = div()
            .id(element_id.clone())
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .h(height)
            .rounded(radius)
            .bg(background)
            .text_metrics(theme.typography.body_short, theme)
            .text_color(text_color);

        if disabled {
            root = root.opacity(0.7);
        }
        if is_interactive {
            root = root.cursor_pointer().hover(move |style| {
                style.bg(background_hover)
            });
        }

        if !disabled && loading {
            root = root.child(
                div()
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .rounded(radius)
                    .child(
                        LabelShimmer {
                            id: ElementId::Name(format!("{id}-shimmer").into()),
                            color: gradient_color,
                            radius,
                            progress: 0.0,
                        }
                        .animated(),
                    ),
            );
        }

        let has_start_addon = icon.is_some();
        if let Some(icon) = icon {
            root = root.child(
                div()
                    .absolute()
                    .top_0()
                    .left(px(2.0))
                    .w(height)
                    .h(height)
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_l(radius)
                    .child(icon.render(icon_size, text_color)),
            );
        }

        // The content area: content + optional `: value`. It is the label's "main button".
        if has_content {
            let text = div()
                .flex()
                .flex_row()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .ml(if has_start_addon {
                    size.margin_addon_start()
                } else {
                    margin_inline
                })
                .mr(if has_end_addon {
                    size.margin_addon_end()
                } else {
                    margin_inline
                });

            let mut content = div()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .flex_shrink()
                .children(children);
            if let Some(value) = value {
                content = content.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .opacity(0.7)
                        .overflow_hidden()
                        .child(div().px(px(4.0)).child(":"))
                        .child(
                            div()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .child(value),
                        ),
                );
            }
            if has_on_click {
                let handler = on_click.clone().unwrap();
                let main_ring = focus_ring.clone();
                let main_id = ElementId::Name(format!("{id}-main").into());
                let focus_handle: FocusHandle =
                    keyed_focus_handle(main_id.clone(), window, cx).0;
                root = root.child(
                    text.id(main_id)
                        .cursor_pointer()
                        .track_focus(&focus_handle)
                        .focus(move |style| style.shadow(main_ring.clone()))
                        .on_click(move |event, window, cx| handler(event, window, cx))
                        .child(content),
                );
            } else {
                root = root.child(text.child(content));
            }
        } else if has_on_click {
            // An icon-only label keeps its clickable area: the web component renders an empty
            // `.g-label__main-button` stretched over the whole label.
            let handler = on_click.unwrap();
            let main_ring = focus_ring.clone();
            let main_id = ElementId::Name(format!("{id}-main").into());
            let focus_handle: FocusHandle = keyed_focus_handle(main_id.clone(), window, cx).0;
            root = root.child(
                div()
                    .id(main_id)
                    .absolute()
                    .inset_0()
                    .rounded(radius)
                    .track_focus(&focus_handle)
                    .focus(move |style| style.shadow(main_ring.clone()))
                    .on_click(move |event, window, cx| handler(event, window, cx)),
            );
        }

        // The end add-on: copy / close buttons or the info icon.
        let addon_icon = if type_copy {
            Some(IconName::Copy)
        } else if type_close {
            Some(IconName::Xmark)
        } else if type_info {
            Some(IconName::CircleInfo)
        } else {
            None
        };
        if let Some(icon_name) = addon_icon {
            let is_button = label_type != LabelType::Info && !disabled;
            let addon = || {
                div()
                    .absolute()
                    .top_0()
                    .right(px(0.0))
                    .w(height)
                    .h(height)
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_r(radius)
                    .child(Icon::new(icon_name).size(icon_size).color(text_color))
            };

            if is_button {
                let addon_id = ElementId::Name(format!("{id}-addon").into());
                let addon_ring = focus_ring.clone();
                let focus_handle: FocusHandle =
                    keyed_focus_handle(addon_id.clone(), window, cx).0;
                let mut button = addon()
                    .id(addon_id)
                    .cursor_pointer()
                    .track_focus(&focus_handle)
                    .focus(move |style| style.shadow(addon_ring.clone()));

                if label_type == LabelType::Close {
                    if let Some(handler) = on_close_click {
                        button =
                            button.on_click(move |event, window, cx| handler(event, window, cx));
                    }
                } else if let Some(text) = copy_text.clone() {
                    let on_click = on_click_for_addon.clone();
                    let on_copy = on_copy.clone();
                    button = button.on_click(move |event, window, cx| {
                        // The copy add-on copies the text; when the label also has an `onClick`
                        // Gravity runs both handlers.
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.to_string()));
                        if let Some(on_copy) = on_copy.as_ref() {
                            on_copy(text.as_ref(), window, cx);
                        }
                        if let Some(handler) = on_click.as_ref() {
                            handler(event, window, cx);
                        }
                    });
                }
                root = root.child(button);
            } else {
                root = root.child(addon());
            }
        }

        // `.g-label_theme_clear` paints a hairline border as an inset box-shadow; GPUI has no
        // inset shadows, so the border is an absolutely positioned overlay that does not consume
        // layout space.
        if is_clear {
            root = root.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(radius)
                    .border_1()
                    .border_color(theme.color.line_generic),
            );
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_names_match_gravity_classes() {
        assert_eq!(LabelSize::X2s.name(), "2xs");
        assert_eq!(LabelSize::Xs.name(), "xs");
        assert_eq!(LabelTheme::Unknown.name(), "unknown");
        assert_eq!(LabelTheme::Clear.name(), "clear");
        assert_eq!(LabelType::Copy.name(), "copy");
        assert_eq!(LabelType::Close.name(), "close");
        assert_eq!(LabelTheme::ALL.len(), 8);
    }

    #[test]
    fn sizes_match_the_scss_metrics() {
        assert_eq!(LabelSize::X2s.height(), px(18.0));
        assert_eq!(LabelSize::M.height(), px(28.0));
        assert_eq!(LabelSize::X2s.margin_inline(), px(6.0));
        assert_eq!(LabelSize::Xs.margin_inline(), px(8.0));
        assert_eq!(LabelSize::S.margin_inline(), px(10.0));
        assert_eq!(LabelSize::M.margin_inline(), px(12.0));
        assert_eq!(LabelSize::X2s.margin_addon_start(), px(22.0));
        assert_eq!(LabelSize::Xs.margin_addon_start(), px(24.0));
        assert_eq!(LabelSize::S.margin_addon_start(), px(28.0));
        assert_eq!(LabelSize::M.margin_addon_start(), px(32.0));
        assert_eq!(LabelSize::X2s.margin_addon_end(), px(20.0));
        assert_eq!(LabelSize::Xs.margin_addon_end(), px(22.0));
        assert_eq!(LabelSize::S.margin_addon_end(), px(26.0));
        assert_eq!(LabelSize::M.margin_addon_end(), px(32.0));
        assert_eq!(LabelSize::X2s.icon_size(), px(12.0));
        assert_eq!(LabelSize::S.icon_size(), px(14.0));
        assert_eq!(LabelSize::M.icon_size(), px(16.0));
        let theme = Theme::light();
        assert_eq!(LabelSize::X2s.radius(&theme), theme.radius.xs);
        assert_eq!(LabelSize::S.radius(&theme), theme.radius.s);
        assert_eq!(LabelSize::M.radius(&theme), theme.radius.m);
    }
}
