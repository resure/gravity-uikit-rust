//! Gravity [`Drawer`] — a side panel that slides in over the veiled app.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Drawer/` (`Drawer.tsx`, `DrawerItem.tsx`,
//! `Drawer.scss`): a full-window veil with a panel attached to one edge
//! ([`DrawerPlacement`]), `--g-color-base-background` panel background, and the modal-style
//! focus/dismiss behaviour of the underlying [`crate::Modal`] (Escape, backdrop click, focus
//! save/restore).
//!
//! # Public API
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Drawer, DrawerPlacement, Text};
//! # fn build() -> impl gpui::IntoElement {
//! Drawer::new("settings")
//!     .open(true)
//!     .placement(DrawerPlacement::Right)
//!     .size(gpui::px(400.0))
//!     .on_close(|_window, _cx| { /* set open = false and re-render */ })
//!     .child(Text::new("Drawer content"))
//! # }
//! ```
//!
//! The drawer is painted by a deferred window-level draw, so it covers the whole window and is
//! not clipped by scroll containers, no matter where in the tree it is rendered.
//!
//! # Deviations from the web component
//!
//! * Pointer resizing (`resizable`/`minSize`/`maxSize`/`onResize*`) and the resizer handle are
//!   not implemented; pick the size with [`Drawer::size`].
//! * The slide-in transition is omitted (no CSS transitions in GPUI overlays).
//! * `hideVeil`, `disableModal`, `disablePortal`, `container` and the ARIA props have no GPUI
//!   equivalent; the veil is always rendered and the panel is always focus-managed.
//! * `disableLayer` is irrelevant (there is no layer manager).

use std::{fmt, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, Hsla, IntoElement, KeyDownEvent, MouseButton, ParentElement,
    Pixels, RenderOnce, Window, div, prelude::*, px,
};

use crate::components::overlay::{is_escape, layer, sync_overlay_focus, window_layer};
use crate::theme::ActiveTheme;

/// Gravity's default drawer size (`DRAWER_ITEM_INITIAL_SIZE`).
pub const DRAWER_DEFAULT_SIZE: Pixels = px(400.0);

/// The edge a [`Drawer`] is attached to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawerPlacement {
    /// Slide in from the left (Gravity default).
    #[default]
    Left,
    /// Slide in from the right.
    Right,
    /// Drop down from the top.
    Top,
    /// Rise up from the bottom.
    Bottom,
}

impl DrawerPlacement {
    /// The Gravity CSS name (`left`, `right`, `top`, `bottom`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }

    fn is_horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A Gravity drawer (side panel).
#[derive(IntoElement)]
pub struct Drawer {
    id: String,
    open: bool,
    on_close: Option<CloseHandler>,
    placement: DrawerPlacement,
    size: Pixels,
    dismissible: bool,
    close_on_escape: bool,
    scrollable: bool,
    children: Vec<AnyElement>,
}

impl fmt::Debug for Drawer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Drawer")
            .field("id", &self.id)
            .field("open", &self.open)
            .field("placement", &self.placement)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl Drawer {
    /// A drawer with the given `id` (used for element and focus state ids).
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            open: false,
            on_close: None,
            placement: DrawerPlacement::Left,
            size: DRAWER_DEFAULT_SIZE,
            dismissible: true,
            close_on_escape: true,
            scrollable: false,
            children: Vec::new(),
        }
    }

    /// Controlled visibility (Gravity `open`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Called when the drawer wants to close (Escape or a veil click). The drawer does not close
    /// itself — update [`Drawer::open`] and re-render.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// The edge the panel is attached to (Gravity `placement`, default `left`).
    pub fn placement(mut self, placement: DrawerPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// The panel width (left/right) or height (top/bottom) in pixels.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Whether a click on the veil closes the drawer (Gravity `disableOutsideClick`, inverted).
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Whether Escape closes the drawer (Gravity `disableEscapeKeyDown`, inverted).
    pub fn close_on_escape(mut self, close_on_escape: bool) -> Self {
        self.close_on_escape = close_on_escape;
        self
    }

    /// Make the panel content scrollable (Gravity `contentOverflow: 'auto'`).
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }
}

impl ParentElement for Drawer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            open,
            on_close,
            placement,
            size,
            dismissible,
            close_on_escape,
            scrollable,
            children,
        } = self;

        let focus_handle = sync_overlay_focus(
            ElementId::Name(format!("{id}-focus").into()),
            open,
            window,
            cx,
        );

        if !open {
            return div().into_any_element();
        }

        let theme = cx.theme();

        let mut panel = div()
            .id(ElementId::Name(format!("{id}-panel").into()))
            .absolute()
            .bg(theme.color.base_background)
            .occlude()
            .track_focus(&focus_handle)
            .flex()
            .flex_col();

        panel = match placement {
            DrawerPlacement::Left => panel.left_0().top_0().bottom_0().w(size),
            DrawerPlacement::Right => panel.right_0().top_0().bottom_0().w(size),
            DrawerPlacement::Top => panel.left_0().right_0().top_0().h(size),
            DrawerPlacement::Bottom => panel.left_0().right_0().bottom_0().h(size),
        };

        if let Some(handler) = on_close.clone() {
            if close_on_escape {
                panel = panel.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if is_escape(event) {
                        handler(window, cx);
                    }
                });
            }
        }

        let mut content = div()
            .id(ElementId::Name(format!("{id}-content").into()))
            .size_full()
            .flex()
            .flex_col()
            .children(children);
        if scrollable {
            content = if placement.is_horizontal() {
                content.overflow_y_scroll()
            } else {
                content.overflow_scroll()
            };
        }
        panel = panel.child(content);

        let veil: Hsla = theme.color.sfx_veil.into();
        let mut backdrop = div()
            .id(ElementId::Name(format!("{id}-backdrop").into()))
            .size_full()
            .bg(veil);
        if dismissible {
            if let Some(handler) = on_close {
                backdrop = backdrop.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    handler(window, cx);
                });
            }
        }
        backdrop = backdrop.child(panel);

        window_layer(window, layer::DRAWER, backdrop).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placement_names_and_defaults() {
        assert_eq!(DrawerPlacement::default(), DrawerPlacement::Left);
        assert_eq!(DrawerPlacement::Left.name(), "left");
        assert_eq!(DrawerPlacement::Right.name(), "right");
        assert_eq!(DrawerPlacement::Top.name(), "top");
        assert_eq!(DrawerPlacement::Bottom.name(), "bottom");
        assert_eq!(DRAWER_DEFAULT_SIZE, px(400.0));
    }
}
