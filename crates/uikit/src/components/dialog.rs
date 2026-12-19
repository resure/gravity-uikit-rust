//! Gravity [`Dialog`] — a modal dialog composed of header, body and footer controls.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Dialog/` (`Dialog.tsx` + `Dialog.scss` and its
//! `DialogHeader`, `DialogBody`, `DialogFooter`, `DialogDivider`, `ButtonClose` parts). A dialog
//! is a [`crate::Modal`] whose content follows Gravity's dialog layout:
//!
//! * 32px side padding on desktop, 20px on mobile;
//! * header: `subheader-3` caption on desktop, `header-1` on mobile;
//! * body: 4px block padding and 24px minimum content height;
//! * footer: right-aligned `l`-size buttons — `Apply` uses the `Action` view (or the configured
//!   `apply_view`) and `Cancel` is `flat` whenever an apply button is present, otherwise
//!   `normal`, mirroring `DialogFooter.tsx`;
//! * an optional flat close button at the inline end.
//!
//! # Public API
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Dialog, DialogMaxWidth, Text};
//! # fn build() -> impl gpui::IntoElement {
//! Dialog::new("confirm")
//!     .open(true)
//!     .on_close(|_window, _cx| { /* set open = false and re-render */ })
//!     .caption("Delete the file?")
//!     .body(Text::new("This action cannot be undone."))
//!     .cancel_button("Cancel", |_window, _cx| {})
//!     .apply_button("Delete", |_window, _cx| {})
//!     .max_width(DialogMaxWidth::S)
//! # }
//! ```
//!
//! # Deviations from the web component
//!
//! * [`Dialog::initial_focus`] can target either footer button. The surface is the default.
//! * Desktop dialogs scroll the body by default. Use [`Dialog::body_scrollable`] to scroll
//!   the whole dialog like Gravity's default `contentOverflow="visible"`.
//! * Select mobile layout with [`Dialog::mobile`].

use std::{fmt, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, FocusHandle, IntoElement, ParentElement, Pixels, RenderOnce,
    ScrollHandle, SharedString, TextAlign, Window, div, prelude::*, px,
};

use crate::components::button::{Button, ButtonSize, ButtonView, ButtonWidth};
use crate::components::modal::{Modal, ModalCloseReason};
use crate::components::overlay::{OverlayFocusReturn, OverlayTransition, TransitionHandler};
use crate::components::popup::{Popup, PopupPlacement};
use crate::components::scroll_container::{ScrollAxes, ScrollContainerState};
use crate::components::scrollbar::focused_two_axis_scroll_on_key;
use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyboard_focus_visible, keyed_focus_handle, pointer_focus};
use crate::theme::{ActiveTheme, direction, is_mobile};
use crate::typography::{Text, TextColor, TextVariant, TextWhiteSpace};

/// Gravity's `maxWidth` presets for dialogs (`480px`, `720px`, `900px`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DialogMaxWidth {
    /// 480px.
    S,
    /// 720px.
    M,
    /// 900px.
    L,
}

impl DialogMaxWidth {
    /// The maximum dialog width in pixels (`Dialog.scss` `--g-modal-max-width`).
    pub fn width(self) -> Pixels {
        match self {
            Self::S => px(480.0),
            Self::M => px(720.0),
            Self::L => px(900.0),
        }
    }
}

/// The footer targets accepted by Gravity Dialog's `initialFocus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogInitialFocus {
    Cancel,
    Apply,
}

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
type CloseHandler = Rc<dyn Fn(ModalCloseReason, &mut Window, &mut App) + 'static>;
type FooterButtons = Box<dyn FnOnce(Option<AnyElement>, Option<AnyElement>) -> AnyElement>;

struct DialogButton {
    label: SharedString,
    on_click: ClickHandler,
}

enum HeaderContent {
    Caption(SharedString),
    Custom(AnyElement),
}

