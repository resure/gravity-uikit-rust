//! Gravity [`Checkbox`] — a checkbox with an optional indeterminate state.
//!
//! Ports `@gravity-ui/uikit` v8.3.0:
//! * `src/components/Checkbox/Checkbox.tsx` and `Checkbox.scss` (sizes, states, colours),
//! * `src/components/Checkbox/CheckboxTickIcon.tsx` / `CheckboxDashIcon.tsx` (the tick and dash
//!   glyphs are painted from their original SVG path data),
//! * the shared `src/components/ControlLabel/ControlLabel.scss` layout (body-1/body-2 label,
//!   8px text gap, 0.6 label opacity when disabled, baseline alignment).
//!
//! Deliberate deviations from the web component:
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

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    App, Bounds, ClickEvent, ElementId, Hsla, PathBuilder, Pixels, RenderOnce, SharedString,
    Styled, Window, canvas, div, point, prelude::*, px,
};

use crate::components::control_label::{ControlLabelLayout, ControlLabelSize};
use crate::components::overlay::{OverlayEasing, OverlayMotion};
use crate::styling::{
    ColorMotion, FocusReveal, keyboard_focus_ring, keyed_focus_handle, pointer_focus, with_alpha,
};
use crate::theme::{ActiveTheme, direction};
use crate::typography::TextVariant;

pub(super) type ChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

pub(super) fn on_space_release<T: InteractiveElement, M: 'static>(
    control: T,
    motion: &gpui::Entity<M>,
    pressed: fn(&mut M) -> &mut bool,
    focus: &gpui::FocusHandle,
    activate: impl Fn(&mut Window, &mut App) + 'static,
) -> T {
    let press = motion.clone();
    let release = motion.clone();
    let focus = focus.clone();
    control
        .on_key_down(move |event, window, cx| {
            if event.keystroke.key != "space" || event.keystroke.modifiers.modified() {
                return;
            }
            window.prevent_default();
            cx.stop_propagation();
            if !event.is_held {
                press.update(cx, |motion, _| *pressed(motion) = true);
            }
        })
        .on_key_up(move |event, window, cx| {
            if event.keystroke.key != "space" {
                return;
            }
            let armed = release.update(cx, |motion, _| std::mem::take(pressed(motion)));
            if armed && focus.is_focused(window) && window.is_window_active() {
                window.prevent_default();
                cx.stop_propagation();
                activate(window, cx);
            }
        })
}

pub(super) fn resolve_checked(
    key: ElementId,
    checked: Option<bool>,
    default_checked: bool,
    on_change: Option<ChangeHandler>,
    window: &mut Window,
    cx: &mut App,
) -> (bool, impl Fn(bool, &mut Window, &mut App) + Clone + use<>) {
    let owned = checked
        .is_none()
        .then(|| window.use_keyed_state(key, cx, |_, _| default_checked));
    let current = owned.as_ref().map_or_else(
        || checked.unwrap_or(default_checked),
        |owned| *owned.read(cx),
    );
    let toggle = move |force_checked, window: &mut Window, cx: &mut App| {
        let checked = owned.as_ref().map_or(current, |owned| *owned.read(cx));
        let next = next_checked(checked, force_checked);
        if let Some(owned) = &owned {
            owned.update(cx, |checked, cx| {
                *checked = next;
                cx.notify();
            });
            window.refresh();
        }
        if let Some(handler) = &on_change {
            handler(next, window, cx);
        }
    };
    (current, toggle)
}

fn next_checked(checked: bool, force_checked: bool) -> bool {
    force_checked || !checked
}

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
/// `indeterminate` renders the dash glyph and a brand-filled box; clicking it reports
/// `checked = true`, exactly like the native checkbox behind Gravity's React component.
#[derive(IntoElement)]
pub struct Checkbox {
    id: SharedString,
    size: CheckboxSize,
    checked: Option<bool>,
    default_checked: bool,
    indeterminate: bool,
    disabled: bool,
    label: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
}

impl Checkbox {
    /// A checkbox with `id` (used for focus tracking and as the element id).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: CheckboxSize::M,
            checked: None,
            default_checked: false,
            indeterminate: false,
            disabled: false,
            label: None,
            accessibility_label: None,
            on_change: None,
        }
    }

    /// The checkbox size (`m`, `l` or `xl`; Gravity's default is `m`).
    pub fn size(mut self, size: CheckboxSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the controlled selection.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Sets the initial local selection. [`Checkbox::checked`] takes precedence.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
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

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Called with the new checked value when the user toggles the box. Not called while the
    /// checkbox is [`Checkbox::disabled`].
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Alias for [`Checkbox::on_change`], matching Gravity's `onUpdate` prop name.
    pub fn on_update(self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change(handler)
    }
}

struct CheckboxMotion {
    focus_reveal: FocusReveal,
    hovered: bool,
    space_pressed: bool,
    background: ColorMotion,
    glyph_opacity: OverlayMotion,
    glyph_slide: OverlayMotion,
}

