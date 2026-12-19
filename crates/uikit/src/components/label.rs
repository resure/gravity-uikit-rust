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

use gpui_base::A11yDisabledExt;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Bounds, ClickEvent, ContentMask, DispatchPhase, Div, ElementId, Entity,
    FocusHandle, Hsla, InteractiveElement, IntoElement, MouseButton, MouseExitEvent, MouseUpEvent,
    ParentElement, Pixels, RenderOnce, SharedString, Stateful, StatefulInteractiveElement, Styled,
    Task, Window, canvas, div, linear_color_stop, linear_gradient, point, prelude::FluentBuilder,
    px, quad, size,
};

use crate::components::clipboard_button::ClipboardIcon;
use crate::components::copy_to_clipboard::CopyToClipboardState;
use crate::components::loading::{animation_start, visible_phase};
use crate::components::overlay::{OverlayEasing, OverlayMotion, prefers_reduced_motion};
use crate::icons::{Icon, IconName};
use crate::selectable_text::without_text_selection;
use crate::styling::{
    ColorMotion, keyboard_focus_ring, keyboard_focus_ring_scaled, keyed_focus_handle, with_alpha,
};
use crate::theme::{ActiveTheme, Theme, control_heights, direction};
use crate::typography::{TextStyled, TextVariant, selectable_ellipsized_text};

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
    rtl: bool,
}

impl RenderOnce for LabelShimmer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color;
        let radius = self.radius;
        let rtl = self.rtl;
        let start = (!prefers_reduced_motion(cx)).then(|| animation_start(self.id, window, cx));
        canvas(
            move |bounds, window, cx| visible_phase(bounds, window, cx, start, 2000),
            move |bounds, progress, window, _| {
                let Some(progress) = progress else { return };
                let width = bounds.size.width;
                let translated = if start.is_some() {
                    width * (2.0 * progress - 1.0)
                } else {
                    px(0.)
                };
                let left = translated.max(Pixels::ZERO);
                let right = (translated + width).min(width);
                if right <= left {
                    return;
                }
                let offset = if rtl { width - right } else { left };
                let band = Bounds::new(
                    bounds.origin + point(offset, Pixels::ZERO),
                    size(right - left, bounds.size.height),
                );
                let background = linear_gradient(
                    if rtl { 270.0 } else { 90.0 },
                    linear_color_stop(with_alpha(color, (left - translated) / width), left / width),
                    linear_color_stop(
                        with_alpha(color, (right - translated) / width),
                        right / width,
                    ),
                );
                window.with_content_mask(Some(ContentMask { bounds: band }), |window| {
                    window.paint_quad(quad(
                        bounds,
                        radius,
                        background,
                        Pixels::ZERO,
                        Hsla::transparent_black(),
                        gpui::BorderStyle::Solid,
                    ));
                });
            },
        )
        .absolute()
        .inset_0()
        .overflow_hidden()
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type CopyHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;

#[derive(Default)]
struct LabelState {
    hovered: bool,
    addon_hovered: bool,
    background: ColorMotion,
    addon: ColorMotion,
    addon_press: OverlayMotion,
    addon_pointer_down: bool,
    addon_space_down: bool,
    copy: CopyToClipboardState,
    reset: Option<Task<()>>,
}

impl LabelState {
    fn addon_scale(&mut self, focused: bool, animate: bool, now: Instant) -> (f32, bool) {
        self.addon_space_down &= focused;
        let progress = self.addon_press.progress(
            self.addon_pointer_down || self.addon_space_down,
            animate,
            now,
            Duration::from_millis(100),
            OverlayEasing::EaseOut,
        );
        (1.0 - 0.04 * progress, self.addon_press.is_transitioning())
    }
}

