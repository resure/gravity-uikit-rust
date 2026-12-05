//! Gravity [`Checkbox`] — a controlled checkbox with an optional indeterminate state.
//!
//! Ports `@gravity-ui/uikit` v8.3.0:
//! * `src/components/Checkbox/Checkbox.tsx` and `Checkbox.scss` (sizes, states, colours),
//! * `src/components/Checkbox/CheckboxTickIcon.tsx` / `CheckboxDashIcon.tsx` (the tick and dash
//!   glyphs are painted from their original SVG path data),
//! * the shared `src/components/ControlLabel/ControlLabel.scss` layout (body-1/body-2 label,
//!   8px text gap, 0.6 label opacity when disabled, baseline alignment).
//!
//! Deliberate deviations from the web component:
//! * controlled only — the app owns `checked` and receives [`Checkbox::on_change`] calls; there is
//!   no uncontrolled `defaultChecked` (the gallery keeps the state in a small entity);
//! * GPUI has no CSS transitions, so the tick's slide-in and the 0.1s background fade are rendered
//!   in their final state immediately;
//! * the native `<input>` is not rendered: focus lives on the indicator, `Space` toggles while it
//!   is focused (GPUI's automatic Enter/Space activation is not used to avoid double toggles),
//!   and the focus ring is painted by the component. The ring touches the box instead of Gravity's
//!   `outline-offset: 1px`, because GPUI box shadows cannot leave a transparent gap;
//! * `title` tooltips are the host app's business (wrap the element in a GPUI tooltip).
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Checkbox, CheckboxSize};
//! # fn build() -> impl gpui::IntoElement {
//! Checkbox::new("terms")
//!     .label("I accept the terms")
//!     .size(CheckboxSize::L)
//!     .checked(true)
//!     .on_change(|checked, _window, _cx| println!("checked = {checked}"))
//! # }
//! ```

use std::rc::Rc;

use gpui::{
    App, Bounds, ElementId, Hsla, PathBuilder, Pixels, RenderOnce, SharedString,
    Styled, Window, canvas, div, point, prelude::*, px,
};

use crate::styling::keyed_focus_handle;
use crate::theme::{ActiveTheme, spacing};
use crate::typography::{TextStyled as _, TextVariant};

type ChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// The size of a checkbox, mirroring Gravity's `CheckboxSize` (`m | l | xl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CheckboxSize {
    /// 14×14 indicator, body-1 label. The default (`size_m`).
    #[default]
    M,
    /// 18×18 indicator, body-1 label (`size_l`).
    L,
    /// 24×24 indicator, body-2 label (`size_xl`).
    Xl,
}

impl CheckboxSize {
    /// Every size, smallest first.
    pub const ALL: [CheckboxSize; 3] = [Self::M, Self::L, Self::Xl];

    /// The Gravity CSS name (`"m"`, `"l"`, `"xl"`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// The indicator box size (`.g-checkbox_size_* .g-checkbox__indicator`).
    pub fn indicator_size(self) -> Pixels {
        match self {
            Self::M => px(14.0),
            Self::L => px(18.0),
            Self::Xl => px(24.0),
        }
    }

    /// The height of the whole control (`ControlLabel`): the body line height, or the indicator
    /// height for `xl` (`18, 18, 24`).
    pub fn control_height(self) -> Pixels {
        match self {
            Self::M | Self::L => px(18.0),
            Self::Xl => px(24.0),
        }
    }

    /// The label typography: body-1 for `m`/`l`, body-2 for `xl` (`ControlLabel_size_xl`).
    pub fn text_variant(self) -> TextVariant {
        match self {
            Self::M | Self::L => TextVariant::Body1,
            Self::Xl => TextVariant::Body2,
        }
    }

    /// The tick glyph box (`.g-checkbox__icon-svg_type_tick`: width × height).
    fn tick_size(self) -> (Pixels, Pixels) {
        match self {
            Self::M => (px(8.0), px(10.0)),
            Self::L => (px(11.0), px(9.0)),
            Self::Xl => (px(16.0), px(13.0)),
        }
    }

    /// The indeterminate dash glyph box (`.g-checkbox__icon-svg_type_dash`).
    fn dash_size(self) -> Pixels {
        match self {
            Self::M => px(12.0),
            Self::L => px(15.0),
            Self::Xl => px(22.0),
        }
    }
}

/// A Gravity checkbox.
///
/// The control is controlled: pass [`Checkbox::checked`] and handle [`Checkbox::on_change`].
/// `indeterminate` renders the dash glyph and a brand-filled box; clicking it reports
/// `checked = true`, exactly like the native checkbox behind Gravity's React component.
#[derive(IntoElement)]
pub struct Checkbox {
    id: SharedString,
    size: CheckboxSize,
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
}

