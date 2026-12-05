//! Gravity [`ColorPicker`] — a desktop colour picker adapted from the web component.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/ColorPicker/`: `ColorPicker.tsx`,
//! `ColorPicker.scss` (CSS block `.g-color-picker`), `components/ColorDisplay/*` and
//! `components/HexInput/*`. The trigger follows `ColorDisplay`: a colour swatch in front of a
//! `100px` field showing the HEX value (or just the swatch in `compact` mode), sized
//! `s`/`m`/`l`/`xl` exactly like the SCSS maps (swatch 18/22/28/36px inside a 24/28/36/44px
//! control).
//!
//! ## Desktop adaptation (deliberate deviations)
//!
//! The web component's popup is `@uiw/react-color` — saturation/hue/alpha canvases plus a
//! `Popup` overlay. Neither canvas painting nor the overlay primitive are part of this port yet,
//! so the panel is a **desktop adaptation**:
//!
//! * The dropdown is an inline, absolutely positioned panel (under the trigger) with a swatch grid
//!   and a HEX input — no saturation/hue canvases, no alpha channel (`withAlpha` is not ported;
//!   only opaque `#rrggbb`/`#rgb` values are supported).
//! * The overlay is **not** a `Popup`: `components/popup.rs` is owned by another agent and was not
//!   available when this component was written. `ColorPicker::render_panel` returns the plain
//!   panel element and `render` only wraps it in an absolute container, so switching to
//!   `Popup::new(..).content(panel)` later is a small localised change (search for "Popup swap
//!   point").
//! * Clicking outside does not close the panel (no outside-click primitive yet); the trigger,
//!   picking a swatch, Enter and Escape do. Escape also cancels HEX editing.
//! * The HEX field is a minimal single-line editor (hexdigits, Backspace, Enter, Escape) — the
//!   full Gravity `TextInput` port with selection/IME arrives in another task and is deliberately
//!   not a dependency here. There is no text caret animation; the focused field shows the Gravity
//!   focus ring and a 1px caret block.
//! * The panel is a standard Gravity floating surface (`base-float`, `shadows.popup`, 1px
//!   `line-generic`, 6px radius) instead of a web popup with an arrow.
//!
//! The value model is controlled exactly like the web component: `value` + `on_update`, plus
//! `open`/`on_open_change` for the panel. When `open` is not provided the picker keeps its own
//! (window-keyed) open state.

use std::fmt;
use std::rc::Rc;

use gpui::{
    App, ClickEvent, Div, ElementId, Hsla, IntoElement, KeyDownEvent, Pixels, RenderOnce,
    SharedString, Styled, Window, div, hsla, prelude::*, px, rgb,
};

use crate::styling::{h_flex, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, control_heights, spacing};

/// Gravity's `DEFAULT_COLOR` (`#000000`).
pub const DEFAULT_COLOR: &str = "#000000";

/// The default swatch grid of the desktop panel.
///
/// These are *colour values* offered for selection (data, not theme tokens): a mix of neutral,
/// brand and semantic hues. The brand/semantic entries follow the Gravity light palette so the
/// picker feels native next to the rest of the library.
pub const DEFAULT_SWATCHES: [&str; 18] = [
    "#000000", "#262626", "#595959", "#8c8c8c", "#bfbfbf", "#ffffff", //
    "#ffbe5c", "#ff8c42", "#e5533d", "#c4294d", "#a64d79", "#7a4fd1", //
    "#3f7ae0", "#2f9ed8", "#2fb5a8", "#36a852", "#9fae2f", "#c9a227",
];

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

    /// The corner radius of the swatch (`--g-border-radius-*` per size).
    pub fn swatch_radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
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

/// Parses `#rgb` / `#rrggbb` (case-insensitive, `#` optional) into an opaque [`Hsla`].
pub fn parse_hex_color(value: &str) -> Option<Hsla> {
    let value = value.trim();
    let hex = value.strip_prefix('#').unwrap_or(value);
    let (r, g, b) = match hex.len() {
        3 => {
            let mut chars = hex.chars();
            let r = chars.next()?.to_digit(16)?;
            let g = chars.next()?.to_digit(16)?;
            let b = chars.next()?.to_digit(16)?;
            ((r * 17) as u32, (g * 17) as u32, (b * 17) as u32)
        }
        6 => {
            let r = u32::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u32::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u32::from_str_radix(&hex[4..6], 16).ok()?;
            (r, g, b)
        }
        _ => return None,
    };
    Some(rgb((r << 16) | (g << 8) | b).into())
}

