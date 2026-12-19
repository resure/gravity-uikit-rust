//! Gallery section: Tabs.
//!
//! Gravity TabList styles, keyboard activation, overflow and panels.

use std::collections::HashMap;

use gpui::{App, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::typography::ellipsized_text;
use gravity_uikit::{Direction, LabelTheme, TabItem, Tabs, TabsOverflow, TabsSize, ThemeProvider};

#[path = "tab_stories.rs"]
mod stories;
pub(super) use stories::{EXAMPLES, example};

const DEFAULT_ID: &str = "default";
const ICON_ID: &str = "icon";
const COUNTER_ID: &str = "counter";
const LABEL_ID: &str = "label";
const WIDTH_ID: &str = "width";
const ACTIVATE_ON_FOCUS_ID: &str = "activate-on-focus";
const RICH_TITLE_ID: &str = "rich-title";
const SIZE_M_ID: &str = "size-m";
const SIZE_L_ID: &str = "size-l";
const SIZE_XL_ID: &str = "size-xl";
const OVERFLOW_WRAP_ID: &str = "overflow-wrap";
const OVERFLOW_COLLAPSE_ID: &str = "overflow-collapse";
const OVERFLOW_LONE_ID: &str = "overflow-lone";
const OVERFLOW_SCROLL_ID: &str = "overflow-scroll";
const PANEL_ID: &str = "panels";

struct TabsDemo {
    active: HashMap<&'static str, SharedString>,
    rich_titles: Vec<Entity<RichTabTitle>>,
}

impl TabsDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut active = HashMap::new();
        for key in [
            DEFAULT_ID,
            ICON_ID,
            COUNTER_ID,
            LABEL_ID,
            WIDTH_ID,
            ACTIVATE_ON_FOCUS_ID,
            RICH_TITLE_ID,
            SIZE_M_ID,
            SIZE_L_ID,
            SIZE_XL_ID,
            OVERFLOW_WRAP_ID,
            OVERFLOW_COLLAPSE_ID,
            OVERFLOW_LONE_ID,
            OVERFLOW_SCROLL_ID,
            PANEL_ID,
        ] {
            active.insert(key, "first".into());
        }
        let rich_titles = TITLES
            .iter()
            .map(|(_, title)| cx.new(|_| RichTabTitle(title)))
            .collect();
        Self {
            active,
            rich_titles,
        }
    }

    fn active(&self, key: &'static str) -> SharedString {
        self.active
            .get(key)
            .cloned()
            .unwrap_or_else(|| "first".into())
    }
}

