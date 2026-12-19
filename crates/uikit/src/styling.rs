//! Shared styling helpers used across components.

use gpui::{
    AnyElement, App, Div, ElementId, FocusHandle, Hsla, Pixels, StyleRefinement, Styled, Window,
    div, prelude::*, px,
};

use crate::theme::Theme;

#[path = "styling_focus.rs"]
mod focus;
#[path = "styling_motion.rs"]
mod motion;

pub(crate) use focus::{
    ClickHandler, FocusReveal, keyboard_focus_ring_scaled, on_activation, pointer_focus,
};
pub use focus::{keyboard_focus_ring, keyboard_focus_visible};
pub use motion::animate_visible;
pub(crate) use motion::{ColorMotion, Tween, mix_color, request_visible_frame, scale_from_center};

/// A vertical flex container.
pub fn v_flex() -> Div {
    div().flex().flex_col()
}

/// A horizontal flex container.
pub fn h_flex() -> Div {
    div().flex().flex_row()
}

/// Multiplies the alpha channel of a colour.
pub fn with_alpha(color: impl Into<Hsla>, alpha: f32) -> Hsla {
    let mut color = color.into();
    color.a *= alpha;
    color
}

/// Replaces the alpha channel of a colour.
pub fn with_alpha_value(color: impl Into<Hsla>, alpha: f32) -> Hsla {
    let mut color = color.into();
    color.a = alpha;
    color
}

/// Creates a focus handle stored in the window, keyed by `id`, and reports whether it is
/// currently focused.
///
/// The handle survives re-renders, which lets stateless [`gpui::RenderOnce`] components support
/// keyboard focus.
pub fn keyed_focus_handle(id: ElementId, window: &mut Window, cx: &mut App) -> (FocusHandle, bool) {
    let handle = window
        .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let focused = handle.is_focused(window);
    (handle, focused)
}

/// Applies the theme's focus ring to a styled element.
pub fn apply_focus_ring<T: Styled>(element: T, theme: &Theme) -> T {
    element.shadow(theme.shadows.focus_ring.clone())
}

/// A fully transparent colour.
pub fn transparent() -> Hsla {
    Hsla::transparent_black()
}

/// A transparent border used to reserve layout space.
pub fn invisible_border() -> Hsla {
    Hsla::transparent_black()
}

/// Builds the four corner radii of a control.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CornerRadii {
    pub top_left: Pixels,
    pub top_right: Pixels,
    pub bottom_right: Pixels,
    pub bottom_left: Pixels,
}

impl CornerRadii {
    pub const fn all(radius: Pixels) -> Self {
        Self {
            top_left: radius,
            top_right: radius,
            bottom_right: radius,
            bottom_left: radius,
        }
    }

    pub const fn none() -> Self {
        Self {
            top_left: px(0.0),
            top_right: px(0.0),
            bottom_right: px(0.0),
            bottom_left: px(0.0),
        }
    }
}

/// Applies [`CornerRadii`] to any styled element.
pub trait RoundCorners: Styled + Sized {
    fn corners(mut self, radii: CornerRadii) -> Self {
        let style = self.style();
        let corner_radii = &mut style.corner_radii;
        corner_radii.top_left = Some(radii.top_left.into());
        corner_radii.top_right = Some(radii.top_right.into());
        corner_radii.bottom_right = Some(radii.bottom_right.into());
        corner_radii.bottom_left = Some(radii.bottom_left.into());
        self
    }
}

impl<T: Styled> RoundCorners for T {}

/// Renders a full-size transparent element; useful as an overlay/backdrop root.
pub fn overlay_layer() -> Div {
    div().absolute().inset_0()
}

/// A vertical separator line (Gravity's `Divider` orientation).
pub fn v_divider(theme: &Theme) -> Div {
    div()
        .w(px(1.0))
        .h_full()
        .bg(theme.color.line_generic)
        .flex_shrink_0()
}

/// Coerces an element into an [`AnyElement`].
pub fn any<E: IntoElement + 'static>(element: E) -> AnyElement {
    element.into_any_element()
}

/// Extends [`Styled`] with helpers used across the component library.
pub trait StyledExt: Styled + Sized {
    /// Applies a stored [`StyleRefinement`] to this element.
    fn refine_style(mut self, style: &StyleRefinement) -> Self {
        use gpui::Refineable as _;
        self.style().refine(style);
        self
    }

    /// Applies a style refinement conditionally.
    fn when_style(self, condition: bool, style: impl FnOnce(Self) -> Self) -> Self {
        if condition { style(self) } else { self }
    }
}

impl<T: Styled> StyledExt for T {}
