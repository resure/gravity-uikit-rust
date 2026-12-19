//! Gravity [`Link`] — inline text link in three views.
//!
//! Ported from `@gravity-ui/uikit`'s `Link` (`Link.tsx` + `Link.scss`, v8.3.0): the `normal`,
//! `primary` and `secondary` views, the `underline` option and the keyboard focus ring. CSS class
//! block: `.g-link`.
//!
//! Absolute destinations open through the desktop URL handler. The host application supplies
//! navigation history through [`Link::visited`].

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};

use crate::selectable_text::{is_link_activation, selectable_plain_text};
use crate::styling::{ClickHandler, FocusReveal, keyboard_focus_ring};
use crate::theme::{ActiveTheme, Theme, direction};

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

    fn colors(self, theme: &Theme, visited: bool) -> (Hsla, Hsla) {
        if visited {
            (
                theme.color.text_link_visited.into(),
                theme.color.text_link_visited_hover.into(),
            )
        } else {
            (self.color(theme), theme.color.text_link_hover.into())
        }
    }
}

pub(crate) const LINK_CONTEXT: &str = "GravityLink";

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
    accessibility_label: Option<SharedString>,
    view: LinkView,
    href: Option<SharedString>,
    underline: bool,
    visitable: bool,
    visited: bool,
    focus_handle: Option<FocusHandle>,
    focusable: bool,
    on_click: Option<ClickHandler>,
}

impl Link {
    /// A link with the given id (used for focus tracking) and no content yet.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            accessibility_label: None,
            view: LinkView::Normal,
            href: None,
            underline: false,
            visitable: false,
            visited: false,
            focus_handle: None,
            focusable: true,
            on_click: None,
        }
    }

    /// The link colour view.
    pub fn view(mut self, view: LinkView) -> Self {
        self.view = view;
        self
    }

    /// Opens an absolute URL with the platform handler on activation.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        let href = href.into();
        self.href = (!href.is_empty()).then_some(href);
        self
    }

    /// Draws the text with an underline (`text-decoration: underline` on the web).
    pub fn underline(mut self, underline: bool) -> Self {
        self.underline = underline;
        self
    }

    /// Enables the visited palette for links marked with [`Link::visited`].
    pub fn visitable(mut self, visitable: bool) -> Self {
        self.visitable = visitable;
        self
    }

    /// Marks a link as visited using the host application's navigation history.
    pub fn visited(mut self, visited: bool) -> Self {
        self.visited = visited;
        self
    }

    /// Track a supplied focus handle so a parent can focus the link.
    pub fn with_focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Runs before opening the destination. Call `window.prevent_default()` to cancel navigation.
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

fn plain_text(child: &mut AnyElement) -> Option<SharedString> {
    if let Some(text) = child.downcast_mut::<SharedString>() {
        Some(text.clone())
    } else {
        child
            .downcast_mut::<&'static str>()
            .map(|text| (*text).into())
    }
}

