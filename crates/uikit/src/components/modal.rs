//! Gravity [`Modal`] — a centered overlay dialog over a veiled backdrop.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Modal/` (`Modal.tsx` + `Modal.scss`):
//!
//! * a `position: fixed` layer filling the window with `--g-color-sfx-veil` backdrop;
//! * a centered content surface with `--g-color-base-modal` background,
//!   `border-radius: 5px` (Gravity's `$modal-default-border-radius`). Gravity paints **no**
//!   box-shadow on the modal surface (the veil provides the depth), so the port has none;
//! * `--g-modal-width/height/min-*/max-*` sizing, with a 20px window margin
//!   (`$modal-default-margin`);
//! * controlled [`Modal::open`], dismissal via [`Modal::on_close`] (Escape and, optionally, a
//!   backdrop click) and focus management: the surface takes focus when the modal opens and the
//!   previously focused element gets it back when the modal closes.
//!
//! The layer is painted by a deferred window-level draw, so a modal rendered anywhere in the
//! element tree (even inside a scroll container) covers the whole window and is not clipped.
//!
//! # Public API
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Modal, Text};
//! # fn build() -> impl gpui::IntoElement {
//! Modal::new("confirm")
//!     .open(true)
//!     .on_close(|_window, _cx| { /* set open = false and re-render */ })
//!     .width(gpui::px(480.0))
//!     .max_height(gpui::px(560.0))
//!     .child(Text::new("Modal content"))
//! # }
//! ```
//!
//! # Deviations from the web component
//!
//! * Enter/leave transitions and `keepMounted` are omitted (GPUI overlays render instantly).
//! * `FloatingOverlay`'s body scroll lock, the focus guards and the visually-hidden dismiss
//!   button are omitted; instead the modal surface is focusable and owns Escape.
//! * Nested focus trapping across stacked modals is not implemented; each open modal restores
//!   the focus it saw when it opened.
//! * ARIA props and the `container`/`disablePortal` props have no GPUI equivalent.

use std::{fmt, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels,
    RenderOnce, Window, div, prelude::*, px,
};

use crate::components::overlay::{is_escape, layer, sync_overlay_focus, window_layer};
use crate::icons::IconName;
use crate::components::button::{Button, ButtonSize, ButtonView};
use crate::theme::ActiveTheme;

/// Gravity's default margin between the modal surface and the window edges
/// (`$modal-default-margin: 20px`).
pub const MODAL_MARGIN: Pixels = px(20.0);
/// Gravity's default modal border radius (`$modal-default-border-radius`).
pub const MODAL_BORDER_RADIUS: Pixels = px(5.0);

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A centered Gravity modal dialog.
#[derive(IntoElement)]
pub struct Modal {
    id: String,
    open: bool,
    on_close: Option<CloseHandler>,
    width: Option<Pixels>,
    min_width: Option<Pixels>,
    max_width: Option<Pixels>,
    height: Option<Pixels>,
    min_height: Option<Pixels>,
    max_height: Option<Pixels>,
    dismissible: bool,
    close_on_escape: bool,
    close_button: bool,
    children: Vec<AnyElement>,
}

impl fmt::Debug for Modal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Modal")
            .field("id", &self.id)
            .field("open", &self.open)
            .field("width", &self.width)
            .field("children", &self.children.len())
            .finish_non_exhaustive()
    }
}

