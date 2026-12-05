//! Gravity [`Slider`] — single-value and range slider.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0: `Slider/Slider.{tsx,scss}`,
//! `Slider/BaseSlider/BaseSlider.scss`, `Slider/SliderTooltip/SliderTooltip.scss` and
//! `Slider/variables.scss`. Mirrors the four sizes (handle 15/18/21/24px, rail 3/4/5/6px), the
//! brand-yellow track, the ring handle with its focus ring, the value tooltip, marks,
//! `startPoint`/`inverted` fills, the disabled/error states and keyboard control (arrows, Home,
//! End).
//!
//! # Model
//!
//! The slider is controlled: pass a [`SliderValue`] and receive updates through `on_change`
//! (every step) and `on_change_complete` (drag finished / key pressed):
//!
//! ```ignore
//! Slider::new("volume")
//!     .value(SliderValue::Single(self.volume))
//!     .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
//!         this.volume = value.end();
//!         cx.notify();
//!     }))
//! ```
//!
//! The interaction state (which handle is dragged, which handle owns the focus ring, the
//! in-flight value) lives in window keyed state, so the builder itself stays stateless and the
//! drag keeps working across frames even while the parent re-renders.
//!
//! # Deliberate deviations
//!
//! * Mark labels are painted but not clickable (the web component lets you click a mark to jump).
//! * `tooltipDisplay="auto"` shows the tooltip while dragging instead of while hovering: a
//!   stateless builder has no hover state to trigger a repaint.
//! * The tooltip "pin" (little arrow under the card) is omitted.
//! * No vertical sliders.

use std::rc::Rc;

use gpui::{
    App, BorderStyle, Bounds, DispatchPhase, Edges, Element, ElementId, Entity,
    FocusHandle, GlobalElementId, Hsla, InspectorElementId, IntoElement, KeyDownEvent, LayoutId,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, ParentElement, Pixels,
    Point, RenderOnce, SharedString, Style, TextRun, Window, div, fill, point, prelude::*, px,
    quad, relative, size,
};

use crate::styling::keyed_focus_handle;
use crate::theme::{ActiveTheme, Theme};
use crate::typography::{Text, TextColor, TextVariant};

/// The value of a [`Slider`]: one number or a `(start, end)` pair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderValue {
    /// A single handle.
    Single(f32),
    /// Two handles, kept in ascending order.
    Range(f32, f32),
}

impl SliderValue {
    /// The lower value (for a single value: the value itself).
    pub fn start(self) -> f32 {
        match self {
            Self::Single(value) => value,
            Self::Range(start, _) => start,
        }
    }

    /// The higher value (for a single value: the value itself).
    pub fn end(self) -> f32 {
        match self {
            Self::Single(value) => value,
            Self::Range(_, end) => end,
        }
    }

    /// Whether this is a two-handle range.
    pub fn is_range(self) -> bool {
        matches!(self, Self::Range(..))
    }

    /// The handle indices that exist (1 for single, 2 for range).
    fn handle_count(self) -> usize {
        match self {
            Self::Single(_) => 1,
            Self::Range(..) => 2,
        }
    }

    fn handle_value(self, index: usize) -> f32 {
        match self {
            Self::Single(value) => value,
            Self::Range(start, end) => {
                if index == 0 {
                    start
                } else {
                    end
                }
            }
        }
    }

    fn with_handle(self, index: usize, value: f32) -> Self {
        match self {
            Self::Single(_) => Self::Single(value),
            Self::Range(start, end) => {
                if index == 0 {
                    Self::Range(value.min(end), end)
                } else {
                    Self::Range(start, value.max(start))
                }
            }
        }
    }
}

impl From<f32> for SliderValue {
    fn from(value: f32) -> Self {
        Self::Single(value)
    }
}

impl From<(f32, f32)> for SliderValue {
    fn from((start, end): (f32, f32)) -> Self {
        Self::Range(start, end)
    }
}

/// The size of a slider, mirroring Gravity's `SliderSize`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SliderSize {
    /// 15px handle, 3px rail (`s`).
    S,
    /// 18px handle, 4px rail (`m`). The default.
    #[default]
    M,
    /// 21px handle, 5px rail (`l`).
    L,
    /// 24px handle, 6px rail (`xl`).
    Xl,
}

impl SliderSize {
    /// Every size, smallest first.
    pub const ALL: [SliderSize; 4] = [Self::S, Self::M, Self::L, Self::Xl];

    /// The Gravity CSS size name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// The diameter of the handle.
    pub fn handle_size(self) -> Pixels {
        match self {
            Self::S => px(15.0),
            Self::M => px(18.0),
            Self::L => px(21.0),
            Self::Xl => px(24.0),
        }
    }

    /// The height of the rail, which is also the width of the handle border.
    pub fn rail_size(self) -> Pixels {
        match self {
            Self::S => px(3.0),
            Self::M => px(4.0),
            Self::L => px(5.0),
            Self::Xl => px(6.0),
        }
    }

    /// The vertical padding above the rail (half the handle overhang).
    pub fn track_padding(self) -> Pixels {
        (self.handle_size() - self.rail_size()) / 2.0
    }

