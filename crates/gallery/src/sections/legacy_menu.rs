use gpui::{App, Div, HighlightStyle, SharedString, StyledText, Window, div, prelude::*, px};

use gravity_uikit::theme::direction;
use gravity_uikit::{
    ButtonSize, Dialog, DropdownMenu, Label, LabelTheme, Menu, MenuGroup, MenuItem, MenuItemTheme,
    MenuSize, prelude::*,
};

use super::ExampleInfo;

pub const MENU_EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "item-active",
        title: "Item Active",
    },
    ExampleInfo {
        id: "item-icon",
        title: "Item Icon",
    },
    ExampleInfo {
        id: "item-both-icons",
        title: "Item Both Icons",
    },
    ExampleInfo {
        id: "item-disabled",
        title: "Item Disabled",
    },
    ExampleInfo {
        id: "item-selected",
        title: "Item Selected",
    },
    ExampleInfo {
        id: "item-theme",
        title: "Item Theme",
    },
    ExampleInfo {
        id: "item-link",
        title: "Item Link",
    },
    ExampleInfo {
        id: "group",
        title: "Group",
    },
];

pub const DROPDOWN_EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "with-groups",
        title: "Options with groups",
    },
    ExampleInfo {
        id: "with-nested-items",
        title: "With nested items",
    },
    ExampleInfo {
        id: "with-nested-items-and-groups",
        title: "With nested items and groups",
    },
    ExampleInfo {
        id: "assorted",
        title: "Different options for each action",
    },
    ExampleInfo {
        id: "disabled",
        title: "Disabled",
    },
    ExampleInfo {
        id: "custom-icon",
        title: "Non-standard icon",
    },
    ExampleInfo {
        id: "switcher-theme",
        title: "Icon theme",
    },
    ExampleInfo {
        id: "text-switcher",
        title: "Overwritten switcher",
    },
    ExampleInfo {
        id: "label-switcher",
        title: "Status switch component",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "menu-size",
        title: "Menu Size",
    },
];

fn item(label: &'static str) -> MenuItem {
    MenuItem::new(label, label)
}

fn named_group(title: &'static str) -> MenuGroup {
    MenuGroup::new(title)
        .items(["One", "Two"].map(|word| MenuItem::new(format!("{title}: {word}"), word)))
}

pub fn menu_example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let mut menu = Menu::new("legacy-inline-menu").legacy_style();
    menu = match id {
        "default" => menu.items(["First", "Second"].map(item)),
        "item-active" => menu.items([item("First").active(true), item("Second"), item("Third")]),
        "item-icon" => menu.item(item("Settings").icon(IconName::Gear)),
        "item-both-icons" => menu.item(
            item("Settings")
                .icon(IconName::Gear)
                .arrow(Icon::new(IconName::CircleExclamationFill).size_16()),
        ),
        "item-disabled" => menu.items([
            item("First"),
            MenuItem::new("Second", "Second (unavailable)").disabled(true),
            item("Third"),
        ]),
        "item-selected" => {
            menu.items([item("First"), item("Second"), item("Third").selected(true)])
        }
        "item-theme" => menu.items([
            item("Normal"),
            item("Danger").theme(MenuItemTheme::Danger),
            item("Danger (disabled)")
                .theme(MenuItemTheme::Danger)
                .disabled(true),
        ]),
        "item-link" => menu.items([
            item("gravity-ui.com"),
            item("disabled gravity-ui.com").disabled(true),
        ]),
        "group" => menu
            .item(item("First"))
            .group(named_group("Group One"))
            .group(named_group("Group Two"))
            .item(item("Middle"))
            .group(named_group("Group Three"))
            .item(item("Last")),
        _ => unreachable!(),
    };

    let result = window.use_keyed_state("legacy-menu-result", cx, |_, _| None::<SharedString>);
    let message = result.read(cx).clone();
    let update = result.clone();
    let close = move |_: &mut Window, cx: &mut App| {
        result.update(cx, |text, cx| {
            *text = None;
            cx.notify();
        });
    };
    v_flex()
        .w_full()
        .child(menu.on_select(move |selected, _, cx| {
            if id == "item-link" {
                cx.open_url("https://gravity-ui.com");
            } else {
                update.update(cx, |text, cx| {
                    *text = Some(format!("{selected} item clicked").into());
                    cx.notify();
                });
            }
        }))
        .child(
            Dialog::new("legacy-menu-result-dialog")
                .open(message.is_some())
                .close_button(false)
                .width(px(320.0))
                .body(Text::new(message.unwrap_or_default()))
                .on_close(close.clone())
                .apply_button("OK", close),
        )
}

