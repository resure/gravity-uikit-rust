//! Gravity UI’s numeric text field with increment and decrement controls.

use std::{cell::Cell, rc::Rc};

use gpui::Focusable as _;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::*, px,
};

use crate::components::text_input::{
    TextInput, TextInputFilter, TextInputPin, TextInputSize, TextInputState, TextInputView,
};
use crate::icons::{Icon, IconName};
use crate::styling::{CornerRadii, h_flex, v_flex};
use crate::theme::{ActiveTheme, direction};
use crate::{
    Alert, AlertTheme, Button, ButtonSize, ButtonStyleOverrides, ButtonView, ButtonWidth, Popover,
    PopupPlacement,
};

type NumberChangeHandler = Rc<dyn Fn(&Option<f64>, &mut Window, &mut App)>;

/// A Gravity number input: a text field with a stepper column on the right.
#[derive(IntoElement)]
pub struct NumberInput {
    id: SharedString,
    value: Option<Option<f64>>,
    default_value: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    step: Option<f64>,
    shift_multiplier: f64,
    allow_decimal: bool,
    size: TextInputSize,
    view: TextInputView,
    pin: TextInputPin,
    placeholder: SharedString,
    label: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    hint: Option<SharedString>,
    error_message: Option<SharedString>,
    invalid: bool,
    error_inside: bool,
    clearable: bool,
    start_content: Option<AnyElement>,
    end_content: Option<AnyElement>,
    disabled: bool,
    read_only: bool,
    hidden_controls: bool,
    on_change: Option<NumberChangeHandler>,
    on_submit: Option<NumberChangeHandler>,
}

impl std::fmt::Debug for NumberInput {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("NumberInput")
            .field("id", &self.id)
            .field("value", &self.value)
            .field("min", &self.min)
            .field("max", &self.max)
            .field("step", &self.step)
            .finish_non_exhaustive()
    }
}

