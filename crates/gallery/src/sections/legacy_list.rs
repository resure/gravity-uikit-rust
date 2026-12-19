//! Storybook fixtures from Gravity UI UIKit v8.3.0 `legacy/List/__stories__`.

use std::time::Duration;

use gpui::{
    AnyElement, App, Context, Entity, FontWeight, InteractiveElement, IntoElement, KeyDownEvent,
    Render, ScrollHandle, SharedString, Window, canvas, div, fill, point, prelude::*, px, size,
};
use gravity_uikit::text_input::{Down, Submit, Up};
use gravity_uikit::{
    ButtonSize, ButtonView, Dialog, List, ListItemView, ListReorderEvent, Loader, Text, TextColor,
    TextInput, TextInputState, TextVariant, prelude::*,
};

use super::ExampleInfo;

pub const LIST_EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "sortable",
        title: "Sortable",
    },
    ExampleInfo {
        id: "render-item",
        title: "Render Item",
    },
    ExampleInfo {
        id: "with-loading-more-items",
        title: "With Loading More Items",
    },
    ExampleInfo {
        id: "showcase",
        title: "Showcase",
    },
];

pub const ITEM_EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "can-be-sorted",
        title: "Can Be Sorted",
    },
    ExampleInfo {
        id: "active",
        title: "Active",
    },
    ExampleInfo {
        id: "selected",
        title: "Selected",
    },
    ExampleInfo {
        id: "custom-render",
        title: "Custom Render",
    },
];

const WORDS: [&str; 8] = [
    "one", "two", "three", "four", "five", "six", "seven", "eight",
];

pub fn list(id: &'static str, window: &mut Window, cx: &mut App) -> AnyElement {
    window
        .use_keyed_state(
            SharedString::from(format!("legacy-list-story-{id}")),
            cx,
            |_, cx| LegacyListStory::new(id, cx),
        )
        .into_any_element()
}

pub fn item(id: &'static str, _: &mut Window, cx: &mut App) -> AnyElement {
    let custom = id == "custom-render";
    let sortable = id == "can-be-sorted";
    let border = cx.theme().color.text_primary;
    let title = if custom {
        "Custom Item"
    } else {
        "Item Content"
    };
    let row = legacy_row(
        "legacy-standalone-row".into(),
        title.into(),
        if sortable { 36.0 } else { 18.0 },
        0.0,
        move |_, row| {
            row.when(sortable, |row| {
                row.flex_col().items_start().gap(px(0.0)).child(
                    div()
                        .flex()
                        .h(px(18.0))
                        .items_center()
                        .child(Icon::new(IconName::Grip).size(px(12.0)).color(border)),
                )
            })
            .child(Text::new(title))
        },
    )
    .active(id == "active")
    .selected(id == "selected")
    .disabled(custom)
    .focusable(false);
    div()
        .w_full()
        .flex()
        .justify_center()
        .child(
            div()
                .relative()
                .w(px(356.0))
                .max_w_full()
                .p(px(28.0))
                .child(row)
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            let origin = bounds.origin;
                            let last_x = bounds.right() - px(2.0);
                            let last_y = bounds.bottom() - px(2.0);
                            let mut x = origin.x;
                            while x <= last_x {
                                for y in [origin.y, last_y] {
                                    window.paint_quad(fill(
                                        gpui::Bounds::new(point(x, y), size(px(2.0), px(2.0))),
                                        border,
                                    ));
                                }
                                x += px(4.0);
                            }
                            let mut y = origin.y + px(4.0);
                            while y < last_y {
                                for x in [origin.x, last_x] {
                                    window.paint_quad(fill(
                                        gpui::Bounds::new(point(x, y), size(px(2.0), px(2.0))),
                                        border,
                                    ));
                                }
                                y += px(4.0);
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                ),
        )
        .into_any_element()
}

struct Row {
    id: SharedString,
    title: SharedString,
    group: bool,
}

impl Row {
    fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            group: false,
        }
    }

    fn words() -> Vec<Self> {
        WORDS
            .into_iter()
            .map(|word| Self::new(word, word))
            .collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Main,
    Simple,
    Sortable,
    Unbounded,
    Virtualized,
    Grouped,
}

impl Panel {
    fn field(self) -> usize {
        match self {
            Self::Main | Self::Simple => 0,
            Self::Sortable => 1,
            Self::Unbounded => 2,
            Self::Virtualized => 3,
            Self::Grouped => 4,
        }
    }
}

