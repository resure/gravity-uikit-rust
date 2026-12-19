//! Gravity [`Slider`] — single-value and range slider.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0: `Slider/Slider.{tsx,scss}`,
//! `Slider/BaseSlider/BaseSlider.scss`, `Slider/SliderTooltip/SliderTooltip.scss` and
//! `Slider/variables.scss`. Mirrors the four sizes (handle 15/18/21/24px, rail 3/4/5/6px), the
//! brand-yellow track, the ring handle with its focus ring, the value tooltip, marks,
//! `startPoint`/`inverted` fills, the disabled/error states and keyboard control (arrows, Home,
//! End, Page Up and Page Down).
//!
//! # Model
//!
//! Pass a [`SliderValue`] with [`Slider::value`] for controlled updates. An uncontrolled slider
//! starts at [`Slider::default_value`], its fill origin, or the minimum. Both report changes
//! through `on_change` and completion through `on_change_complete`:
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
//! * `step(None)` remains continuous by default. Enable [`Slider::snap_to_marks`] for the
//!   web slider’s mark-only mode.
//! * Range thumbs stop at each other by default. Enable [`Slider::allow_cross`] to match the
//!   web slider’s default crossing behavior.
//! * No vertical sliders.

use std::rc::Rc;

use gpui::{
    App, BorderStyle, Bounds, CursorStyle, DispatchPhase, Edges, Element, ElementId, Entity,
    FocusHandle, GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId, IntoElement,
    LayoutId, MouseButton, MouseDownEvent, MouseExitEvent, MouseMoveEvent, MouseUpEvent, PaintQuad,
    ParentElement, PathBuilder, Pixels, Point, RenderOnce, SharedString, Style, TextRun, Window,
    div, point, prelude::*, px, quad, relative, size,
};

