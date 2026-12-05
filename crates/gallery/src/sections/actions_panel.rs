//! Gallery section: ActionsPanel.
//!
//! Mirrors the Gravity UI Storybook "ActionsPanel" stories: default, with note, with icons, forced
//! overflow (`collapsed` actions) and a close button. The row of white-on-brand action buttons uses
//! the SCSS overrides; the overflow "…" opens a small inline menu.

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    ActionsPanel, ActionsPanelAction, Button, ButtonSize, ButtonView, h_flex, v_flex,
};

struct ActionsPanelDemo {
    last_action: SharedString,
}

impl ActionsPanelDemo {
    fn caption(text: &'static str, theme: &Theme) -> impl IntoElement {
        div()
            .text_variant(TextVariant::Caption2, theme)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(theme.color.text_hint)
            .child(text)
    }

    fn tracked(
        cx: &mut Context<Self>,
        item: ActionsPanelAction,
        id: &'static str,
    ) -> ActionsPanelAction {
        let entity = cx.entity().downgrade();
        item.on_click(move |_event, _window, cx| {
            let _ = entity.update(cx, |this: &mut ActionsPanelDemo, cx| {
                this.last_action = SharedString::from(id);
                cx.notify();
            });
        })
    }

    fn action(
        cx: &mut Context<Self>,
        id: &'static str,
        label: &'static str,
        icon: IconName,
    ) -> ActionsPanelAction {
        let item = ActionsPanelAction::new(id).label(label).icon(icon);
        Self::tracked(cx, item, id)
    }

    fn icon_action(cx: &mut Context<Self>, id: &'static str, icon: IconName) -> ActionsPanelAction {
        let item = ActionsPanelAction::new(id).icon(icon);
        Self::tracked(cx, item, id)
    }
}

impl Render for ActionsPanelDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();

        let panel_default = ActionsPanel::new("actions-panel-default")
            .action(Self::action(cx, "copy", "Copy", IconName::Copy))
            .action(Self::action(cx, "move", "Move", IconName::FolderOpen));

        let close_entity = cx.entity().downgrade();
        let panel_note = ActionsPanel::new("actions-panel-note")
            .note("3 items selected")
            .action(Self::action(cx, "duplicate", "Duplicate", IconName::Copy))
            .action(Self::action(cx, "move", "Move", IconName::FolderOpen))
            .action(Self::action(cx, "delete", "Delete", IconName::TrashBin))
            .on_close(move |_event, _window, cx| {
                let _ = close_entity.update(cx, |this: &mut ActionsPanelDemo, cx| {
                    this.last_action = "close".into();
                    cx.notify();
                });
            });

        let icons_only = ActionsPanel::new("actions-panel-icons")
            .action(Self::icon_action(cx, "edit", IconName::Pencil))
            .action(Self::icon_action(cx, "settings", IconName::Gear))
            .action(Self::icon_action(cx, "delete", IconName::TrashBin));

        let overflow = ActionsPanel::new("actions-panel-overflow")
            .note("Overflow demo")
            .max_row_actions(2)
            .action(Self::action(cx, "open", "Open", IconName::FolderOpen))
            .action(Self::action(cx, "copy", "Copy", IconName::Copy))
            .action(Self::action(
                cx,
                "archive",
                "Archive",
                IconName::FileArrowUp,
            ))
            .action(Self::action(cx, "export", "Export", IconName::FileArrowUp).collapsed(true));

        let last = h_flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .text_variant(TextVariant::Body1, &theme)
                    .text_color(theme.color.text_secondary)
                    .child("Last action:"),
            )
            .child(
                div()
                    .text_variant(TextVariant::CodeInline2, &theme)
                    .text_color(theme.color.text_primary)
                    .child(self.last_action.clone()),
            );

        let reset_entity = cx.entity().downgrade();
        v_flex()
            .gap(px(20.0))
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption(
                        "Default (flat white-on-brand actions)",
                        &theme,
                    ))
                    .child(panel_default),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption(
                        "With note, three actions and close button",
                        &theme,
                    ))
                    .child(panel_note),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Icon-only actions", &theme))
                    .child(icons_only),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption(
                        "Overflow (max_row_actions=2, one forced-collapsed action)",
                        &theme,
                    ))
                    .child(overflow),
            )
            .child(last)
            .child(
                Button::new("actions-panel-reset")
                    .label("Reset last action")
                    .view(ButtonView::Flat)
                    .size(ButtonSize::S)
                    .on_click(move |_event, _window, cx| {
                        let _ = reset_entity.update(cx, |this: &mut ActionsPanelDemo, cx| {
                            this.last_action = "—".into();
                            cx.notify();
                        });
                    }),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-actions-panel", cx, |_, _cx| ActionsPanelDemo {
        last_action: "—".into(),
    })
}