    /// The line height of the mark labels and tooltip (`body-1`, or `body-2` for `xl`).
    pub fn mark_line_height(self, theme: &Theme) -> Pixels {
        match self {
            Self::Xl => theme.typography.body_2.line_height,
            _ => theme.typography.body_1.line_height,
        }
    }

    /// The font size of mark labels and tooltips.
    pub fn mark_font_size(self, theme: &Theme) -> Pixels {
        match self {
            Self::Xl => theme.typography.body_2.font_size,
            _ => theme.typography.body_1.font_size,
        }
    }

    /// The height reserved above the track for the tooltip card
    /// (`line-height + 6px + $slider-tooltip-offset`).
    pub fn tooltip_area_height(self, theme: &Theme) -> Pixels {
        self.mark_line_height(theme) + px(12.0)
    }

    /// The tooltip card padding (`4px 4px 2px`).
    pub fn tooltip_padding(self) -> (Pixels, Pixels) {
        (px(4.0), px(2.0))
    }

    /// Margin above the error message (Gravity `&__error_size_*`).
    pub fn error_margin_top(self) -> Pixels {
        match self {
            Self::S => px(0.0),
            Self::M => px(2.0),
            Self::L => px(4.0),
            Self::Xl => px(6.0),
        }
    }
}

/// When the value tooltip is shown, mirroring Gravity's `tooltipDisplay`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SliderTooltipDisplay {
    /// Never.
    Off,
    /// Always.
    On,
    /// While dragging. The default.
    #[default]
    Auto,
}

/// The marks shown under a slider, mirroring Gravity's `marks` prop.
#[derive(Clone, Debug, PartialEq)]
pub enum SliderMarks {
    /// `marks={n}`: `n` evenly spaced marks; `0` hides them.
    Number(usize),
    /// `marks={[...]}`: explicit mark values.
    Values(Vec<f32>),
}

impl Default for SliderMarks {
    fn default() -> Self {
        Self::Number(2)
    }
}

impl From<usize> for SliderMarks {
    fn from(count: usize) -> Self {
        Self::Number(count)
    }
}

impl From<Vec<f32>> for SliderMarks {
    fn from(values: Vec<f32>) -> Self {
        Self::Values(values)
    }
}

impl<const N: usize> From<[f32; N]> for SliderMarks {
    fn from(values: [f32; N]) -> Self {
        Self::Values(values.to_vec())
    }
}

/// A mark/tooltip label formatter (Gravity `markFormat` / `tooltipFormat`).
pub type SliderFormatter = Rc<dyn Fn(f32) -> String>;

type SliderChangeHandler = Rc<dyn Fn(&SliderValue, &mut Window, &mut App)>;

/// Which handle is being dragged, which owns the focus ring, and the in-flight value.
///
/// Kept in window keyed state: GPUI elements are recreated every frame, but a drag spans frames.
#[derive(Default)]
struct SliderInteraction {
    dragging: Option<usize>,
    active: usize,
    local_value: Option<SliderValue>,
}

impl std::fmt::Debug for SliderInteraction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SliderInteraction")
            .field("dragging", &self.dragging)
            .field("active", &self.active)
            .field("local_value", &self.local_value)
            .finish()
    }
}

/// A Gravity slider.
///
/// See the [module docs](self) for the controlled-value model.
#[derive(IntoElement)]
pub struct Slider {
    id: SharedString,
    value: SliderValue,
    min: f32,
    max: f32,
    step: Option<f32>,
    size: SliderSize,
    marks: SliderMarks,
    mark_format: Option<SliderFormatter>,
    tooltip_display: SliderTooltipDisplay,
    tooltip_format: Option<SliderFormatter>,
    start_point: Option<f32>,
    inverted: bool,
    disabled: bool,
    invalid: bool,
    error_message: Option<SharedString>,
    on_change: Option<SliderChangeHandler>,
    on_change_complete: Option<SliderChangeHandler>,
}

