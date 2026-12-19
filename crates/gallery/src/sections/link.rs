//! Gallery section: Link.
//!
//! Mirrors the Gravity UI Storybook "Link" stories: the normal/primary/secondary views,
//! underlines, inline usage and a stateful click demo.

use gpui::{
    App, Context, HighlightStyle, IntoElement, Pixels, Render, StyledText, TextRun, Window, div,
    font, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Link, LinkView, Tooltip, theme::direction, typography::selectable_styled_links_with_hover,
};

use super::ExampleInfo;
use crate::viewport::{focus_reveal, horizontal_preview};

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "playground",
        title: "Link",
    },
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "showcase",
        title: "Showcase",
    },
    ExampleInfo {
        id: "view",
        title: "View",
    },
];

const VIEWS: [(&str, LinkView); 3] = [
    ("Normal", LinkView::Normal),
    ("Primary", LinkView::Primary),
    ("Secondary", LinkView::Secondary),
];

struct LinkShowcase {
    visited: bool,
}

struct ShowcaseColumn {
    heading: String,
    view: LinkView,
    visitable: bool,
    width: Pixels,
    min_width: Pixels,
}

impl Render for LinkShowcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rtl = direction(cx).is_rtl();
        let theme = cx.theme();
        let metrics = TextVariant::Subheader1.metrics(theme);
        let mut typeface = font(theme.font_family(metrics.font_family));
        typeface.weight = metrics.font_weight;
        let text_width = |label: &str| {
            let run = TextRun {
                len: label.len(),
                font: typeface.clone(),
                color: theme.color.text_primary.into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            window
                .text_system()
                .shape_line(label.to_owned().into(), metrics.font_size, &[run], None)
                .width
                .ceil()
        };
        let columns = VIEWS
            .into_iter()
            .flat_map(|(name, view)| [(name, view, false), (name, view, true)])
            .map(|(name, view, visitable)| {
                let status = if visitable {
                    "Visitable"
                } else {
                    "Not visitable"
                };
                let heading = format!("View {}, {status}", name.to_ascii_lowercase());
                let width = text_width(&heading) + px(2.0);
                let min_width = heading
                    .split_whitespace()
                    .map(text_width)
                    .fold(Pixels::ZERO, Pixels::max)
                    + px(2.0);
                ShowcaseColumn {
                    heading,
                    view,
                    visitable,
                    width,
                    min_width,
                }
            })
            .collect::<Vec<_>>();
        let table_row = || {
            h_flex()
                .when(rtl, Styled::flex_row_reverse)
                .w_full()
                .items_center()
                .gap(px(10.0))
        };
        let row_header_width = text_width("blank").max(text_width("top")) + px(2.0);
        let header_and_spacing = row_header_width + px(10.0) * (columns.len() + 2) as f32;
        let table_width = columns
            .iter()
            .fold(header_and_spacing, |total, column| total + column.width);
        let table_min_width = columns
            .iter()
            .fold(header_and_spacing, |total, column| total + column.min_width);
        let row_header = || div().w(row_header_width).flex_shrink_0().p(px(1.0));
        let cell = |column: &ShowcaseColumn| {
            div()
                .w(column.width)
                .flex_shrink(1.0)
                .min_w(column.min_width)
                .p(px(1.0))
        };
        let header = table_row()
            .child(row_header())
            .children(columns.iter().map(|column| {
                cell(column)
                    .when(rtl, Styled::text_right)
                    .child(Text::new(column.heading.clone()).variant(TextVariant::Subheader1))
            }));

        v_flex()
            .w_full()
            .gap(px(20.0))
            .child(
                div()
                    .when(rtl, Styled::text_right)
                    .child(Text::new("Link").variant(TextVariant::Display2)),
            )
            .child(horizontal_preview(
                "link-showcase-grid",
                v_flex()
                    .w_full()
                    .min_w(table_min_width)
                    .max_w(table_width)
                    .p(px(10.0))
                    .gap(px(10.0))
                    .child(header)
                    .children(["blank", "top"].map(|target| {
                        table_row()
                            .child(
                                row_header()
                                    .when(rtl, Styled::text_right)
                                    .child(Text::new(target).variant(TextVariant::Subheader1)),
                            )
                            .children(columns.iter().enumerate().map(|(index, column)| {
                                let id = format!("link-showcase-{target}-{index}");
                                let (focus, reveal) =
                                    focus_reveal(format!("{id}-focus"), window, cx);
                                let item = Link::new(id)
                                    .content("Link")
                                    .view(column.view)
                                    .visitable(column.visitable)
                                    .visited(self.visited)
                                    .with_focus_handle(focus)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.visited = true;
                                        cx.notify();
                                    }));
                                cell(column)
                                    .flex()
                                    .justify_center()
                                    .child(div().relative().child(item).child(reveal))
                            }))
                    })),
            ))
    }
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let frame = v_flex()
        .w_full()
        .when_else(rtl, Styled::items_end, Styled::items_start);
    match id {
        "playground" => frame.child(Tooltip::new("title").trigger(
            "link-playground-title",
            link("playground", "Link", LinkView::Normal).on_click(|_, _, _| {}),
        )),
        "default" => frame.child(link("default", "Link", LinkView::Normal).focusable(false)),
        "showcase" => {
            frame.child(
                window.use_keyed_state("story-link-showcase", cx, |_, _| LinkShowcase {
                    visited: false,
                }),
            )
        }
        "view" => frame.child(
            h_flex()
                .when(rtl, Styled::flex_row_reverse)
                .gap(px(24.0))
                .children(VIEWS.map(|(label, view)| link(label, label, view).focusable(false))),
        ),
        _ => unreachable!(),
    }
}

