//! Gravity [`PinInput`] — a one-time-code style input with N boxes.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `PinInput/PinInput.{tsx,scss}`: N cells (22/26/34/42px
//! wide for `s/m/l/xl`, gap 6/8/10/12px), numeric or alphanumeric input, masking, placeholder,
//! disabled/error states, a responsive mode and note/error text below.
//!
//! # Architecture
//!
//! The web component renders one `<TextInput>` per cell. On the desktop the equivalent behaviour
//! (typing advances, Backspace goes back, arrows move, paste fills all cells) is implemented with
//! a single real editing state: a hidden one-pixel [`TextInputState`] owns the value and the
//! keyboard/IME interaction, while the visible cells are painted by the builder. That keeps the
//! keyboard behaviour identical to every other text field and avoids one focus handle per box.
//!
//! # Model
//!
//! Controlled: pass the cells via [`PinInput::value`] (or [`PinInput::value_text`]) and receive
//! updates through `on_change`; `on_complete` fires once every cell is filled.
//!
//! ```ignore
//! PinInput::new("otp")
//!     .length(4)
//!     .value_text(self.code.clone())
//!     .on_change(cx.listener(|this, values: &Vec<String>, _window, cx| {
//!         this.code = values.concat();
//!         cx.notify();
//!     }))
//! ```
//!
//! # Deliberate deviations
//!
//! * The value is modelled as a flat string: the first N characters fill the cells left to right.
//!   Gravity's `string[]` can technically hold gaps (`["1", "", "3"]`); a programmatic value with
//!   gaps is compacted when it is written into the field.
//! * Each cell is painted rather than being a real focusable control, so there is one tab stop per
//!   pin input instead of one per cell.

use std::rc::Rc;

use gpui::{
    App, BoxShadow, ElementId, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, point, prelude::*, px,
};

use crate::components::text_input::{
    TextInput, TextInputFilter, TextInputSize, TextInputState, TextInputView,
};
use crate::styling::{h_flex, v_flex};
use crate::theme::{ActiveTheme, TextMetrics, Theme};
use crate::typography::{Text, TextColor, TextStyled as _, TextVariant};

/// The kind of characters a [`PinInput`] accepts, mirroring Gravity's `type` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PinInputType {
    /// Digits only (`type="numeric"`). The default.
    #[default]
    Numeric,
    /// ASCII letters and digits (`type="alphanumeric"`).
    Alphanumeric,
}

impl PinInputType {
    /// The Gravity CSS/type name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Numeric => "numeric",
            Self::Alphanumeric => "alphanumeric",
        }
    }

    fn filter(self) -> TextInputFilter {
        match self {
            Self::Numeric => TextInputFilter::Digits,
            Self::Alphanumeric => TextInputFilter::Alphanumeric,
        }
    }
}

type PinChangeHandler = Rc<dyn Fn(&Vec<String>, &mut Window, &mut App)>;

/// A Gravity PIN / one-time-code input.
#[derive(IntoElement)]
pub struct PinInput {
    id: SharedString,
    value: Vec<String>,
    length: usize,
    size: TextInputSize,
    input_type: PinInputType,
    mask: bool,
    placeholder: Option<SharedString>,
    hint: Option<SharedString>,
    error_message: Option<SharedString>,
    invalid: bool,
    disabled: bool,
    responsive: bool,
    on_change: Option<PinChangeHandler>,
    on_complete: Option<PinChangeHandler>,
}

