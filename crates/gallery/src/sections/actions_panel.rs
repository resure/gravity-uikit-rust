use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::direction;
use gravity_uikit::{
    ActionsPanel, ActionsPanelAction, Button, ButtonSize, Icon, IconName, Menu, MenuItem,
    MenuItemTheme, MenuSize,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "with-icons",
        title: "With Icons",
    },
    ExampleInfo {
        id: "with-note",
        title: "With Note",
    },
    ExampleInfo {
        id: "groups",
        title: "Groups",
    },
    ExampleInfo {
        id: "submenu",
        title: "Submenu",
    },
];

struct ActionsPanelDemo {
    story: Option<&'static str>,
    preview_width: f32,
    last_action: Option<SharedString>,
}

impl ActionsPanelDemo {
    fn action(
        label: &'static str,
        icon: Option<IconName>,
        cx: &Context<Self>,
    ) -> ActionsPanelAction {
        let model = cx.entity().downgrade();
        let action = ActionsPanelAction::new(label)
            .label(label)
            .on_click(move |_, _, cx| {
                let _ = model.update(cx, |this, cx| {
                    this.last_action = Some(label.into());
                    cx.notify();
                });
            });
        match icon {
            Some(icon) => action.icon(icon),
            None => action,
        }
    }

    fn menu_item(label: &'static str, model: gpui::WeakEntity<Self>) -> MenuItem {
        MenuItem::new(label, label).on_click(move |_, _, cx| {
            let _ = model.update(cx, |this, cx| {
                this.last_action = Some(label.into());
                cx.notify();
            });
        })
    }

    fn submenu_action(cx: &Context<Self>) -> ActionsPanelAction {
        let menu_model = cx.entity().downgrade();
        ActionsPanelAction::new("submenu")
            .label("Sub-menu")
            .outlined(true)
            .button_content(|_, cx| {
                h_flex()
                    .when(direction(cx).is_rtl(), |row| row.flex_row_reverse())
                    .items_center()
                    .gap(px(4.0))
                    .child("Sub-menu")
                    .child(Icon::new(IconName::ChevronDown).size(px(16.0)))
                    .into_any_element()
            })
            .submenu(move || {
                Menu::new("edit-or-delete")
                    .size(MenuSize::S)
                    .item(Self::menu_item("Edit", menu_model.clone()))
                    .item(
                        Self::menu_item("Delete", menu_model.clone()).theme(MenuItemTheme::Danger),
                    )
            })
    }

    fn nested_action(cx: &Context<Self>) -> ActionsPanelAction {
        let model = cx.entity().downgrade();
        ActionsPanelAction::new("nested")
            .label("Nested")
            .menu_item(|| MenuItem::new("nested", "Other"))
            .collapsed(true)
            .submenu(move || {
                Menu::new("other")
                    .size(MenuSize::S)
                    .item(
                        MenuItem::new("select", "Select").submenu(
                            Menu::new("select-depth")
                                .size(MenuSize::S)
                                .item(Self::menu_item("One", model.clone()))
                                .item(Self::menu_item("All", model.clone())),
                        ),
                    )
                    .item(Self::menu_item("Copy", model.clone()))
                    .item(
                        MenuItem::new("move", "Move to").submenu(
                            Menu::new("move-depth")
                                .size(MenuSize::S)
                                .item(Self::menu_item("Folder 1", model.clone()))
                                .item(Self::menu_item("Folder 2", model.clone())),
                        ),
                    )
            })
    }

    fn default_panel(cx: &Context<Self>) -> ActionsPanel {
        ActionsPanel::new("actions-panel-default")
            .responsive(true)
            .actions(["Action 1", "Action 2"].map(|label| Self::action(label, None, cx)))
    }

    fn note_panel(cx: &Context<Self>) -> ActionsPanel {
        ActionsPanel::new("actions-panel-note")
            .responsive(true)
            .note("10 items")
            .max_row_actions(2)
            .actions([
                Self::action("Action 1", None, cx).contrast_light(),
                Self::action("Action 2", None, cx),
                Self::action("Action 3", None, cx),
                Self::action("Action 4", None, cx),
            ])
            .on_close(cx.listener(|this, _, _, cx| {
                this.last_action = Some("Close".into());
                cx.notify();
            }))
    }

