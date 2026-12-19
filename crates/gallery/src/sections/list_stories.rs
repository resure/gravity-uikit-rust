use std::sync::LazyLock;

use gpui::Focusable as _;
use gpui::{
    AnyElement, App, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*,
    px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::text_input::{Down, Submit, Up};
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{
    Avatar, AvatarSize, Button, ButtonSize, ButtonView, Label, List, ListCell, ListItemView,
    ListSelectionMode, ListSize, ListVirtualization, TextInput, TextInputState,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "sizes",
        title: "Sizes",
    },
    ExampleInfo {
        id: "actions",
        title: "Actions",
    },
    ExampleInfo {
        id: "sections",
        title: "Sections",
    },
    ExampleInfo {
        id: "item-content",
        title: "Item Content",
    },
    ExampleInfo {
        id: "item-slots",
        title: "Item Slots",
    },
    ExampleInfo {
        id: "custom-markup",
        title: "Custom Markup",
    },
    ExampleInfo {
        id: "links",
        title: "Links",
    },
    ExampleInfo {
        id: "controlled-activation",
        title: "Controlled Activation",
    },
    ExampleInfo {
        id: "single-selection",
        title: "Single Selection",
    },
    ExampleInfo {
        id: "multiple-selection",
        title: "Multiple Selection",
    },
    ExampleInfo {
        id: "virtualized",
        title: "Virtualized",
    },
    ExampleInfo {
        id: "interactive-rows",
        title: "Interactive Rows",
    },
    ExampleInfo {
        id: "focus-owner",
        title: "Focus Owner",
    },
];

const LANGUAGES: [&str; 6] = ["TypeScript", "JavaScript", "Python", "Go", "Rust", "Kotlin"];
const COMMANDS: [(&str, &str); 4] = [
    ("copy", "Copy"),
    ("paste", "Paste"),
    ("duplicate", "Duplicate"),
    ("delete", "Delete"),
];

const FRAMEWORKS: [&str; 7] = [
    "React", "Vue", "Svelte", "Solid", "Angular", "Qwik", "Preact",
];

static ARCHIVE_ROWS: LazyLock<Vec<(SharedString, SharedString)>> = LazyLock::new(|| {
    (1..=10_000)
        .map(|index| {
            let title = ARCHIVE_TITLES[(index - 1) % ARCHIVE_TITLES.len()];
            (
                format!("track-{index}").into(),
                format!("{index:05} · {title}").into(),
            )
        })
        .collect()
});

fn row(id: impl Into<SharedString>, title: impl Into<SharedString>) -> ListItemView {
    ListItemView::new(id).title(title)
}

fn list(id: &'static str) -> List {
    List::new(id).keyboard_navigation(true)
}

fn languages(id: &'static str) -> List {
    List::new(id)
        .accessibility_label("Languages")
        .keyboard_navigation(true)
        .items(LANGUAGES.map(|name| row(name, name)))
}

fn column(width: f32) -> gpui::Div {
    v_flex()
        .w(px(width))
        .max_w_full()
        .gap(spacing::X2)
        .flex_shrink_0()
}

fn secondary(text: impl Into<SharedString>) -> Text {
    Text::new(text).color(TextColor::Secondary)
}

pub(super) fn example(id: &'static str, window: &mut Window, cx: &mut App) -> AnyElement {
    match id {
        "default" => column(91.0)
            .child(languages("story-list-default"))
            .into_any_element(),
        "sizes" => sizes(cx).into_any_element(),
        "sections" => sections().into_any_element(),
        "item-content" => item_content(cx).into_any_element(),
        "item-slots" => item_slots().into_any_element(),
        "custom-markup" => column(260.0).child(custom_markup()).into_any_element(),
        "links" => column(300.0).child(links()).into_any_element(),
        "single-selection" => single_selection().into_any_element(),
        "virtualized" => virtualized().into_any_element(),
        "focus-owner" => window
            .use_keyed_state("story-list-focus-owner", cx, |_, cx| FocusOwner {
                input: cx.new(|cx| TextInputState::new(cx, "")),
                active: None,
            })
            .into_any_element(),
        "actions" | "controlled-activation" | "multiple-selection" | "interactive-rows" => window
            .use_keyed_state(id, cx, |_, _| InteractiveStory {
                example: id,
                active: Some(LANGUAGES[1].into()),
                action: None,
                selected: Vec::new(),
                commands: COMMANDS.to_vec(),
            })
            .into_any_element(),
        _ => unreachable!(),
    }
}

