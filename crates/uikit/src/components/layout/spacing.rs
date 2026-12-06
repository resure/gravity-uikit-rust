use gpui::{App, Pixels};

use super::{Breakpoint, Responsive, provider::capture_layout_scope};
use crate::theme::spacing::X1;

/// A fixed pixel length or a multiple of the current layout provider's spacing base.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LayoutSpacing {
    Pixels(Pixels),
    Units(f32),
}

impl LayoutSpacing {
    /// Gravity's `spacing-half` token.
    pub const HALF: Self = Self::Units(0.5);

    /// A multiple of Gravity's spacing base. For example, three units default to 12 px.
    pub const fn units(units: f32) -> Self {
        Self::Units(units)
    }

    pub fn resolve(self, cx: &App) -> Pixels {
        match self {
            Self::Pixels(value) => value,
            Self::Units(units) => layout_spacing_base(cx) * units,
        }
    }
}

impl From<Pixels> for LayoutSpacing {
    fn from(value: Pixels) -> Self {
        Self::Pixels(value)
    }
}

impl From<Pixels> for Responsive<LayoutSpacing> {
    fn from(value: Pixels) -> Self {
        Self::new(value.into())
    }
}

impl From<Responsive<Pixels>> for Responsive<LayoutSpacing> {
    fn from(value: Responsive<Pixels>) -> Self {
        Self(value.0.map(|item| item.map(LayoutSpacing::from)))
    }
}

/// The nearest layout provider's spacing base, or Gravity's default of 4 px.
pub fn layout_spacing_base(cx: &App) -> Pixels {
    capture_layout_scope(cx).map_or(X1, |scope| scope.spacing_base)
}

#[derive(Default)]
pub(super) struct SpacingInsets {
    pub all: Responsive<LayoutSpacing>,
    pub inline: Responsive<LayoutSpacing>,
    pub block: Responsive<LayoutSpacing>,
}

impl SpacingInsets {
    pub fn resolve(&self, breakpoint: Breakpoint, cx: &App) -> (Option<Pixels>, Option<Pixels>) {
        let all = self.all.resolve(breakpoint);
        let resolve = |axis: &Responsive<LayoutSpacing>| {
            axis.resolve(breakpoint)
                .or(all)
                .map(|value| value.resolve(cx))
        };
        (resolve(&self.inline), resolve(&self.block))
    }
}

pub(super) fn apply_box_spacing(
    element: gpui::Div,
    padding: &SpacingInsets,
    margin: &SpacingInsets,
    breakpoint: Breakpoint,
    cx: &App,
) -> gpui::Div {
    use gpui::{Styled, prelude::FluentBuilder};

    let (padding_inline, padding_block) = padding.resolve(breakpoint, cx);
    let (margin_inline, margin_block) = margin.resolve(breakpoint, cx);
    element
        .when_some(padding_inline, |element, value| element.px(value))
        .when_some(padding_block, |element, value| element.py(value))
        .when_some(margin_inline, |element, value| element.mx(value))
        .when_some(margin_block, |element, value| element.my(value))
}