impl CheckboxMotion {
    fn new(selected: bool) -> Self {
        Self {
            focus_reveal: FocusReveal::default(),
            hovered: false,
            space_pressed: false,
            background: ColorMotion::default(),
            glyph_opacity: OverlayMotion::settled(selected),
            glyph_slide: OverlayMotion::settled(selected),
        }
    }

    fn sample(&mut self, target: Hsla, selected: bool, now: Instant) -> (Hsla, f32, f32, bool) {
        let (background, background_moving) =
            self.background
                .color(target, now, Duration::from_millis(100), true);
        let opacity = self.glyph_opacity.progress(
            selected,
            true,
            now,
            Duration::from_millis(100),
            OverlayEasing::Ease,
        );
        let slide = self.glyph_slide.progress(
            selected,
            true,
            now,
            Duration::from_millis(200),
            OverlayEasing::Ease,
        );
        let glyph_moving =
            self.glyph_opacity.is_transitioning() || self.glyph_slide.is_transitioning();
        (
            background,
            opacity,
            slide,
            background_moving || selected && glyph_moving,
        )
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            size,
            checked,
            default_checked,
            indeterminate,
            disabled,
            label,
            accessibility_label,
            on_change,
        } = self;
        let (checked, toggle) = resolve_checked(
            ElementId::Name(format!("{id}-checkbox-checked").into()),
            checked,
            default_checked,
            on_change,
            window,
            cx,
        );
        let element_id = ElementId::Name(id.clone());
        let (focus_handle, _) = keyed_focus_handle(element_id.clone(), window, cx);
        let focus_handle = focus_handle.tab_stop(true);
        let enabled = !disabled;
        let selected = checked || indeterminate;
        let motion =
            window.use_keyed_state(element_id.clone(), cx, |_, _| CheckboxMotion::new(selected));
        let palette = &cx.theme().color;
        let disabled_background = palette.base_generic_accent_disabled;
        let brand_background = palette.base_brand;
        let hover_background = palette.base_brand_hover;
        let keyboard_focused =
            enabled && focus_handle.is_focused(window) && window.is_window_active();
        let (background, opacity, slide, moving) = motion.update(cx, |motion, cx| {
            motion.hovered &= enabled;
            motion.space_pressed &= keyboard_focused;
            let target = match (disabled, selected, motion.hovered) {
                (true, _, _) => disabled_background.into(),
                (false, true, true) => hover_background.into(),
                (false, true, false) => brand_background.into(),
                _ => Hsla::transparent_black(),
            };
            motion.sample(target, selected, cx.background_executor().now())
        });

        let group_name: SharedString = format!("checkbox-{id}").into();
        let theme = cx.theme();

        // The indicator (`.g-checkbox__indicator`): a 4px-radius box that is transparent with a
        // 1px `line-generic-accent` border, or brand-filled when checked/indeterminate.
        let mut indicator = div()
            .when(moving, crate::styling::animate_visible)
            .flex()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w(size.indicator_size())
            .h(size.indicator_size())
            .rounded(px(4.0))
            .bg(background);
        if enabled && !selected {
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
            indicator = indicator.child(checkbox_glyph(
                size,
                indeterminate,
                with_alpha(glyph_color, opacity),
                px(-5.0) * (1.0 - slide),
            ));
        }
        if enabled {
            indicator = keyboard_focus_ring(
                indicator,
                &focus_handle,
                theme.color.line_focus,
                px(1.0),
                window,
                cx,
            );
        }
        if enabled && !selected {
            let hover_border = theme.color.line_generic_accent_hover;
            indicator = indicator.group_hover(group_name.clone(), move |style| {
                style.border_color(hover_border)
            });
        }

        let label_size = match size {
            CheckboxSize::M => ControlLabelSize::M,
            CheckboxSize::L => ControlLabelSize::L,
            CheckboxSize::Xl => ControlLabelSize::Xl,
        };
        let layout =
            ControlLabelLayout::new(label_size, size.indicator_size(), theme, direction(cx));
        let control = gpui_base::Checkbox::new(element_id)
            .checked(checked)
            .indeterminate(indeterminate)
            .disabled(disabled)
            .track_focus(&focus_handle)
            .when_some(
                accessibility_label.or_else(|| label.clone()),
                |control, label| control.accessibility_label(label),
            );
        let mut root = layout
            .style_row(control, theme)
            .min_h(size.control_height())
            .group(group_name)
            .child(indicator.mt(layout.indicator_top));
        if let Some(label) = label {
            root = root.child(layout.text(disabled).child(label));
        }