fn sizes(cx: &App) -> gpui::Div {
    let rtl = direction(cx).is_rtl();
    h_flex()
        .max_w_full()
        .flex_wrap()
        .items_start()
        .when(rtl, |row| row.flex_row_reverse())
        .gap(spacing::X8)
        .children(
            ListSize::ALL
                .into_iter()
                .zip([83.0, 91.0, 99.0, 109.0])
                .map(|(size, width)| {
                    column(width)
                        .child(secondary(size.name()).variant(TextVariant::Caption2))
                        .child(
                            languages(size.name())
                                .accessibility_label(format!("Languages, size {}", size.name()))
                                .size(size),
                        )
                }),
        )
}

fn sections() -> gpui::Div {
    column(240.0).child(
        list("story-list-sections")
            .accessibility_label("Documents")
            .section(
                "Recent",
                [
                    row("report", "Annual report"),
                    row("plan", "Marketing plan"),
                ],
            )
            .section("All", [row("backlog", "Backlog"), row("sync", "Team sync")]),
    )
}

fn item_content(cx: &App) -> gpui::Div {
    let rtl = direction(cx).is_rtl();
    column(240.0).child(
        list("story-list-item-content")
            .accessibility_label("Services")
            .items(
                [
                    (
                        "api",
                        "API gateway",
                        IconName::CircleCheck,
                        TextColor::Positive,
                    ),
                    (
                        "database",
                        "Database",
                        IconName::TriangleExclamation,
                        TextColor::Warning,
                    ),
                    ("cdn", "CDN", IconName::CircleCheck, TextColor::Positive),
                ]
                .map(|(id, name, icon, color)| {
                    row(id, name).content(
                        h_flex()
                            .when(rtl, |row| row.flex_row_reverse())
                            .gap(spacing::X2)
                            .child(
                                Icon::new(icon)
                                    .size(px(14.0))
                                    .color(color.color(cx.theme())),
                            )
                            .child(name),
                    )
                }),
            ),
    )
}

fn item_slots() -> gpui::Div {
    column(300.0).child(
        list("story-list-item-slots")
            .accessibility_label("Mailboxes")
            .items(
                [
                    ("inbox", "Inbox", "Unread first", IconName::Envelope, "24"),
                    ("starred", "Starred", "Flagged by you", IconName::Star, "3"),
                    (
                        "snoozed",
                        "Snoozed",
                        "Back later today",
                        IconName::Clock,
                        "1",
                    ),
                    (
                        "trash",
                        "Trash",
                        "Cleared every 30 days",
                        IconName::TrashBin,
                        "0",
                    ),
                ]
                .map(|(id, title, description, icon, count)| {
                    row(id, title)
                        .icon(icon)
                        .description(description)
                        .end_content(Label::new(id).content(count))
                }),
            ),
    )
}

fn single_selection() -> gpui::Div {
    column(91.0).child(
        languages("story-list-single-selection")
            .selection_mode(ListSelectionMode::Single)
            .default_selected_ids([LANGUAGES[0].into()]),
    )
}

fn virtualized() -> gpui::Div {
    column(400.0).child(
        list("story-list-virtualized")
            .accessibility_label("Archive")
            .max_height(px(480.0))
            .virtualization(ListVirtualization {
                overscan: 25,
                ..Default::default()
            })
            .items(
                ARCHIVE_ROWS
                    .iter()
                    .map(|(id, title)| row(id.clone(), title.clone()).wrap_title(true)),
            ),
    )
}