fn track_addon_press(
    addon: Stateful<Div>,
    state: Entity<LabelState>,
    focus: FocusHandle,
) -> Stateful<Div> {
    let pointer = state.clone();
    let keyboard = state.clone();
    let key_release = state.clone();
    addon
        .capture_any_mouse_down(move |event, _, cx| {
            if event.button == MouseButton::Left {
                pointer.update(cx, |state, cx| {
                    state.addon_pointer_down = true;
                    cx.notify();
                });
            }
        })
        .on_key_down(move |event, window, cx| {
            if event.keystroke.key == "space"
                && !event.keystroke.modifiers.modified()
                && focus.is_focused(window)
            {
                keyboard.update(cx, |state, cx| {
                    state.addon_space_down = true;
                    cx.notify();
                });
            }
        })
        .on_key_up(move |event, _, cx| {
            if event.keystroke.key == "space" {
                key_release.update(cx, |state, cx| {
                    state.addon_space_down = false;
                    cx.notify();
                });
            }
        })
        .child(
            canvas(
                |_, _, _| (),
                move |_, (), window, _| {
                    let released = state.clone();
                    let exited = state.clone();
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                        if phase == DispatchPhase::Capture
                            && event.button == MouseButton::Left
                            && released.read(cx).addon_pointer_down
                        {
                            released.update(cx, |state, cx| {
                                state.addon_pointer_down = false;
                                cx.notify();
                            });
                        }
                    });
                    window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                        if phase == DispatchPhase::Capture && exited.read(cx).addon_pointer_down {
                            exited.update(cx, |state, cx| {
                                state.addon_pointer_down = false;
                                cx.notify();
                            });
                        }
                    });
                },
            )
            .absolute()
            .size_0(),
        )
}

