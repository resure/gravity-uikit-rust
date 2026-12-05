//! Gallery section: Breadcrumbs.
//!
//! Mirrors the Gravity UI Storybook "Breadcrumbs" stories: default, events, separators, icons,
//! disabled items, root context (collapsed trail) and end content.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    BreadcrumbItem, BreadcrumbSeparator, Breadcrumbs, Button, ButtonSize, IconName,
};

struct BreadcrumbsDemo {
    clicked: Option<usize>,
}

impl Render for BreadcrumbsDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let clicked = self.clicked;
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
    }
}

fn location_items() -> Vec<BreadcrumbItem> {
    vec![
        BreadcrumbItem::new("Region"),
        BreadcrumbItem::new("Country"),
        BreadcrumbItem::new("City"),
        BreadcrumbItem::new("District"),
        BreadcrumbItem::new("Street"),
    ]
}

fn label(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader1)
        .color(TextColor::Secondary)
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-breadcrumbs", cx, |_window, _cx| BreadcrumbsDemo {
        clicked: None,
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
            v_flex()
                .gap(px(8.0))
                .child(label("With icons"))
                .child(
                    Breadcrumbs::new("gallery-breadcrumbs-icons")
                        .item(BreadcrumbItem::new("uikit").icon(IconName::House))
                        .item(BreadcrumbItem::new("components").icon(IconName::Flame))
                        .item(BreadcrumbItem::new("Breadcrumbs").icon(IconName::Rocket)),
                ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Disabled items"))
                .child(
                    Breadcrumbs::new("gallery-breadcrumbs-disabled")
                        .item(BreadcrumbItem::new("Region"))
                        .item(BreadcrumbItem::new("Country").disabled(true))
                        .item(BreadcrumbItem::new("City"))
                        .item(BreadcrumbItem::new("District").disabled(true))
                        .item(BreadcrumbItem::new("Street")),
                ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Root context (collapsed: showRoot + maxItems)"))
                .child(div().w(px(320.0)).child(
                    Breadcrumbs::new("gallery-breadcrumbs-root")
                        .show_root(true)
                        .max_items(3)
                        .items(location_items()),
                )),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("End content"))
                .child(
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
