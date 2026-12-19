//! Gallery section: Table (library extension).
//!
//! The aggregate gallery showcases the native table's styling and state. Standalone stories use
//! the legacy Gravity fixtures and their table adapters.

#[path = "table_stories.rs"]
mod stories;
pub use stories::{EXAMPLES, example};

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Table, TableCell, TableCellAlign, TableColumn, TableColumnSticky, TableRow, TableSize, h_flex,
    v_flex,
};

use crate::viewport::horizontal_preview as table_frame;

struct TableDemo {
    selected: Option<SharedString>,
}

impl TableDemo {
    fn caption(text: &'static str, theme: &Theme) -> impl IntoElement {
        div()
            .text_variant(TextVariant::Caption2, theme)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(theme.color.text_hint)
            .child(text)
    }

    fn badge(text: &str, theme: &Theme) -> impl IntoElement {
        div()
            .px(px(6.0))
            .rounded(theme.radius.s)
            .bg(theme.color.base_generic)
            .text_variant(TextVariant::Body1, theme)
            .text_color(theme.color.text_secondary)
            .child(text.to_string())
    }

    fn columns() -> Vec<TableColumn> {
        vec![
            TableColumn::new("Service").width(px(180.0)),
            TableColumn::new("Environment").width(px(140.0)),
            TableColumn::new("CPU")
                .align(TableCellAlign::End)
                .width(px(90.0)),
            TableColumn::new("Memory")
                .align(TableCellAlign::End)
                .width(px(90.0)),
            TableColumn::new("Uptime")
                .min_width(px(90.0))
                .align(TableCellAlign::Center),
        ]
    }
}

