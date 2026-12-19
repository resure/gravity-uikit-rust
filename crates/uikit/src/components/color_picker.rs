//! Gravity color picker with editable HEX and RGB fields, hue, saturation and optional opacity.
//!
//! Ports v8.3.0 `src/components/ColorPicker/ColorPicker.tsx`, `ColorPicker.scss`, and their
//! color field components, including the ordered [`Popup`] placement fallbacks.
//! Applications can opt into an extra row of preset swatches.

mod color;
mod surface;

use std::cell::Cell;
use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    App, ClickEvent, DispatchPhase, Div, ElementId, Entity, Focusable, Hsla, IntoElement,
    MouseButton, MouseExitEvent, MouseUpEvent, Pixels, RenderOnce, SharedString, Styled,
    Subscription, Task, Window, canvas, div, prelude::*, px, rgb, size,
};

use crate::styling::{
    h_flex, keyboard_focus_ring, keyboard_focus_ring_scaled, keyed_focus_handle, v_flex,
};
use crate::theme::{ActiveTheme, Theme, control_heights, direction, spacing};
use crate::{
    Popup, PopupPlacement, Select, SelectOption, SelectWidth, TextInput, TextInputPin,
    TextInputSize, TextInputState,
};

use self::color::{Hsva, byte, format_hex, parse_hex};
use self::surface::{Surface, checkerboard};

/// Default color shown by the picker.
pub const DEFAULT_COLOR: &str = "#000000";

/// Preset colors available through [`ColorPicker::swatches`].
pub const DEFAULT_SWATCHES: [&str; 18] = [
    "#000000", "#262626", "#595959", "#8c8c8c", "#bfbfbf", "#ffffff", "#ffbe5c", "#ff8c42",
    "#e5533d", "#c4294d", "#a64d79", "#7a4fd1", "#3f7ae0", "#2f9ed8", "#2fb5a8", "#36a852",
    "#9fae2f", "#c9a227",
];

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum SwatchPress {
    #[default]
    Idle,
    Pointer,
    Keyboard,
}

impl SwatchPress {
    fn set(state: &Entity<Self>, press: Self, cx: &mut App) {
        if *state.read(cx) != press {
            state.update(cx, |state, cx| {
                *state = press;
                cx.notify();
            });
        }
    }

    fn release(state: &Entity<Self>, press: Self, cx: &mut App) -> bool {
        if *state.read(cx) == press {
            Self::set(state, Self::Idle, cx);
            true
        } else {
            false
        }
    }
}

/// The size of a color picker (Gravity `size` prop, `s`…`xl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorPickerSize {
    /// 24px control, 18px swatch (`s`).
    S,
    /// 28px control, 22px swatch (`m`). The default.
    #[default]
    M,
    /// 36px control, 28px swatch (`l`).
    L,
    /// 44px control, 36px swatch (`xl`).
    Xl,
}

impl ColorPickerSize {
    pub const ALL: [Self; 4] = [Self::S, Self::M, Self::L, Self::Xl];

    /// The Gravity CSS name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// The height of the trigger control (`TextInput` height for the same size).
    pub const fn control_height(self) -> Pixels {
        match self {
            Self::S => control_heights::S,
            Self::M => control_heights::M,
            Self::L => control_heights::L,
            Self::Xl => control_heights::XL,
        }
    }

    /// The swatch height (`ColorPicker.scss` `--_--height`).
    pub const fn swatch_height(self) -> Pixels {
        match self {
            Self::S => px(18.0),
            Self::M => px(22.0),
            Self::L => px(28.0),
            Self::Xl => px(36.0),
        }
    }

    /// The corner radius of the swatch (`--g-border-radius-s`).
    pub fn swatch_radius(self, theme: &Theme) -> Pixels {
        theme.radius.s
    }

    /// The corner radius of the trigger control.
    pub fn control_radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
    }
}

