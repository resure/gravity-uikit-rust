//! Gravity [`SegmentedRadioGroup`] — a segmented (button-group style) radio control.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `SegmentedRadioGroup/SegmentedRadioGroup.tsx`,
//! `SegmentedRadioGroupOption.tsx` and `SegmentedRadioGroup.scss`: `s`, `m`, `l` and `xl` sizes,
//! `auto`/`max` widths, per-option icons and `checked`/`disabled`/`hover`/`focus` states.
//! The option separators, radii and checked brand border are painted as regular elements instead
//! of the web component's `::before`/`::after` pseudo-elements.
//!
//! Deliberate deviations from the web component:
//! * controlled only — pass [`SegmentedRadioGroup::value`] and handle
//!   [`SegmentedRadioGroup::on_change`]; there is no uncontrolled `defaultValue`;
//! * per-option content is a label, an optional leading icon (16px) and nothing else — arbitrary
//!   React nodes are impossible in a Rust builder API;
//! * the focus outline (`outline: 2px solid line-misc; outline-offset: -1px` in Gravity) is painted
//!   as a 2px ring *around* the option because GPUI box shadows cannot be inset;
//! * the group uses a roving tab stop (only the selected, or first enabled, option is in the tab
//!   order) and Left/Right/Up/Down move the selection and focus, matching native radio-group
//!   behaviour; `Space` selects the focused option;
//! * [`SegmentedRadioGroupWidth::Auto`] is the default and enables the SCSS `width_auto` text
//!   truncation; Gravity's "no width" mode (which does not clip the text) is not exposed. The web
//!   root is `display: inline-flex` (shrink-wrap); GPUI has no inline layout, so `Auto` sets
//!   `align-self: flex-start` on the root, which reproduces the fit-content width inside a flex
//!   parent (a block-level parent still stretches the group).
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

use std::rc::Rc;

use gpui::{
    AlignSelf, App, BoxShadow, ElementId, FocusHandle, IntoElement, KeyDownEvent, Pixels, Point,
    RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::icons::{Icon, IconName};
use crate::styling::{CornerRadii, RoundCorners as _, keyed_focus_handle};
use crate::theme::{ActiveTheme, Theme};
use crate::typography::{TextStyled as _, TextVariant};

type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>;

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
    disabled: bool,
}

impl SegmentedRadioGroupOption {
    /// An enabled option with a text label.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: Some(label.into()),
            icon: None,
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
        self
    }

    /// A 16px leading icon (Gravity's `__option-text_icon`).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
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
    size: SegmentedRadioGroupSize,
    width: SegmentedRadioGroupWidth,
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
            size: SegmentedRadioGroupSize::M,
            width: SegmentedRadioGroupWidth::Auto,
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

    /// The index of the single tab stop: the selected enabled option, else the first enabled one.
    fn tab_stop_index(&self) -> Option<usize> {
        let enabled = |option: &SegmentedRadioGroupOption| !self.disabled && !option.disabled;
        if let Some(value) = self.value.as_ref() {
            if let Some(index) = self
                .options
                .iter()
                .position(|option| option.value == *value && enabled(option))
            {
                return Some(index);
            }
        }
        self.options.iter().position(enabled)
    }
}