/// Formats an [`Hsla`] as a Gravity-style lowercase `#rrggbb` string.
pub fn color_to_hex(color: Hsla) -> String {
    let rgba: gpui::Rgba = color.into();
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u32;
    format!(
        "#{:02x}{:02x}{:02x}",
        channel(rgba.r),
        channel(rgba.g),
        channel(rgba.b)
    )
}

/// The controlled/owned state of the popup panel, stored in window-keyed state.
#[derive(Debug)]
struct PanelState {
    open: bool,
    editing: bool,
    buffer: String,
}

type ColorUpdateHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// A colour picker: swatch trigger + inline palette + HEX input.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::ColorPicker;
/// # fn build() -> impl gpui::IntoElement {
/// ColorPicker::new("brand-color")
///     .value("#ffbe5c")
///     .on_update(|_hex, _window, _cx| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct ColorPicker {
    id: SharedString,
    value: SharedString,
    size: ColorPickerSize,
    compact: bool,
    disabled: bool,
    open: Option<bool>,
    default_open: bool,
    swatches: Vec<SharedString>,
    on_update: Option<ColorUpdateHandler>,
    on_open_change: Option<OpenChangeHandler>,
}

impl ColorPicker {
    /// A picker with `id`, initially showing [`DEFAULT_COLOR`].
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: DEFAULT_COLOR.into(),
            size: ColorPickerSize::M,
            compact: false,
            disabled: false,
            open: None,
            default_open: false,
            swatches: DEFAULT_SWATCHES
                .iter()
                .map(|value| SharedString::from(*value))
                .collect(),
            on_update: None,
            on_open_change: None,
        }
    }

    /// The current HEX value (Gravity `value`). Invalid values render a neutral black swatch.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    /// The picker size (Gravity `size`, default `m`).
    pub fn size(mut self, size: ColorPickerSize) -> Self {
        self.size = size;
        self
    }

    /// Show only the swatch, without the HEX field (Gravity `compact`).
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Disabled state.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls the panel (Gravity `open`); without it the picker keeps its own open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// The initial panel state when `open` is not controlled (Gravity `defaultOpen`).
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// Replaces the swatch grid of the panel.
    pub fn swatches(mut self, swatches: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.swatches = swatches.into_iter().map(Into::into).collect();
        self
    }

    /// Called with the new HEX value when the user picks a colour or commits the HEX input.
    pub fn on_update(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_update = Some(Rc::new(handler));
        self
    }

    /// Called when the panel should open/close (Gravity `onOpenChange`).
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// The swatch element shared by the trigger and the compact variant.
    fn render_swatch(theme: &Theme, size: ColorPickerSize, color: Hsla) -> impl IntoElement {
        div()
            .flex_shrink_0()
            .w(size.swatch_height())
            .h(size.swatch_height())
            .rounded(size.swatch_radius(theme))
            .bg(color)
            // The web swatch paints a checkerboard behind the colour; an opaque colour covers it.
            // A hairline border keeps white/very light swatches visible on both themes.
            .border_1()
            .border_color(theme.color.line_generic)
    }

    /// The dropdown panel content: swatch grid + HEX input.
    ///
    /// Kept separate from `render` on purpose: this is the element that would be handed to a
    /// `Popup` once the overlay primitive lands (see the module docs).
    fn render_panel(
        &self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
        state: &gpui::Entity<PanelState>,
        current: Hsla,
    ) -> Div {
        let editing = state.read(cx).editing;
        let buffer = state.read(cx).buffer.clone();
        let on_update = self.on_update.clone();
        let current_hex = color_to_hex(current);

        let mut grid = v_flex().gap(spacing::X2);
        let mut row = h_flex().gap(spacing::X2);
        let mut cell_count = 0usize;
        let cells_per_row = 6usize;
        for (index, swatch) in self.swatches.iter().enumerate() {
            let Some(swatch_color) = parse_hex_color(swatch) else {
                continue;
            };
            let selected = color_to_hex(swatch_color).eq_ignore_ascii_case(&current_hex);
            let element_id = ElementId::Name(format!("{}-swatch-{index}", self.id).into());
            let (focus_handle, _) = keyed_focus_handle(element_id.clone(), window, cx);
            let focus_ring = theme.shadows.focus_ring.clone();
            let border_color = if selected {
                theme.color.base_brand
            } else {
                theme.color.line_generic
            };
            let hover_border = theme.color.line_generic_hover;
            let handler = on_update.clone();
            let swatch_value = swatch.clone();
            let state_click = state.clone();

            let mut cell = div()
                .id(element_id)
                .flex_shrink_0()
                .w(px(24.0))
                .h(px(24.0))
                .rounded(theme.radius.s)
                .bg(swatch_color)
                .border_1()
                .border_color(border_color)
                .cursor_pointer()
                .track_focus(&focus_handle)
                .hover(move |cell| cell.border_color(hover_border))
                .focus(move |cell| cell.shadow(focus_ring.clone()))
                .on_click(move |_event: &ClickEvent, window, cx| {
                    if let Some(handler) = &handler {
                        handler(swatch_value.clone(), window, cx);
                    }
                    state_click.update(cx, |state, cx| {
                        state.editing = false;
                        state.open = false;
                        cx.notify();
                    });
                });
            if selected {
                // 2px brand ring on the selected swatch (GPUI has no `outline`).
                cell = cell.border_2().border_color(theme.color.base_brand);
            }
            row = row.child(cell);
            cell_count += 1;
            if cell_count % cells_per_row == 0 {
                grid = grid.child(std::mem::replace(&mut row, h_flex().gap(spacing::X2)));
            }
        }
        if cell_count % cells_per_row != 0 {
            grid = grid.child(row);
        }

        // HEX input row (minimal editor, see the module docs).
        let input_element_id = ElementId::Name(format!("{}-hex-input", self.id).into());
        let (input_focus_handle, _) = keyed_focus_handle(input_element_id.clone(), window, cx);
        let input_focus_ring = theme.shadows.focus_ring.clone();
        let input_border = if editing {
            theme.color.line_focus
        } else {
            theme.color.line_generic
        };
        let text_color = theme.color.text_primary;
        let placeholder_color = theme.color.text_hint;
        let display: String = if editing {
            buffer.clone()
        } else {
            self.value.to_string()
        };
        let has_text = !display.trim().is_empty();
        let state_click = state.clone();
        let state_keys = state.clone();
        let value = self.value.clone();
        let handler_for_enter = on_update.clone();

        let input = div()
            .id(input_element_id)
            .flex()
            .items_center()
            .gap(px(1.0))
            .h(control_heights::M - px(2.0))
            .px(spacing::X1)
            .rounded(theme.radius.s)
            .border_1()
            .border_color(input_border)
            .text_color(if has_text {
                text_color
            } else {
                placeholder_color
            })
            .font_family(theme.font_sans)
            .text_size(theme.typography.body_1.font_size)
            .line_height(theme.typography.body_1.line_height)
            .cursor_text()
            .track_focus(&input_focus_handle)
            .focus(move |input| input.shadow(input_focus_ring.clone()))
            .on_click(move |_event: &ClickEvent, window, cx| {
                state_click.update(cx, |state, cx| {
                    if !state.editing {
                        state.editing = true;
                        state.buffer = value.to_string();
                    }
                    cx.notify();
                });
                window.focus(&input_focus_handle);
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                match key {
                    "escape" => {
                        state_keys.update(cx, |state, cx| {
                            state.editing = false;
                            state.open = false;
                            state.buffer.clear();
                            cx.notify();
                        });
                    }
                    "enter" => {
                        let committed = state_keys.read(cx).buffer.clone();
                        if let Some(handler) = &handler_for_enter {
                            if let Some(color) = parse_hex_color(&committed) {
                                handler(color_to_hex(color).into(), window, cx);
                            }
                        }
                        state_keys.update(cx, |state, cx| {
                            state.editing = false;
                            cx.notify();
                        });
                    }
                    "backspace" | "delete" => {
                        state_keys.update(cx, |state, cx| {
                            if state.editing {
                                state.buffer.pop();
                                cx.notify();
                            }
                        });
                    }
                    _ => {
                        if let Some(typed) = event.keystroke.key_char.as_deref() {
                            if let Some(ch) = typed.chars().next() {
                                if ch.is_ascii_hexdigit() {
                                    state_keys.update(cx, |state, cx| {
                                        if state.editing && state.buffer.len() < 7 {
                                            state.buffer.push(ch);
                                            cx.notify();
                                        }
                                    });
                                }
                            }
                        }
                    }
                }
            })
            .child(if has_text {
                div().child(display)
            } else {
                div().child("Type a hex colour")
            })
            .when(editing, |input| {
                input.child(
                    div()
                        .w(px(1.0))
                        .h(theme.typography.body_1.line_height)
                        .bg(theme.color.text_primary),
                )
            });

        let label = h_flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(theme.typography.caption_2.font_size)
                    .line_height(theme.typography.caption_2.line_height)
                    .font_weight(theme.typography.caption_2.font_weight)
                    .text_color(theme.color.text_secondary)
                    .child("Palette"),
            )
            .child(
                div()
                    .text_size(theme.typography.caption_2.font_size)
                    .line_height(theme.typography.caption_2.line_height)
                    .text_color(theme.color.text_hint)
                    .child(current_hex),
            );

        v_flex()
            .w_full()
            .gap(spacing::X2)
            .child(label)
            .child(grid)
            .child(input)
    }
}

