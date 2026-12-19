//! Gallery section: Menu.
//!
//! Mirrors the Gravity UI Storybook "Menu" stories: the `s`/`m`/`l`/`xl` sizes, icons, hotkeys,
//! dividers, item themes, disabled and selected rows, groups, and the `DropdownMenu` presentation
//! (a trigger with an anchored popup). Selection is controlled by this section's demo entity.

use gpui::{
    AnyElement, App, Bounds, Context, IntoElement, MouseButton, Pixels, Render, SharedString,
    Window, div, prelude::*, px, size,
};

use gravity_uikit::popup::PopupPlacement;
use gravity_uikit::prelude::*;
use gravity_uikit::{
    Button, ButtonView, DropdownMenu, Hotkey, IconName, Label, Menu, MenuGroup, MenuItem,
    MenuItemTheme, MenuSize, MenuTrigger, Modal, Popup, Sheet, Switch,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "icon-story",
        title: "Icon",
    },
    ExampleInfo {
        id: "full-featured",
        title: "Full Featured",
    },
    ExampleInfo {
        id: "context",
        title: "Context",
    },
    ExampleInfo {
        id: "inside-sheet",
        title: "Inside Sheet",
    },
    ExampleInfo {
        id: "selection",
        title: "Selection",
    },
    ExampleInfo {
        id: "links",
        title: "Links",
    },
    ExampleInfo {
        id: "inside-popup",
        title: "Inside Popup",
    },
    ExampleInfo {
        id: "inside-modal",
        title: "Inside Modal",
    },
];

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> AnyElement {
    match id {
        "default" => default_menu(id).into_any_element(),
        "icon-story" => icon_menu().into_any_element(),
        "full-featured" => full_featured().into_any_element(),
        "links" => links(window, cx).into_any_element(),
        "context" => window
            .use_keyed_state("menu-context-story", cx, |_, _| ContextStory::default())
            .into_any_element(),
        "inside-sheet" => inside_sheet(window, cx).into_any_element(),
        "selection" => selection(window, cx).into_any_element(),
        "inside-popup" => inside_popup().into_any_element(),
        "inside-modal" => inside_modal().into_any_element(),
        _ => unreachable!(),
    }
}

fn default_menu(id: &'static str) -> DropdownMenu {
    DropdownMenu::new(id)
        .trigger_button(MenuTrigger::new(format!("{id}-action-trigger")))
        .items([
            MenuItem::new("copy", "Copy"),
            MenuItem::new("move", "Move"),
            MenuItem::new("delete", "Delete").theme(MenuItemTheme::Danger),
        ])
}

fn icon_menu() -> DropdownMenu {
    DropdownMenu::new("icon-story")
        .trigger_button(MenuTrigger::new("icon-story-action-trigger"))
        .items(icon_items())
}

fn full_featured() -> DropdownMenu {
    DropdownMenu::new("full-featured")
        .trigger_button(MenuTrigger::new("full-featured-action-trigger"))
        .menu(story_full_menu("featured-menu", true))
}

fn links(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fragment = window.use_keyed_state("menu-links-fragment", cx, |_, _| None::<SharedString>);
    let current = fragment.read(cx).clone();
    let link = |id: &'static str, label: &'static str, icon| {
        let fragment = fragment.clone();
        let href = SharedString::from(format!("#{id}"));
        MenuItem::new(id, label)
            .icon(icon)
            .href(href.clone())
            .on_click(move |_, window, cx| {
                window.prevent_default();
                fragment.update(cx, |current, cx| {
                    *current = Some(href.clone());
                    cx.notify();
                });
            })
    };
    h_flex()
        .items_center()
        .gap_2()
        .child(
            DropdownMenu::new("links")
                .trigger_button(MenuTrigger::new("links-action-trigger"))
                .items([
                    link("mail", "Mail", IconName::Envelope),
                    link("sms", "SMS", IconName::Smartphone).disabled(true),
                    link("telegram", "Telegram", IconName::LogoTelegram),
                ]),
        )
        .when_some(current, |row, href| row.child(Text::new(href)))
}

fn inside_sheet(window: &mut Window, cx: &mut App) -> Sheet {
    let open = window.use_keyed_state("menu-sheet-open", cx, |_, _| true);
    Sheet::new("menu-sheet")
        .open(*open.read(cx))
        .on_close(move |_, cx| {
            open.update(cx, |open, cx| {
                *open = false;
                cx.notify();
            })
        })
        .child(story_full_menu("menu-sheet-inline", false))
}