impl std::fmt::Debug for PinInput {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PinInput")
            .field("id", &self.id)
            .field("length", &self.length)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl PinInput {
    /// A pin input with the given id (used for its keyed editing state).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: Vec::new(),
            length: 4,
            size: TextInputSize::M,
            input_type: PinInputType::Numeric,
            mask: false,
            placeholder: None,
            hint: None,
            error_message: None,
            invalid: false,
            disabled: false,
            responsive: false,
            on_change: None,
            on_complete: None,
        }
    }

    /// The cells (Gravity `value?: string[]`).
    pub fn value(mut self, value: Vec<impl Into<SharedString>>) -> Self {
        self.value = value
            .into_iter()
            .map(Into::into)
            .map(String::from)
            .collect();
        self
    }

    /// Convenience: a flat value; the characters fill the cells left to right.
    pub fn value_text(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value
            .into()
            .as_ref()
            .chars()
            .map(|c| c.to_string())
            .collect();
        self
    }

    /// The number of cells (Gravity `length`, default `4`).
    pub fn length(mut self, length: usize) -> Self {
        self.length = length.max(1);
        self
    }

    /// The size of the cells.
    pub fn size(mut self, size: TextInputSize) -> Self {
        self.size = size;
        self
    }

    /// Which characters are accepted (Gravity `type`).
    pub fn input_type(mut self, input_type: PinInputType) -> Self {
        self.input_type = input_type;
        self
    }

    /// Mask the cells with bullets (Gravity `mask`).
    pub fn mask(mut self, mask: bool) -> Self {
        self.mask = mask;
        self
    }

    /// Placeholder shown in the empty cells (Gravity `placeholder`).
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Note/help text rendered below the cells.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Marks the input as invalid and shows the message below the cells.
    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.invalid = true;
        self.error_message = Some(message.into());
        self
    }

    /// Marks the input as invalid without a message.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Disabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Let the cells fill the available width (Gravity `responsive`).
    pub fn responsive(mut self, responsive: bool) -> Self {
        self.responsive = responsive;
        self
    }

    /// Called whenever the user changes the cells.
    pub fn on_change(
        mut self,
        handler: impl Fn(&Vec<String>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called once every cell is filled.
    pub fn on_complete(
        mut self,
        handler: impl Fn(&Vec<String>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_complete = Some(Rc::new(handler));
        self
    }

    fn normalized(mut self) -> Self {
        if self.length == 0 {
            self.length = 4;
        }
        self
    }
}

/// The width of one cell (Gravity `--_--item-width`).
pub fn pin_item_width(size: TextInputSize) -> Pixels {
    match size {
        TextInputSize::Xs => px(18.0),
        TextInputSize::S => px(22.0),
        TextInputSize::M => px(26.0),
        TextInputSize::L => px(34.0),
        TextInputSize::Xl => px(42.0),
    }
}

/// The gap between cells (Gravity `--_--gap`).
pub fn pin_item_gap(size: TextInputSize) -> Pixels {
    match size {
        TextInputSize::Xs => px(4.0),
        TextInputSize::S => px(6.0),
        TextInputSize::M => px(8.0),
        TextInputSize::L => px(10.0),
        TextInputSize::Xl => px(12.0),
    }
}

/// Split a flat value into `length` cells.
fn cells_from_text(text: &str, length: usize) -> Vec<String> {
    let characters: Vec<char> = text.chars().collect();
    (0..length)
        .map(|index| {
            characters
                .get(index)
                .map(|c| c.to_string())
                .unwrap_or_default()
        })
        .collect()
}

/// Compact cells into the flat value used by the editing state.
#[cfg(test)]
fn text_from_cells(cells: &[String]) -> String {
    cells.iter().map(|cell| cell.as_str()).collect()
}

fn pin_text_metrics(size: TextInputSize, theme: &Theme) -> TextMetrics {
    size.text_metrics(theme)
}

/// One painted cell.
fn pin_cell(
    id: ElementId,
    character: Option<char>,
    placeholder: Option<&SharedString>,
    masked: bool,
    active: bool,
    invalid: bool,
    disabled: bool,
    size: TextInputSize,
    theme: &Theme,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let metrics = pin_text_metrics(size, theme);
    let border_color: Hsla = if disabled {
        gpui::transparent_black()
    } else if invalid {
        theme.color.line_danger.into()
    } else if active {
        theme.color.line_generic_active.into()
    } else {
        theme.color.line_generic.into()
    };
    let background: Hsla = if disabled {
        theme.color.base_generic_accent_disabled.into()
    } else {
        gpui::transparent_black()
    };
    let text_color: Hsla = if disabled {
        theme.color.text_hint.into()
    } else if character.is_some() || placeholder.is_some() {
        theme.color.text_primary.into()
    } else {
        theme.color.text_hint.into()
    };
    let focus_ring: Vec<BoxShadow> = if active && !disabled {
        let ring_color: Hsla = if invalid {
            theme.color.line_danger.into()
        } else {
            theme.color.line_focus.into()
        };
        vec![BoxShadow {
            color: ring_color,
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(2.0),
        }]
    } else {
        Vec::new()
    };

    let label: SharedString = match character {
        Some(_) if masked => "\u{2022}".into(),
        Some(c) => c.to_string().into(),
        None => placeholder.cloned().unwrap_or_default(),
    };
    let display_color: Hsla = if character.is_none() {
        theme.color.text_hint.into()
    } else {
        text_color
    };

    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(size.height())
        .rounded(size.radius(theme))
        .border_1()
        .border_color(border_color)
        .bg(background)
        .shadow(focus_ring)
        .text_metrics(metrics, theme)
        .text_color(display_color)
        .overflow_hidden()
        .whitespace_nowrap()
        .when(!disabled, |element| {
            element.cursor_pointer().on_click(on_click)
        })
        .child(label)
}

impl RenderOnce for PinInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let this = self.normalized();
        let theme = cx.theme().clone();
        let id = this.id.clone();
        let size = this.size;
        let length = this.length;

        let state = window.use_keyed_state(
            ElementId::Name(format!("{id}-pin-input-state").into()),
            cx,
            |_, cx| TextInputState::new(cx, ""),
        );

        // Controlled sync: only when unfocused, so typing never fights the props.
        let focused = state.read(cx).is_focused(window);
        if !focused {
            let expected = this
                .value
                .iter()
                .map(|cell| cell.trim())
                .collect::<String>();
            if state.read(cx).value() != expected {
                state.update(cx, |state, cx| state.set_value(expected, cx));
            }
        }

        let on_change = this.on_change.clone();
        let on_complete = this.on_complete.clone();
        let change_handler = Rc::new(move |text: &str, window: &mut Window, cx: &mut App| {
            let cells = cells_from_text(text, length);
            if let Some(handler) = on_change.as_ref() {
                handler(&cells, window, cx);
            }
            if cells.iter().all(|cell| !cell.is_empty())
                && let Some(handler) = on_complete.as_ref()
            {
                handler(&cells, window, cx);
            }
        });

        let hidden_change = change_handler.clone();
        let hidden = TextInput::new(id.clone(), state.clone())
            .size(size)
            .view(TextInputView::Clear)
            .filter(this.input_type.filter())
            .max_chars(length)
            .disabled(this.disabled)
            .on_change(move |text, window, cx| hidden_change(text, window, cx));

        let value = state.read(cx).value().to_string();
        let characters: Vec<char> = value.chars().take(length).collect();
        let active_index = if focused {
            let cursor = state.read(cx).cursor_offset().min(value.len());
            Some(
                value[..cursor]
                    .chars()
                    .count()
                    .min(length.saturating_sub(1)),
            )
        } else {
            None
        };
        let placeholder = this.placeholder.clone();
        let item_width = pin_item_width(size);
        let gap = pin_item_gap(size);
        let disabled = this.disabled;

        let mut cells = h_flex().gap(gap);
        if this.responsive {
            cells = cells.w_full();
        }
        for index in 0..length {
            let character = characters.get(index).copied();
            let is_active = active_index == Some(index);
            let click_state = state.clone();
            let cell_placeholder = if is_active {
                None
            } else {
                placeholder.as_ref()
            };
            let cell = pin_cell(
                ElementId::Name(format!("{id}-pin-cell-{index}").into()),
                character,
                cell_placeholder,
                this.mask,
                is_active && !disabled,
                this.invalid,
                disabled,
                size,
                &theme,
                move |_event, window, cx| {
                    click_state.update(cx, |state, cx| {
                        state.focus(window);
                        let value = state.value().to_string();
                        let offset = value
                            .char_indices()
                            .nth(index)
                            .map(|(offset, _)| offset)
                            .unwrap_or(value.len());
                        state.set_cursor(offset, cx);
                    });
                },
            );
            let cell = if this.responsive {
                div().flex_1().child(cell)
            } else {
                div().w(item_width).flex_shrink_0().child(cell)
            };
            cells = cells.child(cell);
        }

        let mut root = v_flex()
            .relative()
            .w_full()
            .child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .w(px(1.0))
                    .h(px(1.0))
                    .opacity(0.0)
                    .overflow_hidden()
                    .child(hidden),
            )
            .child(cells);

        if (this.invalid && this.error_message.is_some()) || this.hint.is_some() {
            let mut additional = h_flex().justify_between().w_full();
            if this.invalid
                && let Some(message) = this.error_message.clone()
            {
                additional = additional.child(
                    div().mt(px(2.0)).child(
                        Text::new(message)
                            .variant(TextVariant::Body1)
                            .color(TextColor::Danger),
                    ),
                );
            }
            if let Some(hint) = this.hint.clone() {
                additional = additional.child(
                    div().ml(gpui::auto()).mt(px(2.0)).child(
                        Text::new(hint)
                            .variant(TextVariant::Body1)
                            .color(TextColor::Secondary),
                    ),
                );
            }
            root = root.child(additional);
        }

        // The caret cell position depends on where the editing state's caret is; clicking a cell
        // places the caret there (see below). Keep the hidden input's outer wrapper inert.
        root
    }
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_helpers_round_trip() {
        assert_eq!(
            cells_from_text("12", 4),
            vec![
                "1".to_string(),
                "2".to_string(),
                String::new(),
                String::new()
            ]
        );
        assert_eq!(text_from_cells(&cells_from_text("12", 4)), "12");
        assert_eq!(cells_from_text("123456", 4).len(), 4);
    }

    #[test]
    fn type_names_and_filters() {
        assert_eq!(PinInputType::Numeric.name(), "numeric");
        assert_eq!(PinInputType::Alphanumeric.name(), "alphanumeric");
        assert_eq!(PinInputType::Numeric.filter(), TextInputFilter::Digits);
    }

    #[test]
    fn pin_metrics_match_gravity() {
        assert_eq!(pin_item_width(TextInputSize::S), px(22.0));
        assert_eq!(pin_item_width(TextInputSize::M), px(26.0));
        assert_eq!(pin_item_width(TextInputSize::L), px(34.0));
        assert_eq!(pin_item_width(TextInputSize::Xl), px(42.0));
        assert_eq!(pin_item_gap(TextInputSize::S), px(6.0));
        assert_eq!(pin_item_gap(TextInputSize::M), px(8.0));
        assert_eq!(pin_item_gap(TextInputSize::L), px(10.0));
        assert_eq!(pin_item_gap(TextInputSize::Xl), px(12.0));
    }

    #[test]
    fn normalizes_length() {
        assert_eq!(PinInput::new("p").length(0).normalized().length, 1);
    }
}