use gpui_base::A11yDisabledExt;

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

    fn clamped(self, min: f32, max: f32) -> Self {
        match self {
            Self::Single(value) => Self::Single(value.clamp(min, max)),
            Self::Range(start, end) => {
                let start = start.clamp(min, max);
                let end = end.clamp(min, max);
                Self::Range(start.min(end), start.max(end))
            }
        }
    }

    fn aligned(self, min: f32, max: f32, step: Option<f32>, stops: &[f32]) -> Self {
        let align = |value| nearest_selectable_value(value, min, max, step, stops);
        match self {
            Self::Single(value) => Self::Single(align(value)),
            Self::Range(start, end) => Self::Range(align(start), align(end)),
        }
    }

    fn move_handle(self, index: usize, value: f32, allow_cross: bool) -> (Self, usize) {
        match self {
            Self::Single(_) => (Self::Single(value), 0),
            Self::Range(_, end) if index == 0 && allow_cross && value > end => {
                (Self::Range(end, value), 1)
            }
            Self::Range(start, _) if index == 1 && allow_cross && value < start => {
                (Self::Range(value, start), 0)
            }
            Self::Range(_, end) if index == 0 => (Self::Range(value.min(end), end), 0),
            Self::Range(start, _) => (Self::Range(start, value.max(start)), 1),
        }
    }

    fn closest_handle(self, value: f32) -> usize {
        match self {
            Self::Single(_) => 0,
            Self::Range(start, end) => usize::from((value - end).abs() <= (value - start).abs()),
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
    /// For the hovered, focused or dragged thumb. The default.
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

#[derive(Clone, Copy, Debug, Default)]
pub struct SliderStyleOverrides {
    pub rail_height: Option<Pixels>,
    pub rail_inset: Option<Pixels>,
    pub rail_background: Option<Hsla>,
    pub rail_border: Option<Hsla>,
    pub fill_background: Option<Hsla>,
    pub fill_border: Option<Hsla>,
    pub thumb_diameter: Option<Pixels>,
    pub thumb_background: Option<Hsla>,
    pub thumb_border_width: Option<Pixels>,
}

#[derive(Clone, Copy)]
struct SliderDrag {
    index: usize,
    grab_offset: Pixels,
    last_x: Pixels,
}

#[derive(Default)]
struct SliderInteraction {
    dragging: Option<SliderDrag>,
    hovered: Option<usize>,
    pressed_mark: Option<f32>,
    local_value: Option<SliderValue>,
    owned: bool,
}

/// A Gravity slider.
///
/// See the [module docs](self) for the value model.
#[derive(IntoElement)]
pub struct Slider {
    handle_labels: [Option<SharedString>; 2],
    id: SharedString,
    value: Option<SliderValue>,
    default_value: Option<SliderValue>,
    min: f32,
    max: f32,
    step: Option<f32>,
    snap_to_marks: bool,
    allow_cross: bool,
    size: SliderSize,
    style_overrides: SliderStyleOverrides,
    marks: SliderMarks,
    mark_format: Option<SliderFormatter>,
    tooltip_display: SliderTooltipDisplay,
    tooltip_format: Option<SliderFormatter>,
    start_point: Option<f32>,
    inverted: bool,
    rtl: Option<bool>,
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
            handle_labels: [None, None],
            value: None,
            default_value: None,
            min: 0.0,
            max: 100.0,
            step: Some(1.0),
            snap_to_marks: false,
            allow_cross: false,
            size: SliderSize::M,
            style_overrides: SliderStyleOverrides::default(),
            marks: SliderMarks::default(),
            mark_format: None,
            tooltip_display: SliderTooltipDisplay::Auto,
            tooltip_format: None,
            start_point: None,
            inverted: false,
            rtl: None,
            disabled: false,
            invalid: false,
            error_message: None,
            on_change: None,
            on_change_complete: None,
        }
    }

    /// The value: a `f32` for a single slider, a `(start, end)` pair for a range slider.
    pub fn value(mut self, value: impl Into<SliderValue>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The initial value for an uncontrolled slider.
    pub fn default_value(mut self, value: impl Into<SliderValue>) -> Self {
        self.default_value = Some(value.into());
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

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.handle_labels = [Some(label.clone()), Some(label)];
        self
    }

    pub fn range_labels(
        mut self,
        start: impl Into<SharedString>,
        end: impl Into<SharedString>,
    ) -> Self {
        self.handle_labels = [Some(start.into()), Some(end.into())];
        self
    }

    /// The step; pass `None` for a continuous slider (Gravity `step={null}`).
    pub fn step(mut self, step: impl Into<Option<f32>>) -> Self {
        self.step = step.into().filter(|step| step.is_finite() && *step > 0.0);
        self
    }

    /// Includes marks among the selectable stops. With no step, only marks and endpoints are used.
    pub fn snap_to_marks(mut self, snap: bool) -> Self {
        self.snap_to_marks = snap;
        self
    }

    /// Allows the active range thumb to pass the other thumb.
    pub fn allow_cross(mut self, allow: bool) -> Self {
        self.allow_cross = allow;
        self
    }

    /// The size.
    pub fn size(mut self, size: SliderSize) -> Self {
        self.size = size;
        self
    }

    pub fn style_overrides(mut self, overrides: SliderStyleOverrides) -> Self {
        self.style_overrides = overrides;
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

    pub fn rtl(mut self, rtl: bool) -> Self {
        self.rtl = Some(rtl);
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

    /// Called when a pointer or adjustment key is released.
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
        let value = self
            .value
            .or(self.default_value)
            .unwrap_or_else(|| {
                SliderValue::Single(if self.inverted {
                    max
                } else {
                    self.start_point.unwrap_or(min)
                })
            })
            .clamped(min, max);
        (min, max, span, value)
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (min, max, span, mut value) = self.normalized();
        let theme = cx.theme().clone();
        let size = self.size;
        let marks = resolve_marks(&self.marks, self.mark_format.as_ref(), min, max);
        let stops: Rc<[f32]> = if self.snap_to_marks {
            marks
                .iter()
                .map(|(value, _)| *value)
                .chain([min, max])
                .collect()
        } else {
            Rc::from([])
        };

        let interaction = window.use_keyed_state(
            ElementId::Name(format!("{}-slider-interaction", self.id).into()),
            cx,
            |_, _| SliderInteraction::default(),
        );
        let owned = self.value.is_none();
        let align =
            |value: SliderValue| value.clamped(min, max).aligned(min, max, self.step, &stops);
        value = align(value);
        interaction.update(cx, |interaction, _| {
            let changed_model = owned != interaction.owned;
            if owned
                && !changed_model
                && let Some(previous) = interaction.local_value
            {
                value = align(previous);
            }
            let changed_shape = interaction
                .local_value
                .is_some_and(|previous| previous.is_range() != value.is_range());
            if self.disabled || changed_shape || changed_model {
                interaction.dragging = None;
                interaction.hovered = None;
                interaction.pressed_mark = None;
            }
            if owned || interaction.dragging.is_none() {
                interaction.local_value = Some(value);
            } else {
                interaction.local_value = interaction.local_value.map(align);
            }
            interaction.owned = owned;
        });
        let focus_handles = (0..value.handle_count())
            .filter(|_| !self.disabled)
            .map(|index| {
                keyed_focus_handle(
                    ElementId::Name(format!("{}-slider-focus-{index}", self.id).into()),
                    window,
                    cx,
                )
                .0
                .tab_stop(true)
            })
            .collect::<Rc<[_]>>();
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
            mark_line_height
        };
        let thumb_diameter = self
            .style_overrides
            .thumb_diameter
            .unwrap_or_else(|| size.handle_size())
            .max(px(1.0));
        let height = tooltip_area + thumb_diameter + mark_area;

        let input = SliderInput {
            value,
            min,
            max,
            span,
            step: self.step,
            stops,
            allow_cross: self.allow_cross,
            rtl: self
                .rtl
                .unwrap_or_else(|| crate::theme::direction(cx).is_rtl()),
            focus_handles,
            interaction,
            on_change: self.on_change,
            on_change_complete: self.on_change_complete,
        };
        let config = SliderConfig {
            size,
            style_overrides: self.style_overrides,
            thumb_diameter,
            marks,
            tooltip_display: self.tooltip_display,
            tooltip_format: self.tooltip_format.or(self.mark_format),
            start_point: self.start_point,
            inverted: self.inverted,
            disabled: self.disabled,
            invalid: self.invalid,
            input: input.clone(),
            colors: SliderColors::new(&theme),
            font_family: theme.body_font(),
            font_weight: gpui::FontWeight::NORMAL,
            height,
            tooltip_area,
            mark_line_height,
            mark_font_size: size.mark_font_size(&theme),
        };

        let mut root = div()
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .child(SliderElement { config });
        let current = input.current(cx);
        for index in 0..current.handle_count() {
            let number = current.handle_value(index);
            let fraction = input.track_fraction(value_fraction(number, min, span));
            let mut thumb = div()
                .id(ElementId::Name(format!("{}-thumb-{index}", self.id).into()))
                .absolute()
                .top(tooltip_area)
                .left(relative(fraction))
                .ml(-thumb_diameter * fraction)
                .size(thumb_diameter)
                .role(gpui::Role::Slider)
                .aria_orientation(gpui::accesskit::Orientation::Horizontal)
                .aria_min_numeric_value(min.into())
                .aria_max_numeric_value(max.into())
                .aria_numeric_value(number.into())
                .when_some(self.step, |thumb, step| {
                    thumb.aria_numeric_value_step(step.into())
                })
                .when_some(self.handle_labels[index].clone(), |thumb, label| {
                    thumb.aria_label(label)
                });
            if let Some(handle) = input.focus_handles.get(index) {
                thumb = thumb.track_focus(handle);
                for (action, direction) in [
                    (gpui::accesskit::Action::Increment, 1),
                    (gpui::accesskit::Action::Decrement, -1),
                ] {
                    let input = input.clone();
                    thumb = thumb.on_a11y_action(action, move |_, window, cx| {
                        let current = input.current(cx).handle_value(index);
                        let target = input.keyboard_target(current, SliderKey::Step(direction));
                        input.update_handle(index, target, window, cx);
                        input.complete(window, cx);
                    });
                }
            }
            root = root.child(thumb.a11y_disabled(self.disabled));
        }
        if !self.disabled {
            let on_key_down = input.clone();
            let on_key_up = input.clone();
            root = root
                .on_key_down(move |event, window, cx| {
                    if let Some(key) = slider_key(event.keystroke.key.as_str(), on_key_down.rtl)
                        && let Some(index) = on_key_down.focused_handle(window)
                    {
                        window.prevent_default();
                        let current = on_key_down.current(cx).handle_value(index);
                        let target = on_key_down.keyboard_target(current, key);
                        let value = on_key_down.update_handle(index, target, window, cx);
                        if on_key_down.allow_cross
                            && index == 1
                            && matches!(value, SliderValue::Range(start, end) if start == end)
                        {
                            on_key_down.focus_handles[0].focus(window, cx);
                        }
                        cx.stop_propagation();
                    }
                })
                .on_key_up(move |event, window, cx| {
                    if slider_key(event.keystroke.key.as_str(), on_key_up.rtl).is_some()
                        && on_key_up.focused_handle(window).is_some()
                    {
                        on_key_up.complete(window, cx);
                        cx.stop_propagation();
                    }
                });
        }

        if self.invalid
            && !self.disabled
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

/// Snap a value to the slider step. `None` keeps the value continuous.
fn snap_value(value: f32, min: f32, max: f32, step: Option<f32>) -> f32 {
    let value = value.clamp(min, max);
    match step {
        Some(step) if step > 0.0 => {
            let steps = ((value - min) / step).round();
            let snapped = min + steps * step;
            let decimals = |number: f32| {
                number
                    .to_string()
                    .split_once('.')
                    .map_or(0, |(_, fraction)| fraction.len())
            };
            let factor = 10f32.powi(decimals(step).max(decimals(min)) as i32);
            ((snapped * factor).round() / factor).clamp(min, max)
        }
        _ => value,
    }
}

fn nearest_selectable_value(
    target: f32,
    min: f32,
    max: f32,
    step: Option<f32>,
    stops: &[f32],
) -> f32 {
    if stops.is_empty() && step.is_none() {
        return target.clamp(min, max);
    }
    stops
        .iter()
        .copied()
        .chain(step.map(|step| snap_value(target, min, max, Some(step))))
        .chain([min, max])
        .min_by(|a, b| {
            (target - *a)
                .abs()
                .total_cmp(&(target - *b).abs())
                .then_with(|| b.total_cmp(a))
        })
        .unwrap_or(target)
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
    let mut points: Vec<f32> = match marks {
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
    points.sort_by(f32::total_cmp);
    points.dedup();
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SliderKey {
    Step(i32),
    Start,
    End,
}

fn slider_key(key: &str, rtl: bool) -> Option<SliderKey> {
    match key {
        "left" => Some(SliderKey::Step(if rtl { 1 } else { -1 })),
        "right" => Some(SliderKey::Step(if rtl { -1 } else { 1 })),
        "down" => Some(SliderKey::Step(-1)),
        "up" => Some(SliderKey::Step(1)),
        "pageup" => Some(SliderKey::Step(2)),
        "pagedown" => Some(SliderKey::Step(-2)),
        "home" => Some(SliderKey::Start),
        "end" => Some(SliderKey::End),
        _ => None,
    }
}

#[derive(Clone)]
struct SliderInput {
    value: SliderValue,
    min: f32,
    max: f32,
    span: f32,
    step: Option<f32>,
    stops: Rc<[f32]>,
    allow_cross: bool,
    rtl: bool,
    focus_handles: Rc<[FocusHandle]>,
    interaction: Entity<SliderInteraction>,
    on_change: Option<SliderChangeHandler>,
    on_change_complete: Option<SliderChangeHandler>,
}

impl SliderInput {
    fn track_fraction(&self, fraction: f32) -> f32 {
        if self.rtl { 1.0 - fraction } else { fraction }
    }

    fn current(&self, cx: &App) -> SliderValue {
        self.interaction.read(cx).local_value.unwrap_or(self.value)
    }

    fn focused_handle(&self, window: &Window) -> Option<usize> {
        self.focus_handles
            .iter()
            .position(|handle| handle.is_focused(window))
    }

    fn update_handle(
        &self,
        index: usize,
        target: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> SliderValue {
        let current = self.current(cx);
        let (next, moved_handle) = current.move_handle(index, target, self.allow_cross);
        if current == next {
            return current;
        }
        let was_focused = self
            .focus_handles
            .get(index)
            .is_some_and(|handle| handle.is_focused(window));
        self.interaction.update(cx, |interaction, cx| {
            interaction.local_value = Some(next);
            if let Some(drag) = &mut interaction.dragging {
                drag.index = moved_handle;
            }
            cx.notify();
        });
        if moved_handle != index && was_focused {
            self.focus_handles[moved_handle].focus(window, cx);
        }
        if let Some(handler) = &self.on_change {
            handler(&next, window, cx);
        }
        next
    }

    fn drag_to(
        &self,
        drag: SliderDrag,
        x: Pixels,
        track_left: Pixels,
        track_width: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) {
        if drag.last_x == x {
            return;
        }
        self.interaction.update(cx, |interaction, _| {
            if let Some(current_drag) = &mut interaction.dragging {
                current_drag.last_x = x;
            }
        });
        let target = self.pointer_target(x - drag.grab_offset, track_left, track_width);
        self.update_handle(drag.index, target, window, cx);
    }

    fn complete(&self, window: &mut Window, cx: &mut App) {
        let next = self.current(cx);
        self.interaction.update(cx, |interaction, cx| {
            interaction.dragging = None;
            cx.notify();
        });
        if let Some(handler) = &self.on_change_complete {
            handler(&next, window, cx);
        }
    }

    fn pointer_target(&self, x: Pixels, track_left: Pixels, track_width: Pixels) -> f32 {
        let fraction = ((x - track_left) / track_width).clamp(0.0, 1.0);
        let target = self.min + self.track_fraction(fraction) * self.span;
        nearest_selectable_value(target, self.min, self.max, self.step, &self.stops)
    }

    fn keyboard_target(&self, current: f32, key: SliderKey) -> f32 {
        let amount = match key {
            SliderKey::Start => return self.min,
            SliderKey::End => return self.max,
            SliderKey::Step(amount) => amount,
        };
        let mut current = current;
        for _ in 0..amount.abs() {
            let increment = if self.step.is_none() && !self.stops.is_empty() {
                None
            } else {
                Some(snap_value(
                    current + (amount.signum() as f32 * self.step.unwrap_or(1.0)),
                    self.min,
                    self.max,
                    self.step,
                ))
            };
            current = self
                .stops
                .iter()
                .copied()
                .chain(
                    self.step
                        .map(|step| snap_value(current, self.min, self.max, Some(step))),
                )
                .chain(increment)
                .chain([self.min, self.max])
                .filter(|candidate| {
                    if amount > 0 {
                        *candidate > current
                    } else {
                        *candidate < current
                    }
                })
                .min_by(|a, b| (current - *a).abs().total_cmp(&(current - *b).abs()))
                .unwrap_or(current);
        }
        current
    }
}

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
            tooltip_background_disabled: theme
                .color
                .base_background
                .blend(theme.color.base_generic_accent)
                .into(),
            tooltip_background_error: theme.color.base_danger_heavy.into(),
            tooltip_text: theme.color.text_brand_contrast.into(),
            tooltip_text_disabled: theme.color.text_complementary.into(),
            tooltip_text_error: theme.color.text_light_primary.into(),
            mark_text: theme.color.text_secondary.into(),
        }
    }
}

struct SliderConfig {
    size: SliderSize,
    style_overrides: SliderStyleOverrides,
    thumb_diameter: Pixels,
    marks: Vec<(f32, String)>,
    tooltip_display: SliderTooltipDisplay,
    tooltip_format: Option<SliderFormatter>,
    start_point: Option<f32>,
    inverted: bool,
    disabled: bool,
    invalid: bool,
    input: SliderInput,
    colors: SliderColors,
    font_family: SharedString,
    font_weight: gpui::FontWeight,
    height: Pixels,
    tooltip_area: Pixels,
    mark_line_height: Pixels,
    mark_font_size: Pixels,
}

struct SliderMark {
    value: f32,
    text: gpui::ShapedLine,
    bounds: Bounds<Pixels>,
}

struct SliderPrepaint {
    hitbox: Option<Hitbox>,
    track_bounds: Bounds<Pixels>,
    track_left: Pixels,
    track_width: Pixels,
    rail: PaintQuad,
    fill: Option<PaintQuad>,
    handles: Vec<PaintQuad>,
    handle_hitboxes: Vec<Hitbox>,
    handle_rings: Vec<Option<PaintQuad>>,
    dots: Vec<PaintQuad>,
    marks: Vec<SliderMark>,
    mark_hitboxes: Vec<Hitbox>,
    tooltips: Vec<(gpui::ShapedLine, Bounds<Pixels>, Hsla)>,
}

struct SliderElement {
    config: SliderConfig,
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
        let input = &config.input;
        let (dragging_handle, hovered_handle, value) = {
            let interaction = input.interaction.read(cx);
            (
                interaction.dragging.map(|drag| drag.index),
                interaction.hovered,
                input.current(cx),
            )
        };
        let focused_handle = input.focused_handle(window);
        let hitbox =
            (!config.disabled).then(|| window.insert_hitbox(bounds, HitboxBehavior::Normal));

        let style = config.style_overrides;
        let handle_size = config.thumb_diameter;
        let rail_size = style
            .rail_height
            .unwrap_or_else(|| slider_size.rail_size())
            .max(px(1.0))
            .min(handle_size);
        let padding = handle_size / 2.0;
        let track_left = bounds.origin.x + padding;
        let track_width = (bounds.size.width - padding * 2.0).max(px(1.0));
        let track_top = bounds.origin.y + config.tooltip_area;
        let rail_y = track_top + (handle_size - rail_size) / 2.0;
        let track_bounds = Bounds::new(
            point(bounds.left(), track_top),
            size(bounds.size.width, handle_size),
        );
        let x_on_track = |fraction: f32| track_left + track_width * input.track_fraction(fraction);
        let x_for = |value: f32| x_on_track(value_fraction(value, input.min, input.span));
        let rail_extension =
            (padding.floor() - style.rail_inset.unwrap_or_default().max(px(0.0))).max(px(0.0));

        let rail_color = if config.disabled {
            colors.rail_disabled
        } else if config.invalid {
            colors.rail_error
        } else {
            style.rail_background.unwrap_or(colors.rail)
        };
        let rail_border = (!config.disabled && !config.invalid)
            .then_some(style.rail_border)
            .flatten();
        let border_width = |border: Option<Hsla>| {
            Edges::all(if border.is_some() {
                px(1.0)
            } else {
                Pixels::ZERO
            })
        };
        let rail = quad(
            Bounds::new(
                point(track_left - rail_extension, rail_y),
                size(track_width + rail_extension * 2.0, rail_size),
            ),
            px(4.0),
            rail_color,
            border_width(rail_border),
            rail_border.unwrap_or_else(gpui::transparent_black),
            BorderStyle::default(),
        );

        let filled_track = if config.disabled || config.invalid {
            None
        } else {
            let inverted =
                config.inverted || config.start_point.is_some_and(|point| point >= input.max);
            let (start, end) =
                fill_fractions(value, input.min, input.span, inverted, config.start_point);
            let fill_to_edge = !value.is_range()
                && (inverted || config.start_point.is_none_or(|point| point <= input.min));
            let from = x_on_track(start);
            let to = x_on_track(end);
            let fill_left_edge = inverted == input.rtl;
            let start_x = from.min(to)
                - if fill_to_edge && fill_left_edge {
                    rail_extension
                } else {
                    px(0.0)
                };
            let end_x = from.max(to)
                + if fill_to_edge && !fill_left_edge {
                    rail_extension
                } else {
                    px(0.0)
                };
            Some(quad(
                Bounds::new(
                    point(start_x, rail_y),
                    size((end_x - start_x).max(px(0.0)), rail_size),
                ),
                if fill_to_edge { px(4.0) } else { Pixels::ZERO },
                style.fill_background.unwrap_or(colors.track),
                border_width(style.fill_border),
                style.fill_border.unwrap_or_else(gpui::transparent_black),
                BorderStyle::default(),
            ))
        };

        let handle_count = value.handle_count();
        let handle_border = if config.disabled {
            colors.handle_border_disabled
        } else if config.invalid {
            colors.handle_border_error
        } else {
            colors.handle_border
        };
        let mut handles = Vec::with_capacity(handle_count);
        let mut handle_hitboxes = Vec::with_capacity(handle_count);
        let mut handle_rings = Vec::with_capacity(handle_count);
        let mut tooltips = Vec::with_capacity(handle_count);
        let handle_background = if config.disabled || config.invalid {
            colors.handle_background
        } else {
            style.thumb_background.unwrap_or(colors.handle_background)
        };
        let handle_border_width = (!config.disabled && !config.invalid)
            .then_some(style.thumb_border_width)
            .flatten()
            .unwrap_or_else(|| slider_size.rail_size())
            .max(px(0.0))
            .min(handle_size / 2.0);
        let pointer = window.mouse_position();
        for index in 0..handle_count {
            let handle_value = value.handle_value(index);
            let center = point(x_for(handle_value), rail_y + rail_size / 2.0);
            let handle_bounds = Bounds::new(
                point(center.x - handle_size / 2.0, center.y - handle_size / 2.0),
                size(handle_size, handle_size),
            );
            handle_hitboxes.push(window.insert_hitbox(handle_bounds, HitboxBehavior::Normal));
            handles.push(quad(
                handle_bounds,
                handle_size / 2.0,
                handle_background,
                Edges::all(handle_border_width),
                handle_border,
                BorderStyle::default(),
            ));
            let ring_width = if dragging_handle == Some(index) {
                px(4.0)
            } else if focused_handle == Some(index) {
                px(3.0)
            } else {
                px(0.0)
            };
            handle_rings.push((ring_width > px(0.0)).then(|| {
                quad(
                    handle_bounds.dilate(ring_width),
                    handle_size / 2.0 + ring_width,
                    if config.invalid {
                        colors.handle_focus_error
                    } else {
                        colors.handle_focus
                    },
                    Edges::<Pixels>::default(),
                    gpui::transparent_black(),
                    BorderStyle::default(),
                )
            }));

            let tooltip_visible = match config.tooltip_display {
                SliderTooltipDisplay::Off => false,
                SliderTooltipDisplay::On => true,
                SliderTooltipDisplay::Auto => {
                    [dragging_handle, focused_handle].contains(&Some(index))
                        || hovered_handle == Some(index) && handle_bounds.contains(&pointer)
                }
            };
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
                let card_x = center.x - card_width / 2.0;
                let card_y = center.y - handle_size / 2.0 - px(6.0) - card_height;
                tooltips.push((
                    shaped,
                    Bounds::new(point(card_x, card_y), size(card_width, card_height)),
                    background,
                ));
            }
        }

        let mut marks = Vec::new();
        let mut dots = Vec::new();
        let mut mark_hitboxes = Vec::new();
        let marks_top = track_top + handle_size;
        for (index, (value, label)) in config.marks.iter().enumerate() {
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
            let fraction = input.track_fraction(value_fraction(*value, input.min, input.span));
            if !config.disabled && !config.invalid && index > 0 && index + 1 < config.marks.len() {
                let dot_size = rail_size - px(2.0);
                dots.push(quad(
                    Bounds::new(
                        point(x_for(*value) - dot_size / 2.0, rail_y + px(1.0)),
                        size(dot_size, dot_size),
                    ),
                    dot_size / 2.0,
                    colors.track,
                    Edges::<Pixels>::default(),
                    gpui::transparent_black(),
                    BorderStyle::default(),
                ));
            }
            let x = if fraction <= 0.0 {
                bounds.origin.x
            } else if fraction >= 1.0 {
                bounds.origin.x + bounds.size.width - shaped.width
            } else {
                (x_for(*value) - shaped.width / 2.0)
                    .max(bounds.origin.x)
                    .min(bounds.origin.x + bounds.size.width - shaped.width)
            };
            let bounds = Bounds::new(
                point(x, marks_top),
                size(shaped.width, config.mark_line_height),
            );
            mark_hitboxes.push(window.insert_hitbox(bounds, HitboxBehavior::Normal));
            marks.push(SliderMark {
                value: *value,
                text: shaped,
                bounds,
            });
        }

        SliderPrepaint {
            hitbox,
            track_bounds,
            track_left,
            track_width,
            rail,
            fill: filled_track,
            handles,
            handle_hitboxes,
            handle_rings,
            dots,
            marks,
            mark_hitboxes,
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
        for dot in &prepaint.dots {
            window.paint_quad(dot.clone());
        }
        let active = self
            .config
            .input
            .focused_handle(window)
            .or_else(|| self.config.input.interaction.read(cx).hovered);
        let paint_handle = |index: usize, window: &mut Window| {
            let handle = &prepaint.handles[index];
            if let Some(Some(ring)) = prepaint.handle_rings.get(index) {
                window.paint_quad(ring.clone());
            }
            window.paint_quad(handle.clone());
        };
        for index in 0..prepaint.handles.len() {
            if active != Some(index) {
                paint_handle(index, window);
            }
        }
        if let Some(active) = active.filter(|index| *index < prepaint.handles.len()) {
            paint_handle(active, window);
        }
        for mark in &prepaint.marks {
            let _ = mark.text.paint(
                mark.bounds.origin,
                self.config.mark_line_height,
                gpui::TextAlign::Left,
                None,
                window,
                cx,
            );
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
            let pin_center = card.center().x;
            let pin_base = card.bottom();
            paint_tooltip_pin(window, pin_center, pin_base, *background);
            let (padding_x, padding_y) = self.config.size.tooltip_padding();
            let y = card.origin.y + padding_y + px(2.0);
            let _ = line.paint(
                point(card.origin.x + padding_x, y),
                self.config.mark_line_height,
                gpui::TextAlign::Left,
                None,
                window,
                cx,
            );
        }

        let dragged = self.config.input.interaction.read(cx).dragging;
        for (index, handle) in prepaint.handle_hitboxes.iter().enumerate() {
            let cursor = if self.config.disabled {
                CursorStyle::OperationNotAllowed
            } else if dragged.is_some_and(|drag| drag.index == index) {
                CursorStyle::ClosedHand
            } else {
                CursorStyle::OpenHand
            };
            window.set_cursor_style(cursor, handle);
        }
        let mark_cursor = if self.config.disabled {
            CursorStyle::OperationNotAllowed
        } else {
            CursorStyle::PointingHand
        };
        for mark in &prepaint.mark_hitboxes {
            window.set_cursor_style(mark_cursor, mark);
        }
        if let Some(hitbox) = &prepaint.hitbox {
            register_mouse_interaction(window, &self.config.input, prepaint, hitbox);
        }
    }
}

fn paint_tooltip_pin(window: &mut Window, x: Pixels, y: Pixels, color: Hsla) {
    let point_at = |dx, dy| point(x + px(dx), y + px(dy));
    let mut path = PathBuilder::fill();
    path.move_to(point_at(-5.3, 0.0));
    path.cubic_bezier_to(point_at(0.0, 5.0), point_at(-1.77, 0.0), point_at(0.0, 5.0));
    path.cubic_bezier_to(point_at(5.3, 0.0), point_at(0.0, 5.0), point_at(1.77, 0.0));
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn hovered_handle(
    handle_bounds: &[Bounds<Pixels>],
    position: Point<Pixels>,
    preferred: Option<usize>,
) -> Option<usize> {
    preferred
        .filter(|index| {
            handle_bounds
                .get(*index)
                .is_some_and(|bounds| bounds.contains(&position))
        })
        .or_else(|| {
            handle_bounds
                .iter()
                .rposition(|bounds| bounds.contains(&position))
        })
}

fn mark_at(marks: &[(Bounds<Pixels>, f32)], position: Point<Pixels>) -> Option<f32> {
    marks
        .iter()
        .rev()
        .find_map(|(bounds, value)| bounds.contains(&position).then_some(*value))
}

fn register_mouse_interaction(
    window: &mut Window,
    input: &SliderInput,
    prepaint: &SliderPrepaint,
    hitbox: &Hitbox,
) {
    let track_bounds = prepaint.track_bounds;
    let track_left = prepaint.track_left;
    let track_width = prepaint.track_width;
    let thumbs: Rc<[_]> = prepaint
        .handles
        .iter()
        .map(|handle| handle.bounds)
        .collect();
    let marks: Rc<[_]> = prepaint
        .marks
        .iter()
        .map(|mark| (mark.bounds, mark.value))
        .collect();

    let down_input = input.clone();
    let down_hitbox = hitbox.clone();
    let down_marks = marks.clone();
    let down_thumbs = thumbs.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble
            || event.button != MouseButton::Left
            || !down_hitbox.is_hovered(window)
        {
            return;
        }
        if let Some(mark) = mark_at(&down_marks, event.position) {
            down_input
                .interaction
                .update(cx, |interaction, _| interaction.pressed_mark = Some(mark));
            cx.stop_propagation();
        } else if track_bounds.contains(&event.position) {
            let current = down_input.current(cx);
            let hit_thumb = hovered_handle(
                &down_thumbs,
                event.position,
                down_input.focused_handle(window),
            );
            let (index, target, grab_offset) = if let Some(index) = hit_thumb {
                (
                    index,
                    current.handle_value(index),
                    event.position.x - down_thumbs[index].center().x,
                )
            } else {
                let target = down_input.pointer_target(event.position.x, track_left, track_width);
                (current.closest_handle(target), target, px(0.0))
            };

            down_input.focus_handles[index].focus(window, cx);
            down_input.interaction.update(cx, |interaction, cx| {
                interaction.dragging = Some(SliderDrag {
                    index,
                    grab_offset,
                    last_x: event.position.x,
                });
                cx.notify();
            });
            down_input.update_handle(index, target, window, cx);
            cx.stop_propagation();
        }
    });

    let move_input = input.clone();
    let move_hitbox = hitbox.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        let hover = move_hitbox
            .is_hovered(window)
            .then(|| hovered_handle(&thumbs, event.position, move_input.focused_handle(window)))
            .flatten();
        let drag = move_input.interaction.update(cx, |interaction, cx| {
            if interaction.hovered != hover {
                interaction.hovered = hover;
                cx.notify();
            }
            if event.pressed_button.is_none() {
                interaction.pressed_mark = None;
            }
            interaction.dragging
        });
        if let Some(drag) = drag {
            if event.pressed_button == Some(MouseButton::Left) {
                move_input.drag_to(drag, event.position.x, track_left, track_width, window, cx);
                cx.stop_propagation();
            } else {
                move_input.complete(window, cx);
            }
        }
    });

    let exit_interaction = input.interaction.clone();
    window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
        if phase == DispatchPhase::Capture {
            exit_interaction.update(cx, |interaction, cx| {
                if interaction.hovered.take().is_some() {
                    cx.notify();
                }
            });
        }
    });

    let up_input = input.clone();
    let up_hitbox = hitbox.clone();
    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
        if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
            return;
        }
        let (drag, pressed_mark) = up_input.interaction.update(cx, |interaction, _| {
            (interaction.dragging, interaction.pressed_mark.take())
        });
        if let Some(drag) = drag {
            up_input.drag_to(drag, event.position.x, track_left, track_width, window, cx);
            up_input.complete(window, cx);
            cx.stop_propagation();
        } else if let Some(mark) = pressed_mark
            && up_hitbox.is_hovered(window)
            && mark_at(&marks, event.position) == Some(mark)
        {
            let index = up_input.current(cx).closest_handle(mark);
            up_input.update_handle(index, mark, window, cx);
            up_input.complete(window, cx);
            cx.stop_propagation();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn range_exposes_each_thumb_and_follows_rtl_keys(cx: &mut gpui::TestAppContext) {
        struct Range;
        impl Render for Range {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Slider::new("range")
                    .default_value((20., 80.))
                    .range_labels("From", "To")
                    .step(5.)
                    .rtl(true)
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Range);
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("left");
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        for property in [
            "From",
            "To",
            "Slider",
            "Increment",
            "Decrement",
            r#""numeric_value": 25.0"#,
            r#""numeric_value": 80.0"#,
            r#""numeric_value_step": 5.0"#,
            r#""min_numeric_value": 0.0"#,
            r#""max_numeric_value": 100.0"#,
        ] {
            assert!(tree.contains(property), "{tree}");
        }
    }

    #[test]
    fn right_to_left_reverses_only_horizontal_arrows() {
        assert_eq!(slider_key("left", false), Some(SliderKey::Step(-1)));
        assert_eq!(slider_key("left", true), Some(SliderKey::Step(1)));
        assert_eq!(slider_key("right", true), Some(SliderKey::Step(-1)));
        for key in ["up", "down", "pageup", "pagedown", "home", "end"] {
            assert_eq!(slider_key(key, true), slider_key(key, false));
        }
    }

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
    fn implicit_slider_value_starts_at_the_fill_origin() {
        let value = |slider: Slider| slider.normalized().3;
        assert_eq!(
            value(Slider::new("test").min(-20.0)),
            SliderValue::Single(-20.0)
        );
        assert_eq!(
            value(Slider::new("test").start_point(50.0)),
            SliderValue::Single(50.0)
        );
        assert_eq!(
            value(Slider::new("test").start_point(140.0)),
            SliderValue::Single(100.0)
        );
        assert_eq!(
            value(Slider::new("test").start_point(50.0).inverted(true)),
            SliderValue::Single(100.0),
        );
        assert_eq!(
            value(Slider::new("test").start_point(50.0).default_value(30.0)),
            SliderValue::Single(30.0),
        );
    }

    #[test]
    fn crossing_keeps_the_moving_thumb() {
        let start = SliderValue::Range(20.0, 60.0);
        let (next, moved_handle) = start.move_handle(0, 75.0, true);
        assert_eq!((next, moved_handle), (SliderValue::Range(60.0, 75.0), 1));
        assert_eq!(
            next.move_handle(moved_handle, 30.0, true),
            (SliderValue::Range(30.0, 60.0), 0)
        );
        assert_eq!(start.closest_handle(40.0), 1);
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
        assert_eq!(snap_value(0.25, 0.0, 0.25, Some(0.1)), 0.25);
        assert_eq!(snap_value(0.36, 0.25, 1.0, Some(0.1)), 0.35);
    }

    #[test]
    fn off_mark_values_align_to_selectable_stops() {
        let stops = [10.0, 20.0, 50.0, 55.0, 65.0, 80.0];
        assert_eq!(
            SliderValue::Single(17.0).aligned(0.0, 100.0, None, &stops),
            SliderValue::Single(20.0)
        );
        assert_eq!(
            SliderValue::Range(17.0, 53.0).aligned(0.0, 100.0, None, &stops),
            SliderValue::Range(20.0, 55.0)
        );
        assert_eq!(
            SliderValue::Range(11.0, 98.0).aligned(0.0, 100.0, Some(12.0), &stops),
            SliderValue::Range(12.0, 100.0)
        );
    }

    #[test]
    fn an_overlapping_mark_receives_clicks_in_paint_order() {
        let label = |x| Bounds::new(point(px(x), px(20.0)), size(px(16.0), px(16.0)));
        for (first, second) in [(40.0, 48.0), (48.0, 40.0)] {
            let marks = [(label(first), 50.0), (label(second), 60.0)];
            assert_eq!(mark_at(&marks, point(px(52.0), px(25.0))), Some(60.0));
        }
        let marks = [(label(40.0), 50.0), (label(48.0), 60.0)];
        assert_eq!(mark_at(&marks, point(px(42.0), px(25.0))), Some(50.0));
        assert_eq!(mark_at(&marks, point(px(52.0), px(45.0))), None);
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
            &SliderMarks::Values(vec![50.0, 20.0, 50.0, 200.0]),
            Some(&format),
            0.0,
            100.0,
        );
        assert_eq!(
            marks,
            vec![(20.0, "20%".to_string()), (50.0, "50%".to_string())]
        );
    }

    #[test]
    fn fill_fractions_for_single_and_range() {
        let (start, end) = fill_fractions(SliderValue::Single(25.0), 0.0, 100.0, false, None);
        assert!((start - 0.0).abs() < f32::EPSILON);
        assert!((end - 0.25).abs() < f32::EPSILON);

        let (start, end) = fill_fractions(SliderValue::Single(25.0), 0.0, 100.0, false, Some(50.0));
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
    fn slider_value_handles() {
        let single = SliderValue::Single(10.0);
        assert_eq!(single.handle_count(), 1);
        assert_eq!(single.handle_value(0), 10.0);
        assert_eq!(single.start(), 10.0);
        assert_eq!(single.end(), 10.0);

        let range = SliderValue::Range(20.0, 80.0);
        assert_eq!(range.handle_count(), 2);
        assert_eq!(range.handle_value(1), 80.0);
        assert_eq!(
            range.move_handle(0, 90.0, false).0,
            SliderValue::Range(80.0, 80.0)
        );
        assert_eq!(
            range.move_handle(1, 10.0, false).0,
            SliderValue::Range(20.0, 20.0)
        );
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
