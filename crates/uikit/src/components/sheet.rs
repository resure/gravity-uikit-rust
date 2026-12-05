//! Gravity [`Sheet`] — a mobile-style bottom sheet adapted to desktop.
//!
//! Ports the visual language of `@gravity-ui/uikit` v8.3.0 `Sheet/` (`Sheet.scss`,
//! `SheetContentArea`, `SheetVeil`): a bottom-anchored panel over a veiled backdrop, 20px top
//! corner radius, a 20px top bar with a 40×4 `line-generic` drag handle, a centered `body-2`
//! title and scrollable content with 10px side padding.
//!
//! The mobile component is swipe-driven and capped at 90% of the viewport height; on desktop it
//! is a dismissible bottom panel (Escape, backdrop click) that takes focus while open — the
//! GPUI equivalent of the same interaction without touch gestures.
//!
//! # Public API
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Sheet, Text};
//! # fn build() -> impl gpui::IntoElement {
//! Sheet::new("filters")
//!     .open(true)
//!     .title("Filters")
//!     .on_close(|_window, _cx| { /* set open = false and re-render */ })
//!     .child(Text::new("Sheet content"))
//! # }
//! ```
//!
//! # Deviations from the web component
//!
//! * Swipe-to-dismiss, the URL hash integration (`id`/`useSheetHash`) and the enter/leave
//!   transitions are not implemented; dismiss with Escape or a backdrop click.
//! * The top bar is purely decorative (no drag resizing/collapse); use [`Sheet::hide_top_bar`]
//!   to omit it.
//! * `alwaysFullHeight`, `allowHideOnContentScroll`, `maxContentHeightCoefficient`'s resize
//!   observers and ARIA props are simplified or omitted (see [`Sheet::max_height_coefficient`]).
//! * `container`/`disablePortal` have no GPUI equivalent (always a deferred window layer).
//! * The sheet is always the full window width, like the web `width: 100%`; [`Sheet::max_width`]
//!   is a desktop extension for apps that want a narrower panel (the Gravity web Sheet has no
//!   max-width prop).

use std::{fmt, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, Hsla, IntoElement, KeyDownEvent, MouseButton, ParentElement,
    Pixels, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use crate::components::overlay::{is_escape, layer, sync_overlay_focus, window_layer};
use crate::styling::h_flex;
use crate::theme::ActiveTheme;
use crate::typography::{Text, TextColor, TextVariant};

/// Default coefficient limiting the sheet height to 90% of the window height.
pub const SHEET_MAX_HEIGHT_COEFFICIENT: f32 = 0.9;
/// Height of the sheet's top bar.
pub const SHEET_TOP_BAR_HEIGHT: Pixels = px(20.0);
/// The Gravity sheet top corner radius.
pub const SHEET_TOP_RADIUS: Pixels = px(20.0);

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A bottom sheet panel.
#[derive(IntoElement)]
pub struct Sheet {
    id: String,
    open: bool,
    on_close: Option<CloseHandler>,
    title: Option<SharedString>,
    max_height_coefficient: f32,
    max_width: Option<Pixels>,
    hide_top_bar: bool,
    dismissible: bool,
    close_on_escape: bool,
    children: Vec<AnyElement>,
}

impl fmt::Debug for Sheet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sheet")
            .field("id", &self.id)
            .field("open", &self.open)
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

impl Sheet {
    /// A sheet with the given `id` (used for element and focus state ids).
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            open: false,
            on_close: None,
            title: None,
            max_height_coefficient: SHEET_MAX_HEIGHT_COEFFICIENT,
            max_width: None,
            hide_top_bar: false,
            dismissible: true,
            close_on_escape: true,
            children: Vec::new(),
        }
    }

    /// Controlled visibility (Gravity `open`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Called when the sheet wants to close (Escape or a backdrop click). The sheet does not
    /// close itself — update [`Sheet::open`] and re-render.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// The centered title shown under the top bar (Gravity `title`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Limits the sheet height to this fraction of the window height (Gravity
    /// `maxContentHeightCoefficient`, range `0.0..=1.0`, default `0.9`).
    pub fn max_height_coefficient(mut self, coefficient: f32) -> Self {
        self.max_height_coefficient = coefficient.clamp(0.0, 1.0);
        self
    }

    /// An optional maximum panel width; the panel stays centered when set (desktop adaptation).
    pub fn max_width(mut self, max_width: impl Into<Pixels>) -> Self {
        self.max_width = Some(max_width.into());
        self
    }

    /// Hide the top bar and its drag handle (Gravity `hideTopBar`).
    pub fn hide_top_bar(mut self, hide_top_bar: bool) -> Self {
        self.hide_top_bar = hide_top_bar;
        self
    }

    /// Whether a click on the veil closes the sheet (Gravity `disableOutsideClick`, inverted).
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Whether Escape closes the sheet (Gravity `disableEscapeKeyDown`, inverted).
    pub fn close_on_escape(mut self, close_on_escape: bool) -> Self {
        self.close_on_escape = close_on_escape;
        self
    }
}

impl ParentElement for Sheet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Sheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            open,
            on_close,
            title,
            max_height_coefficient,
            max_width,
            hide_top_bar,
            dismissible,
            close_on_escape,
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
        let viewport = window.viewport_size();
        let max_height = viewport.height * max_height_coefficient;

        let mut panel = div()
            .id(ElementId::Name(format!("{id}-panel").into()))
            .absolute()
            .bottom_0()
            .left_0()
            .right_0()
            .mx_auto()
            .w_full()
            .max_h(max_height)
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded_t(SHEET_TOP_RADIUS)
            .bg(theme.color.base_float)
            .occlude()
            .track_focus(&focus_handle);
        if let Some(max_width) = max_width {
            panel = panel.max_w(max_width);
        }

        if let Some(handler) = on_close.clone() {
            if close_on_escape {
                panel = panel.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if is_escape(event) {
                        handler(window, cx);
                    }
                });
            }
        }

        if !hide_top_bar {
            panel = panel.child(
                div()
                    .relative()
                    .h(SHEET_TOP_BAR_HEIGHT)
                    .w_full()
                    .flex_shrink_0()
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .w(px(40.0))
                                    .h(px(4.0))
                                    .rounded(px(4.0))
                                    .bg(theme.color.line_generic),
                            ),
                    ),
            );
        }

        let mut content = div()
            .id(ElementId::Name(format!("{id}-content").into()))
            .w_full()
            .flex()
            .flex_col()
            .flex_shrink()
            .overflow_y_scroll()
            .px(px(10.0));

        if let Some(title) = title {
            content = content.child(
                div()
                    .w_full()
                    .pb(px(8.0))
                    .text_align(gpui::TextAlign::Center)
                    .child(
                        // Gravity title line-height is 28px (`.g-sheet-content-area__content-title`).
                        h_flex().h(px(28.0)).w_full().justify_center().child(
                            Text::new(title)
                                .variant(TextVariant::Body2)
                                .color(TextColor::Primary),
                        ),
                    ),
            );
        }
        content = content.children(children);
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

        window_layer(window, layer::SHEET, backdrop).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_tokens_match_scss() {
        assert_eq!(SHEET_TOP_BAR_HEIGHT, px(20.0));
        assert_eq!(SHEET_TOP_RADIUS, px(20.0));
        let sheet = Sheet::new("test");
        assert_eq!(sheet.max_height_coefficient, 0.9);
        assert!(!sheet.hide_top_bar);
    }
}
