//! Gravity [`NumberInput`] — a text field with increment/decrement arrows.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `NumberInput/NumberInput.{tsx,scss}`,
//! `NumberInput/NumericArrows/*` and `NumberInput/utils.ts`: the numeric keyboard behaviour
//! (Up/Down step, Shift multiplies the step), the arrow buttons, min/max clamping, step snapping,
//! optional decimals and the same sizes/views/states as [`crate::TextInput`].
//!
//! # Model
//!
//! `NumberInput` is controlled: it owns the editing text in a [`TextInputState`] kept in window
//! keyed state and reports parsed `Option<f64>` values through `on_change`. The value is clamped
//! and formatted when the field loses focus; while typing, partial input like `"-"` or `"1."` is
//! allowed and simply parses to `None`.
//!
//! ```ignore
//! NumberInput::new("quantity")
//!     .value(self.quantity)
//!     .min(0.0)
//!     .max(10.0)
//!     .on_change(cx.listener(|this, value: &Option<f64>, _window, cx| {
//!         this.quantity = *value;
//!         cx.notify();
//!     }))
//! ```
//!
//! # Deliberate deviations
//!
//! * No native `<input type=number>` browser spinner (the web component hides it too); the
//!   keyboard and the arrow column are the input methods.
//! * Gravity's default min/max are `Number.MIN_SAFE_INTEGER`/`MAX_SAFE_INTEGER`; this port uses
//!   `-inf`/`+inf`, which behaves identically for clamping.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::*, px,
};

use crate::components::text_input::{
    NumberConfig, TextInput, TextInputFilter, TextInputPin, TextInputSize, TextInputState,
    TextInputView, format_number,
};
use crate::icons::{Icon, IconName};
use crate::styling::v_flex;
use crate::theme::{ActiveTheme, Theme};

type NumberChangeHandler = Rc<dyn Fn(&Option<f64>, &mut Window, &mut App)>;

/// A Gravity number input: a text field with a stepper column on the right.
#[derive(IntoElement)]
pub struct NumberInput {
    id: SharedString,
    value: Option<f64>,
    min: f64,
    max: f64,
    step: f64,
    shift_multiplier: f64,
    allow_decimal: bool,
    size: TextInputSize,
    view: TextInputView,
    pin: TextInputPin,
    placeholder: SharedString,
    label: Option<SharedString>,
    hint: Option<SharedString>,
    error_message: Option<SharedString>,
    invalid: bool,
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
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            step: 1.0,
            shift_multiplier: 10.0,
            allow_decimal: false,
            size: TextInputSize::M,
            view: TextInputView::Normal,
            pin: TextInputPin::RoundRound,
            placeholder: SharedString::default(),
            label: None,
            hint: None,
            error_message: None,
            invalid: false,
            disabled: false,
            read_only: false,
            hidden_controls: false,
            on_change: None,
            on_submit: None,
        }
    }

    /// The value; `None` is an empty field (Gravity `value?: number | null`).
    pub fn value(mut self, value: Option<f64>) -> Self {
        self.value = value;
        self
    }

    /// The minimum allowed value (clamped on blur and when stepping).
    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    /// The maximum allowed value (clamped on blur and when stepping).
    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    /// The increment/decrement step used by the arrows and the Up/Down keys (default `1`).
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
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

    /// Called with the parsed value whenever the user changes it (`None` = empty/partial input).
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

    /// Resolve min/max order and sane steps.
    fn normalized(mut self) -> Self {
        if self.max < self.min {
            std::mem::swap(&mut self.min, &mut self.max);
        }
        if !self.step.is_finite() || self.step == 0.0 {
            self.step = 1.0;
        }
        self.step = self.step.abs();
        if !self.shift_multiplier.is_finite() || self.shift_multiplier == 0.0 {
            self.shift_multiplier = 10.0;
        }
        self
    }
}

/// Parse the editing text into a number (`None` for an empty or partial value like `"-"`).
fn parse_number(text: &str) -> Option<f64> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    text.parse::<f64>().ok().filter(|value| value.is_finite())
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
    id: ElementId,
    icon: IconName,
    enabled: bool,
    theme: &Theme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let icon_color = if enabled {
        theme.color.text_secondary
    } else {
        theme.color.text_hint
    };
    let hover_color = theme.color.text_primary;
    let hover_background = theme.color.base_simple_hover;
    div()
        .id(id)
        .flex()
        .flex_1()
        .w_full()
        .items_center()
        .justify_center()
        .when(enabled, |element| element.cursor_pointer())
        .text_color(icon_color)
        .when(enabled, |element| {
            element
                .hover(move |style| style.bg(hover_background).text_color(hover_color))
                .on_click(on_click)
        })
        .child(Icon::new(icon).size(px(12.0)))
}

