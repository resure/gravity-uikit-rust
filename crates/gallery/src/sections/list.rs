//! Gallery section: List + ListItemView.
//!
//! Mirrors the Gravity UI Storybook "List" and "ListItemView" stories: sizes, item slots (icon,
//! title, description, end content), selection styles (highlight / check / none), separators, and
//! the selected / active / hovered / disabled states.

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{List, ListItemView, ListSelectionStyle, ListSize, h_flex, v_flex};

struct ListDemo {
    selected: Option<SharedString>,
    checked: Option<SharedString>,
}

fn row(id: impl Into<SharedString>, title: impl Into<SharedString>) -> ListItemView {
    ListItemView::new(id).title(title)
}

impl ListDemo {
    fn caption(text: &'static str, theme: &Theme) -> impl IntoElement {
        div()
            .text_variant(TextVariant::Caption2, theme)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(theme.color.text_hint)
            .child(text)
    }

    fn count_label(count: &str, theme: &Theme) -> impl IntoElement {
        div()
            .px(px(6.0))
            .rounded(theme.radius.s)
            .bg(theme.color.base_generic)
            .text_variant(TextVariant::Body1, theme)
            .text_color(theme.color.text_secondary)
            .child(count.to_string())
    }
}

impl Render for ListDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();

        let mut sizes = h_flex().items_start().gap(px(32.0));
        for size in ListSize::ALL {
            let prefix = size.name();
            let list = List::new(format!("list-size-{prefix}")).size(size).items([
                row(format!("{prefix}-1"), "TypeScript"),
                row(format!("{prefix}-2"), "JavaScript"),
                row(format!("{prefix}-3"), "Rust"),
            ]);
            sizes = sizes.child(
                v_flex()
                    .w(px(180.0))
                    .gap(px(8.0))
                    .child(Self::caption(size.name(), &theme))
                    .child(list),
            );
        }

        let slots = List::new("list-slots").items([
            ListItemView::new("inbox")
                .title("Inbox")
                .description("Unread first")
                .icon(IconName::Envelope)
                .end_content(Self::count_label("24", &theme)),
            ListItemView::new("starred")
                .title("Starred")
                .description("Flagged by you")
                .icon(IconName::Star)
                .end_content(Self::count_label("3", &theme)),
            ListItemView::new("snoozed")
                .title("Snoozed")
                .description("Back later today")
                .icon(IconName::Clock)
                .end_content(Self::count_label("1", &theme)),
            ListItemView::new("trash")
                .title("Trash")
                .description("Cleared every 30 days")
                .icon(IconName::TrashBin)
                .end_content(Self::count_label("0", &theme)),
        ]);

        let select_entity = cx.entity().downgrade();
        let selected_list = List::new("list-selected")
            .selectable(true)
            .selected(self.selected.clone())
            .items([
                row("ts", "TypeScript"),
                row("js", "JavaScript"),
                row("py", "Python"),
                row("go", "Go"),
                row("rust", "Rust"),
            ])
            .on_select(move |id, _window, cx| {
                let _ = select_entity.update(cx, |this: &mut ListDemo, cx| {
                    this.selected = Some(id);
                    cx.notify();
                });
            });

        let checked_list = List::new("list-checked")
            .selectable(true)
            .selection_style(ListSelectionStyle::Check)
            .selected(Some("kotlin".into()))
            .items([
                row("ts2", "TypeScript"),
                row("js2", "JavaScript"),
                row("kotlin", "Kotlin"),
                row("swift", "Swift"),
            ]);

        let check_entity = cx.entity().downgrade();
        let checked_interactive = List::new("list-checked-interactive")
            .selectable(true)
            .selection_style(ListSelectionStyle::Check)
            .selected(self.checked.clone())
            .items([row("c1", "Apple"), row("c2", "Banana"), row("c3", "Cherry")])
            .on_select(move |id, _window, cx| {
                let _ = check_entity.update(cx, |this: &mut ListDemo, cx| {
                    this.checked = Some(id);
                    cx.notify();
                });
            });

        let separators = List::new("list-separators").separators(true).items([
            row("sep1", "List item one"),
            row("sep2", "List item two"),
            row("sep3", "List item three"),
        ]);

        let states = List::new("list-states").items([
            row("state-normal", "Normal row"),
            ListItemView::new("state-hovered")
                .title("Hovered row")
                .hovered(true),
            ListItemView::new("state-active")
                .title("Active row")
                .active(true),
            ListItemView::new("state-selected")
                .title("Selected row")
                .selected(true),
            ListItemView::new("state-disabled")
                .title("Disabled row")
                .disabled(true),
            ListItemView::new("state-indent")
                .title("Nested row (indent 1)")
                .indent(1)
                .icon(IconName::Folder),
        ]);

        let custom = List::new("list-custom").items([
            ListItemView::new("custom-1").content(
                h_flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(Icon::new(IconName::Rocket).size(px(16.0)))
                    .child(
                        div()
                            .text_variant(TextVariant::Body1, &theme)
                            .text_color(theme.color.text_primary)
                            .child("Custom content row"),
                    ),
            ),
            ListItemView::new("custom-2")
                .title("Two-line custom end content")
                .end_content(
                    v_flex()
                        .items_end()
                        .child(Self::count_label("new", &theme))
                        .child(
                            div()
                                .text_variant(TextVariant::Caption2, &theme)
                                .text_color(theme.color.text_hint)
                                .child("12:04"),
                        ),
                ),
        ]);

        v_flex()
            .gap(px(24.0))
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Sizes (24 / 28 / 36 / 44 px rows)", &theme))
                    .child(sizes),
            )
            .child(
                h_flex()
                    .items_start()
                    .gap(px(48.0))
                    .child(
                        v_flex()
                            .w(px(300.0))
                            .gap(px(8.0))
                            .child(Self::caption(
                                "Item slots (icon / title / description / end content)",
                                &theme,
                            ))
                            .child(slots),
                    )
                    .child(
                        v_flex()
                            .w(px(240.0))
                            .gap(px(8.0))
                            .child(Self::caption("Custom content and end content", &theme))
                            .child(custom),
                    ),
            )
            .child(
                h_flex()
                    .items_start()
                    .gap(px(48.0))
                    .child(
                        v_flex()
                            .w(px(240.0))
                            .gap(px(8.0))
                            .child(Self::caption("Selectable: highlight (interactive)", &theme))
                            .child(selected_list),
                    )
                    .child(
                        v_flex()
                            .w(px(240.0))
                            .gap(px(8.0))
                            .child(Self::caption("Selection style: check", &theme))
                            .child(checked_list),
                    )
                    .child(
                        v_flex()
                            .w(px(240.0))
                            .gap(px(8.0))
                            .child(Self::caption(
                                "Selection style: check (interactive)",
                                &theme,
                            ))
                            .child(checked_interactive),
                    ),
            )
            .child(
                h_flex()
                    .items_start()
                    .gap(px(48.0))
                    .child(
                        v_flex()
                            .w(px(240.0))
                            .gap(px(8.0))
                            .child(Self::caption("Separators", &theme))
                            .child(separators),
                    )
                    .child(
                        v_flex()
                            .w(px(280.0))
                            .gap(px(8.0))
                            .child(Self::caption("States", &theme))
                            .child(states),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-list", cx, |_, _cx| ListDemo {
        selected: Some("rust".into()),
        checked: Some("c2".into()),
    })
}
