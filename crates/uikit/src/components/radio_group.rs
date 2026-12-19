//! Gravity [`RadioGroup`] — a set of mutually exclusive radio buttons.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `RadioGroup/RadioGroup.tsx` + `RadioGroup.scss`. The group
//! renders [`crate::Radio`] controls (with their shared `ControlLabel` layout) and owns the
//! spacing rules: horizontal options wrap and are 16px apart (20px for `xl`), and vertical
//! options are 8/12/16px apart depending on size.
//!
//! Options are Rust builders. The group has a single Tab stop and uses the arrow keys to move
//! focus and select an enabled option. Space selects the focused option. Use [`RadioGroup::value`]
//! to control selection or [`RadioGroup::default_value`] to set the initial local selection.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{RadioGroup, RadioGroupOption, RadioSize};
//! # fn build() -> impl gpui::IntoElement {
//! RadioGroup::new("plan")
//!     .options(vec![
//!         RadioGroupOption::new("basic", "Basic"),
//!         RadioGroupOption::new("pro", "Pro").disabled(true),
//!     ])
//!     .value("basic")
//!     .size(RadioSize::M)
//!     .on_change(|value, _window, _cx| println!("selected {value}"))
//! # }
//! ```

use std::rc::Rc;

use gpui::{
    App, ElementId, FocusHandle, IntoElement, KeyDownEvent, RenderOnce, SharedString, Styled,
    Window, div, prelude::*, px,
};

use gpui_base::A11yDisabledExt;

use crate::components::radio::{Radio, RadioSize};
use crate::styling::keyed_focus_handle;
use crate::theme::{Direction, direction as inline_direction};

pub(super) type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>;

/// The size of a radio group, mirroring Gravity's `RadioGroupSize` (a `RadioSize`).
pub type RadioGroupSize = RadioSize;

/// The layout direction of a radio group, mirroring Gravity's `direction` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RadioGroupDirection {
    /// Options in a row (`direction_horizontal`, the default).
    #[default]
    Horizontal,
    /// Options stacked vertically (`direction_vertical`).
    Vertical,
}

impl RadioGroupDirection {
    /// The Gravity CSS name (`"horizontal"` / `"vertical"`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// One option of a [`RadioGroup`], mirroring Gravity's `RadioGroupOption` (`ControlGroupOption`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioGroupOption {
    value: SharedString,
    label: Option<SharedString>,
    disabled: bool,
}

impl RadioGroupOption {
    /// An enabled option with a label (Gravity's `{value, content}` pair).
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: Some(label.into()),
            disabled: false,
        }
    }

    /// The option value reported to [`RadioGroup::on_change`].
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// The option label; `None` renders a radio without text.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Disables just this option (`option.disabled` in Gravity).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The option value.
    pub fn get_value(&self) -> &SharedString {
        &self.value
    }

    /// The option label.
    pub fn get_label(&self) -> Option<&SharedString> {
        self.label.as_ref()
    }

    /// Whether the option is disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }
}