/// A Gravity dialog: a [`crate::Modal`] with the standard header/body/footer layout.
#[derive(IntoElement)]
pub struct Dialog {
    id: String,
    open: bool,
    on_close: Option<CloseHandler>,
    accessibility_label: Option<SharedString>,
    header: Option<HeaderContent>,
    header_before: Option<AnyElement>,
    header_after: Option<AnyElement>,
    body: Vec<AnyElement>,
    body_scrollable: bool,
    body_scroll_handle: Option<ScrollHandle>,
    body_borders: bool,
    footer: Option<AnyElement>,
    render_buttons: Option<FooterButtons>,
    cancel: Option<DialogButton>,
    apply: Option<DialogButton>,
    apply_view: ButtonView,
    loading: bool,
    apply_error: Option<SharedString>,
    max_width: Option<DialogMaxWidth>,
    width: Option<Pixels>,
    full_width: bool,
    mobile: Option<bool>,
    close_button: bool,
    dismissible: bool,
    close_on_escape: bool,
    keep_mounted: bool,
    disable_transition: bool,
    on_transition: Option<TransitionHandler>,
    initial_focus: Option<DialogInitialFocus>,
    return_focus: OverlayFocusReturn,
}

impl fmt::Debug for Dialog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Dialog")
            .field("id", &self.id)
            .field("open", &self.open)
            .field("max_width", &self.max_width)
            .finish_non_exhaustive()
    }
}

