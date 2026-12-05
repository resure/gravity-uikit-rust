//! Gravity [`Link`] — inline text link in three views.
//!
//! Ported from `@gravity-ui/uikit`'s `Link` (`Link.tsx` + `Link.scss`, v8.3.0): the `normal`,
//! `primary` and `secondary` views, the `underline` option and the keyboard focus ring. CSS class
//! block: `.g-link`.
//!
//! Deviations from the web component (desktop vs browser):
//! * There is no `href`/navigation and no `<a>` semantics; the link is a focusable element that
//!   calls [`Link::on_click`]. This mirrors the desktop interaction rules of the port.
//! * `visitable` has no visual effect: GPUI text has no `:visited` pseudo-class and the desktop
//!   application does not track navigation history. The builder is kept for API parity.
//! * The focus ring is drawn as Gravity's 2px `line-focus` outline (via a box-shadow ring, as
//!   everywhere else in this crate) instead of a CSS `outline`.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div,
    px,
};

use crate::styling::keyed_focus_handle;
use crate::theme::{ActiveTheme, Theme};

/// The colour of a link, mirroring Gravity's `view` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LinkView {
    /// The theme's link colour (default).
    #[default]
    Normal,
    /// Primary text colour — looks like regular text, hover shows the link colour.
    Primary,
    /// Secondary text colour — looks like muted text, hover shows the link colour.
    Secondary,
}

impl LinkView {
    /// The Gravity CSS name, e.g. `"normal"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Primary => "primary",
            Self::Secondary => "secondary",
        }
    }

    /// The Gravity token for the resting colour.
    fn color(self, theme: &Theme) -> Hsla {
        match self {
            Self::Normal => theme.color.text_link.into(),
            Self::Primary => theme.color.text_primary.into(),
            Self::Secondary => theme.color.text_secondary.into(),
        }
    }

    /// The Gravity token for the hovered colour (`:hover` uses the link colour for all views).
    fn hover_color(self, theme: &Theme) -> Hsla {
        theme.color.text_link_hover.into()
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A Gravity text link.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::Link;
/// # fn build() -> impl gpui::IntoElement {
/// Link::new("docs").child("Read the docs").on_click(|_, _, _| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct Link {
    id: SharedString,
    children: Vec<AnyElement>,
    view: LinkView,
    underline: bool,
    visitable: bool,
    on_click: Option<ClickHandler>,
}

impl Link {
    /// A link with the given id (used for focus tracking) and no content yet.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            view: LinkView::Normal,
            underline: false,
            visitable: false,
            on_click: None,
        }
    }

    /// The link colour view.
    pub fn view(mut self, view: LinkView) -> Self {
        self.view = view;
        self
    }

    /// Draws the text with an underline (`text-decoration: underline` on the web).
    pub fn underline(mut self, underline: bool) -> Self {
        self.underline = underline;
        self
    }

    /// Accepted for parity with Gravity's `visitable` prop; GPUI has no visited state, so this
    /// has no visual effect (see the module docs).
    pub fn visitable(mut self, visitable: bool) -> Self {
        self.visitable = visitable;
        self
    }

    /// The click handler (this port does not navigate to a URL).
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Convenience for a single text child (Gravity's `children`).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.extend(std::iter::once(content.into_any_element()));
        self
    }
}

impl ParentElement for Link {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Link {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            children,
            view,
            underline,
            visitable,
            on_click,
        } = self;

        // Kept for API parity; see the module docs.
        let _visitable = visitable;

        // Clone the theme so the `&mut App` focus-handle lookup below does not conflict with the
        // immutable theme borrow.
        let theme = cx.theme().clone();
        let theme = &theme;
        let rest = view.color(theme);
        let hover = view.hover_color(theme);
        let focus_ring = theme.shadows.focus_ring.clone();

        let element_id = ElementId::Name(id.clone());
        // Focus is tracked through keyed window state so the component stays stateless.
        let focus_handle: FocusHandle = keyed_focus_handle(element_id.clone(), window, cx).0;

        let mut root = div()
            .id(element_id)
            .flex()
            .flex_row()
            .items_center()
            .rounded(px(2.0))
            .text_color(rest)
            .cursor_pointer()
            .track_focus(&focus_handle)
            .focus(move |style| style.shadow(focus_ring.clone()))
            .hover(move |style| style.text_color(hover))
            .children(children);

        if underline {
            root = root.underline();
        }
        if let Some(handler) = on_click {
            root = root.on_click(move |event, window, cx| handler(event, window, cx));
        }
        root
    }
}

impl Default for Link {
    fn default() -> Self {
        Self::new("gravity-link")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_names_match_gravity_classes() {
        assert_eq!(LinkView::Normal.name(), "normal");
        assert_eq!(LinkView::Primary.name(), "primary");
        assert_eq!(LinkView::Secondary.name(), "secondary");
    }
}
