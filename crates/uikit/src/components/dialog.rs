//! Gravity [`Dialog`] — a modal dialog composed of header, body and footer controls.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Dialog/` (`Dialog.tsx` + `Dialog.scss` and its
//! `DialogHeader`, `DialogBody`, `DialogFooter`, `DialogDivider`, `ButtonClose` parts). A dialog
//! is a [`crate::Modal`] whose content follows Gravity's dialog layout:
//!
//! * 32px side padding, 20px top / 24px bottom padding (dropped on the sides that have a
//!   header / footer, because those parts bring their own padding);
//! * header: `subheader-3` caption, 12px/8px block padding, 36px minimum height;
//! * body: 4px block padding, 24px minimum height;
//! * footer: right-aligned `l`-size buttons — `Apply` uses the `Action` view (or the configured
//!   `apply_view`) and `Cancel` is `flat` whenever an apply button is present, otherwise
//!   `normal`, mirroring `DialogFooter.tsx`;
//! * an optional flat close button in the top-right corner.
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
//! * `Dialog.Footer`'s `errorText` tooltip, `loading` state and `renderButtons` slot have no
//!   direct equivalent here; compose [`Dialog::footer`] for custom controls.
//! * `initialFocus: 'cancel' | 'apply'` is not implemented; the dialog surface takes focus, so
//!   Escape works and Tab reaches the buttons.
//! * Mobile layout, transition callbacks and `Dialog.Divider` are omitted;
//!   [`Dialog::divider`] is available for the common case.

use std::{fmt, rc::Rc};

use gpui::{
    AnyElement, App, IntoElement, ParentElement, Pixels, RenderOnce, SharedString, Window, div,
    prelude::*, px,
};

use crate::components::button::{Button, ButtonSize, ButtonView};
use crate::components::modal::Modal;
use crate::icons::{Icon, IconName};
use crate::styling::h_flex;
use crate::theme::ActiveTheme;
use crate::typography::{Text, TextVariant};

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

type ClickHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

struct DialogButton {
    label: SharedString,
    on_click: ClickHandler,
}