impl RenderOnce for Link {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            children,
            accessibility_label,
            view,
            href,
            underline,
            visitable,
            visited,
            focus_handle,
            focusable,
            on_click,
        } = self;

        let element_id = ElementId::Name(id.clone());
        let state = focusable.then(|| {
            window.use_keyed_state(element_id.clone(), cx, |_, cx| {
                (cx.focus_handle(), FocusReveal::default())
            })
        });
        let focus = state.as_ref().map(|state| {
            let (default_focus, reveal) = state.read(cx);
            let handle = focus_handle
                .unwrap_or_else(|| default_focus.clone())
                .tab_stop(true);
            (handle, reveal)
        });
        let theme = cx.theme();
        let (rest, hover) = view.colors(theme, visitable && visited);
        let mut name: Option<SharedString> = None;
        let mut parts = children.into_iter().enumerate().peekable();
        let children = std::iter::from_fn(|| {
            let (index, mut child) = parts.next()?;
            let Some(mut text) = plain_text(&mut child) else {
                return Some(child);
            };
            let mut joined = None;
            while let Some(next) = parts.peek_mut().and_then(|(_, part)| plain_text(part)) {
                joined
                    .get_or_insert_with(|| text.to_string())
                    .push_str(&next);
                parts.next();
            }
            if let Some(joined) = joined {
                text = joined.into();
            }
            if accessibility_label.is_none() {
                name = Some(match name.take() {
                    Some(prefix) => format!("{prefix}{text}").into(),
                    None => text.clone(),
                });
            }
            Some(selectable_plain_text(("link-text", index), text).into_any_element())
        });

        let mut root = div()
            .id(element_id)
            .role(gpui::Role::Link)
            .flex()
            .flex_row()
            .when(direction(cx).is_rtl(), |link| {
                link.flex_row_reverse().text_right()
            })
            .items_center()
            .rounded(px(2.0))
            .text_color(rest)
            .cursor_pointer()
            .when_some(focus.as_ref(), |link, (handle, _)| {
                link.key_context(LINK_CONTEXT).track_focus(handle)
            })
            .hover(move |style| style.text_color(hover))
            .children(children);

        if let Some(label) = accessibility_label.or(name) {
            root = root.aria_label(label);
        }
        if underline {
            root = root.underline();
        }
        if href.is_some() || on_click.is_some() {
            root = crate::styling::on_activation(
                root,
                focus.as_ref().map(|(handle, _)| handle),
                Default::default(),
                window,
                Rc::new(move |event, window, cx| {
                    if !is_link_activation(event, window, cx) {
                        return;
                    }
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                    if !window.default_prevented()
                        && let Some(href) = &href
                    {
                        cx.open_url(href.as_ref());
                    }
                }),
            );
        }
        root.when_some(focus, |root, (handle, reveal)| {
            let root = reveal.reveal(root, Some(&handle), window, cx);
            keyboard_focus_ring(root, &handle, theme.color.line_focus, px(1.0), window, cx)
        })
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

    #[gpui::test]
    fn named_links_distinguish_selection_from_activation(cx: &mut gpui::TestAppContext) {
        use gpui::{MouseButton, StyledText, point};
        struct Page(Rc<std::cell::RefCell<Vec<usize>>>);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let clicks = self.0.clone();
                let inline = self.0.clone();
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(
                        Link::new("docs")
                            .child("Read ")
                            .child("docs".to_owned())
                            .on_click(move |_, _, _| clicks.borrow_mut().push(0)),
                    )
                    .child(crate::typography::selectable_styled_links(
                        "more",
                        StyledText::new("See guide or FAQ"),
                        vec![4..9, 13..16],
                        move |index, _, _| inline.borrow_mut().push(index + 1),
                    ))
                    .child(Link::new("icon").accessibility_label("Home").child("⌂"))
            }
        }
        cx.update(crate::init);
        let clicks = Rc::new(std::cell::RefCell::new(Vec::new()));
        let (_, cx) = cx.add_window_view(|_, _| Page(clicks.clone()));
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert_eq!(tree.matches(r#""role": "Link""#).count(), 4, "{tree}");
        for name in ["Read docs", "guide", "FAQ", "Home"] {
            assert!(tree.contains(&format!(r#""label": "{name}""#)), "{tree}");
        }
        cx.simulate_keystrokes("space enter");
        assert_eq!(*clicks.borrow(), [0]);
        for _ in 0..2 {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
            cx.simulate_keystrokes("enter");
        }
        assert_eq!(*clicks.borrow(), [0, 1, 2]);
        let start = point(px(2.), px(8.));
        cx.simulate_click(start, Default::default());
        assert_eq!(*clicks.borrow(), [0, 1, 2, 0]);
        for x in [27., 120.] {
            let end = point(px(x), px(8.));
            cx.simulate_mouse_down(start, MouseButton::Left, Default::default());
            cx.simulate_mouse_move(end, MouseButton::Left, Default::default());
            cx.simulate_mouse_up(end, MouseButton::Left, Default::default());
            assert_eq!(*clicks.borrow(), [0, 1, 2, 0]);
            cx.simulate_keystrokes(if cfg!(target_os = "macos") {
                "cmd-c"
            } else {
                "ctrl-c"
            });
            let copied = cx
                .update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
                .unwrap();
            if x == 27. {
                assert!(
                    !copied.is_empty() && "Read ".starts_with(&copied),
                    "{copied}"
                );
            } else {
                assert_eq!(copied, "Read docs");
            }
        }
    }

    #[test]
    fn enum_names_match_gravity_classes() {
        assert_eq!(LinkView::Normal.name(), "normal");
        assert_eq!(LinkView::Primary.name(), "primary");
        assert_eq!(LinkView::Secondary.name(), "secondary");
    }
}