struct LegacyListStory {
    example: &'static str,
    inputs: [Entity<TextInputState>; 5],
    words: Vec<Row>,
    sortable: Vec<Row>,
    randomized: Vec<Row>,
    grouped: Vec<Row>,
    selected: Option<SharedString>,
    active: [Option<SharedString>; 5],
    message: Option<SharedString>,
    scroll: ScrollHandle,
    loading: bool,
}

impl LegacyListStory {
    fn new(example: &'static str, cx: &mut App) -> Self {
        Self {
            example,
            inputs: std::array::from_fn(|index| {
                cx.new(|cx| {
                    TextInputState::new(
                        cx,
                        if index == 0 && example == "showcase" {
                            "Hello!"
                        } else {
                            ""
                        },
                    )
                })
            }),
            words: Row::words(),
            sortable: Row::words(),
            randomized: if example == "showcase" {
                random_rows()
            } else {
                Vec::new()
            },
            grouped: WORDS
                .into_iter()
                .enumerate()
                .map(|(index, word)| Row {
                    group: matches!(index, 0 | 4 | 6),
                    ..Row::new(word, word)
                })
                .collect(),
            selected: None,
            active: Default::default(),
            message: None,
            scroll: ScrollHandle::new(),
            loading: false,
        }
    }

    fn input(&self, panel: Panel, cx: &mut Context<Self>) -> TextInput {
        let story = cx.entity();
        let index = panel.field();
        TextInput::new(
            format!("legacy-list-input-{index}"),
            self.inputs[index].clone(),
        )
        .read_only(panel == Panel::Simple)
        .clearable(panel != Panel::Simple)
        .placeholder(if matches!(panel, Panel::Sortable | Panel::Unbounded) {
            "Filter list"
        } else {
            ""
        })
        .on_change(move |_, _, cx| {
            story.update(cx, |story, cx| {
                story.active[index] = None;
                cx.notify();
            });
        })
    }

    fn filter_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        if window.modifiers().modified() {
            return;
        }
        let panels: &[Panel] = if self.example == "showcase" {
            &[
                Panel::Simple,
                Panel::Sortable,
                Panel::Unbounded,
                Panel::Virtualized,
                Panel::Grouped,
            ]
        } else {
            &[Panel::Main]
        };
        let Some(panel) = panels
            .iter()
            .copied()
            .find(|panel| self.inputs[panel.field()].read(cx).is_focused(window))
        else {
            return;
        };
        let field = panel.field();
        let filter = if panel == Panel::Simple {
            ""
        } else {
            self.inputs[field].read(cx).value()
        };
        let rows: Vec<_> = self
            .data(panel)
            .iter()
            .filter(|row| row.title.contains(filter))
            .collect();
        if rows.is_empty() {
            return;
        }
        let current = self.active[field]
            .as_ref()
            .and_then(|active| rows.iter().position(|row| &row.id == active));
        if key == "enter" && self.example == "render-item" {
            if let Some(index) = current {
                let title = &rows[index].title;
                self.message = Some(format!("Click on item {title} with index {index}").into());
            }
        } else {
            let step: isize = match key {
                "up" => -1,
                "down" => 1,
                "pageup" => -5,
                "pagedown" => 5,
                _ => return,
            };
            let start = current.map_or(if step == 1 { -1 } else { 0 }, |index| index as isize);
            let Some(row) = (0..rows.len())
                .map(|offset| {
                    let next = start + step + step.signum() * offset as isize;
                    rows[next.rem_euclid(rows.len() as isize) as usize]
                })
                .find(|row| !row.group)
            else {
                return;
            };
            self.active[field] = Some(row.id.clone());
        }
        window.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    fn data(&self, panel: Panel) -> &[Row] {
        match panel {
            Panel::Main | Panel::Simple => &self.words,
            Panel::Sortable | Panel::Unbounded => &self.sortable,
            Panel::Virtualized => &self.randomized,
            Panel::Grouped => &self.grouped,
        }
    }

    fn acknowledge(
        &mut self,
        panel: Panel,
        id: SharedString,
        title: SharedString,
        cx: &mut Context<Self>,
    ) {
        if panel == Panel::Virtualized {
            self.selected = Some(id);
        }
        self.message = Some(format!("You're the chosen one, {title}!").into());
        cx.notify();
    }

