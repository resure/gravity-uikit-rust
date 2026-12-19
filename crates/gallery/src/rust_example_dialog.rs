use gpui::{
    App, Context, IntoElement, RenderOnce, ScrollHandle, SharedString, Window, point, prelude::*,
    px,
};

use gravity_uikit::{
    ActiveTheme, Button, ButtonSize, ButtonView, ClipboardButton, Dialog, IconName,
    OverlayTransition, Text, TextVariant, Tooltip, h_flex, theme::spacing, v_flex,
};

use super::{Gallery, component_docs, rust_examples, theme_control};

pub(super) struct RustExampleDialog {
    source: rust_examples::RustExample,
    location: SharedString,
    full: bool,
    example_scroll: ScrollHandle,
    file_scroll: ScrollHandle,
    open: bool,
}

impl RustExampleDialog {
    fn new(source: rust_examples::RustExample, full: bool) -> Self {
        let location = format!("{}:{}", source.path, source.line).into();
        let file_scroll = ScrollHandle::new();
        file_scroll.set_offset(point(
            px(0.0),
            -component_docs::CODE_LINE_HEIGHT * source.line.saturating_sub(1) as f32,
        ));
        Self {
            example_scroll: ScrollHandle::new(),
            file_scroll,
            source,
            location,
            full,
            open: true,
        }
    }

    fn view(&self) -> (&'static str, &'static str, &ScrollHandle) {
        if self.full {
            (
                "gallery-rust-full-source",
                self.source.text,
                &self.file_scroll,
            )
        } else {
            (
                "gallery-rust-render-function",
                self.source.entry,
                &self.example_scroll,
            )
        }
    }
}

#[derive(IntoElement)]
struct RustCode {
    id: &'static str,
    text: &'static str,
}

impl RenderOnce for RustCode {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        component_docs::rust_dialog_code(self.id, self.text, window, cx)
    }
}

impl Gallery {
    pub(super) fn open_rust_example(&mut self, cx: &mut Context<Self>) {
        let section = self.options.section.as_deref().unwrap_or(self.selected);
        let example = self.options.example.as_deref().or(self.selected_example);
        if let Some(source) = rust_examples::source(section, example) {
            self.show_rust_example(source, false, cx);
        }
    }

    pub(super) fn show_rust_example(
        &mut self,
        source: rust_examples::RustExample,
        full: bool,
        cx: &mut Context<Self>,
    ) {
        self.rust_example_dialog = Some(RustExampleDialog::new(source, full));
        cx.notify();
    }

    pub(super) fn rust_example_button(&self, cx: &Context<Self>) -> Button {
        Button::icon(
            "gallery-view-rust-example",
            theme_control::toolbar_icon(IconName::Code, cx.theme().mode),
        )
        .view(ButtonView::Flat)
        .size(ButtonSize::S)
        .accessibility_label("View Rust example")
        .tooltip(|window, cx| Tooltip::new("View Rust example").build(window, cx))
        .on_click(cx.listener(|gallery, _, _, cx| gallery.open_rust_example(cx)))
    }

    pub(super) fn rust_example_dialog(&self, compact: bool, cx: &Context<Self>) -> Option<Dialog> {
        let state = self.rust_example_dialog.as_ref()?;
        let (id, code, scroll) = state.view();
        let has_full_source = state.source.entry.len() < state.source.text.len();
        let gallery = cx.weak_entity();
        let toggle = gallery.clone();
        let closed = gallery.clone();
        Some(
            Dialog::new("gallery-rust-example")
                .open(state.open)
                .mobile(compact)
                .width(px(900.0))
                .body_borders(true)
                .with_body_scroll_handle(scroll.clone())
                .header(
                    v_flex()
                        .gap(spacing::X1)
                        .child(Text::new("Rust example").variant(TextVariant::Header2))
                        .child(
                            Text::new(state.location.clone())
                                .variant(TextVariant::CodeInline2)
                                .when(compact, Text::ellipsis),
                        ),
                )
                .body(RustCode { id, text: code })
                .footer(
                    h_flex()
                        .gap(spacing::X2)
                        .when(compact, |footer| footer.flex_wrap().justify_end())
                        .when(has_full_source, |footer| {
                            footer.child(
                                Button::new("gallery-rust-example-extent")
                                    .label(if state.full { "Example" } else { "Full source" })
                                    .size(ButtonSize::M)
                                    .on_click(move |_, _, cx| {
                                        let _ = toggle.update(cx, |gallery, cx| {
                                            if let Some(state) = &mut gallery.rust_example_dialog {
                                                state.full = !state.full;
                                                cx.notify();
                                            }
                                        });
                                    }),
                            )
                        })
                        .child(
                            ClipboardButton::new(
                                "gallery-rust-example-copy",
                                SharedString::new_static(code),
                            )
                            .label("Copy Rust")
                            .size(ButtonSize::M)
                            .automatic_feedback(),
                        ),
                )
                .on_close(move |_, cx| {
                    let _ = gallery.update(cx, |gallery, cx| {
                        if let Some(state) = &mut gallery.rust_example_dialog {
                            state.open = false;
                            cx.notify();
                        }
                    });
                })
                .on_transition(move |transition, _, cx| {
                    if transition == OverlayTransition::Closed {
                        let _ = closed.update(cx, |gallery, cx| {
                            if gallery
                                .rust_example_dialog
                                .as_ref()
                                .is_some_and(|state| !state.open)
                            {
                                gallery.rust_example_dialog = None;
                                cx.notify();
                            }
                        });
                    }
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_source_starts_at_the_entry_and_each_view_keeps_its_position() {
        let source = rust_examples::source("text_input", None).unwrap();
        let mut dialog = RustExampleDialog::new(source, false);
        let snippet = point(px(-50.), px(-140.));
        let file = point(px(-12.), px(-810.));
        dialog.view().2.set_offset(snippet);
        dialog.full = true;
        let (_, text, scroll) = dialog.view();
        assert_eq!(text, source.text);
        let preceding = text.split_once(source.entry).unwrap().0.lines().count();
        assert_eq!(
            scroll.offset().y,
            -component_docs::CODE_LINE_HEIGHT * preceding as f32
        );
        scroll.set_offset(file);
        dialog.full = false;
        assert_eq!(dialog.view().2.offset(), snippet);
        dialog.full = true;
        assert_eq!(dialog.view().2.offset(), file);
    }
}
