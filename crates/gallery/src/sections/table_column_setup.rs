use gpui::{App, Context, IntoElement, Render, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    TableColumnSetup, TableColumnSetupItem, TableColumnSetupWidth, TableColumnSticky,
};

use super::{ExampleInfo, indicator_story_item, indicator_story_row};

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "sortable",
        title: "Sortable",
    },
    ExampleInfo {
        id: "with-sticky-columns",
        title: "With Sticky Columns",
    },
    ExampleInfo {
        id: "with-status",
        title: "With Status",
    },
    ExampleInfo {
        id: "immediate-mode",
        title: "Immediate Mode",
    },
    ExampleInfo {
        id: "disabled",
        title: "Disabled",
    },
    ExampleInfo {
        id: "with-custom-switcher",
        title: "With Custom Switcher",
    },
    ExampleInfo {
        id: "popup-width",
        title: "Popup Width",
    },
    ExampleInfo {
        id: "with-complex-titles",
        title: "With Complex Titles",
    },
    ExampleInfo {
        id: "playground",
        title: "Playground",
    },
];

fn basic_items() -> Vec<TableColumnSetupItem> {
    vec![
        TableColumnSetupItem::new("name", "Name")
            .selected(true)
            .required(true),
        TableColumnSetupItem::new("email", "Email").selected(true),
        TableColumnSetupItem::new("phone", "Phone"),
        TableColumnSetupItem::new("location", "Location").selected(true),
        TableColumnSetupItem::new("date", "Date Created"),
    ]
}

fn sticky_items() -> Vec<TableColumnSetupItem> {
    let mut items = basic_items();
    items[0].required = false;
    items[0].sticky = Some(TableColumnSticky::Start);
    items.insert(
        0,
        TableColumnSetupItem::new("checkbox", "Selection")
            .selected(true)
            .required(true)
            .sticky(TableColumnSticky::Start),
    );
    items.push(
        TableColumnSetupItem::new("actions", "Actions")
            .selected(true)
            .sticky(TableColumnSticky::End),
    );
    items
}

fn complex_items() -> Vec<TableColumnSetupItem> {
    vec![
        TableColumnSetupItem::new("name", "Name (Required)")
            .selected(true)
            .required(true)
            .render_title(|_| {
                h_flex()
                    .gap(px(3.0))
                    .child(Text::new("Name").weight(gpui::FontWeight::BOLD))
                    .child(Text::new("(Required)"))
                    .into_any_element()
            }),
        TableColumnSetupItem::new("email", "📧 Email Address").selected(true),
        TableColumnSetupItem::new("phone", "📞 Phone Number"),
        TableColumnSetupItem::new("location", "📍 Location").selected(true),
        TableColumnSetupItem::new("date", "Date Created").render_title(|_| {
            Text::new("Date Created")
                .color(TextColor::Secondary)
                .into_any_element()
        }),
    ]
}

fn playground_items() -> Vec<TableColumnSetupItem> {
    [
        ("id", "ID", true),
        ("name", "Full Name", true),
        ("firstName", "First Name", false),
        ("lastName", "Last Name", false),
        ("email", "Email Address", true),
        ("phone", "Phone Number", false),
        ("mobile", "Mobile Phone", false),
        ("address", "Address", false),
        ("city", "City", true),
        ("state", "State/Province", false),
        ("country", "Country", true),
        ("zipCode", "ZIP Code", false),
        ("company", "Company", false),
        ("position", "Position", false),
        ("department", "Department", false),
        ("salary", "Salary", false),
        ("startDate", "Start Date", true),
        ("endDate", "End Date", false),
        ("status", "Status", true),
        ("notes", "Notes", false),
    ]
    .into_iter()
    .map(|(id, title, checked)| {
        TableColumnSetupItem::new(id, title)
            .selected(checked)
            .required(id == "id")
    })
    .collect()
}

fn basic(id: impl Into<gpui::SharedString>) -> TableColumnSetup {
    TableColumnSetup::new(id).items(basic_items())
}

struct ImmediateDemo {
    items: Vec<TableColumnSetupItem>,
}

impl Render for ImmediateDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.items.iter().filter(|item| item.selected).count();
        let demo = cx.weak_entity();
        v_flex()
            .items_start()
            .gap(px(13.0))
            .pt(px(13.0))
            .child(Text::new(format!("Current selected columns: {count}")))
            .child(Text::new(
                "Changes are applied immediately without Apply button",
            ))
            .child(
                TableColumnSetup::new("column-setup-immediate")
                    .items(self.items.clone())
                    .hide_apply_button(true)
                    .on_update(move |items, _, cx| {
                        let _ = demo.update(cx, |demo, cx| {
                            demo.items = items;
                            cx.notify();
                        });
                    }),
            )
    }
}

fn sortable() -> TableColumnSetup {
    TableColumnSetup::new("column-setup-sortable")
        .items(basic_items())
        .sortable(true)
}

fn with_status() -> TableColumnSetup {
    TableColumnSetup::new("column-setup-status")
        .items(basic_items())
        .show_status(true)
}

fn disabled() -> TableColumnSetup {
    TableColumnSetup::new("column-setup-disabled")
        .items(basic_items())
        .disabled(true)
}

fn custom_switcher() -> TableColumnSetup {
    TableColumnSetup::new("column-setup-custom")
        .items(basic_items())
        .switcher(
            Button::new("column-setup-custom-trigger")
                .label("Configure Columns")
                .start_icon(IconName::Gear)
                .outlined(),
        )
}

fn popup_width(rtl: bool) -> gpui::Div {
    indicator_story_row(rtl).children(
        [
            ("default", "Default width", TableColumnSetupWidth::Default),
            (
                "custom",
                "Custom width (300px)",
                TableColumnSetupWidth::Fixed(px(300.0)),
            ),
            ("fit", "Fit width", TableColumnSetupWidth::Fit),
        ]
        .map(|(key, title, width)| {
            indicator_story_item(
                title,
                basic(format!("column-setup-width-{key}")).width(width),
                rtl,
            )
        }),
    )
}

fn playground() -> TableColumnSetup {
    TableColumnSetup::new("column-setup-playground")
        .items(playground_items())
        .sortable(true)
        .show_status(true)
        .width(TableColumnSetupWidth::Fixed(px(280.0)))
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> gpui::Div {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    let setup = match id {
        "default" => basic("column-setup-default"),
        "sortable" => sortable(),
        "with-sticky-columns" => TableColumnSetup::new("column-setup-sticky").items(sticky_items()),
        "with-status" => with_status(),
        "immediate-mode" => {
            return indicator_story_row(rtl).child(window.use_keyed_state(
                "column-setup-demo-immediate",
                cx,
                |_, _| ImmediateDemo {
                    items: basic_items(),
                },
            ));
        }
        "disabled" => disabled(),
        "with-custom-switcher" => custom_switcher(),
        "popup-width" => return popup_width(rtl),
        "with-complex-titles" => {
            TableColumnSetup::new("column-setup-complex").items(complex_items())
        }
        "playground" => playground(),
        _ => unreachable!(),
    };
    indicator_story_row(rtl).child(setup)
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    example("default", window, cx)
}
