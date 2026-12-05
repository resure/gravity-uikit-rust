//! Gravity [`Tooltip`] — a small text tip shown on hover/focus.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Tooltip/` (`Tooltip.tsx` + `Tooltip.scss`). GPUI renders
//! tooltips natively: any [`gpui::InteractiveElement`] can be given a tooltip with
//! `InteractiveElement::tooltip(build_tooltip)`, where the builder returns an [`AnyView`]. This
//! module provides [`Tooltip`] as the Gravity-styled view for that builder, plus
//! [`Tooltip::attach`] as a one-line convenience.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Button, Tooltip};
//! # fn build() -> impl gpui::IntoElement {
//! Button::new("save").label("Save").tooltip(|window, cx| {
//!     Tooltip::new("Saves the document").build(window, cx)
//! })
//! # }
//! ```
//!
//! Visual tokens: `background-color: base-float`, `box-shadow: float`,
//! `border-radius: 4px`, `padding: 4px 8px`, `max-width: 360px` (Gravity `Tooltip.scss`).
//!
//! # Deviations from the web component
//!
//! * Opening delays (`openDelay`/`closeDelay`, `TooltipDelayGroup`) are not implemented: GPUI
//!   owns tooltip timing.
//! * `placement` is controlled by GPUI's native tooltip placement (it keeps the tip inside the
//!   window); the web component lets the caller choose any floating-ui placement.
//! * The `role`/`aria-label` props have no equivalent — tooltips are paint-only in GPUI.
//! * [`TooltipSize`] is a small extension: Gravity has a single tooltip size, this port also
//!   offers a compact `s` variant (body-2 + tighter padding) for dense desktop UIs.

use std::fmt;

use gpui::{
    AnyView, App, Context, IntoElement, ParentElement, Pixels, Render, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::*, px,
};

use crate::styling::{h_flex, v_flex};
use crate::theme::ActiveTheme;
use crate::typography::{TextColor, TextStyled, TextVariant};

/// The size of a [`Tooltip`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TooltipSize {
    /// Compact: `body-2` text and 2px/6px padding (extension).
    S,
    /// Regular: `body-1` text and 4px/8px padding (Gravity default).
    #[default]
    M,
}

impl TooltipSize {
    fn variant(self) -> TextVariant {
        match self {
            Self::S => TextVariant::Body2,
            Self::M => TextVariant::Body1,
        }
    }

    fn padding(self) -> Pixels {
        match self {
            Self::S => px(2.0),
            Self::M => px(4.0),
        }
    }

    fn horizontal_padding(self) -> Pixels {
        match self {
            Self::S => px(6.0),
            Self::M => px(8.0),
        }
    }
}

/// A Gravity-styled tooltip view, ready to be returned from a GPUI tooltip builder.
///
/// Build one out of text and hand it to [`Tooltip::attach`] (or to
/// `InteractiveElement::tooltip` directly via [`Tooltip::build`]).
#[derive(Clone)]
pub struct Tooltip {
    text: SharedString,
    description: Option<SharedString>,
    size: TooltipSize,
    max_width: Pixels,
}

impl fmt::Debug for Tooltip {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tooltip")
            .field("text", &self.text)
            .field("description", &self.description)
            .field("size", &self.size)
            .field("max_width", &self.max_width)
            .finish()
    }
}

impl Tooltip {
    /// A tooltip showing `text`.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            description: None,
            size: TooltipSize::M,
            max_width: px(360.0),
        }
    }

    /// An additional secondary line under the main text.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The tooltip size (Gravity has one size; [`TooltipSize::S`] is a compact extension).
    pub fn size(mut self, size: TooltipSize) -> Self {
        self.size = size;
        self
    }

    /// The maximum width of the tooltip (Gravity: `max-width: 360px`).
    pub fn max_width(mut self, max_width: impl Into<Pixels>) -> Self {
        self.max_width = max_width.into();
        self
    }

    /// Creates the view GPUI expects from a tooltip builder.
    pub fn build(self, _window: &mut Window, cx: &mut App) -> AnyView {
        cx.new(|_| self).into()
    }

    /// Attaches this tooltip to a stateful (id-carrying) interactive element.
    ///
    /// GPUI's tooltip API lives on [`StatefulInteractiveElement`], so the element must already
    /// have an [`gpui::ElementId`] (e.g. `div().id("anchor")`). Components with their own
    /// `tooltip` builder (like [`crate::Button`]) take the closure directly:
    /// `Button::new("save").tooltip(|window, cx| Tooltip::new("Save").build(window, cx))`.
    pub fn attach<E>(self, element: E) -> E
    where
        E: StatefulInteractiveElement + 'static,
    {
        let tooltip = self;
        element.tooltip(move |window, cx| tooltip.clone().build(window, cx))
    }
}

impl Render for Tooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let variant = self.size.variant();

        let mut content = v_flex()
            .gap(px(2.0))
            .text_variant(variant, theme)
            .text_color(theme.color.text_primary)
            .child(self.text.clone());

        if let Some(description) = self.description.clone() {
            content = content.child(
                div()
                    .text_variant(TextVariant::Body2, theme)
                    .text_color(TextColor::Secondary.color(theme))
                    .child(description),
            );
        }

        // Gravity `_tooltip`: background = base-float, shadow = float, radius 4,
        // padding = spacing-1 spacing-2, max-width 360, overflow hidden.
        h_flex()
            .max_w(self.max_width)
            .px(self.size.horizontal_padding())
            .py(self.size.padding())
            .rounded(px(4.0))
            .bg(theme.color.base_float)
            .shadow(theme.shadows.float.clone())
            .overflow_hidden()
            .child(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

    #[test]
    fn sizes_use_gravity_typography() {
        let theme = Theme::light();
        assert_eq!(TooltipSize::M.variant(), TextVariant::Body1);
        assert_eq!(TooltipSize::S.variant(), TextVariant::Body2);
        assert_eq!(TooltipSize::M.padding(), crate::theme::spacing::X1);
        assert_eq!(
            TooltipSize::M.horizontal_padding(),
            crate::theme::spacing::X2
        );
        // Sanity check: both variants exist in the generated scale.
        let _ = TextVariant::Body1.metrics(&theme);
    }
}