/// A Gravity dialog: a [`crate::Modal`] with the standard header/body/footer layout.
#[derive(IntoElement)]
pub struct Dialog {
    id: String,
    open: bool,
    on_close: Option<Rc<dyn Fn(&mut Window, &mut App) + 'static>>,
    header: Option<AnyElement>,
    body: Vec<AnyElement>,
    footer: Option<AnyElement>,
    cancel: Option<DialogButton>,
    apply: Option<DialogButton>,
    apply_view: ButtonView,
    max_width: Option<DialogMaxWidth>,
    width: Option<Pixels>,
    full_width: bool,
    close_button: bool,
    dismissible: bool,
    close_on_escape: bool,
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
            header: None,
            body: Vec::new(),
            footer: None,
            cancel: None,
            apply: None,
            apply_view: ButtonView::Action,
            max_width: None,
            width: None,
            full_width: false,
            close_button: true,
            dismissible: true,
            close_on_escape: true,
        }
    }

    /// Controlled visibility (Gravity `open`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Called when the dialog wants to close (Escape, backdrop click or the close button).
    /// The dialog does not close itself — update [`Dialog::open`] and re-render.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// A plain-text header caption (Gravity `Dialog.Header` with `variant="subheader-3"`).
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.header = Some(
            Text::new(caption.into())
                .variant(TextVariant::Subheader3)
                .into_any_element(),
        );
        self
    }

    /// A custom header element (Gravity `Dialog.Header` with arbitrary children).
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Adds a body element (Gravity `Dialog.Body`).
    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body.push(body.into_any_element());
        self
    }

    /// A horizontal divider between the dialog parts (Gravity `Dialog.Divider`).
    pub fn divider(mut self) -> Self {
        self.body.push(DialogDivider.into_any_element());
        self
    }

    /// A custom footer, rendered on the left of the standard buttons.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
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

    /// Show the close button in the top-right corner (Gravity `hasCloseButton`, default `true`).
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
            header,
            body,
            footer,
            cancel,
            apply,
            apply_view,
            max_width,
            width,
            full_width,
            close_button,
            dismissible,
            close_on_escape,
        } = self;

        let theme = cx.theme();
        let close_button_space = if close_button { px(26.0) } else { px(0.0) };
        let side_padding = px(32.0);
        let viewport = window.viewport_size();
        let full_width_value = viewport.width - px(40.0);

        let has_header = header.is_some();
        let has_footer = footer.is_some() || cancel.is_some() || apply.is_some();

        let mut content = div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .pt(if has_header { px(0.0) } else { px(20.0) })
            .pb(if has_footer { px(0.0) } else { px(24.0) });

        if close_button {
            let on_close = on_close.clone();
            content = content.child(
                h_flex().absolute().top(px(12.0)).right(px(16.0)).child(
                    Button::new(format!("{id}-close"))
                        .view(ButtonView::Flat)
                        .size(ButtonSize::L)
                        .start_icon(Icon::new(IconName::Xmark).size(px(20.0)))
                        .on_click(move |_, window, cx| {
                            if let Some(handler) = on_close.as_ref() {
                                handler(window, cx);
                            }
                        }),
                ),
            );
        }

        if let Some(header) = header {
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .min_h(px(36.0))
                    .pt(px(12.0))
                    .pb(px(8.0))
                    .pl(side_padding)
                    .pr(side_padding + close_button_space)
                    .text_color(theme.color.text_primary)
                    .child(header),
            );
        }

        if !body.is_empty() {
            content = content.child(
                div()
                    .id(gpui::ElementId::Name(format!("{id}-body").into()))
                    .flex()
                    .flex_col()
                    .flex_1()
                    .overflow_y_scroll()
                    .min_h(px(24.0))
                    .px(side_padding)
                    .py(px(4.0))
                    .children(body),
            );
        }

        if has_footer {
            let mut buttons = h_flex().gap(px(8.0));
            if let Some(cancel) = cancel {
                // Gravity `DialogFooter`: the cancel button is `flat` when an apply button is
                // present (so only the primary action is filled) and `normal` otherwise.
                let view = if apply.is_some() {
                    ButtonView::Flat
                } else {
                    ButtonView::Normal
                };
                buttons = buttons.child(
                    Button::new(format!("{id}-cancel"))
                        .label(cancel.label)
                        .view(view)
                        .size(ButtonSize::L)
                        .on_click(move |_, window, cx| (cancel.on_click)(window, cx)),
                );
            }
            if let Some(apply) = apply {
                buttons = buttons.child(
                    Button::new(format!("{id}-apply"))
                        .label(apply.label)
                        .view(apply_view)
                        .size(ButtonSize::L)
                        .on_click(move |_, window, cx| (apply.on_click)(window, cx)),
                );
            }

            let mut footer_row = h_flex()
                .items_center()
                .pt(px(24.0))
                .pb(px(28.0))
                .px(side_padding)
                .gap(px(8.0));
            if let Some(footer) = footer {
                footer_row = footer_row.child(div().flex_1().child(footer));
            } else {
                footer_row = footer_row.child(div().flex_1());
            }
            footer_row = footer_row.child(buttons);
            content = content.child(footer_row);
        } else if let Some(footer) = footer {
            content = content.child(
                div()
                    .pt(px(24.0))
                    .pb(px(28.0))
                    .px(side_padding)
                    .child(footer),
            );
        }

        let mut modal = Modal::new(id)
            .open(open)
            .dismissible(dismissible)
            .close_on_escape(close_on_escape)
            .child(content);
        if let Some(on_close) = on_close {
            let handler = on_close.clone();
            modal = modal.on_close(move |window, cx| handler(window, cx));
        }
        if let Some(max_width) = max_width {
            modal = modal.max_width(max_width.width());
        }
        if let Some(width) = width {
            modal = modal.width(width);
        } else if full_width {
            modal = modal.width(full_width_value);
        }
        modal
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_width_presets_match_dialog_scss() {
        assert_eq!(DialogMaxWidth::S.width(), px(480.0));
        assert_eq!(DialogMaxWidth::M.width(), px(720.0));
        assert_eq!(DialogMaxWidth::L.width(), px(900.0));
    }
}