fn block(title: &'static str, children: impl IntoElement) -> gpui::Div {
    v_flex()
        .gap(px(8.0))
        .child(
            Text::new(title)
                .variant(TextVariant::Caption2)
                .color(TextColor::Hint),
        )
        .child(children)
}

fn row(rtl: bool) -> gpui::Div {
    h_flex()
        .when(rtl, Styled::flex_row_reverse)
        .flex_wrap()
        .items_center()
        .gap(px(20.0))
}

fn link(id: &str, text: &str, view: LinkView) -> Link {
    Link::new(format!("link-{id}"))
        .child(text.to_owned())
        .view(view)
}

struct ClickDemo {
    clicks: usize,
}

impl Render for ClickDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        row(direction(cx).is_rtl())
            .child(
                Link::new("link-click-demo")
                    .child("Click me")
                    .visitable(true)
                    .visited(self.clicks > 0)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
            .child(
                Text::new(format!("clicked {} times", self.clicks))
                    .variant(TextVariant::Caption2)
                    .color(TextColor::Secondary),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let click_demo =
        window.use_keyed_state("section-link-click", cx, |_, _cx| ClickDemo { clicks: 0 });

    let views = row(rtl)
        .child(link("normal", "Normal", LinkView::Normal))
        .child(link("primary", "Primary", LinkView::Primary))
        .child(link("secondary", "Secondary", LinkView::Secondary));

    let underlines = row(rtl)
        .child(
            Link::new("link-underline-normal")
                .child("Normal")
                .underline(true),
        )
        .child(
            Link::new("link-underline-primary")
                .child("Primary")
                .view(LinkView::Primary)
                .underline(true),
        )
        .child(
            Link::new("link-underline-secondary")
                .child("Secondary")
                .view(LinkView::Secondary)
                .underline(true),
        );

    let visited = row(rtl)
        .child(
            link("visited-normal", "Normal", LinkView::Normal)
                .visitable(true)
                .visited(true),
        )
        .child(
            link("visited-primary", "Primary", LinkView::Primary)
                .visitable(true)
                .visited(true),
        )
        .child(
            link("visited-secondary", "Secondary", LinkView::Secondary)
                .visitable(true)
                .visited(true),
        );

    let sentence = "Read the documentation or the FAQ before you continue.";
    let ranges: Vec<_> = ["documentation", "FAQ"]
        .map(|label| {
            let start = sentence.find(label).expect("inline link in sample text");
            start..start + label.len()
        })
        .into();
    let colors = &cx.theme().color;
    let resting = [colors.text_link.into(), colors.text_primary.into()];
    let hover_color = colors.text_link_hover.into();
    let styles = ranges.clone();
    let inline = div()
        .w_full()
        .whitespace_normal()
        .when(rtl, Styled::text_right)
        .child(selectable_styled_links_with_hover(
            "link-inline-sentence",
            ranges,
            move |hovered| {
                StyledText::new(sentence).with_highlights(styles.into_iter().enumerate().map(
                    |(index, range)| {
                        let color = if hovered == Some(index) {
                            hover_color
                        } else {
                            resting[index]
                        };
                        (
                            range,
                            HighlightStyle {
                                color: Some(color),
                                ..Default::default()
                            },
                        )
                    },
                ))
            },
            |_, _, _| {},
        ));

    v_flex()
        .gap(px(24.0))
        .when(rtl, Styled::text_right)
        .child(block("Views", views))
        .child(block("Underline", underlines))
        .child(block("Visited", visited))
        .child(block("Inline in text", inline))
        .child(block("Click handler (no navigation)", click_demo))
}