impl NumberInput {
    /// A number input with the given id (used for its keyed editing state).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            min: None,
            max: None,
            step: None,
            shift_multiplier: 10.0,
            allow_decimal: false,
            size: TextInputSize::M,
            view: TextInputView::Normal,
            pin: TextInputPin::RoundRound,
            placeholder: SharedString::default(),
            label: None,
            accessibility_label: None,
            hint: None,
            error_message: None,
            invalid: false,
            error_inside: false,
            clearable: false,
            start_content: None,
            end_content: None,
            disabled: false,
            read_only: false,
            hidden_controls: false,
            on_change: None,
            on_submit: None,
        }
    }

    /// The value; `None` is an empty field (Gravity `value?: number | null`).
    pub fn value(mut self, value: Option<f64>) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, value: Option<f64>) -> Self {
        self.default_value = value;
        self
    }

    /// The minimum allowed value (clamped on blur and when stepping).
    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    /// The maximum allowed value (clamped on blur and when stepping).
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    /// The increment/decrement step used by the arrows and the Up/Down keys (default `1`).
    pub fn step(mut self, step: f64) -> Self {
        self.step = Some(step);
        self
    }

    /// The step multiplier while Shift is held (Gravity `shiftMultiplier`, default `10`).
    pub fn shift_multiplier(mut self, multiplier: f64) -> Self {
        self.shift_multiplier = multiplier;
        self
    }

    /// Allow fractional values (Gravity `allowDecimal`).
    pub fn allow_decimal(mut self, allow_decimal: bool) -> Self {
        self.allow_decimal = allow_decimal;
        self
    }

    /// The control size.
    pub fn size(mut self, size: TextInputSize) -> Self {
        self.size = size;
        self
    }

    /// The border view.
    pub fn view(mut self, view: TextInputView) -> Self {
        self.view = view;
        self
    }

    /// The corner treatment.
    pub fn pin(mut self, pin: TextInputPin) -> Self {
        self.pin = pin;
        self
    }

    /// The placeholder shown while the field is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// An inline label rendered before the value.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Note/help text rendered below the field.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn error_inside(mut self, error_inside: bool) -> Self {
        self.error_inside = error_inside;
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    pub fn start_content(mut self, content: impl IntoElement) -> Self {
        self.start_content = Some(content.into_any_element());
        self
    }

    pub fn end_content(mut self, content: impl IntoElement) -> Self {
        self.end_content = Some(content.into_any_element());
        self
    }

    /// Marks the field as invalid and shows the message below it.
    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.invalid = true;
        self.error_message = Some(message.into());
        self
    }

    /// Hides the increment/decrement arrows (Gravity `hiddenControls`).
    pub fn hidden_controls(mut self, hidden: bool) -> Self {
        self.hidden_controls = hidden;
        self
    }

    /// Disabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Read-only state.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Called with the parsed value whenever the user changes it (`None` = empty input).
    pub fn on_change(
        mut self,
        handler: impl Fn(&Option<f64>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called when the user presses Enter (`None` = empty/partial input).
    pub fn on_submit(
        mut self,
        handler: impl Fn(&Option<f64>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    fn config(&self) -> NumberConfig {
        let (mut min, mut max) = (self.min, self.max);
        if let (Some(lower), Some(upper)) = (min, max)
            && lower > upper
        {
            (min, max) = (max, min);
        }
        let step = normalize_number(self.step.map(f64::abs), self.allow_decimal)
            .filter(|value| *value != 0.0)
            .unwrap_or(1.0);
        let shift_multiplier = normalize_number(Some(self.shift_multiplier), self.allow_decimal)
            .filter(|value| *value != 0.0)
            .unwrap_or(10.0);
        NumberConfig {
            min: min.filter(|value| value.is_finite() && *value >= -MAX_SAFE_INTEGER),
            max: max.filter(|value| value.is_finite() && *value <= MAX_SAFE_INTEGER),
            step,
            shift_multiplier,
            snap_on_blur: !self.allow_decimal || self.step.is_some_and(|value| value != 0.0),
            has_controls: !self.hidden_controls,
        }
    }
}

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NumberConfig {
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    shift_multiplier: f64,
    pub(crate) snap_on_blur: bool,
    pub(crate) has_controls: bool,
}

impl NumberConfig {
    pub(crate) fn accessible_field(
        self,
        field: gpui::Stateful<gpui::Div>,
        state: &gpui::Entity<TextInputState>,
        value: Option<f64>,
        editable: bool,
    ) -> gpui::Stateful<gpui::Div> {
        let mut field = field
            .aria_numeric_value_step(self.step)
            .when_some(self.min, |field, min| field.aria_min_numeric_value(min))
            .when_some(self.max, |field, max| field.aria_max_numeric_value(max))
            .when_some(value, |field, value| field.aria_numeric_value(value));
        if editable {
            for (action, steps) in [
                (gpui::accesskit::Action::Increment, 1),
                (gpui::accesskit::Action::Decrement, -1),
            ] {
                let state = state.clone();
                field = field.on_a11y_action(action, move |_, window, cx| {
                    state.update(cx, |state, cx| state.step_by(steps, false, window, cx));
                });
            }
        }
        field
    }

    pub(crate) fn step_by(self, value: f64, steps: i32, shift: bool) -> Option<f64> {
        let up = steps > 0;
        if steps == 0
            || (up && value >= self.max.unwrap_or(MAX_SAFE_INTEGER))
            || (!up && value <= self.min.unwrap_or(-MAX_SAFE_INTEGER))
        {
            return None;
        }
        let multiplier = if shift { self.shift_multiplier } else { 1.0 };
        Some(self.clamp(value + self.step * multiplier * f64::from(steps), Some(up)))
    }

    pub(crate) fn bound(self, upper: bool) -> Option<f64> {
        if upper {
            self.max.map(|max| self.clamp(max, None))
        } else {
            self.min
        }
    }

    pub(crate) fn clamp(self, value: f64, stepping_up: Option<bool>) -> f64 {
        let min = self.min.unwrap_or(-MAX_SAFE_INTEGER);
        let max = self.max.unwrap_or(MAX_SAFE_INTEGER);
        let base = self.min.unwrap_or(0.0);
        let clamped = step_precision(value, self.step).max(min).min(max);
        if value.fract() != 0.0 || self.step.fract() != 0.0 {
            return clamped;
        }
        let lower = base + ((clamped - base) / self.step).floor() * self.step;
        if lower == clamped {
            return clamped;
        }
        let upper = lower + self.step;
        let prefer_lower = stepping_up.unwrap_or(upper - clamped > clamped - lower);
        if (upper > max || prefer_lower) && lower >= min {
            lower
        } else if upper <= max {
            upper
        } else {
            step_precision(clamped, self.step)
        }
    }
}

fn normalize_number(value: Option<f64>, allow_decimal: bool) -> Option<f64> {
    value
        .filter(|value| value.is_finite())
        .map(|value| if allow_decimal { value } else { value.floor() })
}

fn step_precision(value: f64, step: f64) -> f64 {
    let decimals = step
        .to_string()
        .split_once('.')
        .map_or(0, |(_, digits)| digits.len());
    if decimals == 0 {
        return value.round();
    }
    if decimals > 100 || !value.is_finite() || value.abs() >= 1e21 {
        return value;
    }
    let absolute = value.abs();
    let half_steps = absolute * 2f64.powi(decimals as i32 + 1);
    let next = absolute.next_up();
    let rounded = if half_steps % 2.0 == 1.0 && next - absolute < 10f64.powi(-(decimals as i32)) {
        // JavaScript's toFixed rounds exact decimal ties away from zero.
        next
    } else {
        absolute
    };
    format!("{rounded:.decimals$}")
        .parse::<f64>()
        .unwrap_or(absolute)
        .copysign(value)
}

pub(crate) fn format_number(value: f64) -> String {
    if value == 0.0 {
        "0".into()
    } else {
        value.to_string()
    }
}

pub(crate) fn parse_number(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|value| value.is_finite())
}

fn equivalent_edit(text: &str, value: Option<f64>) -> bool {
    match value {
        Some(value) => parse_number(text) == Some(value),
        None => !text.bytes().any(|byte| byte.is_ascii_digit()),
    }
}

/// The height of one arrow button for a control size (Gravity `--g-button-height`).
fn arrow_button_height(size: TextInputSize) -> Pixels {
    match size {
        TextInputSize::Xs => px(9.0),
        TextInputSize::S => px(11.0),
        TextInputSize::M => px(13.0),
        TextInputSize::L => px(17.0),
        TextInputSize::Xl => px(21.0),
    }
}

/// One arrow of the stepper: a flat icon button.
fn arrow_button(
    id: String,
    icon: IconName,
    enabled: bool,
    height: Pixels,
    corners: CornerRadii,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    Button::new(id)
        .size(ButtonSize::Xs)
        .view(ButtonView::FlatSecondary)
        .width(ButtonWidth::Max)
        .focusable(false)
        .disabled(!enabled)
        .accessibility_label(if icon == IconName::ChevronUp {
            "Increment"
        } else {
            "Decrement"
        })
        .start_icon(icon)
        .style_overrides(ButtonStyleOverrides {
            height: Some(height),
            corners: Some(corners),
            ..Default::default()
        })
        .on_click(on_click)
}

impl RenderOnce for NumberInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = self.config();
        let rtl = direction(cx).is_rtl();
        let theme = cx.theme().clone();
        let id = self.id.clone();
        let size = self.size;
        let initial_value =
            normalize_number(self.value.unwrap_or(self.default_value), self.allow_decimal);
        let state = window.use_keyed_state(
            ElementId::Name(format!("{id}-number-input-state").into()),
            cx,
            |_, cx| TextInputState::new(cx, initial_value.map(format_number).unwrap_or_default()),
        );

        if self.value.is_some() && !equivalent_edit(state.read(cx).value(), initial_value) {
            state.update(cx, |state, cx| {
                state.set_value(initial_value.map(format_number).unwrap_or_default(), cx);
            });
        }

        let value = Cell::new(parse_number(state.read(cx).value()));
        let on_change = self.on_change;
        let controlled = self.value.is_some();
        let mut input = TextInput::new(id.clone(), state.clone())
            .size(size)
            .view(self.view)
            .pin(self.pin)
            .placeholder(self.placeholder)
            .when_some(self.accessibility_label, |input, name| {
                input.accessibility_label(name)
            })
            .disabled(self.disabled)
            .read_only(self.read_only)
            .invalid(self.invalid)
            .clearable(self.clearable)
            .on_change(move |text, window, cx| {
                let parsed = parse_number(text);
                if (text.is_empty() || parsed.is_some())
                    && value.replace(parsed) != parsed
                    && let Some(handler) = &on_change
                {
                    handler(&parsed, window, cx);
                }
                if controlled {
                    window.refresh();
                }
            })
            .filter(TextInputFilter::Number {
                allow_decimal: self.allow_decimal,
            })
            .number_config(config);
        if let Some(handler) = self.on_submit {
            input =
                input.on_submit(move |text, window, cx| handler(&parse_number(text), window, cx));
        }
        if let Some(label) = self.label {
            input = input.label(label);
        }
        if let Some(hint) = self.hint {
            input = input.hint(hint);
        }
        if let Some(start) = self.start_content {
            input = input.start_content(start);
        }

        let mut trailing = h_flex()
            .when(rtl, |row| row.flex_row_reverse())
            .items_center();
        let mut has_trailing = self.end_content.is_some() || config.has_controls;
        if self.invalid
            && let Some(message) = self.error_message
        {
            if self.error_inside {
                has_trailing = true;
                let icon_size = if matches!(size, TextInputSize::Xs | TextInputSize::S) {
                    12.0
                } else {
                    16.0
                };
                trailing =
                    trailing.child(
                        Popover::new(format!("{id}-number-error"))
                            .placement(if rtl {
                                PopupPlacement::Left
                            } else {
                                PopupPlacement::Right
                            })
                            .arrow(true)
                            .max_width(px(300.0))
                            .trigger(div().text_color(theme.color.text_danger).child(
                                Icon::new(IconName::TriangleExclamation).size(px(icon_size)),
                            ))
                            .content(move |_, _| {
                                Alert::new("number-input-validation")
                                    .theme(AlertTheme::Clear)
                                    .message(message.clone())
                                    .into_any_element()
                            }),
                    );
            } else {
                input = input.error(message);
            }
        }
        if let Some(end) = self.end_content {
            let focus = state.clone();
            trailing = trailing.child(
                div()
                    .id(ElementId::Name(format!("{id}-number-end").into()))
                    .when(!self.disabled, |element| {
                        element.on_click(move |_, window, cx| {
                            if !focus.read(cx).is_focused(window)
                                && focus.read(cx).selected_range().is_empty()
                            {
                                focus.read(cx).focus_handle(cx).focus(window, cx);
                            }
                        })
                    })
                    .child(end),
            );
        }

        if config.has_controls {
            let enabled = !self.disabled && !self.read_only;
            let separator_color: gpui::Hsla = if self.view == TextInputView::Clear {
                gpui::Hsla::transparent_black()
            } else if self.invalid {
                theme.color.line_danger.into()
            } else {
                theme.color.line_generic.into()
            };
            let corners = if self.view == TextInputView::Clear {
                CornerRadii::none()
            } else {
                self.pin.corners(size, &theme).0
            };
            let mut up_corners = CornerRadii {
                top_right: corners.top_right,
                ..CornerRadii::none()
            };
            let mut down_corners = CornerRadii {
                bottom_right: corners.bottom_right,
                ..CornerRadii::none()
            };
            if rtl {
                std::mem::swap(&mut up_corners.top_left, &mut up_corners.top_right);
                std::mem::swap(
                    &mut down_corners.bottom_left,
                    &mut down_corners.bottom_right,
                );
            }
            let button_height = arrow_button_height(size);
            let up_state = state.clone();
            let up = arrow_button(
                format!("{id}-number-up"),
                IconName::ChevronUp,
                enabled,
                button_height,
                up_corners,
                move |event, window, cx| {
                    up_state.update(cx, |state, cx| {
                        state.focus(window, cx);
                        state.step_by(1, event.modifiers().shift, window, cx);
                    });
                },
            );
            let down = arrow_button(
                format!("{id}-number-down"),
                IconName::ChevronDown,
                enabled,
                button_height,
                down_corners,
                move |event, window, cx| {
                    state.update(cx, |state, cx| {
                        state.focus(window, cx);
                        state.step_by(-1, event.modifiers().shift, window, cx);
                    });
                },
            );
            trailing = trailing.child(
                v_flex()
                    .w(px(24.0))
                    .when(rtl, |arrows| {
                        arrows.mr(size.additional_content_padding()).border_r_1()
                    })
                    .when(!rtl, |arrows| {
                        arrows.ml(size.additional_content_padding()).border_l_1()
                    })
                    .flex_shrink_0()
                    .border_color(separator_color)
                    .child(up)
                    .child(div().w_full().h(px(1.0)).bg(separator_color))
                    .child(down),
            );
        }

        if has_trailing {
            input = input.end_content(trailing);
        }
        input
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn spin_button_exposes_keyboard_steps_and_bounds(cx: &mut gpui::TestAppContext) {
        struct Field(bool);
        impl gpui::Render for Field {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                NumberInput::new("quantity")
                    .accessibility_label("Quantity")
                    .hidden_controls(true)
                    .read_only(self.0)
                    .min(-5.0)
                    .max(10.0)
                    .allow_decimal(true)
                    .step(1.25)
                    .shift_multiplier(2.0)
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        let (field, cx) = cx.add_window_view(|_, _| Field(false));
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        let snapshot = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, _| window.debug_a11y_tree_json())
                .unwrap()
        };
        let tree = snapshot(cx);
        for property in [
            "SpinButton",
            "Quantity",
            "Increment",
            "Decrement",
            r#""min_numeric_value": -5.0"#,
            r#""max_numeric_value": 10.0"#,
            r#""numeric_value_step": 1.25"#,
        ] {
            assert!(tree.contains(property), "{property}: {tree}");
        }
        assert!(!tree.contains(r#""numeric_value":"#));
        for (key, expected) in [
            ("up", "1.25"),
            ("shift-up", "3.75"),
            ("down", "2.5"),
            ("end", "10.0"),
            ("up", "10.0"),
            ("home", "-5.0"),
            ("down", "-5.0"),
        ] {
            cx.simulate_keystrokes(key);
            cx.run_until_parked();
            let tree = snapshot(cx);
            assert!(
                tree.contains(&format!(r#""numeric_value": {expected}"#)),
                "{key}: {tree}"
            );
        }
        cx.update(|_, cx| {
            field.update(cx, |field, cx| {
                field.0 = true;
                cx.notify();
            })
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("up end");
        cx.run_until_parked();
        let tree = snapshot(cx);
        assert!(tree.contains(r#""numeric_value": -5.0"#));
        assert!(!tree.contains("Increment") && !tree.contains("Decrement"));
    }

    #[test]
    fn parses_partial_numbers() {
        assert_eq!(parse_number("42"), Some(42.0));
        assert_eq!(parse_number("-1.5"), Some(-1.5));
        assert_eq!(parse_number(""), None);
        assert_eq!(parse_number("-"), None);
        assert_eq!(parse_number("1."), Some(1.0));
        assert_eq!(parse_number("abc"), None);
    }

    #[test]
    fn normalizes_bounds_and_steps() {
        let config = NumberInput::new("n").min(10.0).max(0.0).step(0.0).config();
        assert_eq!(config.min, Some(0.0));
        assert_eq!(config.max, Some(10.0));
        assert_eq!(config.step, 1.0);
    }

    #[test]
    fn steps_on_the_minimum_anchored_grid() {
        let config = NumberInput::new("n").min(-2.0).max(10.0).step(5.0).config();
        assert_eq!(config.step_by(2.0, 1, false), Some(3.0));
        assert_eq!(config.step_by(4.0, -1, false), Some(3.0));
        assert_eq!(config.step_by(10.0, 1, false), None);
        assert_eq!(config.step_by(0.0, 1, true), Some(8.0));
        assert_eq!(config.bound(false), Some(-2.0));
        assert_eq!(config.bound(true), Some(8.0));
    }

    #[test]
    fn keeps_decimal_precision_and_skips_implicit_decimal_blur_clamping() {
        let input = NumberInput::new("n").allow_decimal(true).max(3.0);
        assert!(!input.config().snap_on_blur);
        let config = input.step(0.1).config();
        assert!(config.snap_on_blur);
        assert_eq!(config.step_by(0.2, 1, false), Some(0.3));
        assert_eq!(config.clamp(1.37, None), 1.4);
        assert_eq!(config.clamp(1.15, None), 1.1);
        assert_eq!(config.clamp(1.25, None), 1.3);
        assert_eq!(config.clamp(-1.25, None), -1.3);
        let large_value = 7_573_011_985_865_387.0;
        assert_eq!(step_precision(large_value, 1.25), large_value);
        let large_tie = 562_949_953_421_312.125;
        assert_eq!(step_precision(large_tie, 1.25), large_tie);
    }

    #[test]
    fn arrow_heights_match_gravity() {
        assert_eq!(arrow_button_height(TextInputSize::S), px(11.0));
        assert_eq!(arrow_button_height(TextInputSize::M), px(13.0));
        assert_eq!(arrow_button_height(TextInputSize::L), px(17.0));
        assert_eq!(arrow_button_height(TextInputSize::Xl), px(21.0));
    }
}