fn custom_markup() -> List {
    list("story-list-custom-markup")
        .accessibility_label("Teammates")
        .items(
            [
                ("ada", "Ada Lovelace", "Engineer", true),
                ("alan", "Alan Turing", "Researcher", true),
                ("grace", "Grace Hopper", "Manager", false),
            ]
            .map(|(id, title, role, spacing_after)| {
                row(id, title).render_row(move |row, state, theme| {
                    let outline = if state.active {
                        theme.color.line_brand
                    } else {
                        theme.color.line_generic
                    };
                    let hover = theme.color.base_simple_hover;
                    row.cursor_pointer()
                        .gap(spacing::X3)
                        .p(spacing::X3)
                        .when(spacing_after, |row| row.mb(spacing::X2))
                        .rounded(theme.radius.xl)
                        .relative()
                        .child(
                            div()
                                .absolute()
                                .top(px(-2.0))
                                .bottom(px(-2.0))
                                .left(px(-2.0))
                                .right(px(-2.0))
                                .rounded(theme.radius.xl + px(2.0))
                                .border_2()
                                .border_color(outline),
                        )
                        .hover(move |row| row.bg(hover))
                        .child(Avatar::text(title).size(AvatarSize::L))
                        .child(
                            v_flex()
                                .child(Text::new(title).variant(TextVariant::Subheader1))
                                .child(secondary(role).variant(TextVariant::Caption2)),
                        )
                })
            }),
        )
}

fn links() -> List {
    list("story-list-links")
        .accessibility_label("Specifications")
        .items(
            [
                (
                    "listbox",
                    "ARIA listbox pattern",
                    "w3.org",
                    "https://www.w3.org/WAI/ARIA/apg/patterns/listbox/",
                ),
                (
                    "grid",
                    "ARIA grid pattern",
                    "w3.org",
                    "https://www.w3.org/WAI/ARIA/apg/patterns/grid/",
                ),
                (
                    "components",
                    "Gravity UI components",
                    "gravity-ui.com",
                    "https://gravity-ui.com/components",
                ),
            ]
            .map(|(id, title, description, href)| {
                row(id, title)
                    .description(description)
                    .end_content(Icon::new(IconName::ArrowUpRightFromSquare).size(px(14.0)))
                    .on_click(move |_, _, cx| cx.open_url(href))
            }),
        )
}

struct InteractiveStory {
    example: &'static str,
    active: Option<SharedString>,
    action: Option<&'static str>,
    selected: Vec<SharedString>,
    commands: Vec<(&'static str, &'static str)>,
}

