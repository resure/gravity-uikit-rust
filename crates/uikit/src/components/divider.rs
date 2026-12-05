//! Gravity [`Divider`] — a horizontal or vertical separator line, optionally with content.
//!
//! Ported from `@gravity-ui/uikit`'s `Divider` (`Divider.tsx` + `Divider.scss`, v8.3.0). Mirrors
//! both orientations, the three content alignments and the `children` slot, whose lines grow
//! around the content exactly like the web component's `::before`/`::after` pseudo-elements.
//! CSS class block: `.g-divider`.
//!
//! Deviations from the web component:
//! * The divider colour and thickness are Gravity CSS variables (`--g-divider-color`,
//!   `--g-divider-size`); here they default to the theme's `line-generic` token and 1px. They are
//!   not exposed as builder methods so every divider stays on the design tokens.
//! * A content-less horizontal divider fills the available width; a vertical one stretches to the
//!   height of its flex parent, matching CSS block/flex auto sizing.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window, div,
};

use crate::theme::{ActiveTheme, Theme};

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

/// The gap between the divider line and its content (`--_--content-gap`).
const CONTENT_GAP: Pixels = gpui::px(8.0);
/// The line thickness (`--_--size`).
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
    children: Vec<AnyElement>,
}

impl Divider {
    /// A horizontal, start-aligned divider.
    pub fn new() -> Self {
        Self {
            orientation: DividerOrientation::Horizontal,
            align: DividerAlign::Start,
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
        let theme = cx.theme();
        self.render_with_theme(theme)
    }
}

impl Divider {
    fn render_with_theme(self, theme: &Theme) -> gpui::AnyElement {
        let color = theme.color.line_generic;
        let line_style = |line: gpui::Div| line.bg(color);
        let horizontal = self.orientation == DividerOrientation::Horizontal;

        if self.children.is_empty() {
            return if horizontal {
                line_style(div().h(LINE_SIZE).w_full()).into_any_element()
            } else {
                line_style(div().w(LINE_SIZE)).into_any_element()
            };
        }

        let mut children = self.children;
        let content = match children.len() {
            1 => children.pop().unwrap(),
            _ => div().children(children).into_any_element(),
        };

        if horizontal {
            let mut root = div().flex().flex_row().items_center().w_full();
            if self.align != DividerAlign::Start {
                root = root.child(line_style(div().h(LINE_SIZE).flex_grow().mr(CONTENT_GAP)));
            }
            root = root.child(content);
            if self.align != DividerAlign::End {
                root = root.child(line_style(div().h(LINE_SIZE).flex_grow().ml(CONTENT_GAP)));
            }
            root.into_any_element()
        } else {
            let mut root = div().flex().flex_col().items_center().h_full();
            if self.align != DividerAlign::Start {
                root = root.child(line_style(div().w(LINE_SIZE).flex_grow().mb(CONTENT_GAP)));
            }
            root = root.child(content);
            if self.align != DividerAlign::End {
                root = root.child(line_style(div().w(LINE_SIZE).flex_grow().mt(CONTENT_GAP)));
            }
            root.into_any_element()
        }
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