impl Dialog {
    /// A dialog with the given `id` (used for the element and focus state ids).
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            open: false,
            on_close: None,
            accessibility_label: None,
            header: None,
            header_before: None,
            header_after: None,
            body: Vec::new(),
            body_scrollable: true,
            body_scroll_handle: None,
            body_borders: false,
            footer: None,
            render_buttons: None,
            cancel: None,
            apply: None,
            apply_view: ButtonView::Action,
            loading: false,
            apply_error: None,
            max_width: None,
            width: None,
            full_width: false,
            mobile: None,
            close_button: true,
            dismissible: true,
            close_on_escape: true,
            keep_mounted: false,
            disable_transition: false,
            on_transition: None,
            initial_focus: None,
            return_focus: OverlayFocusReturn::Previous,
        }
    }

    /// Controlled visibility (Gravity `open`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Called when the dialog wants to close (Escape, backdrop click or the close button).
    /// The dialog does not close itself — update [`Dialog::open`] and re-render.
    pub fn on_close(self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close_with_reason(move |_, window, cx| handler(window, cx))
    }

    /// Receive the reason for a dismissal from the close button, Escape or the backdrop.
    pub fn on_close_with_reason(
        mut self,
        handler: impl Fn(ModalCloseReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// A plain-text header caption (Gravity `Dialog.Header`).
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.header = Some(HeaderContent::Caption(caption.into()));
        self
    }

    /// A custom header element (Gravity `Dialog.Header` with arbitrary children).
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(HeaderContent::Custom(header.into_any_element()));
        self
    }

    /// An element before the caption (Gravity `Dialog.Header.insertBefore`).
    pub fn header_before(mut self, element: impl IntoElement) -> Self {
        self.header_before = Some(element.into_any_element());
        self
    }

    /// An element after the caption (Gravity `Dialog.Header.insertAfter`).
    pub fn header_after(mut self, element: impl IntoElement) -> Self {
        self.header_after = Some(element.into_any_element());
        self
    }

    /// Adds a body element (Gravity `Dialog.Body`).
    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body.push(body.into_any_element());
        self
    }

    /// Scrolls an overflowing body while keeping the header and footer visible. Defaults to true.
    /// Setting false lets the entire dialog scroll, matching Gravity's desktop default.
    pub fn body_scrollable(mut self, scrollable: bool) -> Self {
        self.body_scrollable = scrollable;
        self
    }

    pub fn with_body_scroll_handle(mut self, handle: ScrollHandle) -> Self {
        self.body_scroll_handle = Some(handle);
        self
    }

    /// Draws a line along each block edge of the body (Gravity `Dialog.Body.hasBorders`).
    pub fn body_borders(mut self, borders: bool) -> Self {
        self.body_borders = borders;
        self
    }

    /// A horizontal divider between the dialog parts (Gravity `Dialog.Divider`).
    pub fn divider(mut self) -> Self {
        self.body.push(DialogDivider.into_any_element());
        self
    }

    /// Footer content rendered before the standard buttons in reading order.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Lay out or supplement the prepared apply and cancel buttons (Gravity `renderButtons`).
    pub fn render_buttons<E: IntoElement>(
        mut self,
        render: impl FnOnce(Option<AnyElement>, Option<AnyElement>) -> E + 'static,
    ) -> Self {
        self.render_buttons = Some(Box::new(move |apply, cancel| {
            render(apply, cancel).into_any_element()
        }));
        self
    }

    /// The cancel button (Gravity `textButtonCancel` / `onClickButtonCancel`).
    pub fn cancel_button(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.cancel = Some(DialogButton {
            label: label.into(),
            on_click: Rc::new(on_click),
        });
        self
    }

    /// The apply button (Gravity `textButtonApply` / `onClickButtonApply`).
    pub fn apply_button(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.apply = Some(DialogButton {
            label: label.into(),
            on_click: Rc::new(on_click),
        });
        self
    }

    /// The view of the apply button (Gravity's `Dialog.Footer` always uses `action` for the
    /// default/success/danger presets).
    pub fn apply_view(mut self, view: ButtonView) -> Self {
        self.apply_view = view;
        self
    }

    /// Shows the apply spinner and disables the footer actions (Gravity `loading`).
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Shows a validation error above the apply button (Gravity `errorText` and `showError`).
    pub fn apply_error(mut self, error: impl Into<SharedString>) -> Self {
        self.apply_error = Some(error.into());
        self
    }

    /// The maximum width preset (Gravity `maxWidth: 's' | 'm' | 'l'`).
    pub fn max_width(mut self, max_width: DialogMaxWidth) -> Self {
        self.max_width = Some(max_width);
        self
    }

    /// A fixed dialog width (Gravity `Dialog.scss` `--g-dialog-width`).
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Whether the dialog takes the full window width (Gravity `fullWidth`).
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Override the inherited mobile layout.
    pub fn mobile(mut self, mobile: bool) -> Self {
        self.mobile = Some(mobile);
        self
    }

    /// Show the close button at the inline end (Gravity `hasCloseButton`, default `true`).
    pub fn close_button(mut self, close_button: bool) -> Self {
        self.close_button = close_button;
        self
    }

    /// Whether a backdrop click closes the dialog (Gravity `disableOutsideClick`, inverted).
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Whether Escape closes the dialog (Gravity `disableEscapeKeyDown`, inverted).
    pub fn close_on_escape(mut self, close_on_escape: bool) -> Self {
        self.close_on_escape = close_on_escape;
        self
    }

    pub fn keep_mounted(mut self, keep_mounted: bool) -> Self {
        self.keep_mounted = keep_mounted;
        self
    }

    /// Skip the modal fade (Gravity `disableTransition`).
    pub fn disable_transition(mut self, disable_transition: bool) -> Self {
        self.disable_transition = disable_transition;
        self
    }

    /// Receives opening, opened, closing, and closed notifications.
    pub fn on_transition(
        mut self,
        handler: impl Fn(OverlayTransition, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_transition = Some(Rc::new(handler));
        self
    }

    /// Override the opening focus with a footer button (Gravity `initialFocus`).
    pub fn initial_focus(mut self, target: DialogInitialFocus) -> Self {
        self.initial_focus = Some(target);
        self
    }

    /// Override the focus target on close (Gravity `returnFocus`).
    pub fn return_focus(mut self, handle: FocusHandle) -> Self {
        self.return_focus = OverlayFocusReturn::Target(handle);
        self
    }

    /// Set to `false` to skip focus restoration on close (Gravity `returnFocus={false}`).
    pub fn restore_focus(mut self, enabled: bool) -> Self {
        self.return_focus = OverlayFocusReturn::restore_previous(enabled);
        self
    }
}