impl Render for TabsDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let default_active = self.active(DEFAULT_ID);
        let icon_active = self.active(ICON_ID);
        let counter_active = self.active(COUNTER_ID);
        let size_m_active = self.active(SIZE_M_ID);
        let size_l_active = self.active(SIZE_L_ID);
        let size_xl_active = self.active(SIZE_XL_ID);
        let overflow_wrap_active = self.active(OVERFLOW_WRAP_ID);
        let overflow_scroll_active = self.active(OVERFLOW_SCROLL_ID);
        let panel_active = self.active(PANEL_ID);
        let panel_content = match panel_active.as_ref() {
            "active" => "Content of the active tab panel",
            "disabled" => "Content of the disabled tab panel",
            "fourth" => "Content of the fourth tab panel",
            "fifth" => "Content of the fifth tab panel",
            _ => "Content of the first tab panel",
        };

        v_flex()
            .gap(px(24.0))
            .child(
                v_flex().gap(px(8.0)).child(label("Default")).child(
                    Tabs::new("gallery-default")
                        .active(default_active)
                        .items(default_items())
                        .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                            this.active.insert(DEFAULT_ID, id.clone());
                            cx.notify();
                        })),
                ),
            )
            .child(
                v_flex().gap(px(8.0)).child(label("Right to left")).child(
                    ThemeProvider::new(cx.theme().clone())
                        .id("gallery-tabs-rtl")
                        .direction(Direction::Rtl)
                        .w(px(425.0))
                        .max_w_full()
                        .child(
                            v_flex().gap(px(8.0)).children(
                                [
                                    ("rtl-scroll", TabsOverflow::Scroll),
                                    ("rtl-collapse", TabsOverflow::Collapse),
                                ]
                                .map(|(id, overflow)| {
                                    let mut items = default_items();
                                    items[0] = TabItem::new("first", "First Tab")
                                        .icon(IconName::Flame)
                                        .counter_value(4)
                                        .label("Normal", LabelTheme::Normal);
                                    Tabs::new(id)
                                        .items(items)
                                        .overflow(overflow)
                                        .active(self.active(id))
                                        .on_change(cx.listener(
                                            move |this, tab: &SharedString, _, cx| {
                                                this.active.insert(id, tab.clone());
                                                cx.notify();
                                            },
                                        ))
                                }),
                            ),
                        ),
                ),
            )
            .child(
                v_flex().gap(px(8.0)).child(label("Icon")).child(
                    Tabs::new("gallery-icon")
                        .active(icon_active)
                        .items(
                            default_items()
                                .into_iter()
                                .map(|item| item.icon(IconName::Flame).icon_size(px(18.0))),
                        )
                        .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                            this.active.insert(ICON_ID, id.clone());
                            cx.notify();
                        })),
                ),
            )
            .child(
                v_flex().gap(px(8.0)).child(label("Label")).child(
                    Tabs::new("gallery-label")
                        .active(self.active(LABEL_ID))
                        .items(
                            default_items()
                                .into_iter()
                                .map(|item| match item.id().as_ref() {
                                    "first" => item.label("Normal", LabelTheme::Normal),
                                    "disabled" => item.label("Danger", LabelTheme::Danger),
                                    _ => item.label("Warning", LabelTheme::Warning),
                                }),
                        )
                        .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                            this.active.insert(LABEL_ID, id.clone());
                            cx.notify();
                        })),
                ),
            )
            .child(
                v_flex().gap(px(8.0)).child(label("Custom width")).child(
                    Tabs::new("gallery-custom-width")
                        .active(self.active(WIDTH_ID))
                        .items(default_items().into_iter().map(|item| item.width(px(50.0))))
                        .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                            this.active.insert(WIDTH_ID, id.clone());
                            cx.notify();
                        })),
                ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(label("Custom content with overflow"))
                    .child(
                        div().w(px(620.0)).max_w_full().child(
                            Tabs::new("gallery-rich-title")
                                .active(self.active(RICH_TITLE_ID))
                                .overflow(TabsOverflow::Collapse)
                                .items(
                                    default_items()
                                        .into_iter()
                                        .zip(self.rich_titles.iter().cloned())
                                        .map(|(tab, view)| tab.content_view(view)),
                                )
                                .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                                    this.active.insert(RICH_TITLE_ID, id.clone());
                                    cx.notify();
                                })),
                        ),
                    ),
            )
            .child(
                v_flex().gap(px(8.0)).child(label("Counter")).child(
                    Tabs::new("gallery-counter")
                        .active(counter_active)
                        .items(
                            default_items()
                                .into_iter()
                                .enumerate()
                                .map(|(index, item)| {
                                    if item.is_disabled() {
                                        item
                                    } else {
                                        item.counter_value(index + 1)
                                    }
                                }),
                        )
                        .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                            this.active.insert(COUNTER_ID, id.clone());
                            cx.notify();
                        })),
                ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(label("Size"))
                    .child(
                        Tabs::new("gallery-size-m")
                            .size(TabsSize::M)
                            .active(size_m_active)
                            .items(default_items())
                            .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                                this.active.insert(SIZE_M_ID, id.clone());
                                cx.notify();
                            })),
                    )
                    .child(
                        Tabs::new("gallery-size-l")
                            .size(TabsSize::L)
                            .active(size_l_active)
                            .items(default_items())
                            .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                                this.active.insert(SIZE_L_ID, id.clone());
                                cx.notify();
                            })),
                    )
                    .child(
                        Tabs::new("gallery-size-xl")
                            .size(TabsSize::Xl)
                            .active(size_xl_active)
                            .items(default_items())
                            .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                                this.active.insert(SIZE_XL_ID, id.clone());
                                cx.notify();
                            })),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(label("Content overflow: wrap"))
                    .child(
                        div().w(px(600.0)).max_w_full().child(
                            Tabs::new("gallery-overflow-wrap")
                                .active(overflow_wrap_active)
                                .items(default_items())
                                .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                                    this.active.insert(OVERFLOW_WRAP_ID, id.clone());
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(label("Content overflow: collapse"))
                    .child(
                        div().w(px(600.0)).max_w_full().child(
                            Tabs::new("gallery-overflow-collapse")
                                .active(self.active(OVERFLOW_COLLAPSE_ID))
                                .overflow(TabsOverflow::Collapse)
                                .items(default_items())
                                .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                                    this.active.insert(OVERFLOW_COLLAPSE_ID, id.clone());
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(label("Content overflow: scroll"))
                    .child(
                        div().w(px(600.0)).max_w_full().child(
                            Tabs::new("gallery-overflow-scroll")
                                .active(overflow_scroll_active)
                                .overflow(TabsOverflow::Scroll)
                                .items(default_items())
                                .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                                    this.active.insert(OVERFLOW_SCROLL_ID, id.clone());
                                    cx.notify();
                                })),
                        ),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(label("Content overflow: selected tab as trigger"))
                    .child(
                        div().w(px(110.0)).child(
                            Tabs::new("gallery-overflow-lone")
                                .active(self.active(OVERFLOW_LONE_ID))
                                .overflow(TabsOverflow::Collapse)
                                .items(default_items())
                                .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                                    this.active.insert(OVERFLOW_LONE_ID, id.clone());
                                    cx.notify();
                                })),
                        ),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(label("Panels"))
                    .child(
                        Tabs::new("gallery-panels")
                            .active(panel_active)
                            .items(default_items())
                            .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                                this.active.insert(PANEL_ID, id.clone());
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .pt(px(10.0))
                            .child(Text::new(panel_content).color(TextColor::Secondary)),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(label("Activate on focus"))
                    .child(
                        Tabs::new("gallery-activate-on-focus")
                            .active(self.active(ACTIVATE_ON_FOCUS_ID))
                            .items(default_items())
                            .activate_on_focus(true)
                            .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                                this.active.insert(ACTIVATE_ON_FOCUS_ID, id.clone());
                                cx.notify();
                            })),
                    ),
            )
    }
}

