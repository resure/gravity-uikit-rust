//! Gallery section: Overlay.
//!
//! Mirrors the Gravity UI Storybook "Overlay" stories: the `base` and `float` backgrounds and
//! the visible/hidden states, including an interactive example.

use std::time::Duration;

use gpui::{App, Context, Div, IntoElement, Render, ScrollHandle, Window, div, prelude::*, px};
use gravity_uikit::prelude::*;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{
    Button, Icon, Loader, LoaderSize, Overlay, OverlayBackground, Table, TableCell, TableCellAlign,
    TableColumn, TableRow, horizontal_scroll_origin,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "background",
        title: "Background",
    },
    ExampleInfo {
        id: "table",
        title: "Table",
    },
];

fn story_content(lines: [&'static str; 2], overlay: Overlay) -> Div {
    v_flex()
        .relative()
        .flex_shrink_0()
        .p(spacing::X1)
        .children(lines.map(Text::new))
        .child(overlay)
}

fn background_example(title: &'static str, background: OverlayBackground) -> Div {
    v_flex()
        .gap(spacing::X3)
        .child(Text::new(title).variant(TextVariant::Subheader3))
        .child(story_content(
            ["I am an example", "content"],
            Overlay::new(background).id(title).visible(true),
        ))
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let row = h_flex()
        .flex_wrap()
        .gap(spacing::X6)
        .when(direction(cx).is_rtl(), gpui::Styled::flex_row_reverse);
    match id {
        "default" => {
            let overlay = |id| Overlay::new(OverlayBackground::Base).id(id).visible(true);
            row.child(story_content(
                ["Example of overlay", "with loader"],
                overlay("overlay-loader")
                    .child(Loader::new("overlay-example-loader").size(LoaderSize::M)),
            ))
            .child(story_content(
                ["Example of overlay", "with text"],
                overlay("overlay-text").child(Text::new("Loading...")),
            ))
            .child(story_content(
                ["Example of overlay", "with icon"],
                overlay("overlay-icon").child(Icon::new(IconName::ArrowsRotateRight)),
            ))
            .child(story_content(
                ["Example of overlay", "without children"],
                overlay("overlay-empty"),
            ))
        }
        "background" => row
            .items_start()
            .child(background_example("base", OverlayBackground::Base))
            .child(background_example("float", OverlayBackground::Float)),
        "table" => div().child(
            window.use_keyed_state("overlay-table-story", cx, |_, _| OverlayTable::default()),
        ),
        _ => unreachable!(),
    }
}

#[derive(Default)]
struct OverlayTable {
    loading: bool,
    loaded: bool,
    scroll: ScrollHandle,
    direction: Option<Direction>,
}

fn table_columns(loaded: bool) -> impl Iterator<Item = TableColumn> {
    let widths = if loaded {
        [
            142.78125, 188.09375, 135.6875, 141.578125, 54.1875, 100.671875,
        ]
    } else {
        [
            117.671875, 123.21875, 86.078125, 115.953125, 112.0, 208.078125,
        ]
    };
    ["Name", "Region", "City", "Phone", "Count", "Date created"]
        .into_iter()
        .zip(widths)
        .map(|(name, width)| {
            let align = if name == "Count" {
                TableCellAlign::End
            } else {
                TableCellAlign::Start
            };
            TableColumn::new(name).width(px(width)).align(align)
        })
}

fn table_rows(rtl: bool) -> impl Iterator<Item = TableRow> {
    [
        (
            "Nomlanga Compton",
            "Liguria",
            "Erli",
            "+7 (923) 737-89-72",
            "82",
            "2019-03-15",
        ),
        (
            "Paul Hatfield",
            "Trentino-Alto Adige/Südtirol",
            "Campitello di Fassa",
            "+7 (900) 333-82-02",
            "51",
            "2019-11-23",
        ),
        (
            "Phelan Daniel",
            "Piedmont",
            "Meugliano",
            "+7 (925) 549-50-23",
            "10",
            "2019-05-14",
        ),
        (
            "Hiram Mayer",
            "Calabria",
            "—",
            "+7 (950) 372-56-84",
            "54",
            "2019-03-29",
        ),
        (
            "Madeline Puckett",
            "—",
            "—",
            "+7 (908) 582-05-91",
            "75",
            "2019-02-01",
        ),
    ]
    .into_iter()
    .enumerate()
    .map(move |(index, (name, region, city, phone, count, date))| {
        let name_cell = if index % 2 == 1 {
            TableCell::element(
                v_flex()
                    .when(rtl, gpui::Styled::items_end)
                    .children(name.split(' ').map(Text::new)),
            )
        } else {
            TableCell::text(name)
        };
        TableRow::new(name).cells([
            name_cell,
            TableCell::text(region),
            TableCell::text(city),
            TableCell::text(phone),
            TableCell::text(count),
            TableCell::text(date),
        ])
    })
}

impl Render for OverlayTable {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let direction = direction(cx);
        let rtl = direction.is_rtl();
        let previous_direction = self.direction.replace(direction);
        let table = Table::new("overlay-data-table")
            .hoverable(false)
            .columns(table_columns(self.loaded))
            .rows(table_rows(rtl).take(if self.loaded { 5 } else { 0 }));
        let board = div()
            .relative()
            .w(px(771.0))
            .flex_shrink_0()
            .p(spacing::X1)
            .child(table)
            .child(
                Overlay::new(OverlayBackground::Base)
                    .id("overlay-loading")
                    .visible(self.loading)
                    .child(Loader::new("overlay-table-loader").size(LoaderSize::M)),
            );
        v_flex()
            .w_full()
            .gap(spacing::X1)
            .child(
                div()
                    .id("overlay-table-viewport")
                    .w_full()
                    .overflow_x_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        h_flex()
                            .min_w(px(771.0))
                            .when(rtl, gpui::Styled::justify_end)
                            .child(board),
                    )
                    .child(horizontal_scroll_origin(
                        &self.scroll,
                        previous_direction,
                        direction,
                    )),
            )
            .child(
                h_flex()
                    .gap(spacing::X1)
                    .when(rtl, gpui::Styled::flex_row_reverse)
                    .child(
                        Button::new("overlay-load-data")
                            .label("Load data")
                            .disabled(self.loading)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.loading = true;
                                cx.notify();
                                let demo = cx.weak_entity();
                                window
                                    .spawn(cx, async move |cx| {
                                        cx.background_executor()
                                            .timer(Duration::from_secs(1))
                                            .await;
                                        let _ = demo.update(cx, |this, cx| {
                                            this.loading = false;
                                            this.loaded = true;
                                            cx.notify();
                                        });
                                    })
                                    .detach();
                            })),
                    )
                    .child(
                        Button::new("overlay-clear-data")
                            .label("Clear data")
                            .disabled(self.loading)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.loaded = false;
                                cx.notify();
                            })),
                    ),
            )
    }
}