impl RenderOnce for NumberInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let this = self.normalized();
        let theme = cx.theme().clone();
        let id = this.id.clone();
        let size = this.size;

        let state = window.use_keyed_state(
            ElementId::Name(format!("{id}-number-input-state").into()),
            cx,
            |_, cx| TextInputState::new(cx, ""),
        );

        // Controlled-value synchronisation: only while the field is not focused, so typing never
        // fights the app's props.
        let focused = state.read(cx).is_focused(window);
        if !focused {
            let expected = this
                .value
                .map(|value| format_number(value, true))
                .unwrap_or_default();
            if state.read(cx).value() != expected {
                state.update(cx, |state, cx| state.set_value(expected, cx));
            }
        }

        let config = NumberConfig {
            min: if this.min.is_finite() {
                this.min
            } else {
                f64::MIN
            },
            max: if this.max.is_finite() {
                this.max
            } else {
                f64::MAX
            },
            step: this.step,
            shift_multiplier: this.shift_multiplier,
            allow_decimal: this.allow_decimal,
        };

        let on_change = this.on_change.clone();
        let change_handler = Rc::new(move |text: &str, window: &mut Window, cx: &mut App| {
            let value = parse_number(text);
            if let Some(handler) = on_change.as_ref() {
                handler(&value, window, cx);
            }
        });
        let on_submit = this.on_submit.clone();
        let submit_handler = Rc::new(move |text: &str, window: &mut Window, cx: &mut App| {
            let value = parse_number(text);
            if let Some(handler) = on_submit.as_ref() {
                handler(&value, window, cx);
            }
        });

        let input_change = change_handler.clone();
        let mut input = TextInput::new(id.clone(), state.clone())
            .size(size)
            .view(this.view)
            .pin(this.pin)
            .placeholder(this.placeholder.clone())
            .on_change(move |text, window, cx| input_change(text, window, cx))
            .filter(TextInputFilter::Number {
                allow_decimal: this.allow_decimal,
            })
            .number_config(config);
        {
            let submit_handler = submit_handler.clone();
            input = input.on_submit(move |text, window, cx| submit_handler(text, window, cx));
        }
        if let Some(label) = this.label.clone() {
            input = input.label(label);
        }
        if let Some(hint) = this.hint.clone() {
            input = input.hint(hint);
        }
        if this.invalid {
            input = match this.error_message.clone() {
                Some(message) => input.error(message),
                None => input.invalid(true),
            };
        }
        if this.disabled {
            input = input.disabled(true);
        }
        if this.read_only {
            input = input.read_only(true);
        }

        if !this.hidden_controls {
            let current = state.read(cx).value().to_string();
            let parsed = parse_number(&current);
            let can_increment = parsed.unwrap_or(config.min) < config.max;
            let can_decrement = parsed.unwrap_or(config.max) > config.min;
            let enabled = !this.disabled && !this.read_only;
            let separator_color: gpui::Hsla = if this.invalid {
                theme.color.line_danger.into()
            } else {
                theme.color.line_generic.into()
            };
            let up_state = state.clone();
            let down_state = state.clone();
            let up = arrow_button(
                ElementId::Name(format!("{id}-number-up").into()),
                IconName::ChevronUp,
                can_increment && enabled,
                &theme,
                move |_event, window, cx| {
                    up_state.update(cx, |state, cx| state.step_by(1, false, window, cx));
                },
            );
            let down = arrow_button(
                ElementId::Name(format!("{id}-number-down").into()),
                IconName::ChevronDown,
                can_decrement && enabled,
                &theme,
                move |_event, window, cx| {
                    down_state.update(cx, |state, cx| state.step_by(-1, false, window, cx));
                },
            );
            let button_height = arrow_button_height(size);
            let stepper = v_flex()
                .w(px(24.0))
                .flex_shrink_0()
                .justify_center()
                .border_l_1()
                .border_color(separator_color)
                .child(div().h(button_height).w_full().child(up))
                .child(div().w_full().h(px(1.0)).bg(separator_color))
                .child(div().h(button_height).w_full().child(down));
            input = input.end_content(stepper);
        }

        input
    }
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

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
        let input = NumberInput::new("n").min(10.0).max(0.0).step(0.0);
        let input = input.normalized();
        assert_eq!(input.min, 0.0);
        assert_eq!(input.max, 10.0);
        assert_eq!(input.step, 1.0);
    }

    #[test]
    fn arrow_heights_match_gravity() {
        assert_eq!(arrow_button_height(TextInputSize::S), px(11.0));
        assert_eq!(arrow_button_height(TextInputSize::M), px(13.0));
        assert_eq!(arrow_button_height(TextInputSize::L), px(17.0));
        assert_eq!(arrow_button_height(TextInputSize::Xl), px(21.0));
    }
}