impl Checkbox {
    /// A checkbox with `id` (used for focus tracking and as the element id).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: CheckboxSize::M,
            checked: false,
            indeterminate: false,
            disabled: false,
            label: None,
            on_change: None,
        }
    }

    /// The checkbox size (`m`, `l` or `xl`; Gravity's default is `m`).
    pub fn size(mut self, size: CheckboxSize) -> Self {
        self.size = size;
        self
    }

    /// Whether the box is filled with the brand colour and shows the tick.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// The indeterminate state (`.g-checkbox_indeterminate`): a brand-filled box with a dash.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Disabled state: muted colours, label at 60% opacity, no focus and no callbacks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The label text next to the box (Gravity's `content`/`children`).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Called with the new checked value when the user toggles the box. Not called while the
    /// checkbox is [`Checkbox::disabled`].
    pub fn on_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Alias for [`Checkbox::on_change`], matching Gravity's `onUpdate` prop name.
    pub fn on_update(self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change(handler)
    }

    /// The value reported when the box is activated: `true` out of the indeterminate state,
    /// otherwise the opposite of the current value.
    fn next_checked(&self) -> bool {
        if self.indeterminate { true } else { !self.checked }
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            size,
            checked,
            indeterminate,
            disabled,
            label,
            on_change,
        } = self;
        let element_id = ElementId::Name(id.clone());
        let (focus_handle, _) = keyed_focus_handle(element_id.clone(), window, cx);
        let focus_handle = focus_handle.tab_stop(true);
        let theme = cx.theme();
        let enabled = !disabled;
        let selected = checked || indeterminate;
        let next = if indeterminate { true } else { !checked };

        let group_name: SharedString = format!("checkbox-{id}").into();

        // The indicator (`.g-checkbox__indicator`): a 4px-radius box that is transparent with a
        // 1px `line-generic-accent` border, or brand-filled when checked/indeterminate.
        let mut indicator = div()
            .flex()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w(size.indicator_size())
            .h(size.indicator_size())
            .rounded(px(4.0));
        if disabled {
            indicator = indicator.bg(theme.color.base_generic_accent_disabled);
        } else if selected {
            indicator = indicator.bg(theme.color.base_brand);
        } else {
            indicator = indicator
                .border_1()
                .border_color(theme.color.line_generic_accent);
        }
        if selected {
            let glyph_color: Hsla = if disabled {
                theme.color.text_hint.into()
            } else {
                theme.color.text_brand_contrast.into()
            };
            indicator = indicator.child(checkbox_glyph(size, indeterminate, glyph_color));
        }
        if enabled {
            indicator = indicator
                .track_focus(&focus_handle)
                .focus(|style| style.shadow(theme.shadows.focus_ring.clone()));
            let handler = on_change.clone();
            indicator = indicator.on_key_down(move |event, window, cx| {
                if event.is_held || event.keystroke.modifiers.modified() {
                    return;
                }
                if event.keystroke.key == "space" {
                    cx.stop_propagation();
                    if let Some(handler) = &handler {
                        handler(next, window, cx);
                    }
                }
            });
        }
        if enabled {
            let hover_bg = selected.then_some(theme.color.base_brand_hover);
            let hover_border = (!selected).then_some(theme.color.line_generic_accent_hover);
            indicator = indicator.group_hover(group_name.clone(), move |style| {
                let mut style = style;
                if let Some(background) = hover_bg {
                    style = style.bg(background);
                }
                if let Some(border) = hover_border {
                    style = style.border_color(border);
                }
                style
            });
        }

        // The label row (`ControlLabel`): inline-flex, baseline text, 8px gap between the
        // indicator and the text (`--g-spacing-2`).
        let mut root = div()
            .flex()
            .flex_row()
            .items_center()
            .h(size.control_height())
            .text_variant(size.text_variant(), theme)
            .text_color(theme.color.text_primary)
            .group(group_name)
            .child(indicator);
        if let Some(label) = label {
            let mut text = div().ml(spacing::X2).child(label);
            if disabled {
                text = text.opacity(0.6);
            }
            root = root.child(text);
        }

        let mut root = root.id(element_id);
        if enabled {
            let handler = on_change.clone();
            let focus_for_click = focus_handle.clone();
            root = root
                .cursor_pointer()
                .on_click(move |_, window, cx| {
                    window.focus(&focus_for_click);
                    if let Some(handler) = &handler {
                        handler(next, window, cx);
                    }
                });
        } else {
            root = root.cursor_default();
        }
        root
    }
}