struct OverlayDemo {
    visible: bool,
    clicks: usize,
}

impl OverlayDemo {
    fn new() -> Self {
        Self {
            visible: true,
            clicks: 0,
        }
    }
}

impl Render for OverlayDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let demo = cx.entity();
        let controls = demo.clone();

        v_flex()
            .gap(px(12.0))
            .child(
                h_flex().items_center().gap(px(12.0)).child(
                    Button::new("overlay-toggle")
                        .label(if self.visible {
                            "Hide overlay"
                        } else {
                            "Show overlay"
                        })
                        .on_click(move |_, _window, cx| {
                            demo.update(cx, |this, cx| {
                                this.visible = !this.visible;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(
                div()
                    .relative()
                    .h(px(180.0))
                    .w_full()
                    .rounded(px(8.0))
                    .overflow_hidden()
                    .bg(theme.color.base_generic)
                    .child(
                        h_flex()
                            .absolute()
                            .inset_0()
                            .items_start()
                            .p(px(16.0))
                            .child(
                                Button::new("overlay-underlying-action")
                                    .label(format!("Underlying action ({})", self.clicks))
                                    .on_click(move |_, _, cx| {
                                        controls.update(cx, |demo, cx| {
                                            demo.clicks += 1;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(
                        Overlay::new(OverlayBackground::Base)
                            .id("gallery-interactive-overlay")
                            .visible(self.visible)
                            .child(Text::new("Overlay content")),
                    ),
            )
    }
}

/// A static overlay preview: a panel with the overlay always visible.
fn static_overlay(
    title: &'static str,
    background: OverlayBackground,
    panel_background: gpui::Hsla,
) -> impl IntoElement {
    div()
        .relative()
        .flex_1()
        .h(px(180.0))
        .rounded(px(8.0))
        .overflow_hidden()
        .bg(panel_background)
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(Text::new("Behind the overlay")),
        )
        .child(
            Overlay::new(background)
                .visible(true)
                .child(Text::new(title).variant(TextVariant::Subheader3)),
        )
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-overlay", cx, |_window, _cx| OverlayDemo::new());
    let panel_background = cx.theme().color.base_generic.into();

    v_flex()
        .max_w(px(760.0))
        .gap(px(20.0))
        .child(
            Text::new("Background: base / float, always visible")
                .variant(TextVariant::Subheader3)
                .color(TextColor::Secondary),
        )
        .child(
            h_flex()
                .gap(px(16.0))
                .child(static_overlay(
                    "Base",
                    OverlayBackground::Base,
                    panel_background,
                ))
                .child(static_overlay(
                    "Float",
                    OverlayBackground::Float,
                    panel_background,
                )),
        )
        .child(
            Text::new("Interactive: visible prop")
                .variant(TextVariant::Subheader3)
                .color(TextColor::Secondary),
        )
        .child(demo)
}