impl Render for TableDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();

        let environments = [
            ("api", "production", "12%", "256 MB", "42d"),
            ("worker", "production", "48%", "1.2 GB", "42d"),
            ("scheduler", "staging", "3%", "128 MB", "6d"),
            ("web", "production", "22%", "512 MB", "42d"),
            ("analytics", "development", "81%", "4.0 GB", "2h"),
        ];
        let mut rows = Vec::new();
        for (index, (name, env, cpu, memory, uptime)) in environments.into_iter().enumerate() {
            let env_element = Self::badge(env, &theme).into_any_element();
            rows.push(
                TableRow::new(format!("service-{index}"))
                    .cells([
                        TableCell::text(name),
                        TableCell::element(env_element),
                        TableCell::text(cpu),
                        TableCell::text(memory),
                        TableCell::text(uptime),
                    ])
                    .disabled(index == 4),
            );
        }

        let select_entity = cx.entity().downgrade();
        let services = Table::new("table-services")
            .columns(Self::columns())
            .rows(rows)
            .striped(true)
            .selectable(true)
            .selected(self.selected.clone())
            .on_select(move |id, _window, cx| {
                let _ = select_entity.update(cx, |this: &mut TableDemo, cx| {
                    this.selected = Some(id);
                    cx.notify();
                });
            });

        let mut size_tables = h_flex().items_start().gap(px(32.0));
        for size in TableSize::ALL {
            size_tables = size_tables.child(
                v_flex()
                    .w(px(200.0))
                    .flex_shrink_0()
                    .gap(px(8.0))
                    .child(Self::caption(size.name(), &theme))
                    .child(
                        Table::new(format!("table-size-{}", size.name()))
                            .size(size)
                            .hoverable(false)
                            .columns([
                                TableColumn::new("Key").width(px(96.0)),
                                TableColumn::new("Value")
                                    .width(px(104.0))
                                    .align(TableCellAlign::End),
                            ])
                            .rows([
                                TableRow::new("k1").cells(["region", "eu-west-1"]),
                                TableRow::new("k2").cells(["replicas", "3"]),
                            ]),
                    ),
            );
        }

        let aligned = Table::new("table-aligned")
            .columns([
                TableColumn::new("Start").width(px(120.0)),
                TableColumn::new("Center")
                    .align(TableCellAlign::Center)
                    .width(px(120.0)),
                TableColumn::new("End")
                    .align(TableCellAlign::End)
                    .width(px(120.0)),
            ])
            .rows([
                TableRow::new("align-1").cells(["left", "middle", "right"]),
                TableRow::new("align-2").cells(["start", "center", "end"]),
            ]);

        let empty = Table::new("table-empty")
            .columns([
                TableColumn::new("Name").width(px(100.0)),
                TableColumn::new("Status").width(px(100.0)),
            ])
            .empty_label("No services yet");
        let select_sticky = cx.entity().downgrade();
        let sticky = Table::new("table-sticky-columns")
            .selectable(true)
            .selected(self.selected.clone())
            .on_select(move |id, _, cx| {
                let _ = select_sticky.update(cx, |this: &mut TableDemo, cx| {
                    this.selected = Some(id);
                    cx.notify();
                });
            })
            .columns([
                TableColumn::new("Service")
                    .width(px(112.0))
                    .sticky(TableColumnSticky::Start),
                TableColumn::new("Environment").min_width(px(220.0)),
                TableColumn::new("Deployment").min_width(px(270.0)),
                TableColumn::new("Availability zone").min_width(px(210.0)),
                TableColumn::new("Status")
                    .width(px(100.0))
                    .sticky(TableColumnSticky::End),
            ])
            .rows([
                TableRow::new("sticky-api").cells([
                    "API",
                    "Production",
                    "API gateway",
                    "eu-west-1",
                    "Healthy",
                ]),
                TableRow::new("sticky-worker").cells([
                    "Worker",
                    "Staging",
                    "Background jobs",
                    "us-east-1",
                    "Updating",
                ]),
            ]);
        let text_overflow = h_flex()
            .flex_shrink_0()
            .items_start()
            .gap(px(24.0))
            .children(
                [("Truncated text", false), ("Wrapped text", true)].map(|(label, wrap)| {
                    v_flex()
                        .w(px(288.0))
                        .flex_shrink_0()
                        .gap(px(8.0))
                        .child(Self::caption(label, &theme))
                        .child(
                            Table::new(format!("table-text-overflow-{wrap}"))
                                .fit_columns(true)
                                .word_wrap(wrap)
                                .columns([
                                    TableColumn::new("Deployment identifier").width(px(128.0)),
                                    TableColumn::new("Description").width(px(160.0)),
                                ])
                                .row(TableRow::new("forwarder").cells([
                                    "eventforwarderproductionuseast1",
                                    "Replicates events to the analytics pipeline.",
                                ])),
                        )
                }),
            );
        let variants = h_flex()
            .items_start()
            .flex_shrink_0()
            .gap(px(64.0))
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Sizes s / m / l", &theme))
                    .child(size_tables),
            )
            .child(
                v_flex()
                    .w(px(360.0))
                    .flex_shrink_0()
                    .gap(px(8.0))
                    .child(Self::caption("Cell alignment", &theme))
                    .child(aligned),
            )
            .child(
                v_flex()
                    .w(px(200.0))
                    .flex_shrink_0()
                    .gap(px(8.0))
                    .child(Self::caption("Empty state", &theme))
                    .child(empty),
            );

        v_flex()
            .gap(px(24.0))
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption(
                        "Selectable + striped + hover (custom element cells, disabled row)",
                        &theme,
                    ))
                    .child(table_frame("service-table-viewport", services)),
            )
            .child(table_frame("table-variants-viewport", variants))
            .child(table_frame("table-text-overflow-viewport", text_overflow))
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Sticky columns", &theme))
                    .child(sticky),
            )
            .child(
                div()
                    .text_variant(TextVariant::Body1, &theme)
                    .text_color(theme.color.text_secondary)
                    .child(format!(
                        "Selected: {}",
                        self.selected
                            .as_ref()
                            .map(|value| value.to_string())
                            .unwrap_or_else(|| "—".into())
                    )),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-table", cx, |_, _cx| TableDemo {
        selected: Some("service-1".into()),
    })
}