    fn more(&mut self, count: usize, cx: &mut Context<Self>) {
        if self.loading || count != self.words.len() {
            return;
        }
        self.loading = true;
        cx.spawn(async move |story, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(300))
                .await;
            story
                .update(cx, |story, cx| {
                    story.words.extend(
                        WORDS
                            .into_iter()
                            .enumerate()
                            .map(|(index, word)| Row::new((count + index).to_string(), word)),
                    );
                    story.loading = false;
                    cx.notify();
                })
                .ok();
        })
        .detach();
    }

    fn rows(&self, panel: Panel, filter: &str, cx: &mut Context<Self>) -> List {
        let id = match panel {
            Panel::Main => "legacy-standalone-list",
            Panel::Simple => "legacy-simple-list",
            Panel::Sortable => "legacy-sortable-list",
            Panel::Unbounded => "legacy-unbounded-list",
            Panel::Virtualized => "legacy-virtualized-list",
            Panel::Grouped => "legacy-grouped-list",
        };
        let custom_render = panel == Panel::Main && self.example == "render-item";
        let with_loader = panel == Panel::Main && self.example == "with-loading-more-items";
        let sortable = filter.is_empty()
            && (matches!(
                panel,
                Panel::Sortable | Panel::Unbounded | Panel::Virtualized
            ) || panel == Panel::Main && self.example == "sortable");
        let mut rows = self
            .data(panel)
            .iter()
            .filter(|row| row.title.contains(filter))
            .enumerate()
            .peekable();
        let visible_count = rows.clone().count();
        let mut list = List::new(id)
            .legacy_style()
            .virtualization(Default::default())
            .keyboard_navigation(true)
            .active(self.active[panel.field()].clone())
            .when(panel == Panel::Virtualized, |list| {
                list.selected(self.selected.clone())
            })
            .on_active_change({
                let story = cx.entity();
                move |id, _, cx| {
                    story.update(cx, |story, cx| {
                        story.active[panel.field()] = Some(id);
                        cx.notify();
                    })
                }
            })
            .when(sortable, |list| {
                let story = cx.entity();
                list.on_reorder(move |event: ListReorderEvent, _, cx| {
                    story.update(cx, |story, cx| {
                        let target = match panel {
                            Panel::Sortable | Panel::Unbounded => &mut story.sortable,
                            Panel::Virtualized => &mut story.randomized,
                            _ => &mut story.words,
                        };
                        if event.apply(target, |row| &row.id) {
                            cx.notify();
                        }
                    })
                })
            });
        list = match panel {
            Panel::Main if !custom_render && !with_loader => list.max_height(px(150.0)),
            Panel::Simple | Panel::Virtualized | Panel::Grouped => list.max_height(px(200.0)),
            Panel::Sortable if rows.peek().is_some() => {
                list.max_height(px(36.0 * visible_count.min(5) as f32))
            }
            _ => list,
        };
        list.items(rows.map(|(index, data)| {
            let id = data.id.clone();
            let title = data.title.clone();
            let button = matches!(panel, Panel::Virtualized | Panel::Grouped) && !data.group;
            let group = data.group;
            let height = match panel {
                Panel::Main if custom_render => 18.0,
                Panel::Main | Panel::Simple | Panel::Virtualized => 28.0,
                Panel::Grouped if group => 24.0,
                _ => 36.0,
            };
            let padding = if panel == Panel::Main { 0.0 } else { 16.0 };
            let display = if custom_render {
                format!("🔥🔥🔥 {title} 🔥🔥🔥").into()
            } else {
                title.clone()
            };
            let on_select = cx.entity();
            let button_id = id.clone();
            let button_title = title.clone();
            let row = legacy_row(
                id.clone(),
                title.clone(),
                height,
                padding,
                move |state, row| {
                    let text = Text::new(display).ellipsis().when(group, |text| {
                        text.color(TextColor::Secondary)
                            .weight(FontWeight::SEMIBOLD)
                    });
                    row.child(
                        div()
                            .flex()
                            .items_center()
                            .flex_1()
                            .min_w_0()
                            .when(button, |content| content.pl(px(10.0)))
                            .child(div().flex_1().min_w_0().child(text))
                            .when(button && (state.hovered || state.active), |content| {
                                content.child(
                                    Button::new(format!("legacy-list-select-{button_id}"))
                                        .view(ButtonView::Flat)
                                        .size(ButtonSize::S)
                                        .label("Select")
                                        .on_click(move |_, _, cx| {
                                            cx.stop_propagation();
                                            on_select.update(cx, |story, cx| {
                                                story.acknowledge(
                                                    panel,
                                                    button_id.clone(),
                                                    button_title.clone(),
                                                    cx,
                                                )
                                            });
                                        }),
                                )
                            }),
                    )
                },
            )
            .disabled(group)
            .slot_metrics(px(12.0), px(4.0));
            let story = cx.entity();
            row.when(custom_render || panel == Panel::Simple, |row| {
                row.on_click(move |_, _, cx| {
                    story.update(cx, |story, cx| {
                        match panel {
                            Panel::Simple => story.active[panel.field()] = Some(id.clone()),
                            _ => {
                                story.message =
                                    Some(format!("Click on item {title} with index {index}").into())
                            }
                        }
                        cx.notify();
                    })
                })
            })
        }))
    }

    fn panel(&self, title: &'static str, panel: Panel, cx: &mut Context<Self>) -> AnyElement {
        let border = cx.theme().color.line_generic;
        let index = match panel {
            Panel::Simple => 0,
            Panel::Sortable => 1,
            Panel::Unbounded => 2,
            Panel::Virtualized => 3,
            Panel::Grouped => 4,
            Panel::Main => unreachable!(),
        };
        let filter = if panel == Panel::Simple {
            String::new()
        } else {
            self.inputs[index].read(cx).value().to_owned()
        };
        let empty = matches!(panel, Panel::Sortable | Panel::Unbounded)
            && self.sortable.iter().all(|row| !row.title.contains(&filter));
        div()
            .flex()
            .flex_col()
            .w(px(200.0))
            .mb(px(40.0))
            .child(
                div().ml(px(16.0)).w(px(200.0)).mb(px(10.0)).child(
                    Text::new(title)
                        .variant(TextVariant::Body3)
                        .color(TextColor::Secondary),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .pt(px(10.0))
                    .border_1()
                    .border_color(border)
                    .rounded(px(3.0))
                    .when(panel != Panel::Simple, |body| {
                        body.child(div().px(px(16.0)).mb(px(8.0)).child(self.input(panel, cx)))
                    })
                    .child(self.rows(panel, &filter, cx))
                    .when(empty, |body| {
                        body.child(
                            div()
                                .min_h(px(36.0))
                                .px(px(16.0))
                                .py(px(8.0))
                                .child(Text::new("Nobody left here").color(TextColor::Hint)),
                        )
                    }),
            )
            .when(panel == Panel::Simple, |panel| {
                panel
                    .child(div().mt(px(20.0)).mb(px(13.0)).child(Text::new(
                        "Some random input. Typing disabled, controlling the list above.",
                    )))
                    .child(self.input(Panel::Simple, cx))
            })
            .into_any_element()
    }
}