    fn icons_panel(cx: &Context<Self>) -> ActionsPanel {
        ActionsPanel::new("actions-panel-icons")
            .responsive(true)
            .actions([
                Self::action("Edit", Some(IconName::PencilToSquare), cx),
                Self::action("Copy", Some(IconName::Files), cx),
                Self::action("Delete", Some(IconName::TrashBin), cx).collapsed(true),
            ])
    }

    fn submenu_panel(cx: &Context<Self>) -> ActionsPanel {
        ActionsPanel::new("actions-panel-submenus")
            .responsive(true)
            .actions([Self::submenu_action(cx), Self::nested_action(cx)])
    }

    fn story(id: &str, cx: &Context<Self>) -> ActionsPanel {
        match id {
            "default" => Self::default_panel(cx),
            "with-icons" => Self::icons_panel(cx),
            "with-note" => Self::note_panel(cx),
            "groups" => ActionsPanel::new("actions-panel-story-groups")
                .responsive(true)
                .actions(
                    [("Action 1", "1"), ("Action 2", "2"), ("Action 3", "1")].map(
                        |(label, group)| {
                            Self::action(label, None, cx)
                                .menu_group(group)
                                .collapsed(true)
                        },
                    ),
                ),
            "submenu" => Self::submenu_panel(cx),
            _ => unreachable!(),
        }
    }

    fn preview(&self, cx: &Context<Self>) -> impl IntoElement {
        let rtl = direction(cx).is_rtl();
        let choices = [("Narrow", 200.0), ("Medium", 300.0), ("Wide", 650.0)];
        let mut widths = h_flex()
            .when(rtl, |widths| widths.flex_row_reverse())
            .gap(px(8.0));
        for (label, width) in choices {
            widths = widths.child(
                Button::new(format!("actions-preview-{label}"))
                    .label(label)
                    .size(ButtonSize::S)
                    .selected(self.preview_width == width)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.preview_width = width;
                        cx.notify();
                    })),
            );
        }

        v_flex()
            .gap(px(8.0))
            .child(Text::new("Responsive overflow").variant(TextVariant::Subheader2))
            .child(widths)
            .child(
                h_flex().when(rtl, |row| row.flex_row_reverse()).child(
                    div().w(px(self.preview_width)).max_w_full().child(
                        ActionsPanel::new("actions-panel-preview")
                            .responsive(true)
                            .actions([
                                Self::action("Edit", Some(IconName::PencilToSquare), cx),
                                Self::action("Copy", Some(IconName::Files), cx),
                                Self::submenu_action(cx),
                                Self::action("Archive", Some(IconName::FileArrowUp), cx),
                            ]),
                    ),
                ),
            )
    }
}

fn labelled_panel(title: &'static str, panel: ActionsPanel) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(panel)
}

impl Render for ActionsPanelDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(id) = self.story {
            return v_flex().w_full().child(Self::story(id, cx));
        }

        let groups = ActionsPanel::new("actions-panel-groups")
            .responsive(true)
            .max_row_actions(0)
            .actions([
                Self::action("Edit", Some(IconName::PencilToSquare), cx).menu_group("edit"),
                Self::action("Duplicate", Some(IconName::Files), cx).menu_group("edit"),
                Self::action("Export", Some(IconName::FileArrowUp), cx),
                Self::action("Archive", None, cx).menu_group("remove"),
                Self::action("Delete", Some(IconName::TrashBin), cx)
                    .menu_group("remove")
                    .disabled(true),
            ]);

        v_flex()
            .gap(px(24.0))
            .child(labelled_panel("Default", Self::default_panel(cx)))
            .child(labelled_panel("With icons", Self::icons_panel(cx)))
            .child(labelled_panel("With note", Self::note_panel(cx)))
            .child(labelled_panel("Groups", groups))
            .child(labelled_panel("Submenus", Self::submenu_panel(cx)))
            .child(self.preview(cx))
            .when_some(self.last_action.as_ref(), |demo, label| {
                demo.child(Text::new(format!("Last action: {label}")).color(TextColor::Secondary))
            })
    }
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state(
        SharedString::from(format!("actions-panel-story-{id}")),
        cx,
        |_, _| ActionsPanelDemo {
            story: Some(id),
            preview_width: 300.0,
            last_action: None,
        },
    )
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-actions-panel", cx, |_, _cx| ActionsPanelDemo {
        story: None,
        preview_width: 300.0,
        last_action: None,
    })
}
