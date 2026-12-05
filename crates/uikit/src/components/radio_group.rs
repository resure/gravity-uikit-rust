//! Gravity [`RadioGroup`] — a controlled set of mutually exclusive radio buttons.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `RadioGroup/RadioGroup.tsx` + `RadioGroup.scss`. The group
//! renders [`crate::Radio`] controls (with their shared `ControlLabel` layout) and owns the
//! spacing rules: horizontal options are 16px apart (20px for `xl`), vertical options are 8/12/16px
//! apart depending on size.
//!
//! Deliberate deviations from the web component:
//! * controlled only — pass [`RadioGroup::value`] and handle [`RadioGroup::on_change`]; there is no
//!   uncontrolled `defaultValue`;
//! * options are declared with [`RadioGroupOption`] values instead of JSX children;
//! * like a native radio group, only the selected option (or the first enabled one when nothing is
//!   selected) is a Tab stop. Arrow-key navigation between options is **not** implemented yet:
//!   desktop users Tab into the group and press `Space` to select the focused radio. This is the
//!   documented interaction gap with the web component.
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

use gpui::{App, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*};

use crate::components::radio::{Radio, RadioSize};

type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>;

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
    value: Option<SharedString>,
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
            value: None,
            size: RadioSize::M,
            direction: RadioGroupDirection::Horizontal,
            disabled: false,
            on_change: None,
        }
    }

    /// The options, in display order (`options` prop).
    pub fn options(mut self, options: Vec<RadioGroupOption>) -> Self {
        self.options = options;
        self
    }

    /// The currently selected value (`value` prop). `None` means nothing is selected.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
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
    pub fn on_change(mut self, handler: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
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

    /// The index of the single tab stop: the selected enabled option, else the first enabled one.
    fn tab_stop_index(&self) -> Option<usize> {
        let enabled = |option: &RadioGroupOption| !self.disabled && !option.disabled;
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

impl RenderOnce for RadioGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let gap = self.option_gap();
        let tab_stop_index = self.tab_stop_index();
        let Self {
            id,
            options,
            value,
            size,
            direction,
            disabled,
            on_change,
        } = self;

        let mut container = match direction {
            RadioGroupDirection::Horizontal => div().flex().flex_row().items_center().gap(gap),
            RadioGroupDirection::Vertical => div().flex().flex_col().gap(gap),
        };

        for (index, option) in options.into_iter().enumerate() {
            let selected = value
                .as_ref()
                .is_some_and(|value| *value == option.value);
            let option_disabled = disabled || option.disabled;
            let tab_stop = tab_stop_index == Some(index);
            let element_id = format!("{id}-{}", option.value);
            let handler = on_change.clone();
            let option_value = option.value.clone();
            let mut radio = Radio::new(element_id)
                .size(size)
                .checked(selected)
                .disabled(option_disabled)
                .tab_stop(tab_stop)
                .on_change(move |_, window, cx| {
                    if let Some(handler) = &handler {
                        handler(option_value.clone(), window, cx);
                    }
                });
            if let Some(label) = option.label {
                radio = radio.label(label);
            }
            container = container.child(radio);
        }
        container
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::px;

    fn option(value: &'static str) -> RadioGroupOption {
        RadioGroupOption::new(value, value)
    }

    #[test]
    fn horizontal_gaps_match_the_scss() {
        let group = |size| {
            RadioGroup::new("g")
                .size(size)
                .options(vec![option("a")])
        };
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
    fn tab_stop_prefers_the_selected_enabled_option() {
        let options = vec![
            option("a"),
            option("b"),
            RadioGroupOption::new("c", "c").disabled(true),
        ];
        let group = RadioGroup::new("g").options(options.clone());
        assert_eq!(group.tab_stop_index(), Some(0));

        let group = group.clone().value("b");
        assert_eq!(group.tab_stop_index(), Some(1));

        // A selected-but-disabled option is not a tab stop.
        let group = group.value("c");
        assert_eq!(group.tab_stop_index(), Some(0));

        let group = RadioGroup::new("g")
            .options(options)
            .disabled(true);
        assert_eq!(group.tab_stop_index(), None);
    }
}