/// Parses `#rgb` or `#rrggbb` into an opaque color. The leading hash is optional.
pub fn parse_hex_color(value: &str) -> Option<Hsla> {
    parse_hex(value, false).map(Into::into)
}

/// Formats an opaque HEX string as lowercase `#rrggbb`.
pub fn color_to_hex(color: Hsla) -> String {
    format_hex(color.into())
}

type ColorUpdateHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Mode {
    #[default]
    Hex,
    Rgb,
}

impl Mode {
    fn name(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
        }
    }
}

struct PickerState {
    color: Hsva,
    external: Option<SharedString>,
    last_published: String,
    with_alpha: bool,
    open: bool,
    mode: Mode,
    drag: Rc<Cell<Option<Surface>>>,
    on_update: Option<ColorUpdateHandler>,
    pending: Option<Task<()>>,
}

impl PickerState {
    fn new(picker: &ColorPicker) -> Self {
        let initial = picker.value.as_ref().unwrap_or(&picker.default_value);
        let color = Hsva::parse(initial, picker.with_alpha).unwrap_or(Hsva::BLACK);
        Self {
            color,
            external: picker.value.clone(),
            last_published: color.hex(picker.with_alpha),
            with_alpha: picker.with_alpha,
            open: picker.default_open,
            mode: Mode::Hex,
            drag: Rc::default(),
            on_update: picker.on_update.clone(),
            pending: None,
        }
    }

    fn sync(&mut self, picker: &ColorPicker) {
        if self.external != picker.value || self.with_alpha != picker.with_alpha {
            self.pending.take();
            self.external = picker.value.clone();
            self.with_alpha = picker.with_alpha;
            if let Some(value) = &self.external {
                if value.trim().is_empty() {
                    self.color = Hsva::BLACK;
                } else if value.as_ref() != self.color.hex(self.with_alpha)
                    && let Some(color) = Hsva::parse(value, self.with_alpha)
                {
                    self.color = color;
                }
            }
            if !self.with_alpha {
                self.color.a = 1.0;
            }
            self.last_published = self.color.hex(self.with_alpha);
        }
        self.on_update = picker.on_update.clone();
        if !picker.open.unwrap_or(self.open) {
            self.drag.set(None);
        }
    }

    fn change(
        state: &Entity<Self>,
        color: Hsva,
        debounce: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let next = state.update(cx, |this, cx| {
            if this.color == color {
                return None;
            }
            this.pending.take();
            this.color = color;
            cx.notify();
            Some(this.color.hex(this.with_alpha))
        });
        let Some(next) = next else { return };
        if debounce {
            let weak = state.downgrade();
            let task = window.spawn(cx, async move |cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
                let _ = cx.update(|window, cx| {
                    if let Some(state) = weak.upgrade() {
                        Self::publish(&state, next, window, cx);
                    }
                });
            });
            state.update(cx, |this, _| this.pending = Some(task));
        } else {
            Self::publish(state, next, window, cx);
        }
    }

    fn publish(state: &Entity<Self>, next: String, window: &mut Window, cx: &mut App) {
        let handler = state.update(cx, |this, _| {
            if this.last_published == next {
                return None;
            }
            this.last_published.clone_from(&next);
            this.on_update.clone()
        });
        if let Some(handler) = handler {
            handler(next.into(), window, cx);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Trigger,
    Hex,
    Channel(usize),
}

impl Field {
    fn name(self) -> &'static str {
        match self {
            Self::Trigger => "value",
            Self::Hex => "hex",
            Self::Channel(index) => ["R", "G", "B", "A"][index],
        }
    }

    fn format(self, color: Hsva, with_alpha: bool) -> String {
        let rgba = color.rgba();
        match self {
            Self::Trigger | Self::Hex => color.hex(with_alpha),
            Self::Channel(index) => [
                byte(rgba.r),
                byte(rgba.g),
                byte(rgba.b),
                (rgba.a * 100.0).round() as u8,
            ][index]
                .to_string(),
        }
    }

    fn parse(self, value: &str, color: Hsva, with_alpha: bool) -> Option<Hsva> {
        match self {
            Self::Trigger | Self::Hex => Hsva::parse(value, with_alpha),
            Self::Channel(index) => {
                let value: f32 = value.trim().parse().ok()?;
                if !value.is_finite() {
                    return None;
                }
                if index == 3 {
                    return Some(Hsva {
                        a: value.clamp(0.0, 100.0).round() / 100.0,
                        ..color
                    });
                }
                let mut rgba = color.rgba();
                *[&mut rgba.r, &mut rgba.g, &mut rgba.b][index] =
                    value.clamp(0.0, 255.0).round() / 255.0;
                let mut next = Hsva::from_rgba(rgba);
                if next.s == 0.0 {
                    next.h = color.h;
                }
                Some(next)
            }
        }
    }
}

