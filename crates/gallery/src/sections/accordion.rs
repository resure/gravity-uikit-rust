use gpui::{App, IntoElement, SharedString, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::direction;
use gravity_uikit::{
    Accordion, AccordionArrowPosition, AccordionItem, AccordionSize, AccordionView, Button,
    ButtonSize, ButtonWidth, Icon,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "playground",
        title: "Playground",
    },
    ExampleInfo {
        id: "disabled",
        title: "Disabled",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "multiple",
        title: "Multiple",
    },
    ExampleInfo {
        id: "view",
        title: "View",
    },
    ExampleInfo {
        id: "with-custom-summary",
        title: "With Custom Summary",
    },
];

fn label(text: impl Into<SharedString>) -> impl IntoElement {
    Text::new(text).variant(TextVariant::Body3)
}

fn item(id: impl Into<SharedString>, title: impl Into<SharedString>) -> AccordionItem {
    AccordionItem::new(id, title).keep_mounted(true)
}

fn settings_accordion(id: &'static str, size: AccordionSize) -> Accordion {
    Accordion::new(id)
        .size(size)
        .default_expanded([] as [&str; 0])
        .item(item("settings", "Settings Configuration").child(Text::new(
            "Configure your application settings and preferences.",
        )))
        .item(
            item("users", "User Management")
                .child(Text::new("Manage users, roles, and permissions.")),
        )
}

fn numbered_items() -> impl Iterator<Item = AccordionItem> {
    (1..=4).map(|index| {
        let label = format!("Item {index}");
        item(index.to_string(), label.clone()).child(label)
    })
}

fn defaults() -> Accordion {
    Accordion::new("gallery-accordion-default")
        .default_expanded([] as [&str; 0])
        .item(item("item-1", "Accordion header 1").child("Content of the first accordion item."))
        .item(item("item-2", "Accordion header 2").child("Content of the second accordion item."))
        .item(item("item-3", "Accordion header 3").child("Content of the third accordion item."))
}

fn playground() -> Accordion {
    Accordion::new("gallery-accordion-playground")
        .default_expanded(["settings"])
        .item(
            item("settings", "Settings").child(
                v_flex()
                    .gap(px(8.0))
                    .child("Configure various application settings here.")
                    .child(
                        Button::new("gallery-accordion-save")
                            .size(ButtonSize::S)
                            .width(ButtonWidth::Max)
                            .label("Save Settings"),
                    ),
            ),
        )
        .item(
            item("notifications", "Notifications")
                .child("Manage notification preferences and settings."),
        )
        .item(item("security", "Security").child("Security and privacy configuration options."))
}

fn disabled() -> Accordion {
    Accordion::new("gallery-accordion-disabled")
        .default_expanded(["first"])
        .item(item("first", "First Item").child("Content of the first accordion item."))
        .item(
            item("second", "Second Item (Disabled)")
                .disabled(true)
                .child("Content of the second accordion item."),
        )
        .item(item("third", "Third Item").child("Content of the third accordion item."))
}

fn custom(expanded: bool) -> Accordion {
    Accordion::new("gallery-accordion-custom")
        .default_expanded(["custom"].into_iter().filter(|_| expanded))
        .item(
            AccordionItem::new("custom", "Custom Summary Button")
                .custom_summary(
                    Button::new("gallery-accordion-custom-visual")
                        .view(ButtonView::Flat)
                        .width(ButtonWidth::Max)
                        .focusable(false)
                        .start_icon(Icon::new(IconName::Check).size(px(14.0)))
                        .label("Custom Summary Button"),
                )
                .child(Text::new(
                    "Content with custom summary using Accordion.Summary component.",
                )),
        )
        .item(
            item("regular", "Regular Summary")
                .child(Text::new("Content with regular summary prop.")),
        )
}

fn sizes() -> impl IntoElement {
    v_flex().gap(px(16.0)).children(
        [
            ("gallery-accordion-size-m", "Size M", AccordionSize::M),
            ("gallery-accordion-size-l", "Size L", AccordionSize::L),
            ("gallery-accordion-size-xl", "Size XL", AccordionSize::Xl),
        ]
        .map(|(id, name, size)| {
            v_flex()
                .gap(px(16.0))
                .child(label(name))
                .child(settings_accordion(id, size))
        }),
    )
}

fn multiple() -> Accordion {
    Accordion::new("gallery-accordion-multiple")
        .multiple(true)
        .default_expanded([] as [&str; 0])
        .items(numbered_items())
}

fn views(rtl: bool, label_views: bool) -> gpui::Div {
    h_flex()
        .when(rtl, |views| views.flex_row_reverse())
        .items_start()
        .gap(px(40.0))
        .children(
            [
                ("gallery-accordion-solid", AccordionView::Solid),
                ("gallery-accordion-top-bottom", AccordionView::TopBottom),
            ]
            .map(|(id, view)| {
                v_flex()
                    .w_auto()
                    .gap(px(8.0))
                    .when(label_views, |column| column.child(label(view.name())))
                    .child(
                        Accordion::new(id)
                            .size(AccordionSize::L)
                            .view(view)
                            .default_expanded([] as [&str; 0])
                            .items(numbered_items()),
                    )
            }),
        )
}

pub fn example(id: &'static str, _: &mut Window, cx: &mut App) -> gpui::Div {
    let story = v_flex().w_full();
    match id {
        "default" => story.child(defaults()),
        "playground" => story.child(playground()),
        "disabled" => story.child(disabled()),
        "size" => story.child(sizes()),
        "multiple" => story.child(multiple()),
        "view" => story.child(views(direction(cx).is_rtl(), false)),
        "with-custom-summary" => story.child(custom(false)),
        _ => unreachable!(),
    }
}

pub fn section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    v_flex()
        .gap(px(24.0))
        .child(defaults())
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Playground"))
                .child(playground()),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Disabled"))
                .child(disabled()),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Custom summary"))
                .child(custom(true)),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Multiple"))
                .child(multiple()),
        )
        .child(views(direction(cx).is_rtl(), true))
        .child(sizes())
        .child(
            v_flex().gap(px(8.0)).child(label("Arrow start")).child(
                settings_accordion("gallery-accordion-arrow-start", AccordionSize::M)
                    .arrow_position(AccordionArrowPosition::Start),
            ),
        )
}