/// Paints the tick (checked) or dash (indeterminate) glyph inside `bounds`.
fn checkbox_glyph(size: CheckboxSize, indeterminate: bool, color: Hsla) -> impl IntoElement {
    let (width, height) = if indeterminate {
        (size.dash_size(), size.dash_size())
    } else {
        size.tick_size()
    };
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            if indeterminate {
                paint_dash(bounds, color, window);
            } else {
                paint_tick(bounds, color, window);
            }
        },
    )
    .flex_shrink_0()
    .w(width)
    .h(height)
}

/// `CheckboxTickIcon.tsx` (`viewBox="0 0 12 10"`) as two closed sub-paths.
const TICK_VIEWBOX: (f32, f32) = (12.0, 10.0);
/// The chevron-shaped outline of the tick: `M.49 5.385l1.644-1.644 4.385 4.385L4.874 9.77.49 5.385z`.
const TICK_OUTLINE: [(f32, f32); 5] = [
    (0.49, 5.385),
    (2.134, 3.741),
    (6.519, 8.126),
    (4.874, 9.77),
    (0.49, 5.385),
];
/// The body of the tick: `M4.874 6.481 10.356 1 12 2.644 6.519 8.126z`.
const TICK_BODY: [(f32, f32); 5] = [
    (4.874, 6.481),
    (10.356, 1.0),
    (12.0, 2.644),
    (6.519, 8.126),
    (4.874, 6.481),
];

/// The dash glyph: `CheckboxDashIcon.tsx` (`viewBox="0 0 17 17"`, `M4 7h9v3H4z`).
const DASH_VIEWBOX: f32 = 17.0;
const DASH_RECT: (f32, f32, f32, f32) = (4.0, 7.0, 13.0, 10.0);

/// Maps viewBox coordinates into an element box, preserving the SVG aspect ratio
/// (`preserveAspectRatio="xMidYMid meet"`).
fn glyph_mapper(
    bounds: Bounds<Pixels>,
    viewbox: (f32, f32),
) -> impl Fn(f32, f32) -> gpui::Point<Pixels> {
    let width = f32::from(bounds.size.width);
    let height = f32::from(bounds.size.height);
    let scale = (width / viewbox.0).min(height / viewbox.1);
    let origin_x = f32::from(bounds.origin.x);
    let origin_y = f32::from(bounds.origin.y);
    let offset_x = (width - viewbox.0 * scale) / 2.0;
    let offset_y = (height - viewbox.1 * scale) / 2.0;
    move |x, y| {
        point(
            px(origin_x + offset_x + x * scale),
            px(origin_y + offset_y + y * scale),
        )
    }
}

fn paint_polygon(window: &mut Window, points: &[(f32, f32)], map: &impl Fn(f32, f32) -> gpui::Point<Pixels>, color: Hsla) {
    let mut path = PathBuilder::fill();
    path.move_to(map(points[0].0, points[0].1));
    for (x, y) in points.iter().skip(1) {
        path.line_to(map(*x, *y));
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn paint_tick(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let map = glyph_mapper(bounds, TICK_VIEWBOX);
    let mut path = PathBuilder::fill();
    path.move_to(map(TICK_OUTLINE[0].0, TICK_OUTLINE[0].1));
    for (x, y) in TICK_OUTLINE.iter().skip(1) {
        path.line_to(map(*x, *y));
    }
    path.move_to(map(TICK_BODY[0].0, TICK_BODY[0].1));
    for (x, y) in TICK_BODY.iter().skip(1) {
        path.line_to(map(*x, *y));
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn paint_dash(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let map = glyph_mapper(bounds, (DASH_VIEWBOX, DASH_VIEWBOX));
    let (left, top, right, bottom) = DASH_RECT;
    let points = [(left, top), (right, top), (right, bottom), (left, bottom)];
    paint_polygon(window, &points, &map, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_match_the_scss() {
        for (size, name, indicator, height, variant) in [
            (
                CheckboxSize::M,
                "m",
                14.0,
                18.0,
                TextVariant::Body1,
            ),
            (
                CheckboxSize::L,
                "l",
                18.0,
                18.0,
                TextVariant::Body1,
            ),
            (
                CheckboxSize::Xl,
                "xl",
                24.0,
                24.0,
                TextVariant::Body2,
            ),
        ] {
            assert_eq!(size.name(), name);
            assert_eq!(size.indicator_size(), px(indicator));
            assert_eq!(size.control_height(), px(height));
            assert_eq!(size.text_variant(), variant);
        }
        assert_eq!(CheckboxSize::default(), CheckboxSize::M);
        assert_eq!(CheckboxSize::ALL, [CheckboxSize::M, CheckboxSize::L, CheckboxSize::Xl]);
    }

    #[test]
    fn indeterminate_activation_reports_checked() {
        let box_ = Checkbox::new("test").indeterminate(true);
        assert!(box_.next_checked());
        assert!(!Checkbox::new("test").checked(true).next_checked());
        assert!(Checkbox::new("test").next_checked());
    }
}
