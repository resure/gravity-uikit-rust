//! Gravity [`SegmentedRadioGroup`] — a segmented (button-group style) radio control.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `SegmentedRadioGroup/SegmentedRadioGroup.tsx`,
//! `SegmentedRadioGroupOption.tsx` and `SegmentedRadioGroup.scss`: `s`, `m`, `l` and `xl` sizes,
//! `auto`/`max` widths, per-option icons and `checked`/`disabled`/`hover`/`focus` states.
//! The option separators, radii and checked brand border are painted as regular elements instead
//! of the web component's `::before`/`::after` pseudo-elements.
//!
//! The group uses a single Tab stop. Arrow keys move focus and selection, and Space selects
//! the focused option. Use [`SegmentedRadioGroup::value`] to control selection or
//! [`SegmentedRadioGroup::default_value`] to set the initial local selection.
//! The option face follows Gravity’s 150 ms color transitions. Auto width shrink-wraps inside
//! a flex container. Options can use a text label, a leading icon, or a native view and can
//! expose an anchored tooltip.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{SegmentedRadioGroup, SegmentedRadioGroupOption, SegmentedRadioGroupSize};
//! # fn build() -> impl gpui::IntoElement {
//! SegmentedRadioGroup::new("period")
//!     .options(vec![
//!         SegmentedRadioGroupOption::new("day", "Day"),
//!         SegmentedRadioGroupOption::new("week", "Week"),
//!     ])
//!     .value("day")
//!     .size(SegmentedRadioGroupSize::M)
//!     .on_change(|value, _window, _cx| println!("selected {value}"))
//! # }
//! ```

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AlignSelf, AnyView, App, BorderStyle, ClickEvent, Corners, Edges, Hsla, IntoElement, Pixels,
    RenderOnce, SharedString, Styled, Window, canvas, div, prelude::*, px, quad,
};

use crate::components::checkbox::on_space_release;
use crate::components::radio_group::{
    ChangeHandler, RadioNavigation, option_id, resolve_group_selection,
};
use crate::components::tooltip::Tooltip;
use crate::icons::{Icon, IconName};
use crate::styling::{
    ColorMotion, CornerRadii, RoundCorners as _, keyboard_focus_ring, keyboard_focus_visible,
};
use crate::theme::{ActiveTheme, Theme, direction};
use crate::typography::{TextStyled as _, TextVariant, ellipsized_text};
use gpui_base::A11yDisabledExt;

/// The size of a segmented radio group, mirroring Gravity's `SegmentedRadioGroupSize`
/// (`s | m | l | xl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SegmentedRadioGroupSize {
    /// 24px tall options, body-1 text (`size_s`).
    S,
    /// 28px tall options, body-1 text. The default (`size_m`).
    #[default]
    M,
    /// 36px tall options, body-1 text (`size_l`).
    L,
    /// 44px tall options, body-2 text (`size_xl`).
    Xl,
}

impl SegmentedRadioGroupSize {
    /// Every size, smallest first.
    pub const ALL: [SegmentedRadioGroupSize; 4] = [Self::S, Self::M, Self::L, Self::Xl];

    /// The Gravity CSS name (`"s"`, `"m"`, `"l"`, `"xl"`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// The option height (`.g-segmented-radio-group_size_* .g-segmented-radio-group__option`).
    pub fn height(self) -> Pixels {
        match self {
            Self::S => px(24.0),
            Self::M => px(28.0),
            Self::L => px(36.0),
            Self::Xl => px(44.0),
        }
    }

    /// The horizontal text padding (`.g-segmented-radio-group__option-text { margin: 0 Npx }`).
    pub fn text_padding(self) -> Pixels {
        match self {
            Self::S => px(10.0),
            Self::M => px(13.0),
            Self::L => px(18.0),
            Self::Xl => px(25.0),
        }
    }

    /// The label typography: body-1, except `xl` which uses body-2.
    pub fn text_variant(self) -> TextVariant {
        match self {
            Self::S | Self::M | Self::L => TextVariant::Body1,
            Self::Xl => TextVariant::Body2,
        }
    }