impl InteractiveStory {
    fn actions(&self, cx: &mut Context<Self>) -> gpui::Div {
        column(240.0)
            .child(
                list("story-list-actions")
                    .accessibility_label("Actions")
                    .items(COMMANDS.map(|(id, title)| {
                        row(id, title).on_click(cx.listener(move |story, _, _, cx| {
                            story.action = Some(id);
                            cx.notify();
                        }))
                    })),
            )
            .child(secondary(format!(
                "You applied item ID: {}",
                self.action.unwrap_or("")
            )))
    }
    fn controlled_activation(&self, cx: &mut Context<Self>) -> gpui::Div {
        let rtl = direction(cx).is_rtl();
        let controls = [
            ("First", Some(LANGUAGES[0])),
            ("Last", LANGUAGES.last().copied()),
            ("None", None),
        ];
        let active = cx.listener(|story, id: &SharedString, _, cx| {
            story.active = Some(id.clone());
            cx.notify();
        });
        column(240.0)
            .child(
                h_flex()
                    .gap(spacing::X2)
                    .when(rtl, |row| row.flex_row_reverse())
                    .children(controls.map(|(button, value)| {
                        Button::new(button).label(button).on_click(cx.listener(
                            move |story, _, _, cx| {
                                story.active = value.map(Into::into);
                                cx.notify();
                            },
                        ))
                    })),
            )
            .child(secondary(format!(
                "activeItemId: {}",
                self.active.as_ref().map_or("null", |value| value.as_ref())
            )))
            .child(
                languages("story-list-controlled")
                    .active(self.active.clone())
                    .on_active_change(move |id, window, cx| active(&id, window, cx)),
            )
    }
    fn multiple_selection(&self, cx: &mut Context<Self>) -> gpui::Div {
        let change = cx.listener(|story, values: &Vec<SharedString>, _, cx| {
            story.selected.clone_from(values);
            cx.notify();
        });
        let values = if self.selected.is_empty() {
            "nothing".to_string()
        } else {
            self.selected
                .iter()
                .map(AsRef::as_ref)
                .collect::<Vec<_>>()
                .join(", ")
        };
        column(240.0)
            .child(
                languages("story-list-multiple")
                    .selection_mode(ListSelectionMode::Multiple)
                    .selected_ids(self.selected.iter().cloned())
                    .on_selected_update(move |ids, window, cx| change(&ids, window, cx)),
            )
            .child(secondary(format!("Selected: {values}")))
    }
    fn interactive_rows(&self, cx: &mut Context<Self>) -> gpui::Div {
        column(280.0).child(
            list("story-list-interactive")
                .accessibility_label("Tasks")
                .items(self.commands.iter().map(|&(id, title)| {
                    row(id, title).end_cell(ListCell::button(
                        "delete",
                        Button::new("delete")
                            .accessibility_label(format!("Delete {title}"))
                            .view(ButtonView::Flat)
                            .size(ButtonSize::S)
                            .start_icon(Icon::new(IconName::TrashBin).size(px(14.0)))
                            .on_click(cx.listener(move |story, _, _, cx| {
                                story.commands.retain(|(key, _)| *key != id);
                                cx.notify();
                            })),
                    ))
                })),
        )
    }
}

impl Render for InteractiveStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.example {
            "actions" => self.actions(cx),
            "controlled-activation" => self.controlled_activation(cx),
            "multiple-selection" => self.multiple_selection(cx),
            "interactive-rows" => self.interactive_rows(cx),
            _ => unreachable!(),
        }
    }
}

struct FocusOwner {
    input: Entity<TextInputState>,
    active: Option<&'static str>,
}

impl FocusOwner {
    fn matching(query: &str) -> impl Iterator<Item = &'static str> {
        let query = query.trim().to_lowercase();
        FRAMEWORKS
            .into_iter()
            .filter(move |name| name.to_lowercase().contains(&query))
    }

    fn navigate(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.input.read(cx);
        if !input.is_focused(window) {
            return;
        }
        let matches = Self::matching(input.value()).collect::<Vec<_>>();
        window.prevent_default();
        cx.stop_propagation();
        if matches.is_empty() {
            return;
        }
        let index = matches.iter().position(|item| Some(*item) == self.active);
        let count = matches.len();
        let target = match key {
            "down" => index.map_or(0, |i| (i + 1) % count),
            "up" => index.map_or(0, |i| (i + count - 1) % count),
            "pagedown" => index.map_or(0, |i| (i + 10).min(count - 1)),
            "pageup" => index.map_or(count - 1, |i| i.saturating_sub(10)),
            _ => return,
        };
        self.activate(matches[target], cx);
    }

    fn activate(&mut self, name: &'static str, cx: &mut Context<Self>) {
        if self.active != Some(name) {
            self.active = Some(name);
            cx.notify();
        }
    }

    fn apply(&mut self, name: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.active = Some(name);
        self.input.update(cx, |input, cx| input.set_value(name, cx));
        self.input.read(cx).focus_handle(cx).focus(window, cx);
        cx.notify();
    }
}

