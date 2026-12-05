//! Gallery section: Tabs.
//!
//! Mirrors the Gravity UI Storybook "TabList" stories: default, icons, counters, sizes, disabled
//! tabs, content overflow and tab panels.

use std::collections::HashMap;

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{TabItem, Tabs, TabsOverflow, TabsSize};

const DEFAULT_ID: &str = "default";
const ICON_ID: &str = "icon";
const COUNTER_ID: &str = "counter";
const SIZE_M_ID: &str = "size-m";
const SIZE_L_ID: &str = "size-l";
const SIZE_XL_ID: &str = "size-xl";
const OVERFLOW_WRAP_ID: &str = "overflow-wrap";
const OVERFLOW_SCROLL_ID: &str = "overflow-scroll";
const PANEL_ID: &str = "panels";

struct TabsDemo {
    active: HashMap<&'static str, SharedString>,
}

impl TabsDemo {
    fn new() -> Self {
        let mut active = HashMap::new();
        for key in [
            DEFAULT_ID,
            ICON_ID,
            COUNTER_ID,
            SIZE_M_ID,
            SIZE_L_ID,
            SIZE_XL_ID,
            OVERFLOW_WRAP_ID,
            OVERFLOW_SCROLL_ID,
            PANEL_ID,
        ] {
            active.insert(key, "first".into());
        }
        Self { active }
    }

    fn active(&self, key: &'static str) -> SharedString {
        self.active.get(key).cloned().unwrap_or_else(|| "first".into())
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
                v_flex()
                    .gap(px(8.0))
                    .child(label("Default"))
                    .child(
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
                v_flex()
                    .gap(px(8.0))
                    .child(label("Icon"))
                    .child(
                        Tabs::new("gallery-icon")
                            .active(icon_active)
                            .items(default_items().into_iter().map(|item| {
                                item.icon(IconName::Flame)
                            }))
                            .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                                this.active.insert(ICON_ID, id.clone());
                                cx.notify();
                            })),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(label("Counter"))
                    .child(
                        Tabs::new("gallery-counter")
                            .active(counter_active)
                            .items(default_items().into_iter().enumerate().map(
                                |(index, item)| {
                                    if item.is_disabled() {
                                        item
                                    } else {
                                        item.counter_value(index + 1)
                                    }
                                },
                            ))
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
                        div().w(px(600.0)).child(
                            Tabs::new("gallery-overflow-wrap")
                                .active(overflow_wrap_active)
                                .items(default_items())
                                .on_change(cx.listener(
                                    |this, id: &SharedString, _, cx| {
                                        this.active.insert(OVERFLOW_WRAP_ID, id.clone());
                                        cx.notify();
                                    },
                                )),
                        ),
                    )
                    .child(label("Content overflow: scroll"))
                    .child(
                        div().w(px(600.0)).child(
                            Tabs::new("gallery-overflow-scroll")
                                .active(overflow_scroll_active)
                                .overflow(TabsOverflow::Scroll)
                                .items(default_items())
                                .on_change(cx.listener(
                                    |this, id: &SharedString, _, cx| {
                                        this.active.insert(OVERFLOW_SCROLL_ID, id.clone());
                                        cx.notify();
                                    },
                                )),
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
    }
}

fn label(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader1)
        .color(TextColor::Secondary)
}

fn default_items() -> Vec<TabItem> {
    vec![
        TabItem::new("first", "First Tab"),
        TabItem::new("active", "Active Tab"),
        TabItem::new("disabled", "Disabled Tab").disabled(true),
        TabItem::new("fourth", "Fourth Long Text To Show Tab"),
        TabItem::new("fifth", "One More Long Text Tab To Show"),
    ]
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-tabs", cx, |_window, _cx| TabsDemo::new())
}