struct PickerInput {
    editor: Entity<TextInputState>,
    rendered: String,
    edited: Rc<Cell<bool>>,
    _blur: Subscription,
}

/// A color picker with controlled or owned color and popup state.
///
/// ```no_run
/// # use gravity_uikit::ColorPicker;
/// let picker = ColorPicker::new("brand-color")
///     .default_value("#ffbe5c")
///     .with_alpha(true)
///     .on_update(|_hex, _window, _cx| {});
/// ```
#[derive(IntoElement)]
pub struct ColorPicker {
    id: SharedString,
    value: Option<SharedString>,
    default_value: SharedString,
    size: ColorPickerSize,
    compact: bool,
    disabled: bool,
    with_alpha: bool,
    open: Option<bool>,
    default_open: bool,
    placement: Option<PopupPlacement>,
    swatches: Vec<SharedString>,
    on_update: Option<ColorUpdateHandler>,
    on_open_change: Option<OpenChangeHandler>,
}

impl ColorPicker {
    /// Creates a picker with an owned color initially set to [`DEFAULT_COLOR`].
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: DEFAULT_COLOR.into(),
            size: ColorPickerSize::M,
            compact: false,
            disabled: false,
            with_alpha: false,
            open: None,
            default_open: false,
            placement: None,
            swatches: Vec::new(),
            on_update: None,
            on_open_change: None,
        }
    }

    /// Supplies a controlled color as HEX(A), RGB(A), HSL(A), or HSV(A).
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Sets the initial color when the value is owned by the picker.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    /// Sets the swatch and field size.
    pub fn size(mut self, size: ColorPickerSize) -> Self {
        self.size = size;
        self
    }

    /// Shows only the swatch trigger.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Disables the swatch trigger and its value field.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Enables the alpha slider, eight-digit HEX values, and the RGB opacity field.
    pub fn with_alpha(mut self, with_alpha: bool) -> Self {
        self.with_alpha = with_alpha;
        self
    }

    /// Controls whether the popup is open.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets the initial state of the uncontrolled popup.
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// Sets the preferred popup placement. The default is bottom-start.
    pub fn popup_placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// Adds optional preset swatches below the color fields.
    pub fn swatches(mut self, swatches: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.swatches = swatches.into_iter().map(Into::into).collect();
        self
    }

    /// Receives normalized HEX(A) on commit or after 200 ms of inactivity while adjusting a color.
    pub fn on_update(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_update = Some(Rc::new(handler));
        self
    }

    /// Receives requests to open or close the popup.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    fn field(
        &self,
        field: Field,
        state: &Entity<PickerState>,
        window: &mut Window,
        cx: &mut App,
    ) -> TextInput {
        let picker = state.read(cx);
        let formatted = field.format(picker.color, picker.with_alpha);
        let id = SharedString::from(format!("{}-{}", self.id, field.name()));
        let weak = state.downgrade();
        let input = window.use_keyed_state(
            ElementId::Name(format!("{id}-editor").into()),
            cx,
            |window, cx| {
                let editor = cx.new(|cx| TextInputState::new(cx, formatted.clone()));
                let edited = Rc::new(Cell::new(false));
                let edit_on_blur = edited.clone();
                let blur_editor = editor.downgrade();
                let handle = editor.read(cx).focus_handle(cx);
                let blur = window.on_focus_out(&handle, cx, move |_, window, cx| {
                    if !edit_on_blur.replace(false) {
                        return;
                    }
                    let (Some(state), Some(editor)) = (weak.upgrade(), blur_editor.upgrade())
                    else {
                        return;
                    };
                    let value = editor.read(cx).value().to_owned();
                    window.defer(cx, move |window, cx| {
                        let picker = state.read(cx);
                        let next = field.parse(&value, picker.color, picker.with_alpha);
                        if let Some(next) =
                            next.or_else(|| (field == Field::Trigger).then_some(Hsva::BLACK))
                        {
                            PickerState::change(&state, next, field == Field::Trigger, window, cx);
                        }
                        let picker = state.read(cx);
                        let normalized = field.format(picker.color, picker.with_alpha);
                        editor.update(cx, |editor, cx| {
                            if editor.value() != normalized {
                                editor.set_value(normalized, cx);
                            }
                        });
                    });
                });
                PickerInput {
                    editor,
                    rendered: formatted.clone(),
                    edited,
                    _blur: blur,
                }
            },
        );
        let editor = input.read(cx).editor.clone();
        let edited = input.read(cx).edited.clone();
        if input.read(cx).rendered != formatted {
            input.update(cx, |this, _| this.rendered.clone_from(&formatted));
            editor.update(cx, |editor, cx| {
                if editor.value() != formatted {
                    edited.set(false);
                    editor.set_value(formatted, cx);
                }
            });
        }
        let weak = state.downgrade();
        let focus = editor.read(cx).focus_handle(cx);
        let mut input = TextInput::new(id.clone(), editor).on_change(move |value, window, cx| {
            edited.set(true);
            if matches!(field, Field::Channel(_))
                && let Some(state) = weak.upgrade()
            {
                let picker = state.read(cx);
                if let Some(next) = field.parse(value, picker.color, picker.with_alpha) {
                    PickerState::change(&state, next, true, window, cx);
                }
            }
        });
        if matches!(field, Field::Channel(_)) {
            let theme = cx.theme();
            input = input.start_content(
                div()
                    .id(ElementId::Name(format!("{id}-label").into()))
                    .px(spacing::X1)
                    .text_size(theme.typography.caption_1.font_size)
                    .text_color(theme.color.text_secondary)
                    .on_click(move |_, window, cx| focus.focus(window, cx))
                    .child(field.name()),
            );
        }
        input
    }

    fn set_open(
        &self,
        state: &Entity<PickerState>,
    ) -> impl Fn(bool, &mut Window, &mut App) + 'static {
        let controlled = self.open.is_some();
        let callback = self.on_open_change.clone();
        let weak = state.downgrade();
        move |open, window, cx| {
            if !controlled && let Some(state) = weak.upgrade() {
                state.update(cx, |this, cx| {
                    this.open = open;
                    cx.notify();
                });
            }
            if let Some(callback) = &callback {
                callback(open, window, cx);
            }
        }
    }

    fn trigger(
        &self,
        state: &Entity<PickerState>,
        open: bool,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let id = ElementId::Name(format!("{}-swatch", self.id).into());
        let focus = keyed_focus_handle(id.clone(), window, cx)
            .0
            .tab_stop(!self.disabled);
        let press = window.use_keyed_state(
            ElementId::Name(format!("{}-swatch-press", self.id).into()),
            cx,
            |_, _| SwatchPress::Idle,
        );
        if self.disabled || !window.is_window_active() {
            SwatchPress::set(&press, SwatchPress::Idle, cx);
        } else if !focus.is_focused(window) {
            SwatchPress::release(&press, SwatchPress::Keyboard, cx);
        }
        let scale = if *press.read(cx) != SwatchPress::Idle {
            0.95
        } else {
            1.0
        };
        let color = state.read(cx).color.hsla();
        let side = self.size.swatch_height();
        let radius = self.size.swatch_radius(theme);
        let inset = side * ((1.0 - scale) / 2.0);
        let mut swatch = div()
            .id(id)
            .relative()
            .size(side)
            .flex_shrink_0()
            .rounded(radius)
            .child(scaled_swatch_fill(color, radius, inset, scale));

        if !self.disabled {
            let toggle = Rc::new(self.set_open(state));
            let enter_toggle = toggle.clone();
            let space_toggle = toggle.clone();
            let pointer_press = press.clone();
            let space_press = press.clone();
            let space_release = press.clone();
            let key_focus = focus.clone();
            swatch = swatch
                .cursor_pointer()
                .track_focus(&focus)
                .capture_any_mouse_down(move |event, _, cx| {
                    if event.button == MouseButton::Left {
                        SwatchPress::set(&pointer_press, SwatchPress::Pointer, cx);
                    }
                })
                .on_key_down(move |event, window, cx| {
                    let key = event.keystroke.key.as_str();
                    if !matches!(key, "enter" | "space") {
                        return;
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                    if event.is_held {
                        return;
                    }
                    if key == "space" {
                        SwatchPress::set(&space_press, SwatchPress::Keyboard, cx);
                    } else {
                        enter_toggle(!open, window, cx);
                    }
                })
                .on_key_up(move |event, window, cx| {
                    if event.keystroke.key == "space"
                        && SwatchPress::release(&space_release, SwatchPress::Keyboard, cx)
                    {
                        window.prevent_default();
                        cx.stop_propagation();
                        if key_focus.is_focused(window) {
                            space_toggle(!open, window, cx);
                        }
                    }
                })
                .on_click(move |event, window, cx| {
                    if matches!(event, ClickEvent::Mouse(_)) {
                        toggle(!open, window, cx);
                    }
                })
                .child(
                    canvas(
                        |_, _, _| (),
                        move |_, (), window, _| {
                            let mouse_up = press.clone();
                            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                                if phase == DispatchPhase::Capture
                                    && event.button == MouseButton::Left
                                {
                                    SwatchPress::release(&mouse_up, SwatchPress::Pointer, cx);
                                }
                            });
                            window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                                if phase == DispatchPhase::Capture {
                                    SwatchPress::release(&press, SwatchPress::Pointer, cx);
                                }
                            });
                        },
                    )
                    .absolute()
                    .size_0(),
                );
            swatch = keyboard_focus_ring_scaled(
                swatch,
                &focus,
                theme.color.line_focus,
                px(1.0),
                scale,
                window,
                cx,
            );
        }

        if self.compact {
            return div().child(swatch);
        }
        let swatch = swatch.when_else(
            direction(cx).is_rtl(),
            |swatch| swatch.ml(spacing::X1),
            |swatch| swatch.mr(spacing::X1),
        );
        let (width, size) = match self.size {
            ColorPickerSize::S => (94.0, TextInputSize::S),
            ColorPickerSize::M => (100.0, TextInputSize::M),
            ColorPickerSize::L => (110.0, TextInputSize::L),
            ColorPickerSize::Xl => (126.0, TextInputSize::Xl),
        };
        div()
            .w(px(width + if self.with_alpha { 14.0 } else { 0.0 }))
            .child(
                self.field(Field::Trigger, state, window, cx)
                    .size(size)
                    .disabled(self.disabled)
                    .start_content(swatch),
            )
    }

    fn panel(
        &self,
        state: &Entity<PickerState>,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let rtl = direction(cx).is_rtl();
        let picker = state.read(cx);
        let (color, mode, drag) = (picker.color, picker.mode, picker.drag.clone());
        let weak = state.downgrade();
        let on_color = Rc::new(move |next, window: &mut Window, cx: &mut App| {
            if let Some(state) = weak.upgrade() {
                PickerState::change(&state, next, true, window, cx);
            }
        });
        let rgb = mode == Mode::Rgb;
        let channels = if self.with_alpha { 4 } else { 3 };
        // UIKit's margin-inline-start override only cancels EditableInputRGBA's left margin in LTR.
        let channel_margin = if rtl { 5.0 } else { 0.0 };
        let input_width = if rgb {
            50.0 * channels as f32 + channel_margin * (channels - 1) as f32
        } else {
            150.0
        };
        let mut panel = v_flex()
            .w(px(84.0 + input_width))
            .p(spacing::X1)
            .gap(spacing::X2);
        for surface in [Surface::Saturation, Surface::Hue, Surface::Alpha] {
            if surface != Surface::Alpha || self.with_alpha {
                panel = panel.child(surface.render(
                    &self.id,
                    color,
                    drag.clone(),
                    on_color.clone(),
                    theme,
                    window,
                    cx,
                ));
            }
        }

        let weak = state.downgrade();
        let select = Select::new(format!("{}-mode", self.id))
            .width(SelectWidth::Fixed(px(68.0)))
            .options([Mode::Hex, Mode::Rgb].map(|mode| SelectOption::new(mode.name(), mode.name())))
            .value([mode.name()])
            .on_change(move |values, _, cx| {
                if let Some(state) = weak.upgrade() {
                    state.update(cx, |picker, cx| {
                        picker.mode = if values.first().is_some_and(|value| value.as_ref() == "RGB")
                        {
                            Mode::Rgb
                        } else {
                            Mode::Hex
                        };
                        cx.notify();
                    });
                }
            });
        let mut fields = h_flex()
            .when(rtl, |row| row.flex_row_reverse())
            .items_center()
            .gap(spacing::X2)
            .child(select);
        if rgb {
            let pins = [
                TextInputPin::RoundBrick,
                TextInputPin::ClearClear,
                if self.with_alpha {
                    TextInputPin::BrickBrick
                } else {
                    TextInputPin::BrickRound
                },
                TextInputPin::ClearRound,
            ];
            let mut inputs = h_flex().when(rtl, |row| row.flex_row_reverse());
            for (index, pin) in pins.into_iter().take(channels).enumerate() {
                let field = Field::Channel(index);
                inputs = inputs.child(
                    div()
                        .w(px(50.0))
                        .when(index > 0, |field| field.ml(px(channel_margin)))
                        .child(self.field(field, state, window, cx).pin(pin)),
                );
            }
            fields = fields.child(inputs);
        } else {
            fields = fields.child(div().w(px(150.0)).child(self.field(
                Field::Hex,
                state,
                window,
                cx,
            )));
        }
        panel = panel.child(fields);

        if !self.swatches.is_empty() {
            let mut swatches = h_flex()
                .when(rtl, |row| row.flex_row_reverse())
                .flex_wrap()
                .gap(spacing::X1);
            for (index, value) in self.swatches.iter().enumerate() {
                if let Some(next) = Hsva::parse(value, self.with_alpha) {
                    let weak = state.downgrade();
                    let id = ElementId::Name(format!("{}-preset-{index}", self.id).into());
                    let focus = keyed_focus_handle(id.clone(), window, cx).0.tab_stop(true);
                    let swatch = div()
                        .id(id)
                        .track_focus(&focus)
                        .relative()
                        .size(px(20.0))
                        .cursor_pointer()
                        .rounded(px(3.0))
                        .child(swatch_fill(next.hsla(), px(3.0)))
                        .on_click(move |_, window, cx| {
                            if let Some(state) = weak.upgrade() {
                                PickerState::change(&state, next, false, window, cx);
                            }
                        });
                    swatches = swatches.child(keyboard_focus_ring(
                        swatch,
                        &focus,
                        theme.color.line_focus,
                        px(1.0),
                        window,
                        cx,
                    ));
                }
            }
            panel = panel.child(swatches);
        }
        panel
    }
}