/// A Gravity label (tag/badge).
#[derive(IntoElement)]
pub struct Label {
    id: SharedString,
    children: Vec<AnyElement>,
    accessibility_label: Option<SharedString>,
    addon_label: Option<SharedString>,
    value: Option<SharedString>,
    icon: Option<LabelIcon>,
    theme: LabelTheme,
    label_type: LabelType,
    size: LabelSize,
    disabled: bool,
    interactive: bool,
    loading: bool,
    max_width: Option<Pixels>,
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
            accessibility_label: None,
            addon_label: None,
            value: None,
            icon: None,
            theme: LabelTheme::Normal,
            label_type: LabelType::Default,
            size: LabelSize::Xs,
            disabled: false,
            interactive: false,
            loading: false,
            max_width: None,
            copy_text: None,
            on_click: None,
            on_copy: None,
            on_close_click: None,
        }
    }

    pub fn accessibility_label(mut self, name: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(name.into());
        self
    }

    pub fn addon_label(mut self, name: impl Into<SharedString>) -> Self {
        self.addon_label = Some(name.into());
        self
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

    /// Caps the label width and truncates the content and value with ellipses.
    pub fn max_width(mut self, width: Pixels) -> Self {
        self.max_width = Some(width);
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
            mut children,
            accessibility_label,
            addon_label,
            value,
            icon,
            theme: label_theme,
            label_type,
            size,
            disabled,
            interactive,
            loading,
            max_width,
            copy_text,
            on_click,
            on_copy,
            on_close_click,
        } = self;

        let rtl = direction(cx).is_rtl();
        let theme = cx.theme();
        let focus_color = theme.color.line_focus;
        let border_color = theme.color.line_generic;
        let (background, background_hover, text_color, gradient_color) = label_theme.colors(theme);
        let height = size.height();
        let radius = size.radius(theme);
        let icon_size = size.icon_size();
        let has_content = !children.is_empty();
        let is_clear = label_theme == LabelTheme::Clear;
        let margin_inline = size.margin_inline();

        let type_copy = label_type == LabelType::Copy && has_content;
        let type_close = label_type == LabelType::Close && has_content;
        let type_info = label_type == LabelType::Info;
        let has_end_addon = type_copy || type_close || type_info;
        let copy_text = copy_text.filter(|text| type_copy && !disabled && !text.is_empty());
        let caption_is_button = on_click.is_some();
        let on_click = on_click.filter(|_| !disabled);
        let is_interactive =
            !disabled && (on_click.is_some() || copy_text.is_some() || type_info || interactive);
        let addon_highlight = !disabled && (type_close || type_copy && on_click.is_some());
        let actionable_addon = !disabled && (type_close || type_copy);
        let state = (is_interactive || actionable_addon).then(|| {
            window.use_keyed_state(ElementId::Name(format!("{id}-state").into()), cx, |_, _| {
                LabelState::default()
            })
        });
        let perform_copy = copy_text.map(|text| {
            let state = state.clone().unwrap();
            move |window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    let generation = state.copy.copy(cx, text.as_ref());
                    state.reset = Some(cx.spawn_in(window, async move |state, cx| {
                        cx.background_executor().timer(Duration::from_secs(1)).await;
                        let _ = state.update(cx, |state, cx| {
                            if state.copy.reset_if(generation) {
                                cx.notify();
                            }
                        });
                    }));
                    cx.notify();
                });
                if let Some(handler) = &on_copy {
                    handler(text.as_ref(), window, cx);
                }
            }
        });

        let animate = state.is_some() && !cx.reduce_motion() && !prefers_reduced_motion(cx);
        let transparent = Hsla::transparent_black();
        let (background, addon_background, moving) =
            state
                .as_ref()
                .map_or((background, transparent, false), |state| {
                    state.update(cx, |state, cx| {
                        let now = cx.background_executor().now();
                        let duration = Duration::from_millis(150);
                        let highlight_root = is_interactive
                            && if state.addon_hovered {
                                !addon_highlight
                            } else {
                                state.hovered
                            };
                        let root_color = if highlight_root {
                            background_hover
                        } else {
                            background
                        };
                        let addon_color = if state.addon_hovered && addon_highlight {
                            background_hover
                        } else {
                            transparent
                        };
                        let ease = |progress| OverlayEasing::EaseInOut.at(progress);
                        let (root_color, root_moving) = state
                            .background
                            .color_eased(root_color, now, duration, animate, ease);
                        let (addon_color, addon_moving) =
                            state
                                .addon
                                .color_eased(addon_color, now, duration, animate, ease);
                        (root_color, addon_color, root_moving || addon_moving)
                    })
                });

        let mut root = div()
            .id(ElementId::Name(id.clone()))
            .when(moving, crate::styling::animate_visible)
            .relative()
            .flex()
            .items_center()
            .min_w_0()
            .max_w_full()
            .h(height)
            .rounded(radius)
            .bg(background)
            .text_variant(TextVariant::BodyShort, cx.theme())
            .text_color(text_color);
        if let Some(width) = max_width {
            root = root.max_w(width);
        }
        if disabled {
            root = root.opacity(0.7);
        }
        if is_interactive && let Some(hover_state) = state.clone() {
            root = root.cursor_pointer().on_hover(move |hovered, window, cx| {
                hover_state.update(cx, |state, _| state.hovered = *hovered);
                window.refresh();
            });
        }

        if !disabled && loading {
            root = root.child(
                div()
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .rounded(radius)
                    .child(LabelShimmer {
                        id: ElementId::Name(format!("{id}-shimmer").into()),
                        color: gradient_color,
                        radius,
                        rtl,
                    }),
            );
        }

        let has_start_addon = icon.is_some();
        if let Some(icon) = icon {
            let mut start = div()
                .size(height)
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .child(icon.render(icon_size, text_color));
            if has_content {
                start = start.absolute().top_0();
                start = if rtl {
                    start.right(px(2.0))
                } else {
                    start.left(px(2.0))
                };
            }
            root = root.child(start);
        }

        if has_content || on_click.is_some() {
            let main_id = ElementId::Name(format!("{id}-main").into());
            let mut main = div()
                .id(main_id.clone())
                .relative()
                .flex()
                .h_full()
                .min_w_0()
                .items_center()
                .rounded(radius);
            let caption = plain_caption(&mut children);
            if caption_is_button {
                let name = accessibility_label.or_else(|| {
                    caption
                        .as_ref()
                        .map(|caption| match value.as_ref().filter(|v| !v.is_empty()) {
                            Some(value) => format!("{caption}: {value}").into(),
                            None => caption.clone(),
                        })
                });
                main = main
                    .role(gpui::Role::Button)
                    .when_some(name, |main, name| main.aria_label(name));
            }
            if has_content {
                let key = div().flex_grow_1().min_w_0().overflow_hidden();
                let key = if let Some(text) = caption {
                    key.child(selectable_ellipsized_text("label-key", text))
                } else {
                    key.whitespace_normal()
                        .text_ellipsis()
                        .line_clamp(1)
                        .children(children)
                };
                let mut text = div()
                    .flex()
                    .when(rtl, |text| text.flex_row_reverse())
                    .flex_grow_1()
                    .min_w_0()
                    .items_center()
                    .child(key);
                if let Some(value) = value.filter(|value| !value.is_empty()) {
                    text = text.child(
                        div()
                            .flex()
                            .when(rtl, |value| value.flex_row_reverse())
                            .min_w_0()
                            .items_center()
                            .opacity(0.7)
                            .overflow_hidden()
                            .child(div().flex_shrink_0().px(px(4.0)).child(":"))
                            .child(
                                div()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .child(selectable_ellipsized_text("label-value", value)),
                            ),
                    );
                }
                let start_padding = if has_start_addon {
                    size.margin_addon_start()
                } else {
                    margin_inline
                };
                let end_padding = if has_end_addon {
                    size.margin_addon_end()
                } else {
                    margin_inline
                };
                let (left, right) = if rtl {
                    (end_padding, start_padding)
                } else {
                    (start_padding, end_padding)
                };
                main = main.pl(left).pr(right);
                main = if caption_is_button {
                    main.child(without_text_selection(text))
                } else {
                    main.child(text)
                };
            } else {
                main = main.absolute().inset_0();
            }
            if let Some(handler) = on_click.clone() {
                let focus = keyed_focus_handle(main_id, window, cx).0.tab_stop(true);
                main = keyboard_focus_ring(
                    main.track_focus(&focus).cursor_pointer(),
                    &focus,
                    focus_color,
                    px(0.0),
                    window,
                    cx,
                )
                .on_click({
                    let copy = perform_copy.clone();
                    move |event, window, cx| {
                        handler(event, window, cx);
                        if let Some(copy) = &copy {
                            copy(window, cx);
                        }
                    }
                });
            } else if let Some(copy) = perform_copy.clone() {
                main = main.on_click(move |_, window, cx| copy(window, cx));
            }
            root = root.child(main.a11y_disabled(disabled && caption_is_button));
        }

        let addon_icon = if type_copy {
            let status = state.as_ref().map(|state| state.read(cx).copy.status());
            Some(ClipboardIcon::icon_for(status.unwrap_or_default()))
        } else if type_close {
            Some(IconName::Xmark)
        } else if type_info {
            Some(IconName::CircleInfo)
        } else {
            None
        };
        if let Some(icon_name) = addon_icon {
            let addon_id = ElementId::Name(format!("{id}-addon").into());
            let mut addon = div()
                .id(addon_id.clone())
                .when(type_copy || type_close, |addon| {
                    let fallback = if type_copy { "Copy" } else { "Close" };
                    addon.role(gpui::Role::Button).aria_label(
                        addon_label
                            .filter(|label| !label.is_empty())
                            .unwrap_or_else(|| fallback.into()),
                    )
                })
                .absolute()
                .top_0()
                .size(height)
                .flex()
                .items_center()
                .justify_center();
            addon = if rtl {
                addon.left_0().rounded_l(radius)
            } else {
                addon.right_0().rounded_r(radius)
            };

            let mut scale = 1.0;
            if actionable_addon && let Some(hover_state) = state {
                let focus = keyed_focus_handle(addon_id, window, cx).0.tab_stop(true);
                let (pressed_scale, moving) = hover_state.update(cx, |state, cx| {
                    state.addon_scale(
                        focus.is_focused(window),
                        animate,
                        cx.background_executor().now(),
                    )
                });
                scale = pressed_scale;
                addon = addon.when(moving, crate::styling::animate_visible);
                addon = keyboard_focus_ring_scaled(
                    addon
                        .block_mouse_except_scroll()
                        .track_focus(&focus)
                        .cursor_pointer(),
                    &focus,
                    focus_color,
                    px(0.0),
                    scale,
                    window,
                    cx,
                );
                addon = track_addon_press(addon, hover_state.clone(), focus);
                addon = addon.on_hover(move |hovered, window, cx| {
                    hover_state.update(cx, |state, _| state.addon_hovered = *hovered);
                    window.refresh();
                });
                let handler = if type_close { on_close_click } else { on_click };
                addon = addon.on_click(move |event, window, cx| {
                    if let Some(handler) = &handler {
                        handler(event, window, cx);
                    }
                    if let Some(copy) = &perform_copy {
                        copy(window, cx);
                    }
                });
            }
            let face = div()
                .debug_selector(|| format!("label-addon-face-{id}"))
                .flex()
                .items_center()
                .justify_center()
                .size(height * scale)
                .bg(addon_background)
                .when_else(
                    rtl,
                    |face| face.rounded_l(radius * scale),
                    |face| face.rounded_r(radius * scale),
                )
                .child(
                    Icon::new(icon_name)
                        .size(icon_size * scale)
                        .color(text_color),
                );
            root = root.child(
                addon
                    .child(face)
                    .a11y_disabled(disabled && (type_close || type_copy)),
            );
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
                    .border_color(border_color),
            );
        }

        root
    }
}