impl Render for LegacyListStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = if self.example == "showcase" {
            let border = cx.theme().color.line_generic;
            div()
                .flex()
                .flex_col()
                .w_full()
                .px(px(20.0))
                .pt(px(20.0))
                .child(
                    div()
                        .border_b_1()
                        .border_color(border)
                        .child(Text::new("List").variant(TextVariant::Header2)),
                )
                .child(
                    div()
                        .id("legacy-list-showcase-panels")
                        .flex()
                        .flex_wrap()
                        .gap_x(px(20.0))
                        .mt(px(10.0))
                        .child(self.panel("Simple list", Panel::Simple, cx))
                        .child(self.panel("Sortable list", Panel::Sortable, cx))
                        .child(self.panel("Non virtualized sortable list", Panel::Unbounded, cx))
                        .child(self.panel("Sortable virtualized list", Panel::Virtualized, cx))
                        .child(self.panel("Sortable virtualized list", Panel::Grouped, cx)),
                )
        } else {
            let filter = self.inputs[0].read(cx).value().to_owned();
            let list = self.rows(Panel::Main, &filter, cx);
            let rows = if self.example == "with-loading-more-items" {
                let story = cx.weak_entity();
                let count = self.words.len();
                gravity_uikit::ScrollContainer::new("legacy-list-loader-viewport")
                    .height(px(150.0))
                    .with_scroll_handle(self.scroll.clone())
                    .child(div().flex_shrink_0().child(list))
                    .child(
                        div()
                            .flex_shrink_0()
                            .relative()
                            .flex()
                            .items_center()
                            .justify_center()
                            .h(px(28.0))
                            .child(Loader::new("legacy-list-continuation-loader"))
                            .when(
                                !self.loading
                                    && self.words.iter().any(|word| word.title.contains(&filter)),
                                |row| {
                                    row.child(
                                        canvas(
                                            move |bounds, window, cx| {
                                                if bounds.intersects(&window.content_mask().bounds)
                                                {
                                                    let story = story.clone();
                                                    window.defer(cx, move |_, cx| {
                                                        story
                                                            .update(cx, |story, cx| {
                                                                story.more(count, cx)
                                                            })
                                                            .ok();
                                                    });
                                                }
                                            },
                                            |_, (), _, _| {},
                                        )
                                        .absolute()
                                        .inset_0(),
                                    )
                                },
                            ),
                    )
                    .into_any_element()
            } else {
                list.into_any_element()
            };
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(self.input(Panel::Main, cx))
                .child(rows)
        };
        let story = cx.entity();
        let close = move |_: &mut Window, cx: &mut App| {
            story.update(cx, |story, cx| {
                story.message = None;
                cx.notify();
            });
        };
        content
            .id("legacy-list-fixture")
            .capture_action(cx.listener(|story, _: &Up, window, cx| {
                story.filter_key("up", window, cx);
            }))
            .capture_action(cx.listener(|story, _: &Down, window, cx| {
                story.filter_key("down", window, cx);
            }))
            .capture_action(cx.listener(|story, _: &Submit, window, cx| {
                story.filter_key("enter", window, cx);
            }))
            .capture_key_down(cx.listener(|story, event: &KeyDownEvent, window, cx| {
                story.filter_key(&event.keystroke.key, window, cx);
            }))
            .child(
                Dialog::new("legacy-list-acknowledgement")
                    .open(self.message.is_some())
                    .close_button(false)
                    .width(px(320.0))
                    .body(Text::new(self.message.clone().unwrap_or_default()))
                    .on_close(close.clone())
                    .apply_button("OK", close),
            )
    }
}

