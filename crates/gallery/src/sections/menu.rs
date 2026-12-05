//! Gallery section: Menu.
//!
//! Mirrors the Gravity UI Storybook "Menu" stories: the `s`/`m`/`l`/`xl` sizes, icons, hotkeys,
//! dividers, item themes, disabled and selected rows, groups, and the `DropdownMenu` presentation
//! (a trigger with an anchored popup). Selection is controlled by this section's demo entity.

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::popup::PopupPlacement;
use gravity_uikit::prelude::*;
use gravity_uikit::{
    Button, ButtonView, DropdownMenu, IconName, Menu, MenuGroup, MenuItem, MenuItemTheme, MenuSize,
    MenuTrigger,
};

/// The state of the section: which menu row is selected, and the last activated row.
struct MenuDemo {
    selected: SharedString,
    last_action: SharedString,
}

impl MenuDemo {
    fn new() -> Self {
        Self {
            selected: "column".into(),
            last_action: "—".into(),
        }
    }
}

fn caption(text: &'static str) -> Text {
    Text::new(text)
        .variant(TextVariant::Subheader3)
        .color(TextColor::Secondary)
}

/// The three-row menu of the simple stories (`getSimpleMenuItems`).
fn simple_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("copy", "Copy").icon(IconName::Copy),
        MenuItem::new("move", "Move").icon(IconName::ArrowsExpand),
        MenuItem::new("delete", "Delete")
            .icon(IconName::TrashBin)
            .theme(MenuItemTheme::Danger),
    ]
}

/// The full-featured story's items, without the nested submenus (see the module docs of
/// `components/menu.rs` for that deviation).
fn full_featured_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("undo", "Undo")
            .icon(IconName::ArrowRotateLeft)
            .arrow(Text::new("⌘ Z").color(TextColor::Secondary)),
        MenuItem::new("redo", "Redo")
            .icon(IconName::ArrowRotateRight)
            .arrow(Text::new("⌘ Y").color(TextColor::Secondary))
            .disabled(true),
        MenuItem::new("cut", "Cut")
            .icon(IconName::Scissors)
            .arrow(Text::new("⌘ X").color(TextColor::Secondary)),
    ]
}

/// The direction menu of the "Selection" story.
fn direction_items(selected: &SharedString) -> Vec<MenuItem> {
    vec![
        MenuItem::new("row", "Row")
            .icon(IconName::LayoutRows3)
            .selected(selected == "row"),
        MenuItem::new("column", "Column")
            .icon(IconName::LayoutColumns3)
            .selected(selected == "column"),
    ]
}

