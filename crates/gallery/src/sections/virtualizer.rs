use std::rc::Rc;

use gpui::{App, Context, IntoElement, Render, Window, prelude::*, px};

use gravity_uikit::{
    Button, ButtonSize, ButtonView, Virtualizer, VirtualizerAlignment, VirtualizerHandle,
    VirtualizerRow,
    prelude::*,
    theme::{direction, spacing},
};

#[derive(Default)]
struct Archive {
    scroll: VirtualizerHandle,
    attachments_collapsed: bool,
    rows: Option<Rc<[VirtualizerRow]>>,
}

impl Render for Archive {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let start = self.scroll.clone();
        let end = self.scroll.clone();
        let rows = self
            .rows
            .get_or_insert_with(|| {
                (1..=10_000)
                    .map(|index| {
                        let row = VirtualizerRow::new(format!("Record {index:05}"), px(32.0));
                        if index == 1 && !self.attachments_collapsed {
                            row.children([
                                VirtualizerRow::new("Attachment 1", px(24.0)),
                                VirtualizerRow::new("Attachment 2", px(24.0)),
                            ])
                        } else {
                            row
                        }
                    })
                    .collect()
            })
            .clone();
        v_flex()
            .w(px(440.0))
            .max_w_full()
            .gap(spacing::X3)
            .child(Text::new("Activity archive").variant(TextVariant::Subheader2))
            .child(
                h_flex()
                    .flex_wrap()
                    .gap(spacing::X2)
                    .child(
                        Button::new("virtualizer-first")
                            .size(ButtonSize::S)
                            .view(ButtonView::Outlined)
                            .label("First record")
                            .on_click(move |_, window, _| {
                                start.scroll_to_index(0, VirtualizerAlignment::Start, window);
                            }),
                    )
                    .child(
                        Button::new("virtualizer-last")
                            .size(ButtonSize::S)
                            .view(ButtonView::Outlined)
                            .label("Last record")
                            .on_click(move |_, window, _| {
                                end.scroll_to_index(9999, VirtualizerAlignment::End, window);
                            }),
                    )
                    .child(
                        Button::new("virtualizer-attachments")
                            .size(ButtonSize::S)
                            .view(ButtonView::Outlined)
                            .label(if self.attachments_collapsed {
                                "Show attachments"
                            } else {
                                "Hide attachments"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.attachments_collapsed = !this.attachments_collapsed;
                                this.rows = None;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                v_flex()
                    .border_1()
                    .border_color(cx.theme().color.line_generic)
                    .rounded(cx.theme().radius.m)
                    .child(
                        Virtualizer::with_shared_rows(
                            "activity-archive",
                            px(244.0),
                            rows,
                            |item, _, cx| {
                                let theme = cx.theme();
                                let rtl = direction(cx).is_rtl();
                                let indent = if item.depth > 0 {
                                    spacing::X6
                                } else {
                                    spacing::X2
                                };
                                h_flex()
                                    .h(if item.depth > 0 {
                                        px(24.0)
                                    } else if item.index % 4 == 0 {
                                        px(40.0)
                                    } else {
                                        px(32.0)
                                    })
                                    .items_center()
                                    .border_b_1()
                                    .border_color(theme.color.line_generic)
                                    .when_else(
                                        rtl,
                                        |row| row.flex_row_reverse().pr(indent),
                                        |row| row.pl(indent),
                                    )
                                    .child(Text::new(item.key.clone()).color(if item.depth > 0 {
                                        TextColor::Secondary
                                    } else {
                                        TextColor::Primary
                                    }))
                            },
                        )
                        .handle(self.scroll.clone())
                        .overscan(1),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-virtualizer", cx, |_, _| Archive::default())
}