impl fmt::Debug for ColorPicker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ColorPicker")
            .field("id", &self.id)
            .field("value", &self.value)
            .field("size", &self.size)
            .field("compact", &self.compact)
            .field("disabled", &self.disabled)
            .field("open", &self.open)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let state_id = ElementId::Name(format!("{}-panel-state", self.id).into());
        let state = window.use_keyed_state(state_id, cx, |_, _| PanelState {
            open: self.default_open,
            editing: false,
            buffer: String::new(),
        });
        let panel_open = if self.disabled {
            false
        } else {
            match self.open {
                Some(open) => open,
                None => state.read(cx).open,
            }
        };

        let current = parse_hex_color(&self.value).unwrap_or_else(|| hsla(0.0, 0.0, 0.0, 1.0));
        let control_height = self.size.control_height();
        let control_radius = self.size.control_radius(&theme);
        let trigger_element_id = ElementId::Name(format!("{}-trigger", self.id).into());
        let (trigger_focus_handle, _) = keyed_focus_handle(trigger_element_id.clone(), window, cx);
        let trigger_focus_ring = theme.shadows.focus_ring.clone();

        // One click handler shared by both trigger shapes: toggle the panel (controlled or owned)
        // and notify the app.
        let next_open = !panel_open;
        let uncontrolled = self.open.is_none();
        let state_toggle = state.clone();
        let open_change = self.on_open_change.clone();
        let on_toggle = move |window: &mut Window, cx: &mut App| {
            if !uncontrolled {
                state_toggle.update(cx, |state, cx| {
                    state.editing = false;
                    cx.notify();
                });
            } else {
                state_toggle.update(cx, |state, cx| {
                    state.open = next_open;
                    state.editing = false;
                    cx.notify();
                });
            }
            if let Some(handler) = &open_change {
                handler(next_open, window, cx);
            }
        };

        let hover_border = theme.color.line_generic_hover;
        let trigger = if self.compact {
            let mut swatch = div()
                .id(trigger_element_id)
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .w(self.size.swatch_height())
                .h(self.size.swatch_height())
                .rounded(self.size.swatch_radius(&theme))
                .track_focus(&trigger_focus_handle)
                .focus(move |element| element.shadow(trigger_focus_ring.clone()))
                .child(Self::render_swatch(&theme, self.size, current));
            if self.disabled {
                swatch = swatch.cursor_default();
            } else {
                swatch = swatch
                    .cursor_pointer()
                    .hover(move |element| element.border_color(hover_border))
                    .on_click(move |_event: &ClickEvent, window, cx| on_toggle(window, cx));
            }
            swatch
        } else {
            let mut element = h_flex()
                .id(trigger_element_id)
                .items_center()
                .h(control_height)
                .w(px(100.0))
                .pl(px(1.0))
                .pr(spacing::X2)
                .gap(spacing::X1)
                .border_1()
                .border_color(theme.color.line_generic)
                .rounded(control_radius)
                .bg(theme.color.base_background)
                .text_color(if self.disabled {
                    theme.color.text_hint
                } else {
                    theme.color.text_primary
                })
                .font_family(theme.font_sans)
                .text_size(theme.typography.body_1.font_size)
                .line_height(theme.typography.body_1.line_height)
                .track_focus(&trigger_focus_handle)
                .focus(move |element| element.shadow(trigger_focus_ring.clone()))
                .child(Self::render_swatch(&theme, self.size, current))
                .child(
                    div()
                        .flex_1()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(self.value.clone()),
                );
            if self.disabled {
                element = element.cursor_default();
            } else {
                element = element
                    .cursor_pointer()
                    .hover(move |element| element.border_color(hover_border))
                    .on_click(move |_event: &ClickEvent, window, cx| on_toggle(window, cx));
            }
            element
        };

        // ---------------------------------------------------------------
        // Popup swap point: once `components/popup.rs` is available, replace this absolute
        // wrapper with `Popup::new(..).content(panel)` anchored to the trigger. The panel content
        // (`render_panel`) does not change.
        // ---------------------------------------------------------------
        let panel = if panel_open {
            let panel_width = px(200.0);
            Some(
                div()
                    .absolute()
                    .top(control_height + px(4.0))
                    .left(px(0.0))
                    .w(panel_width)
                    .p(spacing::X2)
                    .rounded(theme.radius.m)
                    .border_1()
                    .border_color(theme.color.line_generic)
                    .bg(theme.color.base_float)
                    .shadow(theme.shadows.popup.clone())
                    .child(self.render_panel(&theme, window, cx, &state, current)),
            )
        } else {
            None
        };

        div().relative().child(trigger).children(panel)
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
