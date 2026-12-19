use std::collections::HashSet;

use gpui::{
    App, BorderStyle, Corners, DispatchPhase, FocusHandle, Global, Hsla, InteractiveElement,
    MouseDownEvent, ParentElement, Pixels, Styled, Window, WindowId, canvas, px, quad,
};

use super::scale_from_center;

#[derive(Default)]
struct PointerFocus(HashSet<WindowId>);

impl Global for PointerFocus {}

fn install(cx: &mut App) {
    if cx.try_global::<PointerFocus>().is_some() {
        return;
    }
    cx.set_global(PointerFocus::default());
    cx.intercept_keystrokes(|event, window, cx| {
        let modifiers = event.keystroke.modifiers;
        if modifiers.alt || modifiers.control || modifiers.platform || modifiers.function {
            return;
        }
        if cx
            .global_mut::<PointerFocus>()
            .0
            .remove(&window.window_handle().window_id())
        {
            window.refresh();
        }
    })
    .detach();
    cx.on_window_closed(|cx| {
        let live = cx
            .windows()
            .into_iter()
            .map(|handle| handle.window_id())
            .collect::<HashSet<_>>();
        cx.global_mut::<PointerFocus>()
            .0
            .retain(|id| live.contains(id));
    })
    .detach();
}

pub(crate) fn pointer_focus(window: &mut Window, cx: &mut App) {
    install(cx);
    if cx
        .global_mut::<PointerFocus>()
        .0
        .insert(window.window_handle().window_id())
    {
        window.refresh();
    }
}

pub fn keyboard_focus_visible(focus: &FocusHandle, window: &Window, cx: &App) -> bool {
    focus.is_focused(window)
        && !cx
            .try_global::<PointerFocus>()
            .is_some_and(|focus| focus.0.contains(&window.window_handle().window_id()))
}

#[derive(Default)]
pub(crate) struct FocusReveal(std::cell::Cell<bool>);

impl FocusReveal {
    pub(crate) fn reveal<T: ParentElement + Styled>(
        &self,
        element: T,
        focus: Option<&FocusHandle>,
        window: &Window,
        cx: &App,
    ) -> T {
        let focused = focus.is_some_and(|handle| keyboard_focus_visible(handle, window, cx));
        if self.0.replace(focused) || !focused {
            return element;
        }
        element.relative().child(
            canvas(
                |bounds, window, _| window.request_autoscroll(bounds),
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }
}

pub fn keyboard_focus_ring<T>(
    element: T,
    focus: &FocusHandle,
    color: impl Into<Hsla>,
    offset: Pixels,
    window: &Window,
    cx: &App,
) -> T
where
    T: InteractiveElement + ParentElement + Styled,
{
    keyboard_focus_ring_scaled(element, focus, color, offset, 1.0, window, cx)
}

pub(crate) fn keyboard_focus_ring_scaled<T>(
    mut element: T,
    focus: &FocusHandle,
    color: impl Into<Hsla>,
    offset: Pixels,
    scale: f32,
    window: &Window,
    cx: &App,
) -> T
where
    T: InteractiveElement + ParentElement + Styled,
{
    element = element.capture_any_mouse_down(|_, window, cx| pointer_focus(window, cx));
    if !keyboard_focus_visible(focus, window, cx) {
        return element;
    }

    let style = element.style();
    let rem = window.rem_size();
    let corners = &style.corner_radii;
    let radii = Corners {
        top_left: corners.top_left.unwrap_or_default().to_pixels(rem),
        top_right: corners.top_right.unwrap_or_default().to_pixels(rem),
        bottom_right: corners.bottom_right.unwrap_or_default().to_pixels(rem),
        bottom_left: corners.bottom_left.unwrap_or_default().to_pixels(rem),
    };
    let border_top = style.border_widths.top.unwrap_or_default().to_pixels(rem);
    let border_right = style.border_widths.right.unwrap_or_default().to_pixels(rem);
    let border_bottom = style
        .border_widths
        .bottom
        .unwrap_or_default()
        .to_pixels(rem);
    let border_left = style.border_widths.left.unwrap_or_default().to_pixels(rem);
    let color = color.into();
    element.child(
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                let scaled = scale_from_center(bounds, scale);
                let width = px(2.0) * scale;
                let spread = width + offset * scale;
                let radii = radii.clamp_radii_for_quad_size(bounds.size).map(|radius| {
                    if *radius == px(0.0) {
                        *radius
                    } else {
                        (*radius * scale + spread).max(px(0.0))
                    }
                });
                window.paint_quad(quad(
                    scaled.dilate(spread),
                    radii,
                    Hsla::transparent_black(),
                    width,
                    color,
                    BorderStyle::Solid,
                ));
                window.on_mouse_event(|_: &MouseDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture {
                        pointer_focus(window, cx);
                    }
                });
            },
        )
        .absolute()
        .top(-border_top)
        .right(-border_right)
        .bottom(-border_bottom)
        .left(-border_left),
    )
}
