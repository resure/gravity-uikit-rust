//! Gravity [`Divider`] — a horizontal or vertical separator line, optionally with content.
//!
//! Ported from `@gravity-ui/uikit`'s `Divider` (`Divider.tsx` + `Divider.scss`, v8.3.0). Mirrors
//! both orientations, the three content alignments and the `children` slot, whose lines grow
//! around the content exactly like the web component's `::before`/`::after` pseudo-elements.
//! CSS class block: `.g-divider`.
//!
//! The defaults are `line-generic` and 1px. Use the color and thickness builders to
//! override the corresponding Gravity CSS variables.

use gpui::{
    AnyElement, App, Hsla, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window, div,
};

use crate::theme::ActiveTheme;

/// The direction of a divider, mirroring Gravity's `orientation` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DividerOrientation {
    /// A line across the available width (default).
    #[default]
    Horizontal,
    /// A line down the available height.
    Vertical,
}

impl DividerOrientation {
    /// The Gravity CSS name, e.g. `"horizontal"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// The alignment of the content inside a divider, mirroring Gravity's `align` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DividerAlign {
    /// Content starts and the line runs after it (default).
    #[default]
    Start,
    /// Lines on both sides.
    Center,
    /// Content ends and the line runs before it.
    End,
}

impl DividerAlign {
    /// The Gravity CSS name, e.g. `"center"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

const CONTENT_GAP: Pixels = gpui::px(8.0);
const LINE_SIZE: Pixels = gpui::px(1.0);

/// A Gravity divider.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Divider, DividerAlign};
/// # fn build() -> impl gpui::IntoElement {
/// gravity_uikit::v_flex()
///     .child(Divider::new())
///     .child(Divider::new().child("or"))
///     .child(Divider::new().align(DividerAlign::Center).child("center"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct Divider {
    orientation: DividerOrientation,
    align: DividerAlign,
    color: Option<Hsla>,
    thickness: Pixels,
    children: Vec<AnyElement>,
}

impl Divider {
    /// A horizontal, start-aligned divider.
    pub fn new() -> Self {
        Self {
            orientation: DividerOrientation::Horizontal,
            align: DividerAlign::Start,
            color: None,
            thickness: LINE_SIZE,
            children: Vec::new(),
        }
    }

    /// A vertical divider.
    pub fn vertical() -> Self {
        Self::new().orientation(DividerOrientation::Vertical)
    }

    /// The direction of the line.
    pub fn orientation(mut self, orientation: DividerOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// How the optional content is aligned between the line segments.
    pub fn align(mut self, align: DividerAlign) -> Self {
        self.align = align;
        self
    }

    /// The line color (`--g-divider-color`).
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// The line thickness (`--g-divider-size`).
    pub fn thickness(mut self, thickness: Pixels) -> Self {
        self.thickness = thickness.max(Pixels::ZERO);
        self
    }

    /// The content shown in the middle of the divider (Gravity `children`).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.extend(std::iter::once(content.into_any_element()));
        self
    }
}

impl Default for Divider {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Divider {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Divider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self
            .color
            .unwrap_or_else(|| cx.theme().color.line_generic.into());
        let horizontal = self.orientation == DividerOrientation::Horizontal;
        let line = || {
            let line = div().bg(color);
            if horizontal {
                line.h(self.thickness)
            } else {
                line.w(self.thickness)
            }
        };
        if self.children.is_empty() {
            let line = line().flex_shrink_0();
            return if horizontal { line.w_full() } else { line };
        }
        let root = div().flex().items_center();
        let mut root = if horizontal {
            root.flex_row().w_full()
        } else {
            root.flex_col()
        };
        if self.align != DividerAlign::Start {
            let before = line().flex_grow_1();
            root = root.child(if horizontal {
                before.mr(CONTENT_GAP)
            } else {
                before.mb(CONTENT_GAP)
            });
        }
        root = root.children(self.children);
        if self.align != DividerAlign::End {
            let after = line().flex_grow_1();
            root = root.child(if horizontal {
                after.ml(CONTENT_GAP)
            } else {
                after.mt(CONTENT_GAP)
            });
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_names_match_gravity_classes() {
        assert_eq!(DividerOrientation::Vertical.name(), "vertical");
        assert_eq!(DividerAlign::Center.name(), "center");
        assert_eq!(Divider::new().align, DividerAlign::Start);
    }
}