impl RenderOnce for SegmentedRadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tab_stop_index = self.tab_stop_index();
        let Self {
            id,
            options,
            value,
            size,
            width,
            disabled,
            on_change,
        } = self;

        // Focus handles are keyed by the same element ids the options render with, so the arrow
        // keys can move focus between siblings.
        let option_ids: Vec<SharedString> = options
            .iter()
            .map(|option| format!("{id}-{}", option.value).into())
            .collect();
        let focus_handles: Vec<FocusHandle> = option_ids
            .iter()
            .enumerate()
            .map(|(index, option_id)| {
                let element_id = ElementId::Name(option_id.clone());
                keyed_focus_handle(element_id, window, cx)
                    .0
                    .tab_stop(tab_stop_index == Some(index))
            })
            .collect();
        let theme = cx.theme();
        let height = size.height();
        let radius = size.radius(theme);
        let padding = size.text_padding();
        let count = options.len();
        let focus_ring = focus_ring(theme);
        let values: Vec<SharedString> = options.iter().map(|option| option.value.clone()).collect();
        let option_disabled: Vec<bool> = options
            .iter()
            .map(|option| disabled || option.disabled)
            .collect();

        let mut root = div()
            .flex()
            .flex_row()
            .items_center()
            .font_sans(theme)
            .text_variant(size.text_variant(), theme);
        root = match width {
            SegmentedRadioGroupWidth::Auto => {
                // Gravity's root is `display: inline-flex`, i.e. the group shrinks to its
                // content. GPUI has no inline layout, so a flex item would stretch to the
                // parent's width; `align-self: flex-start` reproduces the shrink-wrap when the
                // parent is a flex container (the common case). A block-level parent still
                // stretches the group — GPUI has no inline-level boxes.
                root.style().align_self = Some(AlignSelf::FlexStart);
                root.max_w_full()
            }
            SegmentedRadioGroupWidth::Max => root.w_full(),
        };

        for (index, option) in options.into_iter().enumerate() {
            let checked = value.as_ref().is_some_and(|value| *value == option.value);
            let is_disabled = disabled || option.disabled;
            let first = index == 0;
            let last = index == count - 1;
            let previous_checked = index > 0
                && value
                    .as_ref()
                    .is_some_and(|value| *value == values[index - 1]);

            // `.g-segmented-radio-group__option` background and border. Gravity paints the border
            // in an `::after` pseudo-element; a normal 1px border reproduces it, with side borders
            // removed so adjacent options share a single line.
            let (background, text_color) = if is_disabled {
                if checked {
                    (
                        Some(theme.color.base_generic_accent),
                        theme.color.text_secondary,
                    )
                } else {
                    (Some(theme.color.base_generic), theme.color.text_hint)
                }
            } else if checked {
                (
                    Some(theme.color.base_selection),
                    theme.color.text_brand_heavy,
                )
            } else {
                (None, theme.color.text_complementary)
            };
            let border_color = if checked {
                if is_disabled {
                    theme.color.line_generic_accent
                } else {
                    theme.color.line_brand
                }
            } else {
                theme.color.line_generic
            };

            let corners = CornerRadii {
                top_left: if first { radius } else { px(0.0) },
                top_right: if last { radius } else { px(0.0) },
                bottom_right: if last { radius } else { px(0.0) },
                bottom_left: if first { radius } else { px(0.0) },
            };
            let icon = option.icon;
            let label = option.label;
            let value = values[index].clone();
            let option_handle = focus_handles[index].clone();

            let mut option_element = div()
                .id(ElementId::Name(option_ids[index].clone()))
                .relative()
                .flex()
                .flex_row()
                .flex_grow()
                .flex_shrink()
                .items_center()
                .justify_center()
                .h(height)
                .line_height(height)
                .text_size(size.text_variant().metrics(theme).font_size)
                .text_color(text_color)
                .border_color(border_color)
                .corners(corners)
                .overflow_hidden()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(8.0))
                        .px(padding)
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .children(icon.map(|icon| Icon::new(icon).size(px(16.0))))
                        .children(label.map(|label| {
                            div()
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .child(label)
                        })),
                );
            if let Some(background) = background {
                option_element = option_element.bg(background);
            }
            if checked {
                // The checked option always draws all four sides (`border-color: line-brand`).
                option_element = option_element.border_1();
            } else {
                option_element = option_element.border_t_1().border_b_1();
                if first {
                    option_element = option_element.border_l_1();
                }
                if last {
                    option_element = option_element.border_r_1();
                }
            }

            // The 1px separator between two options (`__option::before`); hidden next to the
            // checked option, exactly like the SCSS sibling rules.
            if index > 0 && !checked && !previous_checked {
                option_element = option_element.child(
                    div()
                        .absolute()
                        .top(px(1.0))
                        .bottom(px(1.0))
                        .left(px(0.0))
                        .w(px(1.0))
                        .bg(theme.color.line_generic),
                );
            }

            if !is_disabled {
                let ring = focus_ring.clone();
                option_element = option_element
                    .track_focus(&option_handle)
                    .cursor_pointer()
                    .focus(move |style| style.shadow(ring));
                let key_handler = on_change.clone();
                let key_values = values.clone();
                let key_disabled = option_disabled.clone();
                let key_handles = focus_handles.clone();
                option_element = option_element.on_key_down(move |event, window, cx| {
                    handle_option_key(
                        event,
                        index,
                        &key_values,
                        &key_disabled,
                        &key_handles,
                        disabled,
                        &key_handler,
                        window,
                        cx,
                    );
                });
                let click_handler = on_change.clone();
                let click_value = value.clone();
                let click_handle = option_handle.clone();
                option_element = option_element.on_click(move |_, window, cx| {
                    if checked {
                        return;
                    }
                    window.focus(&click_handle);
                    if let Some(handler) = &click_handler {
                        handler(click_value.clone(), window, cx);
                    }
                });
                if !checked {
                    // `.g-segmented-radio-group__option:not(checked):not(disabled):hover`.
                    let hover = theme.color.base_simple_hover;
                    let hover_text = theme.color.text_primary;
                    option_element =
                        option_element.hover(move |style| style.bg(hover).text_color(hover_text));
                }
            } else {
                option_element = option_element.cursor_default();
            }

            root = root.child(option_element);
        }
        root
    }
}

