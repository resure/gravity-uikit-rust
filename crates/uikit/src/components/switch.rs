//! Gravity [`Switch`] — an on/off toggle.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Switch/Switch.tsx` + `Switch.scss` and the shared
//! `ControlLabel.scss` layout (`s`, `m`, `l` sizes; checked, disabled and loading states).
//!
//! Use [`Switch::checked`] and [`Switch::on_change`] for controlled state, or
//! [`Switch::default_checked`] to set the initial local state.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Switch, SwitchSize};
//! # fn build() -> impl gpui::IntoElement {
//! Switch::new("notifications")
//!     .label("Enable notifications")
//!     .size(SwitchSize::M)
//!     .checked(true)
//!     .on_change(|checked, _window, _cx| println!("checked = {checked}"))
//! # }
//! ```

use std::{rc::Rc, time::Duration};

use gpui::{
    App, Bounds, ClickEvent, ElementId, Hsla, IntoElement, PathBuilder, Pixels, RenderOnce,
    SharedString, Styled, Window, canvas, div, prelude::*, px,
};

use crate::components::checkbox::{ChangeHandler, on_space_release, resolve_checked};
use crate::components::control_label::{ControlLabelLayout, ControlLabelSize};
use crate::components::overlay::{OverlayEasing, OverlayMotion};
use crate::styling::{
    ColorMotion, FocusReveal, keyboard_focus_ring, keyed_focus_handle, pointer_focus, with_alpha,
};
use crate::theme::{ActiveTheme, direction};

/// The size of a switch, mirroring Gravity's `SwitchSize` (`s | m | l`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SwitchSize {
    /// 28×16 track with a 12px thumb (`size_s`).
    S,
    /// 36×20 track with a 16px thumb. The default (`size_m`).
    #[default]
    M,
    /// 42×24 track with an 18px thumb (`size_l`).
    L,
}

impl SwitchSize {
    /// Every size, smallest first.
    pub const ALL: [SwitchSize; 3] = [Self::S, Self::M, Self::L];

    /// The Gravity CSS name (`"s"`, `"m"`, `"l"`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
        }
    }

    /// The track size (`.g-switch__indicator` width × height).
    pub fn track_size(self) -> (Pixels, Pixels) {
        match self {
            Self::S => (px(28.0), px(16.0)),
            Self::M => (px(36.0), px(20.0)),
            Self::L => (px(42.0), px(24.0)),
        }
    }

    /// The track corner radius (`border-radius`: 10px, 10px, 12px).
    pub fn radius(self) -> Pixels {
        match self {
            Self::S | Self::M => px(10.0),
            Self::L => px(12.0),
        }
    }

    /// The thumb size (`.g-switch__slider` width = height).
    pub fn thumb_size(self) -> Pixels {
        match self {
            Self::S => px(12.0),
            Self::M => px(16.0),
            Self::L => px(18.0),
        }
    }

    /// The thumb offset from the track edge (`inset-block-start` / `inset-inline-start`).
    pub fn thumb_inset(self) -> Pixels {
        match self {
            Self::S | Self::M => px(2.0),
            Self::L => px(3.0),
        }
    }

    /// The loading ring size (`.g-switch__slider::after` width = height).
    pub fn spinner_size(self) -> Pixels {
        match self {
            Self::S => px(8.0),
            Self::M => px(12.0),
            Self::L => px(14.0),
        }
    }

    /// The height of the whole control (`ControlLabel` line height at least 18px).
    pub fn control_height(self) -> Pixels {
        match self {
            Self::S => px(18.0),
            Self::M => px(20.0),
            Self::L => px(24.0),
        }
    }
}

/// A Gravity switch.
#[derive(IntoElement)]
pub struct Switch {
    id: SharedString,
    size: SwitchSize,
    checked: Option<bool>,
    default_checked: bool,
    disabled: bool,
    loading: bool,
    label: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
}

