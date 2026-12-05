//! Gravity layout primitives: [`Flex`], [`Container`] and [`LayoutBox`].
//!
//! Gravity UI ships `Box`, `Row`, `Col`, `Flex` and `Container` as layout wrappers. In GPUI the
//! idiomatic equivalent is `div()` with style helpers, so these components are deliberately thin
//! conveniences kept for parity:
//!
//! | Gravity | here |
//! | --- | --- |
//! | `Box` | [`LayoutBox`] (renamed to avoid clashing with `std::boxed::Box`) |
//! | `Row` | [`Flex::row`] |
//! | `Col` | [`Flex::column`] |
//! | `Flex` | [`Flex`] with explicit direction |
//! | `Container` | [`Container`] |

use gpui::{
    AlignItems, AnyElement, App, Div, FlexDirection, FlexWrap, IntoElement, JustifyContent,
    Pixels, RenderOnce, StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::styling::StyledExt as _;
use crate::theme::{ActiveTheme, spacing};

/// A flex layout container (Gravity `Flex`/`Row`/`Col`).
#[derive(IntoElement)]
pub struct Flex {
    direction: FlexDirection,
    gap: Option<Pixels>,
    align: Option<AlignItems>,
    justify: Option<JustifyContent>,
    wrap: Option<FlexWrap>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Flex {
    /// A flex container with the given direction.
    pub fn new(direction: FlexDirection) -> Self {
        Self {
            direction,
            gap: None,
            align: None,
            justify: None,
            wrap: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// A horizontal flex row (Gravity `Row`).
    pub fn row() -> Self {
        Self::new(FlexDirection::Row).items_center()
    }

    /// A vertical flex column (Gravity `Col`).
    pub fn column() -> Self {
        Self::new(FlexDirection::Column)
    }

    pub fn gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.gap = Some(gap.into());
        self
    }

    pub fn items_center(mut self) -> Self {
        self.align = Some(AlignItems::Center);
        self
    }

    pub fn items_start(mut self) -> Self {
        self.align = Some(AlignItems::FlexStart);
        self
    }

    pub fn items_end(mut self) -> Self {
        self.align = Some(AlignItems::FlexEnd);
        self
    }

    pub fn justify_center(mut self) -> Self {
        self.justify = Some(JustifyContent::Center);
        self
    }

    pub fn justify_between(mut self) -> Self {
        self.justify = Some(JustifyContent::SpaceBetween);
        self
    }

    pub fn justify_end(mut self) -> Self {
        self.justify = Some(JustifyContent::FlexEnd);
        self
    }

    pub fn wrap(mut self) -> Self {
        self.wrap = Some(FlexWrap::Wrap);
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl Styled for Flex {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Flex {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut element = div().flex().refine_style(&self.style);
        element = match self.direction {
            FlexDirection::Row => element.flex_row(),
            FlexDirection::Column => element.flex_col(),
            FlexDirection::RowReverse => element.flex_row_reverse(),
            FlexDirection::ColumnReverse => element.flex_col_reverse(),
        };
        if let Some(gap) = self.gap {
            element = element.gap(gap);
        }
        element = match self.align {
            Some(AlignItems::Center) => element.items_center(),
            Some(AlignItems::FlexStart) => element.items_start(),
            Some(AlignItems::FlexEnd) => element.items_end(),
            _ => element,
        };
        element = match self.justify {
            Some(JustifyContent::Center) => element.justify_center(),
            Some(JustifyContent::SpaceBetween) => element.justify_between(),
            Some(JustifyContent::FlexEnd) => element.justify_end(),
            _ => element,
        };
        if let Some(FlexWrap::Wrap) = self.wrap {
            element = element.flex_wrap();
        }
        element.children(self.children)
    }
}

/// A centered container with a maximum width and horizontal padding
/// (Gravity `Container`).
#[derive(IntoElement)]
pub struct Container {
    max_width: Pixels,
    gutter: Pixels,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Container {
    pub fn new() -> Self {
        Self {
            max_width: px(1280.0),
            gutter: spacing::X4,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.max_width = width.into();
        self
    }

    pub fn gutter(mut self, gutter: impl Into<Pixels>) -> Self {
        self.gutter = gutter.into();
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for Container {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Container {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Container {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .w_full()
            .max_w(self.max_width)
            .mx_auto()
            .px(self.gutter)
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// A plain styled box (Gravity `Box`).
///
/// Named `LayoutBox` so that importing the prelude does not shadow `std::boxed::Box`.
#[derive(IntoElement, Default)]
pub struct LayoutBox {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl LayoutBox {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

}

impl Styled for LayoutBox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for LayoutBox {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// Shorthand for a Gravity-styled section header/title block used by the gallery and examples.
pub fn section_label(text: impl Into<gpui::SharedString>, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .text_size(theme.typography.subheader_1.font_size)
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme.color.text_secondary)
        .child(text.into())
}