fn swatch_fill(color: Hsla, radius: Pixels) -> impl IntoElement {
    scaled_swatch_fill(color, radius, px(0.0), 1.0)
}

fn scaled_swatch_fill(color: Hsla, radius: Pixels, inset: Pixels, scale: f32) -> impl IntoElement {
    let radius = radius * scale;
    let cell = px(4.0) * scale;
    let mut fill = div().absolute().inset(inset).rounded(radius);
    if color.a < 1.0 {
        fill = fill.child(
            canvas(
                |_, _, _| {},
                move |bounds, (), window, _| {
                    checkerboard(
                        bounds,
                        radius,
                        size(cell, cell),
                        rgb(0xcccccc).into(),
                        window,
                    )
                },
            )
            .size_full(),
        );
    }
    fill.child(div().absolute().inset_0().rounded(radius).bg(color))
}

impl fmt::Debug for ColorPicker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ColorPicker")
            .field("id", &self.id)
            .field("value", &self.value)
            .field("size", &self.size)
            .field("with_alpha", &self.with_alpha)
            .field("open", &self.open)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        super::text_input::init(cx);
        let state = window.use_keyed_state(
            ElementId::Name(format!("{}-picker", self.id).into()),
            cx,
            |_, _| PickerState::new(&self),
        );
        state.update(cx, |picker, _| picker.sync(&self));

        let open = self.open.unwrap_or(state.read(cx).open);
        let theme = cx.theme().clone();
        let trigger = self.trigger(&state, open, &theme, window, cx);
        let dismiss = self.set_open(&state);
        let mut popup = Popup::new(self.id.to_string())
            .trigger(trigger)
            .open(open)
            .dismiss_on_focus_out(true)
            .disable_transition(true)
            .on_dismiss(move |window, cx| dismiss(false, window, cx));
        popup = if let Some(placement) = self.placement {
            popup.placement(placement)
        } else {
            popup.placements([
                PopupPlacement::BottomStart,
                PopupPlacement::BottomEnd,
                PopupPlacement::LeftStart,
                PopupPlacement::LeftEnd,
                PopupPlacement::TopStart,
                PopupPlacement::TopEnd,
            ])
        };
        if open {
            popup = popup.child(self.panel(&state, &theme, window, cx));
        }
        popup
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_colours() {
        assert!(parse_hex_color("#ffbe5c").is_some());
        assert!(parse_hex_color("ffbe5c").is_some());
        assert!(parse_hex_color("#fb5").is_some());
        assert!(parse_hex_color("#gggggg").is_none());
        assert!(parse_hex_color("ffbe5").is_none());
        assert!(parse_hex_color("").is_none());
    }

    #[test]
    fn formats_hex_colours_round_trip() {
        let color = parse_hex_color("#ffbe5c").unwrap();
        assert_eq!(color_to_hex(color), "#ffbe5c");
        let shorthand = parse_hex_color("#fb5").unwrap();
        assert_eq!(color_to_hex(shorthand), "#ffbb55");
    }

    #[test]
    fn size_map_matches_scss() {
        assert_eq!(ColorPickerSize::S.swatch_height(), px(18.0));
        assert_eq!(ColorPickerSize::M.swatch_height(), px(22.0));
        assert_eq!(ColorPickerSize::L.swatch_height(), px(28.0));
        assert_eq!(ColorPickerSize::Xl.swatch_height(), px(36.0));
        assert_eq!(ColorPickerSize::S.control_height(), px(24.0));
        assert_eq!(ColorPickerSize::Xl.control_height(), px(44.0));
    }
}