/// Gravity `Dialog.Divider`: a 1px `line-generic` rule spanning the dialog.
#[derive(Clone, Copy, Debug, Default, IntoElement)]
pub struct DialogDivider;

impl RenderOnce for DialogDivider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .h(px(1.0))
            .w_full()
            .bg(theme.color.line_generic)
            .flex_shrink_0()
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            open,
            on_close,
            accessibility_label,
            header,
            header_before,
            header_after,
            body,
            body_scrollable,
            body_scroll_handle,
            body_borders,
            footer,
            render_buttons,
            cancel,
            apply,
            apply_view,
            loading,
            apply_error,
            max_width,
            width,
            full_width,
            mobile,
            close_button,
            dismissible,
            close_on_escape,
            keep_mounted,
            disable_transition,
            on_transition,
            initial_focus,
            return_focus,
        } = self;

        let mobile = mobile.unwrap_or_else(|| is_mobile(cx));
        let mut footer_focus = |action: &str| {
            keyed_focus_handle(
                ElementId::Name(format!("{id}-{action}-focus").into()),
                window,
                cx,
            )
            .0
        };
        let cancel_focus = cancel.as_ref().map(|_| footer_focus("cancel"));
        let apply_focus = apply.as_ref().map(|_| footer_focus("apply"));
        let move_focus_to_surface = open
            && loading
            && [cancel_focus.as_ref(), apply_focus.as_ref()]
                .into_iter()
                .flatten()
                .any(|handle| handle.is_focused(window));
        let initial_focus = initial_focus
            .filter(|_| !loading)
            .and_then(|target| match target {
                DialogInitialFocus::Cancel => cancel_focus.clone(),
                DialogInitialFocus::Apply => apply_focus.clone(),
            });
        let scrollable = body_scrollable || mobile;
        let body_scroll = (scrollable && !body.is_empty()).then(|| {
            let (scroll, bar) = ScrollContainerState::keyed(
                ElementId::Name(format!("{id}-body-scroll-handle").into()),
                window,
                cx,
            );
            (body_scroll_handle.unwrap_or(scroll), bar)
        });
        let body_focus = body_scroll.as_ref().map(|(scroll, _)| {
            let overflow = scroll.max_offset();
            keyed_focus_handle(
                ElementId::Name(format!("{id}-body-focus").into()),
                window,
                cx,
            )
            .0
            .tab_stop(overflow.x > Pixels::ZERO || overflow.y > Pixels::ZERO)
        });
        let theme = cx.theme();
        let rtl = direction(cx).is_rtl();
        let side_padding = px(if mobile { 20.0 } else { 32.0 });
        let viewport = window.viewport_size();
        let inset = theme.modal.margin * 2.0;
        let available_height = (viewport.height - inset).max(Pixels::ZERO);
        let full_width_value = (viewport.width - inset).max(Pixels::ZERO);
        let button_size = if mobile {
            ButtonSize::Xl
        } else {
            ButtonSize::L
        };
        let button_width = if mobile {
            ButtonWidth::Max
        } else {
            ButtonWidth::Auto
        };
        let accessibility_label = accessibility_label.or_else(|| match &header {
            Some(HeaderContent::Caption(text)) => Some(text.clone()),
            _ => None,
        });
        let has_header = header.is_some() || header_before.is_some() || header_after.is_some();
        let has_footer =
            footer.is_some() || render_buttons.is_some() || cancel.is_some() || apply.is_some();

        let mut content = div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .when(mobile, |content| content.h(viewport.height))
            .when(scrollable && !mobile, |content| {
                let max_height = [theme.modal.height, theme.modal.max_height]
                    .into_iter()
                    .flatten()
                    .fold(available_height, |limit, height| {
                        limit.min(height.resolve(viewport, available_height))
                    });
                content.max_h(max_height)
            })
            .when(!has_header, |content| content.pt(px(20.0)))
            .when(!has_footer, |content| content.pb(px(24.0)));

        if close_button {
            let on_close = on_close.clone();
            let inset = px(if mobile { 12.0 } else { 16.0 });
            content = content.child(
                div()
                    .absolute()
                    .top(px(12.0))
                    .when(rtl, |close| close.left(inset))
                    .when(!rtl, |close| close.right(inset))
                    .child(
                        Button::new(format!("{id}-close"))
                            .accessibility_label("Close dialog")
                            .view(ButtonView::Flat)
                            .size(button_size)
                            .start_icon(Icon::new(IconName::Xmark).size(px(20.0)))
                            .on_click(move |_, window, cx| {
                                if let Some(handler) = on_close.as_ref() {
                                    handler(ModalCloseReason::CloseButton, window, cx);
                                }
                            }),
                    ),
            );
        }

        if has_header {
            let end_padding = side_padding
                + if close_button {
                    px(if mobile { 42.0 } else { 26.0 })
                } else {
                    Pixels::ZERO
                };
            let caption_variant = if mobile {
                TextVariant::Header1
            } else {
                TextVariant::Subheader3
            };
            let element = header.map(|header| match header {
                HeaderContent::Caption(text) => Text::new(text)
                    .variant(caption_variant)
                    .white_space(TextWhiteSpace::Normal)
                    .into_any_element(),
                HeaderContent::Custom(element) => element,
            });
            content = content.child(
                h_flex()
                    .items_center()
                    .flex_shrink_0()
                    .min_h(px(if mobile { 60.0 } else { 56.0 }))
                    .pt(px(if mobile { 16.0 } else { 12.0 }))
                    .pb(px(8.0))
                    .when(rtl, |header| {
                        header
                            .flex_row_reverse()
                            .pl(end_padding)
                            .pr(side_padding)
                            .text_align(TextAlign::Right)
                    })
                    .when(!rtl, |header| header.pl(side_padding).pr(end_padding))
                    .text_color(theme.color.text_primary)
                    .when_some(header_before, |row, element| {
                        row.child(div().flex_shrink_0().child(element))
                    })
                    .when_some(element, |row, element| {
                        row.child(
                            div()
                                .debug_selector(|| "dialog-caption".into())
                                .min_w_0()
                                .child(element),
                        )
                    })
                    .when_some(header_after, |row, element| {
                        row.child(div().flex_shrink_0().child(element))
                    }),
            );
        }

        if !body.is_empty() {
            let height = px(if body_borders { 34.0 } else { 32.0 });
            let region = div()
                .id(ElementId::Name(format!("{id}-body").into()))
                .px(side_padding)
                .py(px(4.0))
                .when(rtl, |body| body.text_align(TextAlign::Right));
            content = if let Some(((scroll, bar), focus)) = body_scroll.zip(body_focus) {
                let key_scroll = scroll.clone();
                let focus_visible = keyboard_focus_visible(&focus, window, cx);
                let viewport = region
                    .block()
                    .children(body)
                    .track_focus(&focus)
                    .capture_any_mouse_down(|_, window, cx| pointer_focus(window, cx));
                content
                    .on_key_down(move |event, window, cx| {
                        focused_two_axis_scroll_on_key(&key_scroll, &focus, event, window, cx)
                    })
                    .child(
                        bar.wrap(
                            viewport.flex_auto().min_h_0().min_w_0(),
                            &scroll,
                            ScrollAxes::Both,
                            cx,
                        )
                        .flex_auto()
                        .min_h(height)
                        .when(body_borders, |body| {
                            body.border_t_1()
                                .border_b_1()
                                .border_color(theme.color.line_generic)
                        })
                        .when(focus_visible, |region| {
                            region.child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .border_1()
                                    .border_color(theme.color.line_focus),
                            )
                        }),
                    )
            } else {
                content.child(
                    region
                        .flex()
                        .flex_col()
                        .flex_auto()
                        .min_h(height)
                        .when(body_borders, |body| {
                            body.border_t_1()
                                .border_b_1()
                                .border_color(theme.color.line_generic)
                        })
                        .children(
                            body.into_iter()
                                .map(|element| div().flex_shrink_0().child(element)),
                        ),
                )
            };
        }

        if has_footer {
            let has_apply = apply.is_some();
            let mut buttons = h_flex()
                .debug_selector(|| "dialog-actions".into())
                .when(!mobile, |buttons| {
                    buttons.min_w_0().max_w_full().flex_wrap().justify_end()
                })
                .gap(px(8.0))
                .flex_shrink_0()
                .when(rtl && !mobile, |buttons| buttons.flex_row_reverse())
                .when(mobile, |buttons| buttons.flex_col_reverse().w_full());
            let cancel = cancel.zip(cancel_focus).map(|(cancel, handle)| {
                Button::new(format!("{id}-cancel"))
                    .label(cancel.label)
                    .view(if has_apply {
                        ButtonView::Flat
                    } else {
                        ButtonView::Normal
                    })
                    .size(button_size)
                    .width(button_width)
                    .with_focus_handle(handle)
                    .disabled(loading)
                    .on_click(move |_, window, cx| (cancel.on_click)(window, cx))
                    .into_any_element()
            });
            let apply = apply.zip(apply_focus).map(|(apply, handle)| {
                let button = Button::new(format!("{id}-apply"))
                    .label(apply.label)
                    .view(apply_view)
                    .size(button_size)
                    .width(button_width)
                    .with_focus_handle(handle)
                    .loading(loading)
                    .on_click(move |_, window, cx| (apply.on_click)(window, cx));
                if let Some(error) = apply_error.filter(|error| !error.is_empty()) {
                    Popup::new(format!("{id}-apply-error"))
                        .trigger(button)
                        .placement(PopupPlacement::Top)
                        .arrow(true)
                        .open(open)
                        .focus_on_open(false)
                        .dismiss_on_click_outside(false)
                        .dismiss_on_escape(false)
                        .child(
                            div()
                                .p(px(10.0))
                                .child(Text::new(error).color(TextColor::Danger)),
                        )
                        .into_any_element()
                } else {
                    button.into_any_element()
                }
            });
            buttons = if let Some(render) = render_buttons {
                buttons.child(
                    div()
                        .min_w_0()
                        .max_w_full()
                        .when(mobile, |wrapper| wrapper.w_full())
                        .child(render(apply, cancel)),
                )
            } else {
                buttons.children(cancel).children(apply)
            };

            content = content.child(
                h_flex()
                    .flex_shrink_0()
                    .px(side_padding)
                    .when(rtl && !mobile, |footer| footer.flex_row_reverse())
                    .when(mobile, |footer| footer.flex_col().py(px(12.0)))
                    .when(!mobile, |footer| {
                        footer
                            .flex_wrap()
                            .items_center()
                            .justify_end()
                            .gap(px(8.0))
                            .pt(px(24.0))
                            .pb(px(28.0))
                    })
                    .when_some(footer, |row, footer| {
                        row.child(
                            div()
                                .when(!mobile, |section| section.flex_1())
                                .when(rtl, |section| section.text_align(TextAlign::Right))
                                .child(footer),
                        )
                    })
                    .child(buttons),
            );
        }

        let mut modal = Modal::new(id)
            .open(open)
            .mobile(mobile)
            .focus_surface(move_focus_to_surface)
            .scrollable(scrollable && !mobile)
            .dismissible(dismissible)
            .close_on_escape(close_on_escape)
            .keep_mounted(keep_mounted)
            .disable_transition(disable_transition)
            .child(content);
        if let Some(label) = accessibility_label {
            modal = modal.accessibility_label(label);
        }
        if let Some(handler) = on_transition {
            modal = modal.on_transition(move |event, window, cx| handler(event, window, cx));
        }
        if let Some(handle) = initial_focus {
            modal = modal.initial_focus(handle);
        }
        modal = modal.focus_return(return_focus);
        if let Some(on_close) = on_close {
            modal =
                modal.on_close_with_reason(move |reason, window, cx| on_close(reason, window, cx));
        }
        if !mobile {
            if let Some(max_width) = max_width {
                modal = modal.max_width(max_width.width());
            }
            if let Some(width) = width {
                modal = modal.width(width);
            } else if full_width {
                modal = modal.width(full_width_value);
            }
        }
        modal
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn desktop_dialog_actions_wrap_at_narrow_widths(cx: &mut gpui::TestAppContext) {
        struct Page;
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Dialog::new("responsive")
                    .open(true)
                    .mobile(false)
                    .disable_transition(true)
                    .full_width(true)
                    .caption("Save changes before closing?")
                    .cancel_button("Discard changes", |_, _| {})
                    .apply_button("Save all changes", |_, _| {})
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Page);
        for width in [640., 310., 640.] {
            cx.simulate_resize(gpui::size(px(width), px(480.)));
            cx.run_until_parked();
            let actions = cx.debug_bounds("dialog-actions").unwrap();
            let caption = cx.debug_bounds("dialog-caption").unwrap();
            assert!(caption.right() <= px(width - 78.), "{caption:?}");
            assert!(caption.bottom() < actions.top());
            assert_eq!(caption.size.height > px(28.), width < 400., "{caption:?}");
            assert!(
                actions.left() >= px(52.) && actions.right() <= px(width - 52.),
                "{actions:?}"
            );
            assert_eq!(
                actions.size.height,
                px(if width < 400. { 80. } else { 36. })
            );
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn dialog_name_defaults_to_caption_and_accepts_an_override(cx: &mut gpui::TestAppContext) {
        struct Example(bool);
        impl gpui::Render for Example {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let dialog = Dialog::new("example")
                    .open(true)
                    .disable_transition(true)
                    .caption("Settings")
                    .body(div().h(px(80.)));
                if self.0 {
                    dialog.accessibility_label("Account settings")
                } else {
                    dialog
                }
            }
        }
        cx.update(crate::init);
        for (explicit, expected) in [(false, "Settings"), (true, "Account settings")] {
            let (_, cx) = cx.add_window_view(|_, _| Example(explicit));
            cx.simulate_accessibility_activation();
            cx.run_until_parked();
            let tree = cx
                .update(|window, _| window.debug_a11y_tree_json())
                .unwrap();
            let (_, dialog) = tree.split_once(r#""role": "Dialog""#).expect("dialog role");
            let dialog = dialog.split_once('}').unwrap().0;
            assert!(
                dialog.contains(&format!(r#""label": "{expected}""#)),
                "{tree}"
            );
            assert!(tree.contains(r#""label": "Close dialog""#), "{tree}");
        }
    }

    #[gpui::test]
    fn dialog_body_tracks_both_axes_on_the_supplied_handle(cx: &mut gpui::TestAppContext) {
        struct Example(ScrollHandle);
        impl gpui::Render for Example {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Dialog::new("example")
                    .open(true)
                    .disable_transition(true)
                    .width(px(360.))
                    .with_body_scroll_handle(self.0.clone())
                    .body(div().w(px(720.)).h(px(900.)))
            }
        }
        cx.update(crate::init);
        let scroll = ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| Example(scroll.clone()));
        cx.simulate_resize(gpui::size(px(640.), px(480.)));
        cx.run_until_parked();
        let bounds = scroll.bounds();
        assert_eq!(bounds.size.width, px(360.));
        let delta = gpui::point(px(-35.), px(-50.));
        cx.simulate_event(gpui::ScrollEvent {
            position: bounds.center(),
            delta: gpui::ScrollDelta::Pixels(delta),
            touch_phase: gpui::TouchPhase::Started,
            ..Default::default()
        });
        cx.run_until_parked();
        assert_eq!(scroll.offset(), delta);
        assert_eq!(scroll.bounds(), bounds);
    }

    #[test]
    fn max_width_presets_match_dialog_scss() {
        assert_eq!(DialogMaxWidth::S.width(), px(480.0));
        assert_eq!(DialogMaxWidth::M.width(), px(720.0));
        assert_eq!(DialogMaxWidth::L.width(), px(900.0));
    }
}