impl Render for MenuDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let selected = self.selected.clone();
        let last_action = self.last_action.clone();

        // The row backgrounds of an inline menu are transparent (the web menu has no surface of
        // its own), so the demos sit on a `base-float` card like the menu's own popup surface.
        let card = |content: gpui::Div| {
            content
                .bg(theme.color.base_float)
                .rounded(theme.radius.m)
                .shadow(theme.shadows.float.clone())
        };

        // -- Sizes -------------------------------------------------------------------------
        let mut sizes_row = h_flex().items_start().gap(px(28.0));
        for size in MenuSize::ALL {
            sizes_row = sizes_row.child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption(size.name()))
                    .child(card(
                        div().w(px(170.0)).child(
                            Menu::new(format!("menu-size-{}", size.name()))
                                .size(size)
                                .items(simple_items())
                                .on_select(cx.processor(
                                    move |this: &mut MenuDemo, id: SharedString, _window, cx| {
                                        this.last_action =
                                            format!("{} ({})", id, size.name()).into();
                                        cx.notify();
                                    },
                                )),
                        ),
                    )),
            );
        }

        // -- Full featured: icons, hotkey arrows, disabled row and a divider -----------------
        let full_featured = card(
            div().w(px(240.0)).child(
                Menu::new("menu-full-featured")
                    .items(full_featured_items())
                    .divider()
                    .item(
                        MenuItem::new("delete", "Delete")
                            .icon(IconName::TrashBin)
                            .theme(MenuItemTheme::Danger),
                    )
                    .on_select(cx.processor(
                        |this: &mut MenuDemo, id: SharedString, _window, cx| {
                            this.last_action = id.clone();
                            cx.notify();
                        },
                    )),
            ),
        );

        // -- Item themes -------------------------------------------------------------------
        let themes = card(
            div().w(px(210.0)).child(
                Menu::new("menu-themes")
                    .items([
                        MenuItem::new("info", "Info").theme(MenuItemTheme::Info),
                        MenuItem::new("success", "Success").theme(MenuItemTheme::Success),
                        MenuItem::new("warning", "Warning").theme(MenuItemTheme::Warning),
                        MenuItem::new("danger", "Danger").theme(MenuItemTheme::Danger),
                        MenuItem::new("utility", "Utility").theme(MenuItemTheme::Utility),
                    ])
                    .on_select(cx.processor(
                        |this: &mut MenuDemo, id: SharedString, _window, cx| {
                            this.last_action = id.clone();
                            cx.notify();
                        },
                    )),
            ),
        );

        // -- Groups, dividers and a selected row --------------------------------------------
        let groups = card(
            div().w(px(240.0)).child(
                Menu::new("menu-groups")
                    .group(MenuGroup::new("Directions").items(direction_items(&selected)))
                    .divider()
                    .group(
                        MenuGroup::new("Other")
                            .item(MenuItem::new("other", "More actions…").icon(IconName::Ellipsis)),
                    )
                    .on_select(cx.processor(
                        |this: &mut MenuDemo, id: SharedString, _window, cx| {
                            this.selected = id.clone();
                            this.last_action = id.clone();
                            cx.notify();
                        },
                    )),
            ),
        );

        // -- DropdownMenu: closed + open ----------------------------------------------------
        let dropdown_closed = DropdownMenu::new("menu-dropdown-closed")
            .trigger(MenuTrigger::new("menu-dropdown-closed-trigger"))
            .items(simple_items())
            .on_select(
                cx.processor(|this: &mut MenuDemo, id: SharedString, _window, cx| {
                    this.last_action = id.clone();
                    cx.notify();
                }),
            );

        let dropdown_open = DropdownMenu::new("menu-dropdown-open")
            .trigger(MenuTrigger::new("menu-dropdown-open-trigger").vertical())
            .items(full_featured_items())
            .divider()
            .item(
                MenuItem::new("delete", "Delete")
                    .icon(IconName::TrashBin)
                    .theme(MenuItemTheme::Danger),
            )
            .width(px(220.0))
            .placement(PopupPlacement::BottomEnd)
            .default_open(true)
            .on_select(
                cx.processor(|this: &mut MenuDemo, id: SharedString, _window, cx| {
                    this.last_action = id.clone();
                    cx.notify();
                }),
            );

        let dropdown_label = DropdownMenu::new("menu-dropdown-label")
            .trigger(
                Button::new("menu-dropdown-label-trigger")
                    .label("Direction")
                    .view(ButtonView::Outlined),
            )
            .items(direction_items(&selected))
            .selected(Some(selected.clone()))
            .placement(PopupPlacement::BottomStart)
            .on_select(
                cx.processor(|this: &mut MenuDemo, id: SharedString, _window, cx| {
                    this.selected = id.clone();
                    this.last_action = id.clone();
                    cx.notify();
                }),
            );

        // Keep room for the open popup below its trigger.
        let dropdown_column = v_flex()
            .gap(px(16.0))
            .child(caption("DropdownMenu"))
            .child(
                h_flex()
                    .gap(px(20.0))
                    .items_center()
                    .child(dropdown_closed)
                    .child(dropdown_label),
            )
            .child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption("Open (full featured)"))
                    .child(dropdown_open),
            )
            .child(div().h(px(230.0)));

        v_flex()
            .gap(px(24.0))
            .child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption("Sizes s / m / l / xl"))
                    .child(sizes_row),
            )
            .child(
                h_flex()
                    .items_start()
                    .gap(px(32.0))
                    .child(
                        v_flex()
                            .gap(px(6.0))
                            .child(caption("Full featured"))
                            .child(full_featured),
                    )
                    .child(
                        v_flex()
                            .gap(px(6.0))
                            .child(caption("Item themes"))
                            .child(themes),
                    )
                    .child(
                        v_flex()
                            .gap(px(6.0))
                            .child(caption("Groups · dividers · selection"))
                            .child(groups),
                    ),
            )
            .child(
                h_flex()
                    .items_start()
                    .gap(px(48.0))
                    .child(dropdown_column)
                    .child(
                        v_flex()
                            .gap(px(6.0))
                            .child(caption("Separated rows"))
                            .child(card(
                                div().w(px(220.0)).child(
                                    Menu::new("menu-divider-only")
                                        .item(MenuItem::new("one", "First action"))
                                        .divider()
                                        .item(MenuItem::new("two", "Second action")),
                                ),
                            )),
                    ),
            )
            .child(
                Text::new(format!("Last activated row: {last_action}"))
                    .variant(TextVariant::Caption2)
                    .color(TextColor::Hint),
            )
    }
}

/// Renders the section content (the gallery wraps it with the section header).
pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-menu", cx, |_window, _cx| MenuDemo::new())
}
