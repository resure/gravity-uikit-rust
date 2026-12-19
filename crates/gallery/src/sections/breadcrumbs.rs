//! Gallery section: Breadcrumbs.
//!
use gpui::{App, Context, Div, Entity, IntoElement, Pixels, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    BreadcrumbItem, BreadcrumbSeparator, Breadcrumbs, Button, ButtonSize, Dialog, Direction,
    IconName, SegmentedRadioGroup, SegmentedRadioGroupOption, ThemeProvider,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "events",
        title: "Events",
    },
    ExampleInfo {
        id: "links",
        title: "Links",
    },
    ExampleInfo {
        id: "root-context",
        title: "Root Context",
    },
    ExampleInfo {
        id: "separator",
        title: "Separator",
    },
    ExampleInfo {
        id: "with-icons",
        title: "With Icons",
    },
    ExampleInfo {
        id: "landmarks",
        title: "Landmarks",
    },
    ExampleInfo {
        id: "disabled-items",
        title: "Disabled Items",
    },
    ExampleInfo {
        id: "end-content",
        title: "End Content",
    },
    ExampleInfo {
        id: "client-navigation",
        title: "Client Navigation",
    },
    ExampleInfo {
        id: "mutable-content",
        title: "Mutable Content",
    },
];

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    match id {
        "default" => default_story(),
        "events" => event_story(window, cx),
        "links" => link_story(),
        "landmarks" => landmark_story(),
        "root-context" => root_context_story(),
        "separator" => separator_story(),
        "with-icons" => with_icons_story(),
        "disabled-items" => disabled_items_story(),
        "end-content" => end_content_story(cx),
        "client-navigation" => client_navigation_story(window, cx),
        "mutable-content" => mutable_story(window, cx),
        _ => unreachable!(),
    }
}

fn default_story() -> Div {
    v_flex().child(Breadcrumbs::new("default").items(location_items()))
}

fn link_story() -> Div {
    v_flex().child(
        Breadcrumbs::new("links")
            .items(DESTINATIONS.map(|(label, url, _)| BreadcrumbItem::new(label).href(url))),
    )
}

fn landmark_story() -> Div {
    v_flex().child(
        Breadcrumbs::new("landmarks")
            .accessibility_label("Breadcrumb")
            .items(DESTINATIONS.map(|(label, url, _)| BreadcrumbItem::new(label).href(url))),
    )
}

fn root_context_story() -> Div {
    v_flex().w(px(204.0)).p(px(2.0)).overflow_hidden().child(
        Breadcrumbs::new("root-context")
            .show_root(true)
            .items(root_items()),
    )
}

fn separator_story() -> Div {
    v_flex().children(
        [
            ("separator-chevron", BreadcrumbSeparator::from("›")),
            ("separator-dash", BreadcrumbSeparator::from("—")),
            (
                "separator-icon",
                BreadcrumbSeparator::Icon(IconName::ChevronRight),
            ),
        ]
        .map(|(id, separator)| {
            Breadcrumbs::new(id)
                .separator(separator)
                .items(documentation_items())
        }),
    )
}

fn with_icons_story() -> Div {
    v_flex().child(
        Breadcrumbs::new("with-icons").items(
            [
                ("uikit", IconName::House),
                ("components", IconName::Flame),
                ("Breadcrumbs", IconName::Rocket),
            ]
            .map(|(label, icon)| BreadcrumbItem::new(label).icon(icon)),
        ),
    )
}

fn disabled_items_story() -> Div {
    v_flex().child(
        Breadcrumbs::new("disabled-items").items(
            LOCATIONS
                .into_iter()
                .enumerate()
                .map(|(index, label)| BreadcrumbItem::new(label).disabled(matches!(index, 1 | 4))),
        ),
    )
}

fn end_content_story(cx: &App) -> Div {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    v_flex().child(
        Breadcrumbs::new("end-content")
            .items(location_items())
            .end_content(
                h_flex()
                    .gap(px(4.0))
                    .h(px(24.0))
                    .items_center()
                    .when_else(
                        rtl,
                        |row| row.flex_row_reverse().pr(px(4.0)),
                        |row| row.pl(px(4.0)),
                    )
                    .children(["Test1", "Test2"].map(|label| Button::new(label).label(label))),
            ),
    )
}

fn event_story(window: &mut Window, cx: &mut App) -> Div {
    let clicked = window.use_keyed_state("breadcrumb-story-clicked", cx, |_, _| None::<usize>);
    let message = match clicked.read(cx) {
        Some(id) => format!("You clicked item ID: {id}"),
        None => "You clicked item ID:".to_owned(),
    };
    v_flex()
        .gap(px(13.0))
        .child(
            Breadcrumbs::new("breadcrumb-events")
                .items(location_items())
                .on_action(move |index, _, cx| {
                    clicked.update(cx, |current, cx| {
                        *current = Some(index + 1);
                        cx.notify();
                    })
                }),
        )
        .child(Text::new(message))
}

