//! Gallery section: List + ListItemView.
//!
//! Mirrors the Gravity UI Storybook "List" and "ListItemView" stories: sizes, item slots (icon,
//! title, description, end content), selection styles (highlight / check / none), separators, and
//! the selected / active / hovered / disabled states.

use std::sync::LazyLock;

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Button, ButtonSize, ButtonView, Direction, List, ListCell, ListItemView, ListReorderEvent,
    ListSelectionMode, ListSelectionStyle, ListSize, ListTransferGroup, ListVirtualization,
    ThemeProvider, h_flex, v_flex,
};

static ARCHIVE_TRACKS: LazyLock<Vec<(SharedString, SharedString, bool)>> = LazyLock::new(|| {
    const NAMES: [&str; 6] = [
        "After the Rain",
        "Northern Lights",
        "Second Wind",
        "On the Way",
        "Blue Hour",
        "Night Train",
    ];
    (1..=10_000)
        .map(|index| {
            let name = NAMES[(index - 1) % NAMES.len()];
            let wrap = index % 4 == 1;
            let title = if wrap {
                format!("{index:05} · {name} (live remaster — extended arrangement from the original recording)")
            } else {
                format!("{index:05} · {name}")
            };
            (format!("track-{index}").into(), title.into(), wrap)
        })
        .collect()
});

const LANGUAGES: [&str; 6] = ["TypeScript", "JavaScript", "Python", "Go", "Rust", "Kotlin"];
const SCROLL_LANGUAGES: [&str; 18] = [
    "TypeScript",
    "JavaScript",
    "Python",
    "Go",
    "Rust",
    "Kotlin",
    "Swift",
    "C",
    "C++",
    "C#",
    "Java",
    "Ruby",
    "Lua",
    "Elixir",
    "Erlang",
    "Haskell",
    "Julia",
    "Zig",
];

const PLAYLIST: [&str; 8] = [
    "1 · After the Rain",
    "2 · Northern Lights",
    "3 · Second Wind",
    "4 · On the Way",
    "5 · Blue Hour",
    "6 · Night Train",
    "7 · Island Road",
    "8 · Late Arrival",
];

struct ListDemo {
    selected: Option<SharedString>,
    multiple: Vec<SharedString>,
    active: Option<SharedString>,
    playlist: Vec<&'static str>,
    tasks: Vec<&'static str>,
    rtl_tasks: Vec<&'static str>,
    queued: Vec<&'static str>,
    played: Vec<&'static str>,
    transfer: ListTransferGroup,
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