fn legacy_row(
    id: SharedString,
    title: SharedString,
    height: f32,
    padding: f32,
    children: impl FnOnce(
        gravity_uikit::ListRowState,
        gpui::Stateful<gpui::Div>,
    ) -> gpui::Stateful<gpui::Div>
    + 'static,
) -> ListItemView {
    ListItemView::new(id)
        .title(title)
        .estimated_height(px(height))
        .render_row(move |row, state, theme| {
            let active = (state.active || state.hovered) && !state.disabled;
            let background = match (active, state.selected) {
                (true, true) => Some(theme.color.base_selection_hover),
                (true, false) => Some(theme.color.base_simple_hover),
                (false, true) => Some(theme.color.base_selection),
                (false, false) => None,
            };
            children(
                state,
                row.h(px(height))
                    .min_h(px(height))
                    .overflow_hidden()
                    .gap(px(4.0))
                    .px(px(padding))
                    .text_color(theme.color.text_primary)
                    .when_some(background, |row, color| row.bg(color)),
            )
        })
}

fn random_rows() -> Vec<Row> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut seed = 17123_u32;
    let mut next = |range| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((seed >> 16) as usize) % range
    };
    (0..1000)
        .map(|index| {
            let title: String = (0..=next(30))
                .map(|_| ALPHABET[next(ALPHABET.len())] as char)
                .collect();
            Row::new(index.to_string(), title)
        })
        .collect()
}

#[cfg(test)]
#[gpui::test]
fn gallery_scroll_loads_more_only_at_bottom(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (story, cx) =
        cx.add_window_view(|_, cx| LegacyListStory::new("with-loading-more-items", cx));
    let (scroll, count) = cx.update(|_, cx| {
        let story = story.read(cx);
        assert!(!story.loading);
        (story.scroll.clone(), story.words.len())
    });
    let max = scroll.max_offset().height;
    assert!(max > px(0.0));
    cx.update(|window, _| {
        scroll.set_offset(point(px(0.0), -max));
        window.refresh();
    });
    cx.run_until_parked();
    cx.update(|_, cx| assert!(story.read(cx).loading));
    cx.executor().advance_clock(Duration::from_millis(350));
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert!(story.read(cx).words.len() > count);
        assert!(!story.read(cx).loading);
    });
    assert!(scroll.max_offset().height > max);
    assert_eq!(scroll.offset().y, -max);
}