fn label(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader1)
        .color(TextColor::Secondary)
}

const TITLES: [(&str, &str); 5] = [
    ("first", "First Tab"),
    ("active", "Active Tab"),
    ("disabled", "Disabled Tab"),
    ("fourth", "Fourth Long Text To Show Tab"),
    ("fifth", "One More Long Text Tab To Show"),
];

struct RichTabTitle(&'static str);

impl Render for RichTabTitle {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .when(
                gravity_uikit::theme::direction(cx).is_rtl(),
                Styled::flex_row_reverse,
            )
            .items_center()
            .gap(px(4.0))
            .child(Icon::new(IconName::SquarePlus).size(px(16.0)))
            .child(
                div()
                    .max_w(px(60.0))
                    .min_w_0()
                    .overflow_hidden()
                    .child(ellipsized_text(self.0.into())),
            )
            .child(Icon::new(IconName::SquareXmark).size(px(16.0)))
    }
}

fn default_items() -> Vec<TabItem> {
    TITLES
        .iter()
        .map(|&(id, title)| {
            TabItem::new(id, title)
                .disabled(id == "disabled")
                .hover_title(if id == "disabled" { "disabled" } else { title })
        })
        .collect()
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-tabs", cx, |_window, cx| TabsDemo::new(cx))
}