fn selection(window: &mut Window, cx: &mut App) -> DropdownMenu {
    let selected =
        window.use_keyed_state("menu-selection-story", cx, |_, _| SharedString::from("row"));
    let value = selected.read(cx).clone();
    DropdownMenu::new("menu-selection")
        .trigger_outline(cx.theme().radius.xs)
        .trigger(
            Label::new("menu-direction-label")
                .content("Direction")
                .value(if value == "row" { "Row" } else { "Column" }),
        )
        .items(direction_items(&value))
        .on_select(move |value, _, cx| {
            selected.update(cx, |selection, cx| {
                *selection = value;
                cx.notify();
            });
        })
}

fn inside_popup() -> Popup {
    Popup::new("menu-parent-popup")
        .trigger(Text::new("\u{a0}"))
        .open(true)
        .focus_on_open(false)
        .child(nested_dropdown("inside-popup"))
}

fn inside_modal() -> Modal {
    Modal::new("menu-parent-modal")
        .open(true)
        .child(nested_dropdown("inside-modal"))
}

fn story_full_menu(id: &'static str, submenus: bool) -> Menu {
    let menu = Menu::new(id).items(full_featured_items()).divider().item(
        MenuItem::new("delete", "Delete")
            .icon(IconName::TrashBin)
            .theme(MenuItemTheme::Danger),
    );
    if submenus {
        menu.divider().items(submenu_items())
    } else {
        menu
    }
}

fn nested_dropdown(id: &'static str) -> gpui::Div {
    div().p(px(10.0)).child(default_menu(id))
}

#[derive(Default)]
struct ContextStory {
    anchor: Option<Bounds<Pixels>>,
    open: bool,
}

impl Render for ContextStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let border = cx.theme().color.line_focus;
        div()
            .min_w_0()
            .w((window.viewport_size().width - px(16.)).clamp(px(0.), px(304.)))
            .max_w_full()
            .child(
                h_flex()
                    .id("menu-context-story-area")
                    .debug_selector(|| "context-target".into())
                    .w_full()
                    .h(px(304.0))
                    .items_center()
                    .justify_center()
                    .border_2()
                    .border_dashed()
                    .border_color(border)
                    .rounded(px(12.0))
                    .px(px(8.))
                    .text_center()
                    .whitespace_normal()
                    .child(
                        div()
                            .min_w_0()
                            .max_w_full()
                            .child(Text::new("Right click in the area to open the menu")),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                            this.anchor = Some(Bounds::new(
                                event.position,
                                size(Pixels::ZERO, Pixels::ZERO),
                            ));
                            this.open = true;
                            cx.notify();
                        }),
                    ),
            )
            .when_some(self.anchor, |story, anchor| {
                story.child(
                    DropdownMenu::new("menu-context-story-dropdown")
                        .anchor_to(anchor)
                        .open(self.open)
                        .menu(story_full_menu("menu-context-items", true))
                        .on_open_change(cx.processor(|this: &mut ContextStory, open, _, cx| {
                            this.open = open;
                            cx.notify();
                        })),
                )
            })
    }
}

/// The state of the section: which menu row is selected, and the last activated row.
struct MenuDemo {
    selected: SharedString,
    last_action: SharedString,
    direction_open: bool,
    keep_direction_open: bool,
    context_anchor: Option<Bounds<Pixels>>,
    context_open: bool,
}

impl MenuDemo {
    fn new() -> Self {
        Self {
            selected: "row".into(),
            last_action: "—".into(),
            direction_open: false,
            keep_direction_open: false,
            context_anchor: None,
            context_open: false,
        }
    }
}

fn caption(text: &'static str) -> Text {
    Text::new(text)
        .variant(TextVariant::Subheader3)
        .color(TextColor::Secondary)
}

fn icon_items() -> [MenuItem; 3] {
    [
        MenuItem::new("copy", "Copy").icon(IconName::Copy),
        MenuItem::new("move", "Move").icon(IconName::ArrowsExpand),
        MenuItem::new("delete", "Delete")
            .icon(IconName::TrashBin)
            .theme(MenuItemTheme::Danger),
    ]
}