/// A Gravity radio group.
#[derive(Clone, IntoElement)]
pub struct RadioGroup {
    id: SharedString,
    options: Vec<RadioGroupOption>,
    accessibility_label: Option<SharedString>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    size: RadioGroupSize,
    direction: RadioGroupDirection,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl RadioGroup {
    /// An empty radio group with `id` (used to derive each radio's element id).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            accessibility_label: None,
            value: None,
            default_value: None,
            size: RadioSize::M,
            direction: RadioGroupDirection::Horizontal,
            disabled: false,
            on_change: None,
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// The options, in display order (`options` prop).
    pub fn options(mut self, options: Vec<RadioGroupOption>) -> Self {
        self.options = options;
        self
    }

    /// The controlled selection (`value` prop).
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Starts a locally managed selection (Gravity's `defaultValue`). A controlled value takes precedence.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// The option size (`m`, `l` or `xl`; Gravity's default is `m`).
    pub fn size(mut self, size: RadioGroupSize) -> Self {
        self.size = size;
        self
    }

    /// Horizontal (default) or vertical option layout.
    pub fn direction(mut self, direction: RadioGroupDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Shorthand for `.direction(RadioGroupDirection::Vertical)`.
    pub fn vertical(self) -> Self {
        self.direction(RadioGroupDirection::Vertical)
    }

    /// Disables every option (`disabled` prop). Options can also be disabled individually.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the newly selected value. Not called while the group or the option is disabled.
    pub fn on_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Alias for [`RadioGroup::on_change`], matching Gravity's `onUpdate` prop name.
    pub fn on_update(
        self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change(handler)
    }

    /// The gap between options (`RadioGroup.scss` margin rules).
    fn option_gap(self: &Self) -> gpui::Pixels {
        match self.direction {
            RadioGroupDirection::Horizontal => match self.size {
                RadioSize::M | RadioSize::L => gpui::px(16.0),
                RadioSize::Xl => gpui::px(20.0),
            },
            RadioGroupDirection::Vertical => match self.size {
                RadioSize::M => gpui::px(8.0),
                RadioSize::L => gpui::px(12.0),
                RadioSize::Xl => gpui::px(16.0),
            },
        }
    }
}

pub(super) fn resolve_group_selection(
    id: &SharedString,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    window: &mut Window,
    cx: &mut App,
) -> (Option<SharedString>, Option<ChangeHandler>) {
    if value.is_some() {
        return (value, on_change);
    }
    let key = ElementId::Name(format!("{id}-radio-selection").into());
    let value = window.use_keyed_state(key, cx, |_, _| default_value);
    let current = value.read(cx).clone();
    let update = Rc::new(
        move |selection: SharedString, window: &mut Window, cx: &mut App| {
            value.update(cx, |value, cx| {
                *value = Some(selection.clone());
                cx.notify();
            });
            window.refresh();
            if let Some(on_change) = &on_change {
                on_change(selection, window, cx);
            }
        },
    );
    (current, Some(update))
}

pub(super) struct RadioNavigation {
    handles: Vec<Option<FocusHandle>>,
    values: Vec<SharedString>,
    selected: Option<SharedString>,
    on_change: Option<ChangeHandler>,
}

impl RadioNavigation {
    pub(super) fn new<'a>(
        id: &SharedString,
        options: impl Iterator<Item = (&'a SharedString, bool)>,
        selected: Option<SharedString>,
        on_change: Option<ChangeHandler>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let (handles, values): (Vec<_>, Vec<_>) = options
            .map(|(value, disabled)| {
                let handle =
                    (!disabled).then(|| keyed_focus_handle(option_id(id, value), window, cx).0);
                (handle, value.clone())
            })
            .unzip();
        let focused = handles.iter().position(|handle| {
            handle
                .as_ref()
                .is_some_and(|handle| handle.is_focused(window))
        });
        let tab_stop = focused.or_else(|| {
            preferred_tab_stop(
                &values,
                handles.iter().map(Option::is_some),
                selected.as_ref(),
            )
        });
        let handles = handles
            .into_iter()
            .enumerate()
            .map(|(index, handle)| handle.map(|handle| handle.tab_stop(tab_stop == Some(index))))
            .collect();

        Self {
            handles,
            values,
            selected,
            on_change,
        }
    }

    pub(super) fn handle(&self, index: usize) -> Option<FocusHandle> {
        self.handles[index].clone()
    }

    pub(super) fn select(&self, option: &SharedString, window: &mut Window, cx: &mut App) {
        if self.selected.as_ref() != Some(option)
            && let Some(handler) = &self.on_change
        {
            handler(option.clone(), window, cx);
        }
    }

    pub(super) fn bind_group(
        self: &Rc<Self>,
        container: gpui::Div,
        id: SharedString,
        label: Option<SharedString>,
        horizontal: bool,
        direction: Direction,
    ) -> gpui::Stateful<gpui::Div> {
        let navigation = self.clone();
        container
            .id(id)
            .role(gpui::Role::RadioGroup)
            .aria_orientation(if horizontal {
                gpui::accesskit::Orientation::Horizontal
            } else {
                gpui::accesskit::Orientation::Vertical
            })
            .when_some(label, |group, label| group.aria_label(label))
            .on_key_down(move |event, window, cx| {
                navigation.on_directional_key_down(event, direction, window, cx)
            })
    }

    fn on_directional_key_down(
        &self,
        event: &KeyDownEvent,
        direction: Direction,
        window: &mut Window,
        cx: &mut App,
    ) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let backwards = match event.keystroke.key.as_str() {
            "left" => !direction.is_rtl(),
            "right" => direction.is_rtl(),
            "up" => true,
            "down" => false,
            _ => return,
        };
        let Some(current) = self.handles.iter().position(|handle| {
            handle
                .as_ref()
                .is_some_and(|handle| handle.is_focused(window))
        }) else {
            return;
        };
        window.prevent_default();
        cx.stop_propagation();
        if let Some(next) = next_radio(current, self.handles.len(), backwards, |i| {
            self.handles[i].is_some()
        }) && let Some(handle) = &self.handles[next]
        {
            window.focus(handle, cx);
            self.select(&self.values[next], window, cx);
        }
    }
}

pub(super) fn option_id(group: &SharedString, value: &SharedString) -> ElementId {
    ElementId::Name(format!("{group}-{value}").into())
}

fn preferred_tab_stop(
    options: &[SharedString],
    enabled: impl Iterator<Item = bool>,
    selected: Option<&SharedString>,
) -> Option<usize> {
    let mut first = None;
    for (index, (value, enabled)) in options.iter().zip(enabled).enumerate() {
        if enabled {
            if selected == Some(value) {
                return Some(index);
            }
            first.get_or_insert(index);
        }
    }
    first
}

fn next_radio(
    current: usize,
    count: usize,
    backwards: bool,
    is_enabled: impl Fn(usize) -> bool,
) -> Option<usize> {
    (1..count)
        .map(|step| {
            if backwards {
                (current + count - step) % count
            } else {
                (current + step) % count
            }
        })
        .find(|&index| is_enabled(index))
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let gap = self.option_gap();
        let Self {
            id,
            options,
            accessibility_label,
            value,
            default_value,
            size,
            direction,
            disabled,
            on_change,
        } = self;

        let (value, on_change) =
            resolve_group_selection(&id, value, default_value, on_change, window, cx);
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
        let inline_direction = inline_direction(cx);
        let horizontal = direction == RadioGroupDirection::Horizontal;
        let option_count = options.len();
        let container = match direction {
            RadioGroupDirection::Horizontal => {
                let row_gap = match size {
                    RadioSize::M => px(2.0),
                    RadioSize::L => px(6.0),
                    RadioSize::Xl => px(0.0),
                };
                div()
                    .flex()
                    .flex_wrap()
                    .flex_row()
                    .when(inline_direction.is_rtl(), |row| row.flex_row_reverse())
                    .items_center()
                    .gap_y(row_gap)
            }
            RadioGroupDirection::Vertical => div().flex().flex_col().gap(gap),
        };
        let mut container = navigation.bind_group(
            container,
            id.clone(),
            accessibility_label,
            horizontal,
            inline_direction,
        );

        for (index, option) in options.into_iter().enumerate() {
            let selected = value.as_ref().is_some_and(|value| *value == option.value);
            let option_disabled = disabled || option.disabled;
            let element_id = format!("{id}-{}", option.value);
            let select = navigation.clone();
            let option_value = option.value.clone();
            let mut radio = Radio::new(element_id)
                .size(size)
                .checked(selected)
                .disabled(option_disabled)
                .set_position(index + 1, option_count)
                .group_focus(navigation.handle(index))
                .on_change(move |_, window, cx| select.select(&option_value, window, cx));
            if let Some(label) = option.label {
                radio = radio.label(label);
            }
            container = if horizontal {
                container.child(
                    div()
                        .flex_shrink_0()
                        .max_w_full()
                        .when(index + 1 < option_count, |option| {
                            if inline_direction.is_rtl() {
                                option.ml(gap)
                            } else {
                                option.mr(gap)
                            }
                        })
                        .child(radio),
                )
            } else {
                container.child(radio)
            };
        }
        container.a11y_disabled(disabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::px;

    fn option(value: &'static str) -> RadioGroupOption {
        RadioGroupOption::new(value, value)
    }

    #[gpui::test]
    fn rtl_group_skips_disabled_options_and_has_one_tab_stop(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;
        struct Form(Rc<RefCell<Vec<SharedString>>>);
        impl gpui::Render for Form {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let changes = self.0.clone();
                let standalone = self.0.clone();
                crate::ThemeProvider::mode(crate::ThemeMode::Light)
                    .direction(Direction::Rtl)
                    .child(
                        RadioGroup::new("plans")
                            .accessibility_label("Plans")
                            .options(vec![
                                option("a"),
                                option("b").disabled(true),
                                option("c"),
                                option("d"),
                            ])
                            .default_value("a")
                            .on_change(move |value, _, _| changes.borrow_mut().push(value)),
                    )
                    .child(
                        Radio::new("single")
                            .label("Single")
                            .on_change(move |_, _, _| {
                                standalone.borrow_mut().push("single".into())
                            }),
                    )
            }
        }
        cx.update(crate::init);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let (_, cx) = cx.add_window_view(|_, _| Form(changes.clone()));
        cx.update(|window, _| window.activate_window());
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        for property in [
            r#""role": "RadioGroup""#,
            r#""label": "Plans""#,
            r#""role": "RadioButton""#,
            r#""selected": true"#,
            r#""size_of_set": 4"#,
            r#""position_in_set": 3"#,
        ] {
            assert!(tree.contains(property), "{tree}");
        }
        let tab = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
        };
        tab(cx);
        cx.simulate_keystrokes("left right up down");
        assert_eq!(*changes.borrow(), ["c", "a", "d", "a"]);
        cx.simulate_keystrokes("space");
        tab(cx);
        let release = |cx: &mut gpui::VisualTestContext| {
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse("space").unwrap(),
            })
        };
        release(cx);
        assert_eq!(changes.borrow().len(), 4);
        for _ in 0..2 {
            cx.simulate_keystrokes("space");
            release(cx);
            cx.run_until_parked();
        }
        assert_eq!(*changes.borrow(), ["c", "a", "d", "a", "single"]);
    }

    #[test]
    fn horizontal_gaps_match_the_scss() {
        let group = |size| RadioGroup::new("g").size(size).options(vec![option("a")]);
        assert_eq!(group(RadioSize::M).option_gap(), px(16.0));
        assert_eq!(group(RadioSize::L).option_gap(), px(16.0));
        assert_eq!(group(RadioSize::Xl).option_gap(), px(20.0));
    }

    #[test]
    fn vertical_gaps_match_the_scss() {
        let group = |size| {
            RadioGroup::new("g")
                .size(size)
                .vertical()
                .options(vec![option("a")])
        };
        assert_eq!(group(RadioSize::M).option_gap(), px(8.0));
        assert_eq!(group(RadioSize::L).option_gap(), px(12.0));
        assert_eq!(group(RadioSize::Xl).option_gap(), px(16.0));
    }

    #[test]
    fn tab_stop_prefers_selected_then_first_enabled() {
        let options = ["a".into(), "b".into(), "c".into()];
        assert_eq!(
            preferred_tab_stop(&options, [true, true, false].into_iter(), None),
            Some(0)
        );
        assert_eq!(
            preferred_tab_stop(&options, [true, true, false].into_iter(), Some(&options[1])),
            Some(1)
        );
        assert_eq!(
            preferred_tab_stop(&options, [true, true, false].into_iter(), Some(&options[2])),
            Some(0)
        );
        assert_eq!(
            preferred_tab_stop(&options, [false, false, false].into_iter(), None),
            None
        );
    }

    #[test]
    fn arrows_wrap_and_skip_disabled_options() {
        let enabled = |index| index != 1;
        assert_eq!(next_radio(0, 3, false, enabled), Some(2));
        assert_eq!(next_radio(2, 3, false, enabled), Some(0));
        assert_eq!(next_radio(0, 3, true, enabled), Some(2));
        assert_eq!(next_radio(2, 3, true, enabled), Some(0));
        assert_eq!(next_radio(2, 3, true, |index| index == 2), None);
    }
}
