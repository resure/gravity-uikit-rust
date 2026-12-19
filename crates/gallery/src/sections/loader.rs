//! Gallery section: Loader and the Loader example from the Overlay table story.

use std::time::Duration;

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::spacing;
use gravity_uikit::{Loader, LoaderSize, Overlay, OverlayBackground, Table, TableColumn, TableRow};

use super::{ExampleInfo, indicator_story_item, indicator_story_row};

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
];

pub fn example(id: &'static str, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    match id {
        "default" => indicator_story_row(rtl).child(default_loader()),
        "size" => size_story(rtl),
        _ => unreachable!(),
    }
}

fn default_loader() -> Loader {
    Loader::new("loader-story-default")
}

fn size_story(rtl: bool) -> gpui::Div {
    indicator_story_row(rtl).children(LoaderSize::ALL.map(|size| {
        indicator_story_item(
            format!("Size {}", size.name()),
            Loader::new(size.name()).size(size),
            rtl,
        )
    }))
}

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(spacing::X2)
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

fn sizes(rtl: bool) -> impl IntoElement {
    h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .flex_wrap()
        .items_start()
        .gap(spacing::X6)
        .children(LoaderSize::ALL.into_iter().map(|size| {
            v_flex()
                .when_else(rtl, |item| item.items_end(), |item| item.items_start())
                .gap(spacing::X3)
                .child(Text::new(format!("Size {}", size.name())).variant(TextVariant::Subheader3))
                .child(
                    Loader::new(format!("loader-{rtl}-{}", size.name()))
                        .size(size)
                        .rtl(rtl),
                )
        }))
}

struct LoadingTable {
    loading: bool,
    loaded: bool,
}

impl Render for LoadingTable {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let mut table = Table::new("loader-table").columns([
            TableColumn::new("Name"),
            TableColumn::new("Region"),
            TableColumn::new("City"),
            TableColumn::new("Date created"),
        ]);
        if self.loaded {
            table = table.rows([
                TableRow::new("nomlanga").cells([
                    "Nomlanga Compton",
                    "Liguria",
                    "Erli",
                    "2019-03-15",
                ]),
                TableRow::new("phelan").cells([
                    "Phelan Daniel",
                    "Piedmont",
                    "Meugliano",
                    "2019-05-14",
                ]),
                TableRow::new("hiram").cells(["Hiram Mayer", "Calabria", "—", "2019-03-29"]),
            ]);
        }

        v_flex()
            .w_full()
            .max_w(px(620.0))
            .gap(spacing::X3)
            .child(
                div()
                    .relative()
                    .w_full()
                    .min_h(px(120.0))
                    .overflow_hidden()
                    .rounded(theme.radius.m)
                    .border_1()
                    .border_color(theme.color.line_generic)
                    .child(table)
                    .child(
                        Overlay::new(OverlayBackground::Base)
                            .id("loader-table-overlay")
                            .visible(self.loading)
                            .child(Loader::new("loader-over-table").size(LoaderSize::M)),
                    ),
            )
            .child(
                h_flex()
                    .gap(spacing::X2)
                    .child(
                        Button::new("loader-load-data")
                            .label("Load data")
                            .disabled(self.loading)
                            .on_click(cx.listener(|demo, _, window, cx| {
                                demo.loading = true;
                                cx.notify();
                                let table = cx.weak_entity();
                                window
                                    .spawn(cx, async move |cx| {
                                        cx.background_executor()
                                            .timer(Duration::from_secs(1))
                                            .await;
                                        let _ = table.update(cx, |demo, cx| {
                                            demo.loading = false;
                                            demo.loaded = true;
                                            cx.notify();
                                        });
                                    })
                                    .detach();
                            })),
                    )
                    .child(
                        Button::new("loader-clear-data")
                            .label("Clear data")
                            .on_click(cx.listener(|demo, _, _, cx| {
                                demo.loaded = false;
                                cx.notify();
                            })),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    let table = window.use_keyed_state("section-loader-table", cx, |_, _| LoadingTable {
        loading: false,
        loaded: true,
    });
    v_flex()
        .gap(spacing::X5)
        .child(group("Sizes", sizes(rtl)))
        .child(group(
            if rtl {
                "Left to right"
            } else {
                "Right to left"
            },
            sizes(!rtl),
        ))
        .child(group("Loading table data", table))
}