impl Modal {
    /// A modal with the given `id` (used for the element and focus state ids).
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            open: false,
            on_close: None,
            width: None,
            min_width: None,
            max_width: None,
            height: None,
            min_height: None,
            max_height: None,
            dismissible: true,
            close_on_escape: true,
            close_button: false,
            children: Vec::new(),
        }
    }

    /// Controlled visibility (Gravity `open`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Called when the modal wants to close (Escape, backdrop click or the close button).
    /// The modal does not close itself — update [`Modal::open`] and re-render.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// The fixed content width (Gravity `--g-modal-width`).
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// The minimum content width (Gravity `--g-modal-min-width`).
    pub fn min_width(mut self, min_width: impl Into<Pixels>) -> Self {
        self.min_width = Some(min_width.into());
        self
    }

    /// The maximum content width (Gravity `--g-modal-max-width`).
    pub fn max_width(mut self, max_width: impl Into<Pixels>) -> Self {
        self.max_width = Some(max_width.into());
        self
    }

    /// The fixed content height (Gravity `--g-modal-height`).
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// The minimum content height (Gravity `--g-modal-min-height`).
    pub fn min_height(mut self, min_height: impl Into<Pixels>) -> Self {
        self.min_height = Some(min_height.into());
        self
    }

    /// The maximum content height (Gravity `--g-modal-max-height`).
    pub fn max_height(mut self, max_height: impl Into<Pixels>) -> Self {
        self.max_height = Some(max_height.into());
        self
    }

    /// Whether a click on the backdrop closes the modal (Gravity `disableOutsideClick`,
    /// inverted). Default `true`.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Whether Escape closes the modal (Gravity `disableEscapeKeyDown`, inverted).
    /// Default `true`.
    pub fn close_on_escape(mut self, close_on_escape: bool) -> Self {
        self.close_on_escape = close_on_escape;
        self
    }

    /// Show a flat close button in the top-right corner of the surface (extension; Gravity's
    /// bare `Modal` has none, its `Dialog` adds one).
    pub fn close_button(mut self, close_button: bool) -> Self {
        self.close_button = close_button;
        self
    }
}

impl ParentElement for Modal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Modal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            open,
            on_close,
            width,
            min_width,
            max_width,
            height,
            min_height,
            max_height,
            dismissible,
            close_on_escape,
            close_button,
            children,
        } = self;

        let focus_handle =
            sync_overlay_focus(ElementId::Name(format!("{id}-focus").into()), open, window, cx);

        if !open {
            return div().into_any_element();
        }

        let theme = cx.theme();
        let viewport = window.viewport_size();
        let max_window_width = viewport.width - MODAL_MARGIN * 2.0;
        let max_window_height = viewport.height - MODAL_MARGIN * 2.0;

        let mut surface = div()
            .id(ElementId::Name(format!("{id}-surface").into()))
            .occlude()
            .track_focus(&focus_handle)
            .relative()
            .flex()
            .flex_col()
            .overflow_hidden()
            .m(MODAL_MARGIN)
            .rounded(MODAL_BORDER_RADIUS)
            .bg(theme.color.base_modal)
            .max_w(max_window_width)
            .max_h(max_window_height)
            .when_some(width, |this, width| this.w(width))
            .when_some(min_width, |this, width| this.min_w(width))
            .when_some(max_width, |this, width| this.max_w(width))
            .when_some(height, |this, height| this.h(height))
            .when_some(min_height, |this, height| this.min_h(height))
            .when_some(max_height, |this, height| this.max_h(height))
            .children(children);

        if close_button {
            let on_close = on_close.clone();
            surface = surface.child(
                div()
                    .absolute()
                    .top(px(12.0))
                    .right(px(16.0))
                    .child(
                        Button::icon(format!("{id}-close"), IconName::Xmark)
                            .view(ButtonView::Flat)
                            .size(ButtonSize::L)
                            .on_click(move |_, window, cx| {
                                if let Some(handler) = on_close.as_ref() {
                                    handler(window, cx);
                                }
                            }),
                    ),
            );
        }

        if let Some(handler) = on_close.clone() {
            if close_on_escape {
                surface = surface.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if is_escape(event) {
                        handler(window, cx);
                    }
                });
            }
        }

        let mut backdrop = div()
            .id(ElementId::Name(format!("{id}-backdrop").into()))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.color.sfx_veil);
        if dismissible {
            if let Some(handler) = on_close {
                backdrop = backdrop.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    handler(window, cx);
                });
            }
        }

        window_layer(window, layer::MODAL, backdrop.child(surface)).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modal_defaults() {
        let modal = Modal::new("test");
        assert!(!modal.open);
        assert!(modal.dismissible);
        assert!(modal.close_on_escape);
        assert!(!modal.close_button);
    }
}