fn full_featured_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("undo", "Undo")
            .icon(IconName::ArrowRotateLeft)
            .arrow(Hotkey::new("mod z")),
        MenuItem::new("redo", "Redo")
            .icon(IconName::ArrowRotateRight)
            .arrow(Hotkey::new("mod y"))
            .disabled(true),
        MenuItem::new("cut", "Cut")
            .icon(IconName::Scissors)
            .arrow(Hotkey::new("mod x")),
    ]
}

fn submenu_items() -> [MenuItem; 2] {
    [
        MenuItem::new("copy-as", "Copy as").submenu(
            Menu::new("copy-formats").items([
                MenuItem::new("text", "Text").icon(IconName::Text),
                MenuItem::new("video", "Video").icon(IconName::Video),
                MenuItem::new("image", "Image")
                    .icon(IconName::Picture)
                    .submenu(Menu::new("image-formats").items([
                        MenuItem::new("png", ".png"),
                        MenuItem::new("jpg", ".jpg"),
                        MenuItem::new("svg", ".svg"),
                        MenuItem::new("gif", ".gif"),
                    ])),
                MenuItem::new("audio", "Audio").icon(IconName::MusicNote),
            ]),
        ),
        MenuItem::new("share", "Share")
            .icon(IconName::ArrowShapeTurnUpRight)
            .submenu(Menu::new("share-options").items([
                MenuItem::new("mail", "Mail").icon(IconName::Envelope),
                MenuItem::new("telegram", "Telegram").icon(IconName::LogoTelegram),
            ])),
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
        let mut sizes_row = h_flex().items_start().flex_wrap().gap(px(28.0));
        for size in MenuSize::ALL {
            sizes_row = sizes_row.child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption(size.name()))
                    .child(card(
                        div().w(px(170.0)).child(
                            Menu::new(format!("menu-size-{}", size.name()))
                                .size(size)
                                .items(icon_items())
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
            .trigger_button(MenuTrigger::new("menu-dropdown-closed-trigger"))
            .items(icon_items())
            .on_select(
                cx.processor(|this: &mut MenuDemo, id: SharedString, _window, cx| {
                    this.last_action = id.clone();
                    cx.notify();
                }),
            );

        let dropdown_open = DropdownMenu::new("menu-dropdown-open")
            .trigger_button(MenuTrigger::new("menu-dropdown-open-trigger").vertical())
            .items(full_featured_items())
            .divider()
            .item(
                MenuItem::new("delete", "Delete")
                    .icon(IconName::TrashBin)
                    .theme(MenuItemTheme::Danger),
            )
            .divider()
            .items(submenu_items())
            .default_open(true)
            .on_select(
                cx.processor(|this: &mut MenuDemo, id: SharedString, _window, cx| {
                    this.last_action = id.clone();
                    cx.notify();
                }),
            );

        let dropdown_label = DropdownMenu::new("menu-dropdown-label")
            .trigger_button(
                Button::new("menu-dropdown-label-trigger")
                    .label("Direction")
                    .view(ButtonView::Outlined),
            )
            .items(direction_items(&selected))
            .selected(Some(selected.clone()))
            .placement(PopupPlacement::BottomStart)
            .open(self.direction_open)
            .on_open_change(cx.processor(|this: &mut MenuDemo, open, _, cx| {
                if open || !this.keep_direction_open {
                    this.direction_open = open;
                    cx.notify();
                }
            }))
            .on_select(
                cx.processor(|this: &mut MenuDemo, id: SharedString, _window, cx| {
                    this.selected = id.clone();
                    this.last_action = id.clone();
                    cx.notify();
                }),
            );

        let keep_direction_open = Switch::new("keep-direction-menu-open")
            .label("Keep Direction menu open")
            .checked(self.keep_direction_open)
            .on_update(cx.processor(|this: &mut MenuDemo, checked, _, cx| {
                this.keep_direction_open = checked;
                if !checked {
                    this.direction_open = false;
                }
                cx.notify();
            }));

        let rtl_dropdown = ThemeProvider::new(theme.clone())
            .id("menu-rtl-provider")
            .direction(Direction::Rtl)
            .flex()
            .flex_col()
            .items_end()
            .gap(px(6.0))
            .w(px(260.0))
            .max_w_full()
            .child(caption("Right-to-left menus"))
            .child(
                DropdownMenu::new("menu-dropdown-rtl")
                    .trigger_button(MenuTrigger::new("menu-dropdown-rtl-trigger").label("Actions"))
                    .items(full_featured_items())
                    .divider()
                    .items(submenu_items())
                    .on_select(
                        cx.processor(|this: &mut MenuDemo, id: SharedString, _, cx| {
                            this.last_action = id;
                            cx.notify();
                        }),
                    ),
            );

        let dropdowns = h_flex()
            .items_start()
            .flex_wrap()
            .gap(px(24.0))
            .child(
                v_flex()
                    .w(px(440.0))
                    .max_w_full()
                    .gap(px(6.0))
                    .child(caption("Nested menus"))
                    .child(dropdown_open)
                    .child(div().h(px(216.0))),
            )
            .child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption("DropdownMenu"))
                    .child(
                        h_flex()
                            .gap(px(20.0))
                            .items_center()
                            .child(dropdown_closed)
                            .child(dropdown_label),
                    )
                    .child(keep_direction_open),
            )
            .child(rtl_dropdown);

        let context = v_flex()
            .gap(px(6.0))
            .child(caption("Context menu"))
            .child(
                h_flex()
                    .id("menu-context-area")
                    .w(px(300.0))
                    .max_w_full()
                    .h(px(300.0))
                    .items_center()
                    .justify_center()
                    .border_2()
                    .border_dashed()
                    .border_color(theme.color.line_focus)
                    .rounded(px(12.0))
                    .px(px(8.))
                    .text_center()
                    .whitespace_normal()
                    .child(
                        div()
                            .min_w_0()
                            .max_w_full()
                            .child(Text::new("Right click in the area to open the menu")),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                            this.context_anchor = Some(Bounds::new(
                                event.position,
                                size(Pixels::ZERO, Pixels::ZERO),
                            ));
                            this.context_open = true;
                            cx.notify();
                        }),
                    ),
            )
            .when_some(self.context_anchor, |context, anchor| {
                context.child(
                    DropdownMenu::new("menu-context")
                        .anchor_to(anchor)
                        .open(self.context_open)
                        .items(full_featured_items())
                        .divider()
                        .item(
                            MenuItem::new("delete", "Delete")
                                .icon(IconName::TrashBin)
                                .theme(MenuItemTheme::Danger),
                        )
                        .divider()
                        .items(submenu_items())
                        .on_open_change(cx.processor(|this: &mut MenuDemo, open, _, cx| {
                            this.context_open = open;
                            cx.notify();
                        }))
                        .on_select(
                            cx.processor(|this: &mut MenuDemo, id: SharedString, _, cx| {
                                this.last_action = id;
                                cx.notify();
                            }),
                        ),
                )
            });

        v_flex()
            .gap(px(24.0))
            .child(dropdowns)
            .child(context)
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
                    )
                    .child(
                        v_flex()
                            .gap(px(6.0))
                            .child(caption("Scrollable menu"))
                            .child(card(
                                div().w(px(240.0)).child(
                                    Menu::new("menu-scrollable")
                                        .max_height(px(144.0))
                                        .items((1..=16).map(|index| {
                                            MenuItem::new(
                                                format!("action-{index}"),
                                                format!("Action {index}"),
                                            )
                                            .disabled(index == 2)
                                        }))
                                        .on_select(cx.processor(
                                            |this: &mut MenuDemo, id: SharedString, _, cx| {
                                                this.last_action = id;
                                                cx.notify();
                                            },
                                        )),
                                ),
                            )),
                    ),
            )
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

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn context_menu_fits_the_canvas_and_opens_at_the_pointer(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(|cx| {
        gravity_uikit::set_motion_preference(cx, gravity_uikit::MotionPreference::Reduced)
    });
    let (story, cx) = cx.add_window_view(|_, _| ContextStory::default());
    for width in [520., 240.] {
        cx.simulate_resize(size(px(width), px(420.)));
        cx.run_until_parked();
        let target = cx.debug_bounds("context-target").unwrap();
        assert_eq!(target.size.width, px((width - 16.).min(304.)));
        assert_eq!(target.size.height, px(304.));
    }
    let point = gpui::point(px(32.), px(60.));
    cx.simulate_mouse_down(point, MouseButton::Right, Default::default());
    cx.simulate_mouse_up(point, MouseButton::Right, Default::default());
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(story.read(cx).anchor.unwrap().origin, point));
    assert!(cx.debug_bounds("menu-row-undo").is_some());
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(cx.debug_bounds("menu-row-undo").is_none());
}