const DESTINATIONS: [(&str, &str, &str); 3] = [
    ("Home", "https://gravity-ui.com", "/"),
    (
        "Components",
        "https://gravity-ui.com/components",
        "/components",
    ),
    (
        "Breadcrumbs",
        "https://gravity-ui.com/components/uikit/breadcrumbs",
        "/components/breadcrumbs",
    ),
];

fn client_navigation_story(window: &mut Window, cx: &mut App) -> Div {
    let route = window.use_keyed_state("breadcrumb-client-destination", cx, |_, _| {
        None::<&'static str>
    });
    let destination = *route.read(cx);
    let close = {
        let route = route.clone();
        move |_: &mut Window, cx: &mut App| {
            route.update(cx, |current, cx| {
                *current = None;
                cx.notify();
            });
        }
    };
    v_flex()
        .child(
            Breadcrumbs::new("breadcrumb-client-links").items(DESTINATIONS.map(
                |(label, _, path)| {
                    let route = route.clone();
                    BreadcrumbItem::new(label).on_click(move |_, _, cx| {
                        route.update(cx, |current, cx| {
                            *current = Some(path);
                            cx.notify();
                        })
                    })
                },
            )),
        )
        .child(
            Dialog::new("breadcrumb-client-acknowledgement")
                .open(destination.is_some())
                .close_button(false)
                .width(px(320.0))
                .body(Text::new(destination.map_or_else(String::new, |path| {
                    format!("navigate to {path}")
                })))
                .on_close(close.clone())
                .apply_button("OK", close),
        )
}

fn mutable_story(window: &mut Window, cx: &mut App) -> Div {
    let more = window.use_keyed_state("breadcrumb-story-more", cx, |_, _| false);
    let long = window.use_keyed_state("breadcrumb-story-long", cx, |_, _| false);
    let labels: &[&str] = match (*more.read(cx), *long.read(cx)) {
        (false, false) => &["squid", "coal", "nephew", "nephew", "status"],
        (true, false) => &[
            "hutch", "cope", "horst", "zebra", "jacket", "scout", "zebra", "muscat",
        ],
        (false, true) => &["crocodile", "density", "strategy", "overcoat", "avalanche"],
        (true, true) => &[
            "tomatillo",
            "ceramic",
            "awareness",
            "emergent",
            "pneumonia",
            "handover",
            "elevator",
            "importance",
        ],
    };
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    v_flex()
        .child(
            Breadcrumbs::new("breadcrumb-mutable")
                .items(labels.iter().copied().map(BreadcrumbItem::new)),
        )
        .child(mutable_control(
            "Count:",
            "count",
            ["Less", "More"],
            more,
            rtl,
            cx,
        ))
        .child(mutable_control(
            "Length:",
            "length",
            ["Short", "Long"],
            long,
            rtl,
            cx,
        ))
}