impl std::fmt::Debug for Slider {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Slider")
            .field("id", &self.id)
            .field("value", &self.value)
            .field("min", &self.min)
            .field("max", &self.max)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl Slider {
    /// A slider with the given id (used for its keyed interaction/focus state).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: SliderValue::Single(0.0),
            min: 0.0,
            max: 100.0,
            step: Some(1.0),
            size: SliderSize::M,
            marks: SliderMarks::default(),
            mark_format: None,
            tooltip_display: SliderTooltipDisplay::Auto,
            tooltip_format: None,
            start_point: None,
            inverted: false,
            disabled: false,
            invalid: false,
            error_message: None,
            on_change: None,
            on_change_complete: None,
        }
    }

    /// The value: a `f32` for a single slider, a `(start, end)` pair for a range slider.
    pub fn value(mut self, value: impl Into<SliderValue>) -> Self {
        self.value = value.into();
        self
    }

    /// The minimum value (default `0`).
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    /// The maximum value (default `100`).
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// The step; pass `None` for a continuous slider (Gravity `step={null}`).
    pub fn step(mut self, step: impl Into<Option<f32>>) -> Self {
        self.step = step.into().filter(|step| *step > 0.0);
        self
    }

    /// The size.
    pub fn size(mut self, size: SliderSize) -> Self {
        self.size = size;
        self
    }

    /// How many marks to show, or the explicit mark values (Gravity `marks`).
    pub fn marks(mut self, marks: impl Into<SliderMarks>) -> Self {
        self.marks = marks.into();
        self
    }

    /// Format the mark labels (Gravity `markFormat`).
    pub fn mark_format(mut self, format: impl Fn(f32) -> String + 'static) -> Self {
        self.mark_format = Some(Rc::new(format));
        self
    }

    /// When to show the value tooltip (Gravity `tooltipDisplay`).
    pub fn tooltip_display(mut self, display: SliderTooltipDisplay) -> Self {
        self.tooltip_display = display;
        self
    }

    /// Format the tooltip value (Gravity `tooltipFormat`; falls back to `mark_format`).
    pub fn tooltip_format(mut self, format: impl Fn(f32) -> String + 'static) -> Self {
        self.tooltip_format = Some(Rc::new(format));
        self
    }

    /// The point the track is filled from (Gravity `startPoint`, single-value sliders only).
    pub fn start_point(mut self, start_point: f32) -> Self {
        self.start_point = Some(start_point);
        self
    }

    /// Fill the track from the value to the maximum instead of from the minimum.
    pub fn inverted(mut self, inverted: bool) -> Self {
        self.inverted = inverted;
        self
    }

    /// Disabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the slider as invalid (Gravity `validationState="invalid"`).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Marks the slider as invalid and shows the message below it.
    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.invalid = true;
        self.error_message = Some(message.into());
        self
    }

    /// Called for every value change (click, drag, keyboard).
    pub fn on_change(
        mut self,
        handler: impl Fn(&SliderValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called when a drag finishes or a keyboard adjustment completes.
    pub fn on_change_complete(
        mut self,
        handler: impl Fn(&SliderValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change_complete = Some(Rc::new(handler));
        self
    }

    /// Resolve `min`/`max` order and clamp the value into range.
    fn normalized(&self) -> (f32, f32, f32, SliderValue) {
        let (mut min, mut max) = (self.min, self.max);
        if max < min {
            std::mem::swap(&mut min, &mut max);
        }
        let span = (max - min).max(f32::EPSILON);
        let clamp = |value: f32| value.clamp(min, max);
        let value = match self.value {
            SliderValue::Single(value) => SliderValue::Single(clamp(value)),
            SliderValue::Range(start, end) => {
                SliderValue::Range(clamp(start).min(clamp(end)), clamp(start).max(clamp(end)))
            }
        };
        (min, max, span, value)
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (min, max, span, value) = self.normalized();
        let theme = cx.theme().clone();
        let size = self.size;

        let focus_handle = keyed_focus_handle(
            ElementId::Name(format!("{}-slider-focus", self.id).into()),
            window,
            cx,
        )
        .0;
        let interaction = window.use_keyed_state(
            ElementId::Name(format!("{}-slider-interaction", self.id).into()),
            cx,
            |_, _cx| SliderInteraction::default(),
        );
        // Synchronise the in-flight value only when no drag is running.
        interaction.update(cx, |interaction, _cx| {
            if interaction.dragging.is_none() {
                interaction.local_value = Some(value);
            }
        });

        let marks = resolve_marks(&self.marks, self.mark_format.as_ref(), min, max);
        let tooltip_area = match self.tooltip_display {
            SliderTooltipDisplay::Off => px(0.0),
            SliderTooltipDisplay::On | SliderTooltipDisplay::Auto => {
                size.tooltip_area_height(&theme)
            }
        };
        let mark_line_height = size.mark_line_height(&theme);
        let mark_area = if marks.is_empty() {
            px(0.0)
        } else {
            mark_line_height + px(2.0)
        };
        let height = tooltip_area + size.handle_size() + mark_area;

        let config = SliderConfig {
            value,
            min,
            max,
            span,
            step: self.step,
            size,
            marks,
            tooltip_display: self.tooltip_display,
            tooltip_format: self.tooltip_format,
            start_point: self.start_point,
            inverted: self.inverted,
            disabled: self.disabled,
            invalid: self.invalid,
            focus_handle: focus_handle.clone(),
            interaction,
            on_change: self.on_change,
            on_change_complete: self.on_change_complete,
            colors: SliderColors::new(&theme),
            font_family: theme.font_sans.into(),
            font_weight: gpui::FontWeight::NORMAL,
            height,
            tooltip_area,
            mark_line_height,
            mark_font_size: size.mark_font_size(&theme),
        };

        let mut root = div()
            .w_full()
            .flex()
            .flex_col()
            .track_focus(&focus_handle)
            .when(!self.disabled, |element| element.cursor_pointer())
            .child(SliderElement { config });

        if self.invalid
            && let Some(message) = self.error_message
        {
            root = root.child(
                div().mt(size.error_margin_top()).child(
                    Text::new(message)
                        .variant(TextVariant::Body1)
                        .color(TextColor::Danger),
                ),
            );
        }
        root
    }
}

// ---------------------------------------------------------------------------------------------
// Pure helpers (unit-tested)
// ---------------------------------------------------------------------------------------------

/// Snap a value to the slider step. `None` keeps the value continuous.
fn snap_value(value: f32, min: f32, max: f32, step: Option<f32>) -> f32 {
    let value = value.clamp(min, max);
    match step {
        Some(step) if step > 0.0 => {
            let steps = ((value - min) / step).round();
            let snapped = min + steps * step;
            let decimals = step
                .to_string()
                .split_once('.')
                .map(|(_, fraction)| fraction.len())
                .unwrap_or(0);
            let factor = 10f32.powi(decimals as i32);
            (snapped * factor).round() / factor
        }
        _ => value,
    }
}

/// Format a mark/tooltip value the way Gravity renders it (no trailing `.0`).
fn format_mark_value(value: f32) -> String {
    if value.fract().abs() < f32::EPSILON {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}

/// The resolved marks: `(value, label)` pairs in ascending order.
fn resolve_marks(
    marks: &SliderMarks,
    mark_format: Option<&SliderFormatter>,
    min: f32,
    max: f32,
) -> Vec<(f32, String)> {
    let points: Vec<f32> = match marks {
        SliderMarks::Number(0) => Vec::new(),
        SliderMarks::Number(1) => vec![((min + max) / 2.0 * 100.0).round() / 100.0],
        SliderMarks::Number(2) => vec![min, max],
        SliderMarks::Number(count) => {
            let span = max - min;
            if span.abs() < f32::EPSILON {
                vec![min]
            } else {
                (0..*count)
                    .map(|index| {
                        let step = span / (*count - 1) as f32;
                        ((min + step * index as f32) * 100.0).round() / 100.0
                    })
                    .collect()
            }
        }
        SliderMarks::Values(values) => values
            .iter()
            .copied()
            .filter(|value| *value >= min && *value <= max)
            .collect(),
    };
    points
        .into_iter()
        .map(|value| {
            let label = match mark_format {
                Some(format) => format(value),
                None => format_mark_value(value),
            };
            (value, label)
        })
        .collect()
}

/// The fraction of the track covered by `value` (`0.0` at min, `1.0` at max).
fn value_fraction(value: f32, min: f32, span: f32) -> f32 {
    ((value - min) / span).clamp(0.0, 1.0)
}

/// The filled track segment as `(start_fraction, end_fraction)`.
fn fill_fractions(
    value: SliderValue,
    min: f32,
    span: f32,
    inverted: bool,
    start_point: Option<f32>,
) -> (f32, f32) {
    match value {
        SliderValue::Single(value) => {
            if inverted {
                (value_fraction(value, min, span), 1.0)
            } else {
                let start = start_point.unwrap_or(min);
                let (low, high) = if start <= value {
                    (start, value)
                } else {
                    (value, start)
                };
                (
                    value_fraction(low, min, span),
                    value_fraction(high, min, span),
                )
            }
        }
        SliderValue::Range(start, end) => (
            value_fraction(start, min, span),
            value_fraction(end, min, span),
        ),
    }
}

/// Convert an x position in the window into a slider value.
fn value_at_x(
    x: Pixels,
    track_left: Pixels,
    track_width: Pixels,
    min: f32,
    max: f32,
    span: f32,
    step: Option<f32>,
) -> f32 {
    let fraction = ((x - track_left) / track_width).clamp(0.0, 1.0);
    snap_value(min + fraction * span, min, max, step)
}

// ---------------------------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------------------------

struct SliderColors {
    rail: Hsla,
    rail_disabled: Hsla,
    rail_error: Hsla,
    track: Hsla,
    handle_background: Hsla,
    handle_border: Hsla,
    handle_border_disabled: Hsla,
    handle_border_error: Hsla,
    handle_focus: Hsla,
    handle_focus_error: Hsla,
    tooltip_background: Hsla,
    tooltip_background_disabled: Hsla,
    tooltip_background_error: Hsla,
    tooltip_text: Hsla,
    tooltip_text_disabled: Hsla,
    tooltip_text_error: Hsla,
    mark_text: Hsla,
}

impl SliderColors {
    fn new(theme: &Theme) -> Self {
        Self {
            rail: theme.color.base_selection.into(),
            rail_disabled: theme.color.base_generic_accent_disabled.into(),
            rail_error: theme.color.base_danger_heavy.into(),
            track: theme.color.base_brand.into(),
            handle_background: theme.color.base_background.into(),
            handle_border: theme.color.base_brand.into(),
            handle_border_disabled: theme.color.base_generic_accent.into(),
            handle_border_error: theme.color.base_danger_heavy.into(),
            handle_focus: theme.color.base_selection_hover.into(),
            handle_focus_error: theme.color.base_danger_light_hover.into(),
            tooltip_background: theme.color.base_brand.into(),
            tooltip_background_disabled: theme.color.base_generic_accent.into(),
            tooltip_background_error: theme.color.base_danger_heavy.into(),
            tooltip_text: theme.color.text_brand_contrast.into(),
            tooltip_text_disabled: theme.color.text_complementary.into(),
            tooltip_text_error: theme.color.text_light_primary.into(),
            mark_text: theme.color.text_secondary.into(),
        }
    }
}

struct SliderConfig {
    value: SliderValue,
    min: f32,
    max: f32,
    span: f32,
    step: Option<f32>,
    size: SliderSize,
    marks: Vec<(f32, String)>,
    tooltip_display: SliderTooltipDisplay,
    tooltip_format: Option<SliderFormatter>,
    start_point: Option<f32>,
    inverted: bool,
    disabled: bool,
    invalid: bool,
    focus_handle: FocusHandle,
    interaction: Entity<SliderInteraction>,
    on_change: Option<SliderChangeHandler>,
    on_change_complete: Option<SliderChangeHandler>,
    colors: SliderColors,
    font_family: SharedString,
    font_weight: gpui::FontWeight,
    height: Pixels,
    tooltip_area: Pixels,
    mark_line_height: Pixels,
    mark_font_size: Pixels,
}

struct SliderPrepaint {
    bounds: Bounds<Pixels>,
    track_left: Pixels,
    track_width: Pixels,
    rail: PaintQuad,
    fill: Option<PaintQuad>,
    handles: Vec<PaintQuad>,
    handle_rings: Vec<Option<PaintQuad>>,
    marks: Vec<(gpui::ShapedLine, Point<Pixels>)>,
    tooltips: Vec<(gpui::ShapedLine, Bounds<Pixels>, Hsla)>,
}

struct SliderElement {
    config: SliderConfig,
}

impl IntoElement for SliderElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for SliderElement {
    type RequestLayoutState = ();
    type PrepaintState = SliderPrepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = self.config.height.into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let config = &self.config;
        let colors = &config.colors;
        let slider_size = config.size;
        let interaction = config.interaction.read(cx);
        let focused = config.focus_handle.is_focused(window) && !config.disabled;
        let value = interaction.local_value.unwrap_or(config.value);

        let handle_size = slider_size.handle_size();
        let rail_size = slider_size.rail_size();
        let padding = handle_size / 2.0;
        let track_left = bounds.origin.x + padding;
        let track_width = (bounds.size.width - padding * 2.0).max(px(1.0));
        let track_top = bounds.origin.y + config.tooltip_area;
        let rail_y = track_top + slider_size.track_padding();
        let x_for = |value: f32| {
            track_left + track_width * value_fraction(value, config.min, config.span)
        };

        let rail_color = if config.disabled {
            colors.rail_disabled
        } else if config.invalid {
            colors.rail_error
        } else {
            colors.rail
        };
        let rail = quad(
            Bounds::new(point(track_left, rail_y), size(track_width, rail_size)),
            px(4.0),
            rail_color,
            Edges::<Pixels>::default(),
            gpui::transparent_black(),
            BorderStyle::default(),
        );

        let filled_track = if config.disabled || config.invalid {
            None
        } else {
            let (start, end) = fill_fractions(
                value,
                config.min,
                config.span,
                config.inverted,
                config.start_point,
            );
            let start_x = track_left + track_width * start;
            let end_x = track_left + track_width * end;
            Some(quad(
                Bounds::new(
                    point(start_x, rail_y),
                    size((end_x - start_x).max(px(0.0)), rail_size),
                ),
                px(4.0),
                colors.track,
                Edges::<Pixels>::default(),
                gpui::transparent_black(),
                BorderStyle::default(),
            ))
        };

        let handle_count = value.handle_count();
        let active_handle = interaction.active.min(handle_count.saturating_sub(1));
        let dragging_handle = interaction.dragging;
        let tooltip_visible = match config.tooltip_display {
            SliderTooltipDisplay::Off => false,
            SliderTooltipDisplay::On => true,
            SliderTooltipDisplay::Auto => dragging_handle.is_some(),
        };
        let handle_border = if config.disabled {
            colors.handle_border_disabled
        } else if config.invalid {
            colors.handle_border_error
        } else {
            colors.handle_border
        };
        let mut handles = Vec::with_capacity(handle_count);
        let mut handle_rings = Vec::with_capacity(handle_count);
        let mut tooltips = Vec::with_capacity(handle_count);
        for index in 0..handle_count {
            let handle_value = value.handle_value(index);
            let center = point(x_for(handle_value), rail_y + rail_size / 2.0);
            handles.push(quad(
                Bounds::new(
                    point(center.x - handle_size / 2.0, center.y - handle_size / 2.0),
                    size(handle_size, handle_size),
                ),
                handle_size / 2.0,
                colors.handle_background,
                Edges {
                    top: rail_size,
                    right: rail_size,
                    bottom: rail_size,
                    left: rail_size,
                },
                handle_border,
                BorderStyle::default(),
            ));
            let ring_width = if dragging_handle == Some(index) {
                px(4.0)
            } else if focused && index == active_handle {
                px(3.0)
            } else {
                px(0.0)
            };
            handle_rings.push((ring_width > px(0.0)).then(|| {
                fill(
                    Bounds::new(
                        point(
                            center.x - handle_size / 2.0 - ring_width,
                            center.y - handle_size / 2.0 - ring_width,
                        ),
                        size(
                            handle_size + ring_width * 2.0,
                            handle_size + ring_width * 2.0,
                        ),
                    ),
                    if config.invalid {
                        colors.handle_focus_error
                    } else {
                        colors.handle_focus
                    },
                )
            }));

            if tooltip_visible {
                let text = match &config.tooltip_format {
                    Some(format) => format(handle_value),
                    None => format_mark_value(handle_value),
                };
                let text_color = if config.disabled {
                    colors.tooltip_text_disabled
                } else if config.invalid {
                    colors.tooltip_text_error
                } else {
                    colors.tooltip_text
                };
                let background = if config.disabled {
                    colors.tooltip_background_disabled
                } else if config.invalid {
                    colors.tooltip_background_error
                } else {
                    colors.tooltip_background
                };
                let mut font = gpui::font(config.font_family.clone());
                font.weight = config.font_weight;
                let runs = [TextRun {
                    len: text.len(),
                    font,
                    color: text_color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }];
                let shaped = window.text_system().shape_line(
                    text.into(),
                    config.mark_font_size,
                    &runs,
                    None,
                );
                let (padding_x, padding_y) = slider_size.tooltip_padding();
                let card_width = shaped.width + padding_x * 2.0;
                let card_height = config.mark_line_height + padding_y + px(4.0);
                let card_x = (center.x - card_width / 2.0)
                    .max(bounds.origin.x)
                    .min(bounds.origin.x + bounds.size.width - card_width);
                let card_y = center.y - handle_size / 2.0 - px(6.0) - card_height;
                tooltips.push((
                    shaped,
                    Bounds::new(point(card_x, card_y), size(card_width, card_height)),
                    background,
                ));
            }
        }

        let mut marks = Vec::new();
        let marks_top = track_top + handle_size;
        for (value, label) in &config.marks {
            let mut font = gpui::font(config.font_family.clone());
            font.weight = config.font_weight;
            let runs = [TextRun {
                len: label.len(),
                font,
                color: colors.mark_text,
                background_color: None,
                underline: None,
                strikethrough: None,
            }];
            let shaped = window.text_system().shape_line(
                label.clone().into(),
                config.mark_font_size,
                &runs,
                None,
            );
            let fraction = value_fraction(*value, config.min, config.span);
            let x = if fraction <= 0.0 {
                bounds.origin.x
            } else if fraction >= 1.0 {
                bounds.origin.x + bounds.size.width - shaped.width
            } else {
                (track_left + track_width * fraction - shaped.width / 2.0)
                    .max(bounds.origin.x)
                    .min(bounds.origin.x + bounds.size.width - shaped.width)
            };
            marks.push((shaped, point(x, marks_top)));
        }

        SliderPrepaint {
            bounds,
            track_left,
            track_width,
            rail,
            fill: filled_track,
            handles,
            handle_rings,
            marks,
            tooltips,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.paint_quad(prepaint.rail.clone());
        if let Some(fill_quad) = prepaint.fill.clone() {
            window.paint_quad(fill_quad);
        }
        for (index, handle) in prepaint.handles.iter().enumerate() {
            if let Some(Some(ring)) = prepaint.handle_rings.get(index) {
                window.paint_quad(ring.clone());
            }
            window.paint_quad(handle.clone());
        }
        for (line, origin) in &prepaint.marks {
            let _ = line.paint(*origin, self.config.mark_line_height, window, cx);
        }
        for (line, card, background) in &prepaint.tooltips {
            window.paint_quad(quad(
                *card,
                px(4.0),
                *background,
                Edges::<Pixels>::default(),
                gpui::transparent_black(),
                BorderStyle::default(),
            ));
            let (padding_x, padding_y) = self.config.size.tooltip_padding();
            let y = card.origin.y + padding_y + px(2.0);
            let _ = line.paint(
                point(card.origin.x + padding_x, y),
                self.config.mark_line_height,
                window,
                cx,
            );
        }

        if !self.config.disabled {
            register_mouse_interaction(window, &self.config, prepaint);
        }
        register_keyboard_interaction(window, &self.config);
    }
}

/// Register the mouse listeners of a slider for the next frame.
///
/// Window-level mouse listeners keep working while the pointer is outside the slider bounds (the
/// drag is not clipped), and they are re-registered on every paint with the freshly painted
/// geometry.
fn register_mouse_interaction(
    window: &mut Window,
    config: &SliderConfig,
    prepaint: &SliderPrepaint,
) {
    let bounds = prepaint.bounds;
    let track_left = prepaint.track_left;
    let track_width = prepaint.track_width;
    let tooltip_area = config.tooltip_area;
    let hitbox = Bounds::new(
        point(
            bounds.origin.x,
            bounds.origin.y + tooltip_area - config.size.handle_size() / 2.0,
        ),
        size(
            bounds.size.width,
            config.size.handle_size() * 2.0,
        ),
    );
    let min = config.min;
    let max = config.max;
    let span = config.span;
    let step = config.step;
    let value = config.value;
    let focus_handle = config.focus_handle.clone();
    let interaction = config.interaction.clone();
    let on_change = config.on_change.clone();
    let on_change_complete = config.on_change_complete.clone();

    // Mouse down: focus, pick a handle and jump to the clicked position.
    let down_interaction = interaction.clone();
    let down_on_change = on_change.clone();
    let down_focus = focus_handle.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble
            || event.button != MouseButton::Left
            || !hitbox.contains(&event.position)
        {
            return;
        }
        down_focus.focus(window);
        let target = value_at_x(
            event.position.x,
            track_left,
            track_width,
            min,
            max,
            span,
            step,
        );
        let handle_index = match value {
            SliderValue::Single(_) => 0,
            SliderValue::Range(start, end) => {
                if (target - start).abs() <= (target - end).abs() {
                    0
                } else {
                    1
                }
            }
        };
        let next = value.with_handle(handle_index, target);
        down_interaction.update(cx, |interaction, _cx| {
            interaction.dragging = Some(handle_index);
            interaction.active = handle_index;
            interaction.local_value = Some(next);
        });
        if let Some(handler) = down_on_change.as_ref() {
            handler(&next, window, cx);
        }
    });

    // Mouse move: update the dragged value.
    let move_interaction = interaction.clone();
    let move_on_change = on_change.clone();
    let move_on_change_complete = on_change_complete.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        let (dragging, base) = {
            let state = move_interaction.read(cx);
            (state.dragging, state.local_value.unwrap_or(value))
        };
        let Some(handle_index) = dragging else {
            return;
        };
        if !event.dragging() {
            // The mouse-up was not delivered (for example outside the window); finish the drag.
            move_interaction.update(cx, |interaction, _cx| interaction.dragging = None);
            if let Some(handler) = move_on_change_complete.as_ref() {
                handler(&base, window, cx);
            }
            return;
        }
        let target = value_at_x(
            event.position.x,
            track_left,
            track_width,
            min,
            max,
            span,
            step,
        );
        let next = base.with_handle(handle_index, target);
        move_interaction.update(cx, |interaction, _cx| {
            interaction.local_value = Some(next);
        });
        if let Some(handler) = move_on_change.as_ref() {
            handler(&next, window, cx);
        }
    });

    // Mouse up: finish the drag.
    let up_interaction = interaction;
    let up_on_change = on_change.clone();
    let up_on_change_complete = on_change_complete;
    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        let Some(handle_index) =
            up_interaction.update(cx, |interaction, _cx| interaction.dragging.take())
        else {
            return;
        };
        let base = up_interaction
            .read(cx)
            .local_value
            .unwrap_or(value);
        let target = value_at_x(
            event.position.x,
            track_left,
            track_width,
            min,
            max,
            span,
            step,
        );
        let next = base.with_handle(handle_index, target);
        up_interaction.update(cx, |interaction, _cx| {
            interaction.local_value = Some(next);
        });
        if let Some(handler) = up_on_change.as_ref() {
            handler(&next, window, cx);
        }
        if let Some(handler) = up_on_change_complete.as_ref() {
            handler(&next, window, cx);
        }
    });
}