        let mut root =
            motion
                .read(cx)
                .focus_reveal
                .reveal(root, enabled.then_some(&focus_handle), window, cx);
        if enabled {
            let key_toggle = toggle.clone();
            root = on_space_release(
                root,
                &motion,
                |m| &mut m.space_pressed,
                &focus_handle,
                move |window, cx| key_toggle(indeterminate, window, cx),
            );
            let focus_for_click = focus_handle.clone();
            root = root
                .cursor_pointer()
                .capture_any_mouse_down(|_, window, cx| pointer_focus(window, cx))
                .on_hover(move |hovered, _, cx| {
                    motion.update(cx, |motion, cx| {
                        if motion.hovered != *hovered {
                            motion.hovered = *hovered;
                            cx.notify();
                        }
                    });
                })
                .on_change(move |_, event, window, cx| {
                    if matches!(event, ClickEvent::Keyboard(_)) {
                        return;
                    }
                    window.focus(&focus_for_click, cx);
                    toggle(indeterminate, window, cx);
                });
        } else {
            root = root.cursor_default();
        }
        root
    }
}

/// Paints the tick (checked) or dash (indeterminate) glyph inside `bounds`.
fn checkbox_glyph(
    size: CheckboxSize,
    indeterminate: bool,
    color: Hsla,
    offset: Pixels,
) -> impl IntoElement {
    let (width, height) = if indeterminate {
        (size.dash_size(), size.dash_size())
    } else {
        size.tick_size()
    };
    canvas(
        |_, _, _| (),
        move |mut bounds, _, window, _| {
            bounds.origin.y += offset;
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

fn paint_polygon(
    window: &mut Window,
    points: &[(f32, f32)],
    map: &impl Fn(f32, f32) -> gpui::Point<Pixels>,
    color: Hsla,
) {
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
            (CheckboxSize::M, "m", 14.0, 18.0, TextVariant::Body1),
            (CheckboxSize::L, "l", 18.0, 18.0, TextVariant::Body1),
            (CheckboxSize::Xl, "xl", 24.0, 24.0, TextVariant::Body2),
        ] {
            assert_eq!(size.name(), name);
            assert_eq!(size.indicator_size(), px(indicator));
            assert_eq!(size.control_height(), px(height));
            assert_eq!(size.text_variant(), variant);
        }
        assert_eq!(CheckboxSize::default(), CheckboxSize::M);
        assert_eq!(
            CheckboxSize::ALL,
            [CheckboxSize::M, CheckboxSize::L, CheckboxSize::Xl]
        );
    }

    #[gpui::test]
    fn mixed_checkbox_exposes_its_state_and_activates_on_release(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;
        struct Form(Rc<RefCell<Vec<bool>>>);
        impl gpui::Render for Form {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let changes = self.0.clone();
                div()
                    .flex()
                    .flex_col()
                    .child(
                        Checkbox::new("mixed")
                            .checked(true)
                            .indeterminate(true)
                            .label("All")
                            .accessibility_label("Select all files")
                            .on_change(move |value, _, _| changes.borrow_mut().push(value)),
                    )
                    .child(
                        Checkbox::new("disabled")
                            .disabled(true)
                            .label("Locked")
                            .on_change(|_, _, _| panic!("disabled checkbox activated")),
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
            r#""role": "CheckBox""#,
            r#""toggled": "Mixed""#,
            r#""label": "Select all files""#,
            r#""label": "Locked""#,
        ] {
            assert!(tree.contains(property), "{tree}");
        }
        let click = |cx: &mut gpui::VisualTestContext, y| {
            cx.simulate_click(point(px(25.), px(y)), gpui::Modifiers::default())
        };
        click(cx, 10.);
        assert_eq!(*changes.borrow(), [true]);
        for key in ["enter", "space"] {
            cx.simulate_keystrokes(key);
            assert_eq!(*changes.borrow(), [true]);
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse(key).unwrap(),
            });
        }
        click(cx, 28.);
        assert_eq!(*changes.borrow(), [true, true]);
    }

    #[test]
    fn indeterminate_activation_reports_checked() {
        assert!(next_checked(false, true));
        assert!(next_checked(true, true));
        assert!(!next_checked(true, false));
        assert!(next_checked(false, false));
    }

    #[test]
    fn fill_fades_before_the_glyph_finishes_sliding() {
        let mut motion = CheckboxMotion::new(false);
        let start = Instant::now();
        let clear = Hsla::transparent_black();
        let brand = gpui::rgb(0xffbe5c).into();
        assert_eq!(motion.sample(clear, false, start), (clear, 0.0, 0.0, false));
        assert_eq!(motion.sample(brand, true, start), (clear, 0.0, 0.0, true));

        let (fill, opacity, slide, moving) =
            motion.sample(brand, true, start + Duration::from_millis(40));
        assert!((fill.a - 0.4).abs() < 0.001);
        assert!((opacity - 0.6825).abs() < 0.001);
        assert!((slide - 0.2952).abs() < 0.001);
        assert!(moving);
        assert_eq!(
            motion.sample(brand, true, start + Duration::from_millis(200)),
            (brand, 1.0, 1.0, false),
        );
    }
}