fn plain_caption(children: &mut [AnyElement]) -> Option<SharedString> {
    let [child] = children else {
        return None;
    };
    if let Some(text) = child.downcast_mut::<SharedString>() {
        return Some(text.clone());
    }
    child
        .downcast_mut::<&'static str>()
        .map(|text| (*text).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn label_actions_have_separate_accessible_names(cx: &mut gpui::TestAppContext) {
        struct Page(bool);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .child(
                        Label::new("tag")
                            .content("Status")
                            .value("Open")
                            .on_click(|_, _, _| {})
                            .label_type(LabelType::Close)
                            .addon_label("Clear status"),
                    )
                    .child(
                        Label::new("key")
                            .content("Key")
                            .label_type(LabelType::Copy)
                            .disabled(true),
                    )
                    .child(
                        crate::UserLabel::new("owner", "Alex")
                            .on_click(cx.listener(|page, _, _, _| page.0 = true))
                            .on_close_click(|_, _, _| {}),
                    )
            }
        }
        cx.update(crate::init);
        let (page, cx) = cx.add_window_view(|_, _| Page(false));
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        for name in ["Status: Open", "Clear status", "Copy", "Alex", "Remove"] {
            assert!(tree.contains(&format!(r#""label": "{name}""#)), "{tree}");
        }
        assert_eq!(tree.matches(r#""role": "Button""#).count(), 5, "{tree}");
        for _ in 0..3 {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
        }
        cx.simulate_keystrokes("enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        cx.run_until_parked();
        cx.update(|_, cx| assert!(page.read(cx).0, "disabled Copy must be skipped"));
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn addon_press_tracks_frame_time_and_reduced_motion(cx: &mut gpui::TestAppContext) {
        struct Page;
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Label::new("tag")
                    .label_type(LabelType::Close)
                    .content("Tag")
                    .on_close_click(|_, _, _| {})
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Full));
        let (_, cx) = cx.add_window_view(|_, _| Page);
        let frame = |cx: &mut gpui::VisualTestContext, ms| {
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
            cx.debug_bounds("label-addon-face-tag").unwrap()
        };
        let initial = frame(cx, 0);
        cx.simulate_mouse_down(initial.center(), MouseButton::Left, Default::default());
        frame(cx, 0);
        let middle = frame(cx, 50).size.width;
        cx.update(|_, cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let pressed = frame(cx, 0).size.width;
        assert!(
            pressed < middle && middle < initial.size.width,
            "{pressed:?} {middle:?} {initial:?}"
        );
        cx.simulate_mouse_up(initial.center(), MouseButton::Left, Default::default());
        assert_eq!(frame(cx, 0).size.width, initial.size.width);
    }

    #[test]
    fn addon_press_and_release_follow_gravitys_transform_timing() {
        let mut state = LabelState::default();
        let start = Instant::now();
        state.addon_pointer_down = true;
        assert_eq!(state.addon_scale(false, true, start), (1.0, true));

        let quarter = state.addon_scale(false, true, start + Duration::from_millis(25));
        let half = state.addon_scale(false, true, start + Duration::from_millis(50));
        assert!((quarter.0 - 0.984874).abs() < 0.0001);
        assert!((half.0 - 0.972614).abs() < 0.0001);

        let release = start + Duration::from_millis(100);
        assert_eq!(state.addon_scale(false, true, release), (0.96, false));
        state.addon_pointer_down = false;
        assert_eq!(state.addon_scale(false, true, release), (0.96, true));
        let halfway_back = state
            .addon_scale(false, true, release + Duration::from_millis(50))
            .0;
        assert!(halfway_back > 0.98 && halfway_back < 1.0);
        assert_eq!(
            state.addon_scale(false, true, release + Duration::from_millis(100)),
            (1.0, false)
        );
    }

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