impl Render for FocusOwner {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let results = Self::matching(self.input.read(cx).value()).collect::<Vec<_>>();
        let rows = results
            .iter()
            .map(|&name| {
                let owner = cx.weak_entity();
                row(name, name)
                    .focusable(false)
                    .on_pointer_move(move |_, cx| {
                        let _ = owner.update(cx, |story, cx| story.activate(name, cx));
                    })
                    .on_click(
                        cx.listener(move |story, _, window, cx| story.apply(name, window, cx)),
                    )
            })
            .collect::<Vec<_>>();
        let input_owner = cx.weak_entity();
        column(240.0)
            .id("story-list-focus-owner-keys")
            .capture_action(cx.listener(|story, _: &Up, window, cx| {
                story.navigate("up", window, cx);
            }))
            .capture_action(cx.listener(|story, _: &Down, window, cx| {
                story.navigate("down", window, cx);
            }))
            .capture_key_down(
                cx.listener(|story, event: &gpui::KeyDownEvent, window, cx| {
                    let key = event.keystroke.key.as_str();
                    if matches!(key, "pageup" | "pagedown") && !event.keystroke.modifiers.modified()
                    {
                        story.navigate(key, window, cx);
                    }
                }),
            )
            .capture_action(cx.listener(|story, _: &Submit, window, cx| {
                let input = story.input.read(cx);
                if !input.is_focused(window) || window.modifiers().modified() {
                    return;
                }
                if let Some(active) = story
                    .active
                    .filter(|active| Self::matching(input.value()).any(|name| name == *active))
                {
                    story.apply(active, window, cx);
                    cx.stop_propagation();
                }
            }))
            .child(
                TextInput::new("story-list-focus-owner-input", self.input.clone())
                    .accessibility_label("Framework")
                    .select_filter(self.active.map(Into::into))
                    .placeholder("Filter the frameworks")
                    .on_change(move |query, _, cx| {
                        let _ = input_owner.update(cx, |story, cx| {
                            story.active = Self::matching(query).next();
                            cx.notify();
                        });
                    }),
            )
            .child(
                List::new("story-list-focus-owner-results")
                    .accessibility_label("Frameworks")
                    .active(self.active.map(Into::into))
                    .keyboard_navigation(false)
                    .items(rows),
            )
    }
}

const ARCHIVE_TITLES: [&str; 20] = [
    "I Love Rock 'n' Roll (Black Metal remaster — Cross-platform empowering protocol)",
    "Kiss On My List",
    "Vogue",
    "Heart of Gold",
    "Royals (Country remaster — Organized dynamic website)",
    "Sugar Sugar",
    "Wishing Well",
    "Can't Get Enough of Your Love, Babe",
    "Sh-Boom (Life Could Be a Dream) (Acid Jazz remaster — Smart dedicated workforce)",
    "Love Theme From 'A Star is Born' (Evergreen)",
    "It's My Party",
    "Breathe",
    "Pennies From Heaven (Latin Jazz remaster — Balanced actuating success)",
    "Roses Are Red",
    "Boogie Oogie Oogie",
    "My Girl",
    "Sweet Caroline (Good Times Never Seemed So Good) (East Coast Rap remaster — Robust actuating knowledge base)",
    "Paper Doll",
    "This Love",
    "Hollaback Girl",
];

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn framework_filter_keeps_focus_while_navigating(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    let (view, cx) = cx.add_window_view(|_, cx| FocusOwner {
        input: cx.new(|cx| TextInputState::new(cx, "")),
        active: None,
    });
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    for (keys, active, value) in [
        ("up", Some("React"), ""),
        ("up", Some("Preact"), ""),
        ("down", Some("React"), ""),
        ("pagedown", Some("Preact"), ""),
        ("pageup", Some("React"), ""),
        ("e", Some("React"), "e"),
        ("up home end", Some("Preact"), "e"),
        ("enter", Some("Preact"), "Preact"),
        ("cmd-a z down enter", None, "z"),
    ] {
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
        cx.update(|window, cx| {
            let story = view.read(cx);
            let input = story.input.read(cx);
            assert!(input.is_focused(window), "{keys}");
            assert_eq!(story.active, active, "{keys}");
            assert_eq!(input.value(), value, "{keys}");
            let tree = window.debug_a11y_tree_json().unwrap();
            assert!(tree.contains("EditableComboBox"), "{tree}");
            if let Some(active) = active {
                assert!(
                    tree.contains(&format!(r#""description": "{active}""#)),
                    "{keys}: {tree}"
                );
            }
        });
    }
}