/// Register the keyboard listener of a slider for the next frame.
fn register_keyboard_interaction(window: &mut Window, config: &SliderConfig) {
    if config.disabled {
        return;
    }
    let focus_handle = config.focus_handle.clone();
    let value = config.value;
    let min = config.min;
    let max = config.max;
    let step = config.step;
    let interaction = config.interaction.clone();
    let on_change = config.on_change.clone();
    let on_change_complete = config.on_change_complete.clone();
    window.on_key_event(move |event: &KeyDownEvent, _phase, window, cx| {
        if !focus_handle.is_focused(window) {
            return;
        }
        let base = interaction.read(cx).local_value.unwrap_or(value);
        let active = interaction.read(cx).active;
        let delta = match event.keystroke.key.as_str() {
            "left" | "down" => -step.unwrap_or(1.0),
            "right" | "up" => step.unwrap_or(1.0),
            "home" => {
                let next = if base.is_range() {
                    SliderValue::Range(min, base.end())
                } else {
                    SliderValue::Single(min)
                };
                interaction.update(cx, |interaction, _cx| {
                    interaction.local_value = Some(next);
                });
                if let Some(handler) = on_change.as_ref() {
                    handler(&next, window, cx);
                }
                if let Some(handler) = on_change_complete.as_ref() {
                    handler(&next, window, cx);
                }
                cx.stop_propagation();
                return;
            }
            "end" => {
                let next = if base.is_range() {
                    SliderValue::Range(base.start(), max)
                } else {
                    SliderValue::Single(max)
                };
                interaction.update(cx, |interaction, _cx| {
                    interaction.local_value = Some(next);
                });
                if let Some(handler) = on_change.as_ref() {
                    handler(&next, window, cx);
                }
                if let Some(handler) = on_change_complete.as_ref() {
                    handler(&next, window, cx);
                }
                cx.stop_propagation();
                return;
            }
            _ => return,
        };
        let current = base.handle_value(active);
        let next_value = snap_value(current + delta, min, max, step);
        let next = base.with_handle(active, next_value);
        if next == base {
            return;
        }
        interaction.update(cx, |interaction, _cx| {
            interaction.local_value = Some(next);
        });
        if let Some(handler) = on_change.as_ref() {
            handler(&next, window, cx);
        }
        if let Some(handler) = on_change_complete.as_ref() {
            handler(&next, window, cx);
        }
        cx.stop_propagation();
    });
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalization_swaps_bounds_and_clamps() {
        let slider = Slider::new("test")
            .min(100.0)
            .max(0.0)
            .value(SliderValue::Single(150.0));
        let (min, max, span, value) = slider.normalized();
        assert_eq!((min, max), (0.0, 100.0));
        assert!((span - 100.0).abs() < f32::EPSILON);
        assert_eq!(value, SliderValue::Single(100.0));
    }

    #[test]
    fn range_values_are_sorted() {
        let slider = Slider::new("test").value(SliderValue::Range(80.0, 20.0));
        let (_, _, _, value) = slider.normalized();
        assert_eq!(value, SliderValue::Range(20.0, 80.0));
    }

    #[test]
    fn snap_value_respects_step() {
        assert_eq!(snap_value(7.0, 0.0, 100.0, Some(5.0)), 5.0);
        assert_eq!(snap_value(8.0, 0.0, 100.0, Some(5.0)), 10.0);
        assert_eq!(snap_value(3.0, 0.0, 10.0, Some(0.5)), 3.0);
        assert_eq!(snap_value(0.26, 0.0, 1.0, Some(0.1)), 0.3);
        assert_eq!(snap_value(0.26, 0.0, 1.0, None), 0.26);
        assert_eq!(snap_value(-5.0, 0.0, 1.0, Some(0.1)), 0.0);
    }

    #[test]
    fn mark_generation() {
        let marks = resolve_marks(&SliderMarks::Number(2), None, 0.0, 100.0);
        assert_eq!(marks.len(), 2);
        assert_eq!(marks[0], (0.0, "0".to_string()));
        assert_eq!(marks[1], (100.0, "100".to_string()));

        let marks = resolve_marks(&SliderMarks::Number(5), None, 0.0, 100.0);
        assert_eq!(
            marks.iter().map(|(value, _)| *value).collect::<Vec<_>>(),
            vec![0.0, 25.0, 50.0, 75.0, 100.0]
        );

        let marks = resolve_marks(&SliderMarks::Number(0), None, 0.0, 100.0);
        assert!(marks.is_empty());

        let format: SliderFormatter = Rc::new(|value| format!("{value}%"));
        let marks = resolve_marks(
            &SliderMarks::Values(vec![20.0, 50.0, 200.0]),
            Some(&format),
            0.0,
            100.0,
        );
        assert_eq!(marks, vec![(20.0, "20%".to_string()), (50.0, "50%".to_string())]);
    }

    #[test]
    fn fill_fractions_for_single_and_range() {
        let (start, end) = fill_fractions(SliderValue::Single(25.0), 0.0, 100.0, false, None);
        assert!((start - 0.0).abs() < f32::EPSILON);
        assert!((end - 0.25).abs() < f32::EPSILON);

        let (start, end) =
            fill_fractions(SliderValue::Single(25.0), 0.0, 100.0, false, Some(50.0));
        assert!((start - 0.25).abs() < f32::EPSILON);
        assert!((end - 0.5).abs() < f32::EPSILON);

        let (start, end) = fill_fractions(SliderValue::Single(25.0), 0.0, 100.0, true, None);
        assert!((start - 0.25).abs() < f32::EPSILON);
        assert!((end - 1.0).abs() < f32::EPSILON);

        let (start, end) = fill_fractions(SliderValue::Range(20.0, 60.0), 0.0, 100.0, false, None);
        assert!((start - 0.2).abs() < f32::EPSILON);
        assert!((end - 0.6).abs() < f32::EPSILON);
    }

    #[test]
    fn value_at_x_clamps_and_snaps() {
        let value = value_at_x(px(50.0), px(0.0), px(100.0), 0.0, 100.0, 100.0, Some(1.0));
        assert_eq!(value, 50.0);
        let value = value_at_x(px(-10.0), px(0.0), px(100.0), 0.0, 100.0, 100.0, Some(1.0));
        assert_eq!(value, 0.0);
        let value = value_at_x(px(140.0), px(0.0), px(100.0), 0.0, 100.0, 100.0, Some(1.0));
        assert_eq!(value, 100.0);
    }

    #[test]
    fn slider_value_handles() {
        let single = SliderValue::Single(10.0);
        assert_eq!(single.handle_count(), 1);
        assert_eq!(single.handle_value(0), 10.0);
        assert_eq!(single.start(), 10.0);
        assert_eq!(single.end(), 10.0);

        let range = SliderValue::Range(20.0, 80.0);
        assert_eq!(range.handle_count(), 2);
        assert_eq!(range.handle_value(1), 80.0);
        // Gravity uses rc-slider with `pushable={false}`, so handles cannot cross: dragging the
        // start handle past the end clamps it to the end instead of reordering or pushing.
        assert_eq!(range.with_handle(0, 90.0), SliderValue::Range(80.0, 80.0));
        assert_eq!(range.with_handle(1, 10.0), SliderValue::Range(20.0, 20.0));
    }

    #[test]
    fn sizes_match_gravity_metrics() {
        assert_eq!(SliderSize::S.handle_size(), px(15.0));
        assert_eq!(SliderSize::M.handle_size(), px(18.0));
        assert_eq!(SliderSize::L.handle_size(), px(21.0));
        assert_eq!(SliderSize::Xl.handle_size(), px(24.0));
        assert_eq!(SliderSize::S.rail_size(), px(3.0));
        assert_eq!(SliderSize::Xl.rail_size(), px(6.0));
        assert_eq!(SliderSize::M.track_padding(), px(7.0));
        assert_eq!(SliderSize::M.name(), "m");
    }

    #[test]
    fn format_mark_values() {
        assert_eq!(format_mark_value(0.0), "0");
        assert_eq!(format_mark_value(100.0), "100");
        assert_eq!(format_mark_value(55.0), "55");
        assert_eq!(format_mark_value(0.5), "0.5");
    }
}