impl Switch {
    /// A switch with `id` (used for focus tracking and as the element id).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: SwitchSize::M,
            checked: None,
            default_checked: false,
            disabled: false,
            loading: false,
            label: None,
            accessibility_label: None,
            on_change: None,
        }
    }

    /// The switch size (`s`, `m` or `l`; Gravity's default is `m`).
    pub fn size(mut self, size: SwitchSize) -> Self {
        self.size = size;
        self
    }

    /// The controlled on or off state (`checked`).
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// The initial on or off state when the switch manages its own state (`defaultChecked`).
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Disabled state: muted colours, label at 60% opacity, no focus and no callbacks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Loading state: Gravity's rotating ring is painted inside the thumb. Interaction stays
    /// enabled, exactly like the web component.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The label text next to the track (Gravity's `content`/`children`).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Called with the new checked value when the user toggles the switch. Not called while the
    /// switch is [`Switch::disabled`].
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Alias for [`Switch::on_change`], matching Gravity's `onUpdate` prop name.
    pub fn on_update(self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change(handler)
    }
}

struct SwitchMotion {
    focus_reveal: FocusReveal,
    hovered: bool,
    space_pressed: bool,
    slide: OverlayMotion,
    track: ColorMotion,
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            size,
            checked,
            default_checked,
            disabled,
            loading,
            label,
            accessibility_label,
            on_change,
        } = self;

        let (checked, toggle) = resolve_checked(
            ElementId::Name(format!("{id}-switch-checked").into()),
            checked,
            default_checked,
            on_change,
            window,
            cx,
        );
        let element_id = ElementId::Name(id.clone());
        let (focus_handle, _) = keyed_focus_handle(element_id.clone(), window, cx);
        let focus_handle = focus_handle.tab_stop(true);
        let motion = window.use_keyed_state(element_id.clone(), cx, |_, _| SwitchMotion {
            focus_reveal: FocusReveal::default(),
            hovered: false,
            space_pressed: false,
            slide: OverlayMotion::settled(checked),
            track: ColorMotion::default(),
        });
        let colors = &cx.theme().color;
        let checked_track = colors.base_brand;
        let unchecked_track = colors.base_generic_medium;
        let hover_track = colors.base_generic_medium_hover;
        let disabled_track = colors.base_generic_accent_disabled;
        let enabled = !disabled;
        let keyboard_focused =
            enabled && focus_handle.is_focused(window) && window.is_window_active();
        let (slide, track_color, moving) = motion.update(cx, |motion, cx| {
            motion.hovered &= enabled;
            motion.space_pressed &= keyboard_focused;
            let now = cx.background_executor().now();
            let slide = motion.slide.progress(
                checked,
                true,
                now,
                Duration::from_millis(150),
                OverlayEasing::EaseOut,
            );
            let target = match (checked, disabled, motion.hovered) {
                (true, _, _) => checked_track.into(),
                (false, true, _) => disabled_track.into(),
                (false, false, true) => hover_track.into(),
                (false, false, false) => unchecked_track.into(),
            };
            let (track, track_moving) =
                motion
                    .track
                    .color(target, now, Duration::from_millis(100), true);
            (
                slide,
                if disabled && checked {
                    with_alpha(track, 0.5)
                } else {
                    track
                },
                motion.slide.is_transitioning() || track_moving,
            )
        });
        let start =
            (loading && !cx.reduce_motion() && !crate::prefers_reduced_motion(cx)).then(|| {
                let spinner_id = ElementId::Name(format!("{id}-spinner").into());
                super::loading::animation_start(spinner_id, window, cx)
            });
        let theme = cx.theme();

        let (track_width, track_height) = size.track_size();
        let thumb_size = size.thumb_size();
        let inset = size.thumb_inset();
        let direction = direction(cx);
        let thumb_offset = inset + thumb_size * slide;

        // `.g-switch__slider` — a white circle on the track.
        let mut thumb = div()
            .debug_selector(|| format!("switch-thumb-{id}"))
            .absolute()
            .top(inset)
            .flex()
            .items_center()
            .justify_center()
            .w(thumb_size)
            .h(thumb_size)
            .rounded(px(100.0))
            .bg(theme.color.base_background);
        thumb = if direction.is_rtl() {
            thumb.right(thumb_offset)
        } else {
            thumb.left(thumb_offset)
        };
        if loading {
            let ring_color: Hsla = if checked {
                theme.color.base_brand.into()
            } else {
                theme.color.base_generic_accent.into()
            };
            let ring_color = if disabled {
                with_alpha(ring_color, 0.5)
            } else {
                ring_color
            };
            thumb = thumb.child(
                canvas(
                    move |bounds, window, cx| {
                        super::loading::visible_phase(bounds, window, cx, start, 1000)
                    },
                    move |bounds, phase, window, _| {
                        if let Some(phase) = phase {
                            paint_ring(bounds, ring_color, phase, window);
                        }
                    },
                )
                .size(size.spinner_size()),
            );
        }

        // `.g-switch__indicator` — the track.
        let mut track = div()
            .relative()
            .flex()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w(track_width)
            .h(track_height)
            .rounded(size.radius())
            .bg(track_color);
        track = track
            .when(moving, crate::styling::animate_visible)
            .child(thumb);
        if enabled {
            track = keyboard_focus_ring(
                track,
                &focus_handle,
                theme.color.line_focus,
                px(1.0),
                window,
                cx,
            );
        }

        let layout = ControlLabelLayout::new(ControlLabelSize::M, track_height, theme, direction);
        let control = gpui_base::Switch::new(element_id)
            .checked(checked)
            .disabled(disabled)
            .track_focus(&focus_handle)
            .when_some(
                accessibility_label.or_else(|| label.clone()),
                |control, label| control.accessibility_label(label),
            );
        let mut root = layout
            .style_row(control, theme)
            .min_h(size.control_height())
            .child(track.mt(layout.indicator_top));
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
                move |window, cx| key_toggle(false, window, cx),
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
                    toggle(false, window, cx);
                });
        } else {
            root = root.cursor_default();
        }
        root
    }
}