        let mut controls = h_flex().gap(px(8.0));
        for (label, active) in [
            ("First", Some(LANGUAGES[0])),
            ("Last", LANGUAGES.last().copied()),
            ("None", None),
        ] {
            controls = controls.child(Button::new(label).label(label).on_click(cx.listener(
                move |this, _, _window, cx| {
                    this.active = active.map(Into::into);
                    cx.notify();
                },
            )));
        }
        let change_active = cx.listener(|this, id: &SharedString, _window, cx| {
            this.active = Some(id.clone());
            cx.notify();
        });
        let controlled = List::new("list-activation")
            .keyboard_navigation(true)
            .active(self.active.clone())
            .items(LANGUAGES.map(|name| row(name, name)))
            .on_active_change(move |id, window, cx| change_active(&id, window, cx));
        let scrolling = List::new("list-keyboard-scroll")
            .keyboard_navigation(true)
            .max_height(px(196.0))
            .selection_mode(ListSelectionMode::Single)
            .default_selected_ids(["Rust".into()])
            .items(SCROLL_LANGUAGES.map(|name| row(name, name).disabled(name == "Go")));
        let interactive_rows = |id, tasks: &[&'static str], rtl| {
            List::new(id).items(tasks.iter().map(|&name| {
                row(format!("{id}-{name}"), name).end_cell(ListCell::button(
                    "delete",
                    Button::new("delete")
                        .view(ButtonView::Flat)
                        .size(ButtonSize::S)
                        .start_icon(Icon::new(IconName::TrashBin).size(px(14.0)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let tasks = if rtl {
                                &mut this.rtl_tasks
                            } else {
                                &mut this.tasks
                            };
                            tasks.retain(|task| *task != name);
                            cx.notify();
                        })),
                ))
            }))
        };
        let interactive = interactive_rows("list-interactive-rows", &self.tasks, false);
        let rtl_interactive = ThemeProvider::new(theme.clone())
            .id("gallery-list-rtl")
            .direction(Direction::Rtl)
            .child(interactive_rows(
                "list-rtl-interactive-rows",
                &self.rtl_tasks,
                true,
            ));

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

        let change_selected = cx.listener(|this, ids: &Vec<SharedString>, _, cx| {
            this.selected = ids.first().cloned();
            cx.notify();
        });
        let selected_list = List::new("list-selected")
            .selection_mode(ListSelectionMode::Single)
            .selected_ids(self.selected.clone())
            .items(LANGUAGES.map(|name| row(name, name)))
            .on_selected_update(move |ids, window, cx| change_selected(&ids, window, cx));

        let change_multiple = cx.listener(|this, ids: &Vec<SharedString>, _, cx| {
            this.multiple.clone_from(ids);
            cx.notify();
        });
        let multiple = List::new("list-multiple")
            .selection_mode(ListSelectionMode::Multiple)
            .selected_ids(self.multiple.iter().cloned())
            .items(LANGUAGES.map(|name| row(name, name)))
            .on_selected_update(move |ids, window, cx| change_multiple(&ids, window, cx));
        let selection_summary = if self.multiple.is_empty() {
            "nothing".to_string()
        } else {
            self.multiple
                .iter()
                .map(AsRef::as_ref)
                .collect::<Vec<_>>()
                .join(", ")
        };

        let sections = List::new("list-sections")
            .keyboard_navigation(true)
            .section(
                "Recent",
                [
                    row("report", "Annual report"),
                    row("plan", "Marketing plan"),
                ],
            )
            .section("All", [row("backlog", "Backlog"), row("sync", "Team sync")]);

        let reorder = cx.listener(|this, event: &ListReorderEvent, _, cx| {
            if event.apply(&mut this.playlist, |title| title) {
                cx.notify();
            }
        });
        let playlist = List::new("list-playlist")
            .items(self.playlist.iter().map(|title| row(*title, *title)))
            .on_reorder(move |event, window, cx| reorder(&event, window, cx));

        let connected_playlists = h_flex().items_start().flex_wrap().gap(px(16.0)).children(
            [
                ("queue", "Queue", &self.queued),
                ("played", "Played", &self.played),
            ]
            .into_iter()
            .map(|(id, title, tracks)| {
                let reorder = cx.listener(move |this, event: &ListReorderEvent, _, cx| {
                    let tracks = if id == "queue" {
                        &mut this.queued
                    } else {
                        &mut this.played
                    };
                    if event.apply(tracks, |track| track) {
                        cx.notify();
                    }
                });
                v_flex()
                    .w(px(232.0))
                    .gap(px(8.0))
                    .child(Self::caption(title, &theme))
                    .child(
                        div()
                            .rounded(theme.radius.m)
                            .border_1()
                            .border_color(theme.color.line_generic)
                            .child(
                                List::new(id)
                                    .transfer_group(self.transfer.clone())
                                    .on_reorder(move |event, window, cx| {
                                        reorder(&event, window, cx)
                                    })
                                    .items(tracks.iter().map(|track| row(*track, *track))),
                            ),
                    )
            }),
        );

        let archive = List::new("list-archive")
            .keyboard_navigation(true)
            .max_height(px(480.0))
            .virtualization(ListVirtualization::default())
            .items(
                ARCHIVE_TRACKS
                    .iter()
                    .map(|(id, title, wrap)| row(id.clone(), title.clone()).wrap_title(*wrap)),
            );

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
                h_flex()
                    .items_start()
                    .flex_wrap()
                    .gap(px(32.0))
                    .child(
                        v_flex()
                            .w(px(240.0))
                            .gap(px(8.0))
                            .child(Self::caption("Controlled activation", &theme))
                            .child(controls)
                            .child(
                                Text::new(format!(
                                    "activeItemId: {}",
                                    self.active.as_ref().map_or("null", |id| &**id),
                                ))
                                .color(TextColor::Secondary),
                            )
                            .child(controlled),
                    )
                    .child(
                        v_flex()
                            .w(px(240.0))
                            .gap(px(8.0))
                            .child(Self::caption("Scrollable single selection", &theme))
                            .child(scrolling),
                    )
                    .child(
                        v_flex()
                            .w(px(240.0))
                            .gap(px(8.0))
                            .child(Self::caption("Multiple selection", &theme))
                            .child(multiple)
                            .child(
                                Text::new(format!("Selected: {selection_summary}"))
                                    .color(TextColor::Secondary),
                            ),
                    )
                    .child(
                        v_flex()
                            .w(px(280.0))
                            .gap(px(8.0))
                            .child(Self::caption("Interactive rows", &theme))
                            .child(interactive)
                            .child(Self::caption("Right to left", &theme))
                            .child(rtl_interactive),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Connected playlists", &theme))
                    .child(connected_playlists)
                    .child(
                        Text::new("Drag between lists, or lift with Space and use ←/→.")
                            .variant(TextVariant::Caption2)
                            .color(TextColor::Secondary),
                    ),
            )
            .child(
                h_flex()
                    .items_start()
                    .flex_wrap()
                    .gap(px(32.0))
                    .child(
                        v_flex()
                            .w(px(240.0))
                            .gap(px(8.0))
                            .child(Self::caption("Sections", &theme))
                            .child(sections),
                    )
                    .child(
                        v_flex()
                            .w(px(400.0))
                            .gap(px(8.0))
                            .child(Self::caption("Virtualized archive", &theme))
                            .child(archive),
                    )
                    .child(
                        v_flex()
                            .w(px(320.0))
                            .gap(px(8.0))
                            .child(Self::caption("Reorder playlist", &theme))
                            .child(playlist)
                            .child(
                                Text::new("Drag the grip, or press →, Space, ↑/↓, Space.")
                                    .variant(TextVariant::Caption2)
                                    .color(TextColor::Secondary),
                            ),
                    ),
            )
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
                            .child(Self::caption("Controlled single selection", &theme))
                            .child(selected_list),
                    )
                    .child(
                        v_flex()
                            .w(px(240.0))
                            .gap(px(8.0))
                            .child(Self::caption("Selection style: check", &theme))
                            .child(checked_list),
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
    window.use_keyed_state("section-list", cx, |_, cx| {
        let demo = cx.weak_entity();
        let transfer = ListTransferGroup::new(move |event, _, cx| {
            let _ = demo.update(cx, |this: &mut ListDemo, cx| {
                let (source, destination) = if event.from_list.as_ref() == "queue" {
                    (&mut this.queued, &mut this.played)
                } else {
                    (&mut this.played, &mut this.queued)
                };
                if event.apply(source, destination, |track| track) {
                    cx.notify();
                }
            });
        });
        ListDemo {
            selected: Some("TypeScript".into()),
            multiple: Vec::new(),
            active: Some("JavaScript".into()),
            playlist: PLAYLIST.to_vec(),
            tasks: vec!["Copy", "Paste", "Duplicate", "Delete"],
            rtl_tasks: vec!["Copy", "Paste", "Duplicate", "Delete"],
            queued: vec!["Dreaming", "After the Rain", "Northern Lights"],
            played: vec!["Second Wind", "On the Way"],
            transfer,
        }
    })
}
