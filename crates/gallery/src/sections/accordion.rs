//! Gallery section: Accordion.
//!
//! Mirrors the Gravity UI Storybook "Accordion" stories: default, playground, sizes, views,
//! multiple expansion, disabled items and custom summaries.

use gpui::{App, Context, IntoElement, Render, SharedString, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Accordion, AccordionArrowPosition, AccordionItem, AccordionSize, AccordionView,
};

struct AccordionDemo {
    expanded: Vec<SharedString>,
}

impl Render for AccordionDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let expanded = self.expanded.clone();
        v_flex()
            .gap(px(8.0))
            .child(
                Text::new("Multiple (controlled)")
                    .variant(TextVariant::Subheader1)
                    .color(TextColor::Secondary),
            )
            .child(
                Accordion::new("gallery-accordion-multiple")
                    .multiple(true)
                    .expanded(expanded)
                    .on_change(cx.listener(|this, keys: &[SharedString], _, cx| {
                        this.expanded = keys.to_vec();
                        cx.notify();
                    }))
                    .item(AccordionItem::new("one", "Item 1").child("Content of the first item."))
                    .item(AccordionItem::new("two", "Item 2").child("Content of the second item."))
                    .item(AccordionItem::new("three", "Item 3").child("Content of the third item."))
                    .item(
                        AccordionItem::new("four", "Item 4").child("Content of the fourth item."),
                    ),
            )
    }
}

fn label(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader1)
        .color(TextColor::Secondary)
}

fn accordion(id: &'static str) -> Accordion {
    Accordion::new(id)
        .item(
            AccordionItem::new("item-1", "Accordion header 1")
                .child("Content of the first accordion item."),
        )
        .item(
            AccordionItem::new("item-2", "Accordion header 2")
                .child("Content of the second accordion item."),
        )
        .item(
            AccordionItem::new("item-3", "Accordion header 3")
                .child("Content of the third accordion item."),
        )
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-accordion", cx, |_window, _cx| AccordionDemo {
        expanded: vec!["one".into()],
    });

    let size_accordion = |id: &'static str, size: AccordionSize| {
        v_flex().gap(px(8.0)).child(label(size.name())).child(
            Accordion::new(id)
                .size(size)
                .item(
                    AccordionItem::new("settings", "Settings Configuration").child(Text::new(
                        "Configure your application settings and preferences.",
                    )),
                )
                .item(
                    AccordionItem::new("users", "User Management")
                        .child(Text::new("Manage users, roles, and permissions.")),
                ),
        )
    };

    v_flex()
        .gap(px(24.0))
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Default"))
                .child(accordion("gallery-accordion-default")),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Expanded (controlled value)"))
                .child(accordion("gallery-accordion-expanded").expanded(["item-2"])),
        )
        .child(
            v_flex().gap(px(8.0)).child(label("Disabled item")).child(
                Accordion::new("gallery-accordion-disabled")
                    .expanded(["first"])
                    .item(
                        AccordionItem::new("first", "First Item")
                            .child("Content of the first item."),
                    )
                    .item(
                        AccordionItem::new("second", "Second Item (disabled)")
                            .disabled(true)
                            .child("Content of the second item."),
                    )
                    .item(
                        AccordionItem::new("third", "Third Item")
                            .child("Content of the third item."),
                    ),
            ),
        )
        .child(demo)
        .child(
            h_flex()
                .items_start()
                .gap(px(40.0))
                .child(
                    v_flex()
                        .gap(px(8.0))
                        .w(px(520.0))
                        .child(label("View: solid"))
                        .child(accordion("gallery-accordion-solid")),
                )
                .child(
                    v_flex()
                        .gap(px(8.0))
                        .w(px(520.0))
                        .child(label("View: top-bottom"))
                        .child(
                            accordion("gallery-accordion-top-bottom")
                                .view(AccordionView::TopBottom),
                        ),
                ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Size"))
                .child(size_accordion("gallery-accordion-size-m", AccordionSize::M))
                .child(size_accordion("gallery-accordion-size-l", AccordionSize::L))
                .child(size_accordion(
                    "gallery-accordion-size-xl",
                    AccordionSize::Xl,
                )),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label(
                    "Custom summary (description and icon, arrow position start)",
                ))
                .child(
                    Accordion::new("gallery-accordion-custom")
                        .arrow_position(AccordionArrowPosition::Start)
                        .expanded(["notifications"])
                        .item(
                            AccordionItem::new("notifications", "Notifications")
                                .description("Email, push and in-app notifications")
                                .icon(IconName::Bell)
                                .child("Notification preferences."),
                        ),
                ),
        )
}