/// Paints a 2px circular stroke with a quarter gap at the top, rotated by `progress`.
fn paint_ring(bounds: Bounds<Pixels>, color: Hsla, progress: f32, window: &mut Window) {
    let size = f32::from(bounds.size.width.min(bounds.size.height));
    let center = bounds.center();
    let radius = (size - 2.0) / 2.0;
    let gap = std::f32::consts::FRAC_PI_2;
    let start = progress * std::f32::consts::TAU - gap / 2.0;
    let sweep = std::f32::consts::TAU - gap;
    let steps = 32;
    let mut path = PathBuilder::stroke(px(2.0));
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let angle = start + sweep * t;
        let point = gpui::point(
            center.x + px(radius * angle.cos()),
            center.y + px(radius * angle.sin()),
        );
        if step == 0 {
            path.move_to(point);
        } else {
            path.line_to(point);
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn controlled_thumb_reverses_from_its_visible_position_even_when_disabled(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Form(bool);
        impl gpui::Render for Form {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .flex_col()
                    .child(Switch::new("live").checked(self.0))
                    .child(Switch::new("locked").checked(self.0).disabled(true))
            }
        }
        cx.update(crate::init);
        let (form, cx) = cx.add_window_view(|_, _| Form(false));
        let position = |cx: &mut gpui::VisualTestContext, ms| {
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
            let x = cx.debug_bounds("switch-thumb-live").unwrap().left();
            assert_eq!(cx.debug_bounds("switch-thumb-locked").unwrap().left(), x);
            x
        };
        let initial = position(cx, 0);
        let toggle = |cx: &mut gpui::VisualTestContext| {
            form.update(cx, |form, cx| {
                form.0 = !form.0;
                cx.notify();
            });
            cx.run_until_parked();
        };
        toggle(cx);
        assert_eq!(position(cx, 0), initial);
        let midpoint = position(cx, 60);
        assert!((midpoint - initial - px(9.14)).abs() <= px(1.));
        toggle(cx);
        assert_eq!(position(cx, 0), midpoint);
        assert!(position(cx, 40) < midpoint);
        assert_eq!(position(cx, 50), initial);
        toggle(cx);
        assert_eq!(position(cx, 150), initial + px(16.));
    }

    #[gpui::test]
    fn loading_switch_frames_follow_visibility_and_motion_preference(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Page(gpui::ScrollHandle);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .id("viewport")
                    .h(px(60.))
                    .overflow_y_scroll()
                    .track_scroll(&self.0)
                    .child(
                        div()
                            .pl(px(32.))
                            .h(px(300.))
                            .child(Switch::new("sync").loading(true)),
                    )
            }
        }
        cx.update(|cx| {
            crate::init(cx);
            crate::set_motion_preference(cx, crate::MotionPreference::Full);
        });
        let scroll = gpui::ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| Page(scroll.clone()));
        let frame = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, cx| window.simulate_next_frame(cx))
        };
        assert!(frame(cx) > 0);
        scroll.set_offset(gpui::point(px(0.), px(-120.)));
        cx.update(|window, _| window.refresh());
        frame(cx);
        assert_eq!(frame(cx), 0);
        scroll.set_offset(gpui::point(px(0.), px(0.)));
        cx.update(|window, _| window.refresh());
        assert!(frame(cx) > 0);
        cx.update(|_, cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        frame(cx);
        assert_eq!(frame(cx), 0);
    }

    #[gpui::test]
    fn label_and_space_toggle_once_and_disabled_ignores_clicks(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;
        struct Form(Rc<RefCell<Vec<bool>>>);
        impl gpui::Render for Form {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let changes = self.0.clone();
                div()
                    .flex()
                    .flex_col()
                    .child(
                        Switch::new("enabled")
                            .label("Notifications")
                            .on_change(move |checked, _, _| changes.borrow_mut().push(checked)),
                    )
                    .child(
                        Switch::new("disabled")
                            .disabled(true)
                            .on_change(|_, _, _| panic!("disabled switch activated")),
                    )
            }
        }
        cx.update(crate::init);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let (_, cx) = cx.add_window_view(|_, _| Form(changes.clone()));
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        cx.update(|window, _| assert!(window.is_window_active()));
        cx.simulate_click(gpui::point(px(50.), px(10.)), gpui::Modifiers::default());
        assert_eq!(*changes.borrow(), [true]);
        for key in ["enter", "space"] {
            cx.simulate_keystrokes(key);
            assert_eq!(*changes.borrow(), [true]);
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse(key).unwrap(),
            });
        }
        cx.simulate_click(gpui::point(px(10.), px(30.)), gpui::Modifiers::default());
        assert_eq!(*changes.borrow(), [true, false]);
    }

    #[test]
    fn sizes_match_the_scss() {
        for (size, name, track, radius, thumb, inset, ring, height) in [
            (SwitchSize::S, "s", (28.0, 16.0), 10.0, 12.0, 2.0, 8.0, 18.0),
            (
                SwitchSize::M,
                "m",
                (36.0, 20.0),
                10.0,
                16.0,
                2.0,
                12.0,
                20.0,
            ),
            (
                SwitchSize::L,
                "l",
                (42.0, 24.0),
                12.0,
                18.0,
                3.0,
                14.0,
                24.0,
            ),
        ] {
            assert_eq!(size.name(), name);
            assert_eq!(size.track_size(), (px(track.0), px(track.1)));
            assert_eq!(size.radius(), px(radius));
            assert_eq!(size.thumb_size(), px(thumb));
            assert_eq!(size.thumb_inset(), px(inset));
            assert_eq!(size.spinner_size(), px(ring));
            assert_eq!(size.control_height(), px(height));
        }
        assert_eq!(SwitchSize::default(), SwitchSize::M);
    }

    #[test]
    fn checked_thumb_sits_at_the_far_edge() {
        for size in SwitchSize::ALL {
            let (track, track_height) = size.track_size();
            let thumb = size.thumb_size();
            let inset = size.thumb_inset();
            // The thumb is `inset` from each edge and is vertically centred:
            // `inset + thumb + inset == track height`.
            assert_eq!(inset + thumb + inset, track_height);
            // Checked, `.g-switch_checked .g-switch__slider { transform: translateX(100%) }`
            // moves the thumb right by its own width, so its far edge lands exactly `inset`
            // from the track's right edge: inset + thumb (start) + thumb (translate) ==
            // track width - inset.
            assert_eq!(inset + thumb + thumb, track - inset);
        }
    }
}
