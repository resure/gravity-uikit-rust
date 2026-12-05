//! Gravity [`Disclosure`] — a summary that expands to reveal details.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 (`Disclosure/Disclosure.tsx`,
//! `Disclosure/DisclosureSummary/DisclosureSummary.tsx`,
//! `Disclosure/DisclosureDetails/DisclosureDetails.tsx` and `Disclosure/Disclosure.scss`).
//! The trigger is the same `button-reset` row with a [`crate::ArrowToggle`] (a chevron rotated to point
//! up when expanded) and an 8px gap; sizes `m`/`l`/`xl` map to `body-1`, `body-2` and
//! `subheader-3` typography exactly like the SCSS.
//!
//! # Deviations from the web component
//!
//! * Controlled only: the web component also supports `defaultExpanded`; here the component is
//!   stateless and always renders the `expanded` value the caller passes (pair it with
//!   `on_update` and a gallery-side state entity, or let the app own the boolean).
//! * `Disclosure.Summary` / `Disclosure.Details` composition: the GPUI port has no context
//!   provider, so the summary is either the [`Disclosure::summary`] text or any custom element
//!   via [`Disclosure::summary_element`]; the details are the children passed with
//!   [`Disclosure::child`]. The arrow toggle is always rendered by `Disclosure` (putting the
//!   custom summary after it, or before it with [`DisclosureArrowPosition::End`]).
//! * `keepMounted` is not supported — the details are simply not rendered while collapsed.
//! * The web expand/collapse opacity animation (`g-disclosure-expanded`) has no GPUI equivalent
//!   and is omitted; `prefers-reduced-motion` users see the same instant result as everyone else,
//!   which matches the accordion's SCSS override.
//! * The web `ArrowToggle` rotates via CSS `transform`; GPUI 0.2 has no element transforms, so the
//!   port swaps the `ChevronDown` icon for `ChevronUp` (the same 180° rotation for a symmetric
//!   chevron).

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    Styled, Window, div, prelude::*, px,
};

use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, TextMetrics, Theme, spacing};
use crate::typography::TextStyled as _;

/// Size of a [`Disclosure`], mirroring Gravity's `size` prop.
///
/// `m` uses `body-1`, `l` uses `body-2` and `xl` uses `subheader-3` typography; the arrow is
/// 14px, 16px and 20px respectively (`ComponentSizeToIconSizeMap` in `DisclosureSummary.tsx`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DisclosureSize {
    /// `g-disclosure_size_m` — 13px/18px text, 14px arrow. The default.
    #[default]
    M,
    /// `g-disclosure_size_l` — 15px/20px text, 16px arrow.
    L,
    /// `g-disclosure_size_xl` — 17px/24px semibold text, 20px arrow.
    Xl,
}

impl DisclosureSize {
    /// All sizes, in Gravity's order.
    pub const ALL: [DisclosureSize; 3] = [Self::M, Self::L, Self::Xl];

    /// The Gravity CSS name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// The text metrics of the summary (`text-body-1`, `text-body-2`, `text-subheader-3`).
    pub fn metrics(self, theme: &Theme) -> TextMetrics {
        match self {
            Self::M => theme.typography.body_1,
            Self::L => theme.typography.body_2,
            Self::Xl => theme.typography.subheader_3,
        }
    }

    /// Size of the [`crate::ArrowToggle`] glyph inside the trigger (14/16/20px).
    pub fn arrow_size(self) -> Pixels {
        match self {
            Self::M => px(14.0),
            Self::L => px(16.0),
            Self::Xl => px(20.0),
        }
    }
}

/// Position of the arrow toggle, mirroring Gravity's `arrowPosition` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DisclosureArrowPosition {
    /// Arrow before the summary (`g-disclosure__trigger_arrow_start`). The default.
    #[default]
    Start,
    /// Arrow after the summary (`g-disclosure__trigger_arrow_end`).
    End,
}

impl DisclosureArrowPosition {
    /// The Gravity CSS suffix, e.g. `"start"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

type UpdateHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A Gravity disclosure: a focusable summary row with an arrow toggle that reveals its details.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::prelude::*;
/// # use gravity_uikit::{Disclosure, DisclosureSize};
/// # fn build(expanded: bool) -> impl gpui::IntoElement {
/// Disclosure::new("advanced")
///     .summary("Advanced settings")
///     .size(DisclosureSize::L)
///     .expanded(expanded)
///     .child("Hidden details")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Disclosure {
    id: SharedString,
    size: DisclosureSize,
    disabled: bool,
    expanded: bool,
    arrow_position: DisclosureArrowPosition,
    summary: Option<SharedString>,
    summary_element: Option<AnyElement>,
    details: Vec<AnyElement>,
    on_update: Option<UpdateHandler>,
}

