//! Gravity [`ArrowToggle`] — the animated chevron used by expandable controls.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `ArrowToggle/` (`ArrowToggle.tsx` +
//! `ArrowToggle.scss`): a `size`×`size` chevron that points in one of four directions.
//!
//! # Deviations from the web component
//!
//! * The web component keeps a single `ChevronDown` icon and rotates the whole `<span>` with
//!   `transform: matrix(...)` plus a `0.1s ease-out` transition. GPUI 0.2 has no element
//!   transforms or transitions, so the four pre-rotated `Chevron*` icons from the same
//!   `@gravity-ui/icons` set are rendered instead (they are pixel-identical to the rotated
//!   glyph) and the direction changes instantly.
//! * Gravity renders an inline `<span>`; GPUI has no inline layout, so the same square flex
//!   box is rendered as a `div` — wrap it in [`crate::styling::h_flex`] together with a text
//!   label to get the web component's inline appearance.

use gpui::{App, IntoElement, Pixels, RenderOnce, Styled, Window, div, prelude::*, px};

use crate::icons::{Icon, IconName};

/// The direction the chevron points at, mirroring Gravity's `direction` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ArrowToggleDirection {
    /// Point down. The default (`g-arrow-toggle_direction_bottom`).
    #[default]
    Bottom,
    /// Point up (`g-arrow-toggle_direction_top`).
    Top,
    /// Point left (`g-arrow-toggle_direction_left`).
    Left,
    /// Point right (`g-arrow-toggle_direction_right`).
    Right,
}

impl ArrowToggleDirection {
    /// All directions, in the order Gravity's stories document them.
    pub const ALL: [Self; 4] = [Self::Top, Self::Right, Self::Bottom, Self::Left];

    /// The Gravity CSS modifier name, e.g. `"bottom"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Top => "top",
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    /// The pre-rotated icon equivalent to Gravity's `transform` matrix.
    fn icon(self) -> IconName {
        match self {
            Self::Bottom => IconName::ChevronDown,
            Self::Top => IconName::ChevronUp,
            Self::Left => IconName::ChevronLeft,
            Self::Right => IconName::ChevronRight,
        }
    }
}

/// A chevron that points in a configurable direction.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::ArrowToggle;
/// # use gravity_uikit::ArrowToggleDirection;
/// # fn build() -> impl gpui::IntoElement {
/// ArrowToggle::new()
///     .direction(ArrowToggleDirection::Right)
///     .size(20.0)
/// # }
/// ```
#[derive(IntoElement)]
pub struct ArrowToggle {
    direction: ArrowToggleDirection,
    size: Pixels,
}

impl ArrowToggle {
    /// A downward-pointing chevron at Gravity's default size (16px).
    pub fn new() -> Self {
        Self {
            direction: ArrowToggleDirection::Bottom,
            size: px(16.0),
        }
    }

    /// The direction to point at (Gravity `direction`, default `bottom`).
    pub fn direction(mut self, direction: ArrowToggleDirection) -> Self {
        self.direction = direction;
        self
    }

    /// The icon size in pixels (Gravity `size`, default 16).
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }
}

impl Default for ArrowToggle {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for ArrowToggle {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        // `g-arrow-toggle`: inline-block, `width`/`height` = size, containing the chevron.
        div()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .w(self.size)
            .h(self.size)
            .child(Icon::new(self.direction.icon()).size(self.size))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons::IconName;

    #[test]
    fn every_direction_has_a_css_name_and_icon() {
        assert_eq!(ArrowToggleDirection::ALL.len(), 4);
        assert_eq!(ArrowToggleDirection::Bottom.name(), "bottom");
        assert_eq!(ArrowToggleDirection::Top.name(), "top");
        assert_eq!(ArrowToggleDirection::Left.name(), "left");
        assert_eq!(ArrowToggleDirection::Right.name(), "right");
        assert_eq!(ArrowToggleDirection::Bottom.icon(), IconName::ChevronDown);
        assert_eq!(ArrowToggleDirection::Top.icon(), IconName::ChevronUp);
        assert_eq!(ArrowToggleDirection::Left.icon(), IconName::ChevronLeft);
        assert_eq!(ArrowToggleDirection::Right.icon(), IconName::ChevronRight);
    }
}