fn delete() -> MenuItem {
    item("Delete").theme(MenuItemTheme::Danger)
}

fn submenu(key: &'static str, rows: impl IntoIterator<Item = MenuItem>) -> Menu {
    Menu::new(key).legacy_style().items(rows)
}

fn nested() -> MenuItem {
    item("Other").submenu(submenu(
        "legacy-other",
        [
            item("Select").submenu(submenu("legacy-select-items", [item("One"), item("All")])),
            item("Copy"),
            item("Move to").submenu(submenu(
                "legacy-move-to",
                [item("Folder 1"), item("Folder 2")],
            )),
        ],
    ))
}

const STATUSES: [(&str, LabelTheme); 5] = [
    ("Open", LabelTheme::Normal),
    ("In progress", LabelTheme::Info),
    ("Needs info", LabelTheme::Warning),
    ("Success", LabelTheme::Success),
    ("Approval", LabelTheme::Danger),
];

fn dropdown_menu(id: &'static str, cx: &App) -> Menu {
    let menu = Menu::new("legacy-dropdown-rows").legacy_style();
    match id {
        "with-groups" => menu
            .items([delete(), item("Rename")])
            .divider()
            .items(["Call", "Send email"].map(item))
            .divider()
            .items(["Accept call", "Accept email"].map(item))
            .divider()
            .items(["Decline call", "Decline email"].map(item)),
        "with-nested-items" => menu.items([item("Edit"), delete(), nested()]),
        "with-nested-items-and-groups" => menu
            .item(item("Edit"))
            .divider()
            .items([delete(), nested()]),
        "assorted" => menu.items([
            item("I am an item"),
            item("I am disabled item").disabled(true),
            item("I am a link item").on_click(|_, _, cx| cx.open_url("https://gravity-ui.com")),
            item("I am magic item with React.Node").content(
                StyledText::new("I am magic item with React.Node").with_highlights([(
                    5..10,
                    HighlightStyle {
                        color: Some(cx.theme().color.text_utility_heavy.into()),
                        ..Default::default()
                    },
                )]),
            ),
        ]),
        "label-switcher" => menu.items(STATUSES.map(|(status, _)| item(status))),
        _ => menu.items([delete(), item("Rename")]),
    }
}

pub fn dropdown_example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let selection = window.use_keyed_state("legacy-dropdown-status", cx, |_, _| 0usize);
    let (status, theme) = STATUSES[*selection.read(cx)];
    let disabled = id == "disabled";
    let dropdown = DropdownMenu::new("legacy-dropdown");
    let dropdown = match id {
        "text-switcher" => dropdown.trigger_label("John Doe").trigger(
            div()
                .px(px(4.0))
                .text_variant(TextVariant::Body1, cx.theme())
                .font_weight(gpui::FontWeight::BOLD)
                .child("John Doe"),
        ),
        "label-switcher" => dropdown.trigger_label(status).trigger(
            Label::new("legacy-status-label")
                .theme(theme)
                .content(status),
        ),
        _ => dropdown.trigger_button(
            Button::new("legacy-dropdown-trigger")
                .view(ButtonView::Flat)
                .size(if id == "size" {
                    ButtonSize::Xl
                } else {
                    ButtonSize::M
                })
                .disabled(disabled)
                .accessibility_label("More actions")
                .start_icon(if id == "custom-icon" {
                    IconName::Bars
                } else {
                    IconName::Ellipsis
                }),
        ),
    };
    let menu_size = match id {
        "size" => MenuSize::Xl,
        "menu-size" => MenuSize::L,
        _ => MenuSize::M,
    };
    let width = match id {
        "with-groups" => 106.0,
        "with-nested-items" | "with-nested-items-and-groups" => 77.0,
        "assorted" => 226.0,
        "label-switcher" => 150.0,
        "size" => 90.0,
        "menu-size" => 82.0,
        _ => 74.0,
    };
    h_flex()
        .items_start()
        .when(direction(cx).is_rtl(), |row| row.flex_row_reverse())
        .child(
            dropdown
                .menu(dropdown_menu(id, cx))
                .size(menu_size)
                .width(px(width))
                .trigger_outline(cx.theme().radius.m)
                .disabled(disabled)
                .when(id == "label-switcher", |dropdown| {
                    dropdown.on_select(move |value, _, cx| {
                        if let Some(index) = STATUSES
                            .iter()
                            .position(|(status, _)| *status == value.as_ref())
                        {
                            selection.update(cx, |current, cx| {
                                *current = index;
                                cx.notify();
                            });
                        }
                    })
                }),
        )
}