fn mutable_control(
    label: &'static str,
    id: &'static str,
    values: [&'static str; 2],
    state: Entity<bool>,
    rtl: bool,
    cx: &App,
) -> Div {
    h_flex()
        .when(rtl, Styled::flex_row_reverse)
        .h(px(40.0))
        .items_center()
        .gap(px(3.0))
        .child(Text::new(label))
        .child(
            div().child(
                SegmentedRadioGroup::new(id)
                    .options(
                        values
                            .map(|value| SegmentedRadioGroupOption::new(value, value))
                            .to_vec(),
                    )
                    .value(values[usize::from(*state.read(cx))])
                    .on_change(move |value, _, cx| {
                        state.update(cx, |selected, cx| {
                            *selected = value.as_ref() == values[1];
                            cx.notify();
                        })
                    }),
            ),
        )
}

const LOCATIONS: [&str; 5] = ["Region", "Country", "City", "District", "Street"];

fn documentation_items() -> impl Iterator<Item = BreadcrumbItem> {
    ["uikit", "components", "Breadcrumbs"]
        .into_iter()
        .map(BreadcrumbItem::new)
}

struct BreadcrumbsDemo {
    clicked: Option<usize>,
    trail_width: Pixels,
}

impl Render for BreadcrumbsDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let clicked = self.clicked;
        let trail_width = self.trail_width;
        v_flex()
            .gap(px(8.0))
            .child(
                Text::new("Events")
                    .variant(TextVariant::Subheader1)
                    .color(TextColor::Secondary),
            )
            .child(
                Breadcrumbs::new("gallery-breadcrumbs-events")
                    .items(location_items())
                    .on_action(cx.listener(|this, index: &usize, _, cx| {
                        this.clicked = Some(*index);
                        cx.notify();
                    })),
            )
            .child(
                Text::new(match clicked {
                    Some(index) => format!("You clicked item index: {index}"),
                    None => "Click an item to see the event".to_string(),
                })
                .color(TextColor::Hint),
            )
            .child(label("Root context"))
            .child(
                h_flex()
                    .gap(px(4.0))
                    .children([200.0, 300.0, 430.0].map(|width| {
                        Button::new(format!("breadcrumb-width-{width}"))
                            .size(ButtonSize::S)
                            .label(format!("{width} px"))
                            .selected(trail_width == px(width))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.trail_width = px(width);
                                cx.notify();
                            }))
                    })),
            )
            .child(
                div().w(trail_width).p(px(2.0)).child(
                    Breadcrumbs::new("gallery-breadcrumbs-root")
                        .show_root(true)
                        .items(root_items())
                        .on_action(cx.listener(|this, index: &usize, _, cx| {
                            this.clicked = Some(*index);
                            cx.notify();
                        })),
                ),
            )
            .child(label("Right to left"))
            .child(
                ThemeProvider::new(cx.theme().clone())
                    .id("gallery-breadcrumbs-rtl")
                    .direction(Direction::Rtl)
                    .w(trail_width)
                    .p(px(2.0))
                    .child(
                        Breadcrumbs::new("gallery-breadcrumbs-rtl-root")
                            .show_root(true)
                            .separator("›")
                            .items(root_items())
                            .on_action(cx.listener(|this, index: &usize, _, cx| {
                                this.clicked = Some(*index);
                                cx.notify();
                            })),
                    ),
            )
    }
}

fn location_items() -> Vec<BreadcrumbItem> {
    LOCATIONS.into_iter().map(BreadcrumbItem::new).collect()
}

fn root_items() -> impl Iterator<Item = BreadcrumbItem> {
    ["Home", "Trendy", "March 2020 Assets", "Winter", "Holiday"]
        .into_iter()
        .map(BreadcrumbItem::new)
}

fn label(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader1)
        .color(TextColor::Secondary)
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-breadcrumbs", cx, |_window, _cx| BreadcrumbsDemo {
        clicked: None,
        trail_width: px(200.0),
    });

    v_flex()
        .gap(px(24.0))
        .child(demo)
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Default"))
                .child(Breadcrumbs::new("gallery-breadcrumbs-default").items(location_items())),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Separator"))
                .child(
                    Breadcrumbs::new("gallery-breadcrumbs-sep-1")
                        .separator("›")
                        .items(location_items()),
                )
                .child(
                    Breadcrumbs::new("gallery-breadcrumbs-sep-2")
                        .separator("—")
                        .items(location_items()),
                )
                .child(
                    Breadcrumbs::new("gallery-breadcrumbs-sep-3")
                        .separator(BreadcrumbSeparator::Icon(IconName::ChevronRight))
                        .items(location_items()),
                ),
        )
        .child(
            v_flex().gap(px(8.0)).child(label("With icons")).child(
                Breadcrumbs::new("gallery-breadcrumbs-icons")
                    .item(BreadcrumbItem::new("uikit").icon(IconName::House))
                    .item(BreadcrumbItem::new("components").icon(IconName::Flame))
                    .item(BreadcrumbItem::new("Breadcrumbs").icon(IconName::Rocket)),
            ),
        )
        .child(
            v_flex().gap(px(8.0)).child(label("Disabled items")).child(
                Breadcrumbs::new("gallery-breadcrumbs-disabled")
                    .item(BreadcrumbItem::new("Region"))
                    .item(BreadcrumbItem::new("Country").disabled(true))
                    .item(BreadcrumbItem::new("City"))
                    .item(BreadcrumbItem::new("District").disabled(true))
                    .item(BreadcrumbItem::new("Street")),
            ),
        )
        .child(
            v_flex().gap(px(8.0)).child(label("End content")).child(
                Breadcrumbs::new("gallery-breadcrumbs-end-content")
                    .items(location_items())
                    .end_content(
                        h_flex()
                            .items_center()
                            .gap(px(4.0))
                            .pl(px(4.0))
                            .child(Button::new("end-1").label("Test1").size(ButtonSize::S))
                            .child(Button::new("end-2").label("Test2").size(ButtonSize::S)),
                    ),
            ),
        )
}