    /// The corner radius of the first/last options (`--_--border-radius`).
    pub fn radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
    }
}

/// The width behaviour of a segmented radio group, mirroring Gravity's `width` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SegmentedRadioGroupWidth {
    /// Keep the intrinsic width even when it exceeds the available space (Gravity without a width modifier).
    Intrinsic,
    /// Fit the content (`width_auto`, the default).
    #[default]
    Auto,
    /// Take all available width (`width_max`).
    Max,
}

/// One option of a [`SegmentedRadioGroup`], mirroring Gravity's
/// `SegmentedRadioGroupOptionProps` (`{value, content, title, disabled}`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentedRadioGroupOption {
    value: SharedString,
    label: Option<SharedString>,
    icon: Option<IconName>,
    content: Option<AnyView>,
    tooltip: Option<SegmentTooltip>,
    accessibility_label: Option<SharedString>,
    disabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum SegmentTooltip {
    Text(SharedString),
    View(AnyView),
}

impl SegmentedRadioGroupOption {
    /// An enabled option with a text label.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: Some(label.into()),
            icon: None,
            content: None,
            tooltip: None,
            accessibility_label: None,
            disabled: false,
        }
    }

    /// An enabled option with only an icon.
    pub fn icon_only(value: impl Into<SharedString>, icon: IconName) -> Self {
        Self {
            value: value.into(),
            label: None,
            icon: Some(icon),
            content: None,
            tooltip: None,
            accessibility_label: None,
            disabled: false,
        }
    }

    /// The option value reported to [`SegmentedRadioGroup::on_change`].
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// The option label; without a label the option renders as an icon button.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self.content = None;
        self
    }

    /// A 16px leading icon (Gravity's `__option-text_icon`).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self.content = None;
        self
    }

    pub fn content_view(mut self, content: impl Into<AnyView>) -> Self {
        self.content = Some(content.into());
        self
    }

    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(SegmentTooltip::Text(text.into()));
        self
    }

    pub fn tooltip_view(mut self, content: impl Into<AnyView>) -> Self {
        self.tooltip = Some(SegmentTooltip::View(content.into()));
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Disables just this option (`option.disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A Gravity segmented radio group.
#[derive(Clone, IntoElement)]
pub struct SegmentedRadioGroup {
    id: SharedString,
    options: Vec<SegmentedRadioGroupOption>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    size: SegmentedRadioGroupSize,
    width: SegmentedRadioGroupWidth,
    accessibility_label: Option<SharedString>,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl SegmentedRadioGroup {
    /// An empty group with `id` (used to derive each option's element id).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            value: None,
            default_value: None,
            size: SegmentedRadioGroupSize::M,
            width: SegmentedRadioGroupWidth::Auto,
            accessibility_label: None,
            disabled: false,
            on_change: None,
        }
    }

    /// The options, in display order.
    pub fn options(mut self, options: Vec<SegmentedRadioGroupOption>) -> Self {
        self.options = options;
        self
    }

    /// The currently selected value. `None` means nothing is selected.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Starts a locally managed selection (Gravity's `defaultValue`). A controlled value takes precedence.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// The option size (`s`, `m`, `l` or `xl`; Gravity's default is `m`).
    pub fn size(mut self, size: SegmentedRadioGroupSize) -> Self {
        self.size = size;
        self
    }

    /// Auto width (default) or full available width.
    pub fn width(mut self, width: SegmentedRadioGroupWidth) -> Self {
        self.width = width;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Disables every option. Options can also be disabled individually.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the newly selected value. Not called while the group or the option is disabled
    /// and not called when the already-selected option is activated.
    pub fn on_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Alias for [`SegmentedRadioGroup::on_change`], matching Gravity's `onUpdate` prop name.
    pub fn on_update(
        self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change(handler)
    }
}

#[derive(Default)]
struct SegmentMotion {
    keyboard_focused: bool,
    space_pressed: bool,
    hovered: bool,
    background: ColorMotion,
    border: ColorMotion,
    text: ColorMotion,
}

impl RenderOnce for SegmentedRadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            options,
            value,
            default_value,
            size,
            width,
            disabled,
            accessibility_label,
            on_change,
        } = self;
        let (value, on_change) =
            resolve_group_selection(&id, value, default_value, on_change, window, cx);
        let direction = direction(cx);
        let rtl = direction.is_rtl();
        let navigation = Rc::new(RadioNavigation::new(
            &id,
            options
                .iter()
                .map(|option| (&option.value, disabled || option.disabled)),
            value.clone(),
            on_change,
            window,
            cx,
        ));

        let theme = cx.theme();
        let height = size.height();
        let radius = size.radius(theme);
        let padding = size.text_padding();
        let font_size = size.text_variant().metrics(theme).font_size;
        let count = options.len();
        let mut root = div()
            .flex()
            .flex_row()
            .when(rtl, Styled::flex_row_reverse)
            .items_center()
            .text_variant(size.text_variant(), theme);
        let intrinsic = width == SegmentedRadioGroupWidth::Intrinsic;
        root = match width {
            SegmentedRadioGroupWidth::Intrinsic => {
                root.style().align_self = Some(AlignSelf::FlexStart);
                root.flex_shrink_0()
            }
            SegmentedRadioGroupWidth::Auto => {
                root.style().align_self = Some(AlignSelf::FlexStart);
                root.min_w(px(0.)).max_w_full()
            }
            SegmentedRadioGroupWidth::Max => root.min_w(px(0.)).w_full(),
        };

        let mut root =
            navigation.bind_group(root, id.clone(), accessibility_label, true, direction);
        let mut previous_checked = false;
        for (index, option) in options.into_iter().enumerate() {
            let checked = value.as_ref() == Some(&option.value);
            let is_disabled = disabled || option.disabled;
            let first = index == 0;
            let last = index + 1 == count;
            let (left, right) = if rtl { (last, first) } else { (first, last) };
            let element_id = option_id(&id, &option.value);
            let motion =
                window.use_keyed_state(element_id.clone(), cx, |_, _| SegmentMotion::default());
            let palette = &cx.theme().color;
            let hover_background = palette.base_simple_hover;
            let hover_text = palette.text_primary;
            let separator = palette.line_generic;
            let focus = palette.line_misc;
            let (background, border, text) = match (is_disabled, checked) {
                (true, true) => (
                    palette.base_generic_accent.into(),
                    palette.line_generic_accent,
                    palette.text_secondary,
                ),
                (true, false) => (
                    palette.base_generic.into(),
                    palette.line_generic,
                    palette.text_hint,
                ),
                (false, true) => (
                    palette.base_selection.into(),
                    palette.line_brand,
                    palette.text_brand_heavy,
                ),
                (false, false) => (
                    Hsla::transparent_black(),
                    palette.line_generic,
                    palette.text_complementary,
                ),
            };
            let handle = navigation.handle(index);
            let focused = handle
                .as_ref()
                .is_some_and(|handle| keyboard_focus_visible(handle, window, cx));
            let (background, border, text, moving, reveal) = motion.update(cx, |motion, _| {
                let reveal = focused && !motion.keyboard_focused;
                motion.keyboard_focused = focused;
                motion.space_pressed &= window.is_window_active()
                    && handle.as_ref().is_some_and(|h| h.is_focused(window));
                let hovered = motion.hovered && !is_disabled && !checked;
                let now = Instant::now();
                let duration = Duration::from_millis(150);
                let (background, background_moving) = motion.background.color(
                    if hovered {
                        hover_background.into()
                    } else {
                        background
                    },
                    now,
                    duration,
                    true,
                );
                let (border, border_moving) =
                    motion.border.color(border.into(), now, duration, true);
                let (text, text_moving) = motion.text.color(
                    if hovered {
                        hover_text.into()
                    } else {
                        text.into()
                    },
                    now,
                    duration,
                    true,
                );
                (
                    background,
                    border,
                    text,
                    background_moving || border_moving || text_moving,
                    reveal,
                )
            });

            let corners = CornerRadii {
                top_left: if left { radius } else { px(0.0) },
                top_right: if right { radius } else { px(0.0) },
                bottom_right: if right { radius } else { px(0.0) },
                bottom_left: if left { radius } else { px(0.0) },
            };
            let radii = Corners {
                top_left: corners.top_left,
                top_right: corners.top_right,
                bottom_left: corners.bottom_left,
                bottom_right: corners.bottom_right,
            };
            let border_widths = Edges {
                top: px(1.0),
                bottom: px(1.0),
                left: if left || checked { px(1.0) } else { px(0.0) },
                right: if right || checked { px(1.0) } else { px(0.0) },
            };
            let name = option
                .accessibility_label
                .or_else(|| option.label.clone())
                .or_else(|| match &option.tooltip {
                    Some(SegmentTooltip::Text(text)) => Some(text.clone()),
                    _ => None,
                })
                .unwrap_or_else(|| option.value.clone());
            let mut option_element = gpui_base::Radio::new(element_id)
                .accessibility_label(name)
                .checked(checked)
                .disabled(is_disabled)
                .set_position(index + 1, count)
                .when_some(handle.as_ref(), |el, h| {
                    el.track_focus(h).tab_stop(h.tab_stop)
                })
                .relative()
                .flex()
                .flex_row()
                .flex_grow_1()
                .when_else(intrinsic, Styled::flex_shrink_0, |el| el.flex_shrink(1.0))
                .min_w(px(0.0))
                .items_center()
                .justify_center()
                .h(height)
                .line_height(height)
                .text_size(font_size)
                .text_color(text)
                .corners(corners)
                .child(
                    canvas(
                        move |bounds, window, _| {
                            if moving {
                                crate::styling::request_visible_frame(bounds, window);
                            }
                            if reveal {
                                window.request_autoscroll(bounds);
                            }
                        },
                        move |bounds, (), window, _| {
                            window.paint_quad(quad(
                                bounds,
                                radii.clamp_radii_for_quad_size(bounds.size),
                                background,
                                border_widths,
                                border,
                                BorderStyle::Solid,
                            ));
                        },
                    )
                    .absolute()
                    .inset_0(),
                );
            if !first && !checked && !previous_checked {
                option_element = option_element.child(
                    div()
                        .absolute()
                        .top(px(1.0))
                        .bottom(px(1.0))
                        .when_else(rtl, Styled::right_0, Styled::left_0)
                        .w(px(1.0))
                        .bg(separator),
                );
            }
            previous_checked = checked;
            let content = div()
                .flex()
                .when(rtl, Styled::flex_row_reverse)
                .min_w(px(0.0))
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .px(padding)
                .overflow_hidden()
                .whitespace_nowrap();
            let content =
                if let Some(view) = option.content {
                    content.child(view)
                } else {
                    content
                        .children(option.icon.map(|icon| {
                            div().flex_shrink_0().child(Icon::new(icon).size(px(16.0)))
                        }))
                        .children(option.label.map(|label| {
                            div()
                                .min_w(px(0.0))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(if intrinsic {
                                    label.into_any_element()
                                } else {
                                    ellipsized_text(label).into_any_element()
                                })
                        }))
                };
            option_element = option_element.child(content);
            let tooltip = option
                .tooltip
                .map(|tooltip| (format!("{id}-option-{}-tooltip", option.value), tooltip));
            if let Some(handle) = handle {
                let select = navigation.clone();
                let value = option.value;
                let key_select = select.clone();
                let key_value = value.clone();
                option_element = on_space_release(
                    option_element,
                    &motion,
                    |m| &mut m.space_pressed,
                    &handle,
                    move |window, cx| key_select.select(&key_value, window, cx),
                );
                option_element =
                    keyboard_focus_ring(option_element, &handle, focus, px(-1.0), window, cx)
                        .on_hover(move |hovered, window, cx| {
                            motion.update(cx, |motion, _| motion.hovered = *hovered);
                            window.refresh();
                        })
                        .on_change(move |_, event, window, cx| {
                            if matches!(event, ClickEvent::Keyboard(_)) {
                                return;
                            }
                            window.focus(&handle, cx);
                            select.select(&value, window, cx);
                        });
                if !checked {
                    option_element = option_element.cursor_pointer();
                }
            } else {
                option_element = option_element.cursor_default();
            }

            root = if let Some((id, tooltip)) = tooltip {
                let tooltip = match tooltip {
                    SegmentTooltip::Text(text) => Tooltip::new(text),
                    SegmentTooltip::View(view) => Tooltip::from_content(move || view.clone()),
                };
                root.child(tooltip.trigger(id, option_element))
            } else {
                root.child(option_element)
            };
        }
        root.a11y_disabled(disabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

    #[gpui::test]
    fn space_selects_on_release_and_arrows_skip_disabled_segments(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;
        struct Form(Rc<RefCell<Vec<SharedString>>>);
        impl Render for Form {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let changes = self.0.clone();
                SegmentedRadioGroup::new("filter")
                    .accessibility_label("Filter")
                    .options(vec![
                        SegmentedRadioGroupOption::icon_only("info", IconName::CircleInfoFill)
                            .accessibility_label("Information"),
                        SegmentedRadioGroupOption::new("disabled", "Unavailable").disabled(true),
                        SegmentedRadioGroupOption::new("all", "All"),
                    ])
                    .on_change(move |value, _, _| changes.borrow_mut().push(value))
            }
        }
        cx.update(crate::init);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let (_, cx) = cx.add_window_view(|_, _| Form(changes.clone()));
        cx.update(|window, _| window.activate_window());
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        for key in ["enter", "space"] {
            cx.simulate_keystrokes(key);
            assert!(changes.borrow().is_empty());
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse(key).unwrap(),
            });
            cx.run_until_parked();
        }
        assert_eq!(*changes.borrow(), ["info"]);
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        for property in [
            r#""role": "RadioGroup""#,
            r#""label": "Filter""#,
            r#""label": "Information""#,
            r#""selected": true"#,
            r#""size_of_set": 3"#,
        ] {
            assert!(tree.contains(property), "{tree}");
        }
        cx.simulate_keystrokes("right right");
        assert_eq!(*changes.borrow(), ["info", "all", "info"]);
    }

    #[gpui::test]
    fn segment_fit_beside_a_fixed_label(cx: &mut gpui::TestAppContext) {
        struct Row(gpui::ScrollHandle, SegmentedRadioGroupWidth);
        impl Render for Row {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .id("row")
                    .flex()
                    .w(px(280.))
                    .overflow_x_scroll()
                    .track_scroll(&self.0)
                    .child(div().flex_shrink_0().w(px(80.)).child("Size xl"))
                    .child(
                        SegmentedRadioGroup::new("sizes")
                            .width(self.1)
                            .size(SegmentedRadioGroupSize::Xl)
                            .options(
                                ["First value", "Second value", "Third value"]
                                    .map(|name| SegmentedRadioGroupOption::new(name, name))
                                    .into_iter()
                                    .collect(),
                            ),
                    )
            }
        }
        cx.update(crate::init);
        for width in [
            SegmentedRadioGroupWidth::Auto,
            SegmentedRadioGroupWidth::Max,
        ] {
            let scroll = gpui::ScrollHandle::new();
            let (_, cx) = cx.add_window_view(|_, _| Row(scroll.clone(), width));
            cx.run_until_parked();
            assert_eq!(scroll.max_offset().x, px(0.), "{width:?}");
        }
    }

    struct Picker {
        scroll: gpui::ScrollHandle,
        direction: crate::theme::Direction,
        selected: SharedString,
    }

    impl Render for Picker {
        fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
            use crate::{ScrollAxes, ScrollContainer, ThemeProvider};
            let picker = cx.weak_entity();
            ThemeProvider::new(Theme::light())
                .direction(self.direction)
                .child(
                    div().w(px(140.)).child(
                        ScrollContainer::new("picker-scroll")
                            .axes(ScrollAxes::Horizontal)
                            .with_scroll_handle(self.scroll.clone())
                            .child(
                                SegmentedRadioGroup::new("picker")
                                    .width(SegmentedRadioGroupWidth::Intrinsic)
                                    .value(self.selected.clone())
                                    .options(
                                        ["Body", "Caption", "Header", "Display", "Code Inline"]
                                            .into_iter()
                                            .map(|label| {
                                                SegmentedRadioGroupOption::new(label, label)
                                            })
                                            .collect(),
                                    )
                                    .on_change(move |value, _, cx| {
                                        let _ = picker.update(cx, |picker, cx| {
                                            picker.selected = value;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    ),
                )
        }
    }

    #[gpui::test]
    fn segment_reveal_on_keyboard_wrap(cx: &mut gpui::TestAppContext) {
        use crate::theme::Direction;
        cx.update(crate::init);
        for direction in [Direction::Ltr, Direction::Rtl] {
            let scroll = gpui::ScrollHandle::new();
            let (picker, cx) = cx.add_window_view(|_, _| Picker {
                direction,
                scroll: scroll.clone(),
                selected: "Body".into(),
            });
            for _ in 0..2 {
                cx.update(|window, cx| window.focus_next(cx));
                cx.run_until_parked();
            }
            let max = scroll.max_offset().x;
            assert!(max > px(0.0));
            let (prev, next, first, last) = if direction.is_rtl() {
                ("right", "left", -max, px(0.))
            } else {
                ("left", "right", px(0.), -max)
            };
            cx.simulate_keystrokes(prev);
            cx.update(|_, cx| assert_eq!(picker.read(cx).selected.as_ref(), "Code Inline"));
            assert_eq!(scroll.offset().x, last);
            cx.simulate_keystrokes(next);
            cx.update(|_, cx| assert_eq!(picker.read(cx).selected.as_ref(), "Body"));
            assert_eq!(scroll.offset().x, first);

            cx.update(|window, _| {
                scroll.set_offset(gpui::point(last, Pixels::ZERO));
                window.refresh();
            });
            cx.run_until_parked();
            assert_eq!(scroll.offset().x, last);
            cx.simulate_keystrokes(next);
            cx.update(|_, cx| assert_eq!(picker.read(cx).selected.as_ref(), "Caption"));
            assert_ne!(scroll.offset().x, last);
        }
    }

    #[test]
    fn sizes_match_the_scss() {
        let theme = Theme::light();
        for (size, name, height, padding, radius, variant) in [
            (
                SegmentedRadioGroupSize::S,
                "s",
                24.0,
                10.0,
                theme.radius.s,
                TextVariant::Body1,
            ),
            (
                SegmentedRadioGroupSize::M,
                "m",
                28.0,
                13.0,
                theme.radius.m,
                TextVariant::Body1,
            ),
            (
                SegmentedRadioGroupSize::L,
                "l",
                36.0,
                18.0,
                theme.radius.l,
                TextVariant::Body1,
            ),
            (
                SegmentedRadioGroupSize::Xl,
                "xl",
                44.0,
                25.0,
                theme.radius.xl,
                TextVariant::Body2,
            ),
        ] {
            assert_eq!(size.name(), name);
            assert_eq!(size.height(), px(height));
            assert_eq!(size.text_padding(), px(padding));
            assert_eq!(size.radius(&theme), radius);
            assert_eq!(size.text_variant(), variant);
        }
        assert_eq!(
            SegmentedRadioGroupSize::default(),
            SegmentedRadioGroupSize::M
        );
    }
}