/// Handles `Space` (select) and the arrow keys (roving selection/focus) for one option.
#[allow(clippy::too_many_arguments)]
fn handle_option_key(
    event: &KeyDownEvent,
    index: usize,
    values: &[SharedString],
    option_disabled: &[bool],
    handles: &[FocusHandle],
    group_disabled: bool,
    on_change: &Option<ChangeHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    if event.is_held || event.keystroke.modifiers.modified() || group_disabled {
        return;
    }
    // `Space`/`Enter` activation is handled by GPUI's automatic click-on-keyup support: the
    // options are stateful, focusable elements with an `on_click` listener, so only the arrow keys
    // need explicit handling here (handling `Space` too would double-fire the callback).
    let count = values.len();
    if count == 0 {
        return;
    }
    let delta: isize = match event.keystroke.key.as_str() {
        "arrowright" | "arrowdown" => 1,
        "arrowleft" | "arrowup" => -1,
        _ => return,
    };
    let mut next = index;
    for _ in 0..count {
        next = (next as isize + delta).rem_euclid(count as isize) as usize;
        if !option_disabled[next] {
            break;
        }
    }
    if next == index || option_disabled[next] {
        return;
    }
    cx.stop_propagation();
    window.focus(&handles[next]);
    if let Some(handler) = on_change {
        handler(values[next].clone(), window, cx);
    }
}

/// The segmented focus outline: `outline: 2px solid var(--g-color-line-misc)` with offset -1.
/// GPUI paints it as a 2px ring around the option (see the module docs).
fn focus_ring(theme: &Theme) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: theme.color.line_misc.into(),
        offset: Point::new(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(2.0),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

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

    #[test]
    fn tab_stop_prefers_selected_then_first_enabled() {
        let options = vec![
            SegmentedRadioGroupOption::new("a", "A"),
            SegmentedRadioGroupOption::new("b", "B"),
            SegmentedRadioGroupOption::new("c", "C").disabled(true),
        ];
        let group = SegmentedRadioGroup::new("g").options(options.clone());
        assert_eq!(group.tab_stop_index(), Some(0));
        assert_eq!(group.clone().value("b").tab_stop_index(), Some(1));
        assert_eq!(group.clone().value("c").tab_stop_index(), Some(0));
        assert_eq!(
            SegmentedRadioGroup::new("g")
                .options(options)
                .disabled(true)
                .tab_stop_index(),
            None
        );
    }
}