impl Disclosure {
    /// A collapsed disclosure with `id` (used for the focus handle and element ids).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: DisclosureSize::M,
            disabled: false,
            expanded: false,
            arrow_position: DisclosureArrowPosition::Start,
            summary: None,
            summary_element: None,
            details: Vec::new(),
            on_update: None,
        }
    }

    /// The summary text shown next to the arrow toggle (Gravity's `summary` prop).
    pub fn summary(mut self, summary: impl Into<SharedString>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    /// A custom summary element rendered inside the trigger instead of the plain text summary.
    ///
    /// The element is not focusable on its own — the disclosure trigger owns the focus handle and
    /// the click handler; build it out of presentational elements (text, icons, labels).
    pub fn summary_element(mut self, element: impl IntoElement) -> Self {
        self.summary_element = Some(element.into_any_element());
        self
    }

    /// One details child, rendered below the trigger while expanded.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.details.push(child.into_any_element());
        self
    }

    /// Several details children, rendered below the trigger while expanded.
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.details
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// The size of the summary typography and the arrow (default [`DisclosureSize::M`]).
    pub fn size(mut self, size: DisclosureSize) -> Self {
        self.size = size;
        self
    }

    /// Whether the disclosure is expanded (controlled; Gravity's `expanded` prop).
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Disabled state: the trigger is not focusable/clickable and is painted with secondary text
    /// (`g-disclosure__trigger_disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Where the arrow toggle sits relative to the summary (default
    /// [`DisclosureArrowPosition::Start`]).
    pub fn arrow_position(mut self, arrow_position: DisclosureArrowPosition) -> Self {
        self.arrow_position = arrow_position;
        self
    }

    /// Called with the next expanded state when the trigger is activated (mouse or Enter/Space).
    pub fn on_update(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_update = Some(Rc::new(handler));
        self
    }
}

impl std::fmt::Debug for Disclosure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Disclosure")
            .field("id", &self.id)
            .field("size", &self.size)
            .field("disabled", &self.disabled)
            .field("expanded", &self.expanded)
            .field("arrow_position", &self.arrow_position)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for Disclosure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            size,
            disabled,
            expanded,
            arrow_position,
            summary,
            summary_element,
            details,
            on_update,
        } = self;

        // Cloned so the keyed focus handle below can borrow `cx` mutably while the theme is used.
        let theme = cx.theme().clone();
        let metrics = size.metrics(&theme);
        let text_color = if disabled {
            theme.color.text_secondary
        } else {
            theme.color.text_primary
        };

        let element_id = ElementId::Name(id.clone());
        let (focus_handle, _) = keyed_focus_handle(element_id.clone(), window, cx);
        let focus_ring = theme.shadows.focus_ring.clone();

        // Gravity's ArrowToggle: `ChevronDown` rotated by 180° when expanded. GPUI has no element
        // transforms, so use the matching `ChevronUp` glyph instead (same geometry).
        let arrow = move || {
            div()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .child(
                    Icon::new(if expanded {
                        IconName::ChevronUp
                    } else {
                        IconName::ChevronDown
                    })
                    .size(size.arrow_size()),
                )
        };

        let summary_content: AnyElement = match summary_element {
            Some(element) => element,
            None => div()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(summary.unwrap_or_default())
                .into_any_element(),
        };

        let mut trigger = div()
            .id(element_id)
            .flex()
            .flex_row()
            .items_center()
            .gap(spacing::X2)
            .text_metrics(metrics, &theme)
            .text_color(text_color)
            .rounded(px(2.0));
        if arrow_position == DisclosureArrowPosition::Start {
            trigger = trigger.child(arrow());
        }
        trigger = trigger.child(summary_content);
        if arrow_position == DisclosureArrowPosition::End {
            // `.g-disclosure__trigger_arrow_end { flex-direction: row-reverse }` — the trigger
            // shrinks to its content, so the arrow simply follows the summary.
            trigger = trigger.child(arrow());
        }

        if disabled {
            trigger = trigger.cursor_default();
        } else {
            let handler = on_update.clone();
            trigger = trigger
                .cursor_pointer()
                .track_focus(&focus_handle)
                .on_click(move |_, window, cx| {
                    if let Some(handler) = handler.as_ref() {
                        handler(&!expanded, window, cx);
                    }
                })
                .focus(move |style| style.shadow(focus_ring.clone()));
        }

        // `.g-disclosure__trigger` is an inline-flex button: it shrinks to its content instead of
        // stretching to the parent width. A row wrapper reproduces that in GPUI's flex layout.
        let mut root = v_flex().child(h_flex().child(trigger));
        if expanded {
            root = root.child(v_flex().children(details));
        }
        root
    }
}

/// The Gravity default summary content (text only), exposed for callers that build the summary
/// with [`Disclosure::summary_element`].
///
/// Mirrors the `summary` text node of `DefaultDisclosureSummary`; the arrow toggle is rendered by
/// [`Disclosure`] itself.
#[derive(IntoElement)]
pub struct DisclosureSummary {
    title: SharedString,
    size: DisclosureSize,
}

impl DisclosureSummary {
    /// A summary text at the default (`m`) size.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            size: DisclosureSize::M,
        }
    }

    /// The summary size (affects typography only).
    pub fn size(mut self, size: DisclosureSize) -> Self {
        self.size = size;
        self
    }
}

impl std::fmt::Debug for DisclosureSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DisclosureSummary")
            .field("title", &self.title)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for DisclosureSummary {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        div()
            .text_metrics(self.size.metrics(&theme), &theme)
            .child(self.title)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_and_positions_have_css_names() {
        assert_eq!(
            DisclosureSize::ALL.map(DisclosureSize::name),
            ["m", "l", "xl"]
        );
        assert_eq!(DisclosureArrowPosition::Start.name(), "start");
        assert_eq!(DisclosureArrowPosition::End.name(), "end");
        let theme = Theme::light();
        assert_eq!(DisclosureSize::M.arrow_size(), px(14.0));
        assert_eq!(DisclosureSize::Xl.arrow_size(), px(20.0));
        assert_eq!(DisclosureSize::M.metrics(&theme).font_size, px(13.0));
        assert_eq!(DisclosureSize::L.metrics(&theme).font_size, px(15.0));
        assert_eq!(DisclosureSize::Xl.metrics(&theme).font_size, px(17.0));
    }
}
