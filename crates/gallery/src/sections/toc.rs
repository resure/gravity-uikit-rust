use gpui::{
    App, Context, IntoElement, Render, ScrollHandle, SharedString, Window, div, prelude::*, px,
};

use gravity_uikit::theme::ActiveTheme as _;
use gravity_uikit::{
    Direction, Text, TextColor, TextVariant, ThemeProvider, Toc, TocItem, h_flex, v_flex,
};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "with-links",
        title: "With Links",
    },
];

const STORY_VALUES: [&str; 6] = ["vm", "info", "disk", "control", "snapshots", "images"];

struct TocStory {
    links: bool,
    active: SharedString,
}

impl Render for TocStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = cx.weak_entity();
        v_flex().w_full().max_w(px(416.0)).child(
            Toc::new("toc-story")
                .items(disk_tree(!self.links, Some(STORY_VALUES)))
                .value(self.active.clone())
                .on_update(move |value, _, cx| {
                    let _ = state.update(cx, |story, cx| {
                        story.active = value;
                        cx.notify();
                    });
                }),
        )
    }
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state(SharedString::from(format!("toc-story-{id}")), cx, |_, _| {
        TocStory {
            links: id == "with-links",
            active: "control".into(),
        }
    })
}

struct TocDemo {
    active: SharedString,
    rtl_active: SharedString,
    links_active: SharedString,
    article_scroll: ScrollHandle,
}

const SECTIONS: [(&str, &str, &str); 6] = [
    (
        "vm-create",
        "Virtual machine creation",
        "Choose a machine image, assign resources, and configure network access.",
    ),
    (
        "vm-info",
        "Getting information about a group of virtual machines",
        "Review machine names, current status, and the network assigned to each instance.",
    ),
    (
        "disk",
        "Disk",
        "Virtual machines can use separate disks for system and application data.",
    ),
    (
        "disk-controls",
        "Disk controls",
        "Attach a data disk and manage its size from the machine settings.",
    ),
    (
        "disk-snapshots",
        "Disk snapshots",
        "Take a snapshot before changing the disk or installing new software.",
    ),
    (
        "images",
        "Images with preinstalled software",
        "Start with an image that includes the tools the machine needs.",
    ),
];

fn entry(label: &'static str, value: &'static str) -> TocItem {
    TocItem::new(div().child(label)).value(value)
}

fn disk_tree(deep: bool, values: Option<[&'static str; 6]>) -> Vec<TocItem> {
    let section_entry = |index: usize| {
        let (id, title, _) = SECTIONS[index];
        let id = values.map_or(id, |values| values[index]);
        let item = entry(title, id);
        if deep {
            item
        } else {
            item.href(format!("#{id}"))
        }
    };
    let mut controls = section_entry(3);
    let mut snapshots = section_entry(4);
    if deep {
        controls = controls.items([entry("Floppy", "floppy"), entry("Hard", "hard")]);
        snapshots = snapshots.item(entry("Standard", "standard"));
    }
    vec![
        section_entry(0),
        section_entry(1),
        section_entry(2).items([controls, snapshots]),
        section_entry(5),
    ]
}

fn caption(text: &'static str) -> Text {
    Text::new(text).variant(TextVariant::Subheader1)
}

impl Render for TocDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let main_entity = cx.entity().downgrade();
        let main = Toc::new("toc-main")
            .items(disk_tree(true, None))
            .value(self.active.clone())
            .on_update(move |value, _window, cx| {
                let _ = main_entity.update(cx, |this, cx| {
                    this.active = value;
                    cx.notify();
                });
            });

        let rtl_entity = cx.entity().downgrade();
        let rtl = ThemeProvider::new(cx.theme().clone())
            .id("gallery-toc-rtl")
            .direction(Direction::Rtl)
            .child(
                Toc::new("toc-rtl")
                    .items(disk_tree(true, None))
                    .value(self.rtl_active.clone())
                    .on_update(move |value, _window, cx| {
                        let _ = rtl_entity.update(cx, |this, cx| {
                            this.rtl_active = value;
                            cx.notify();
                        });
                    }),
            );

        let links_entity = cx.entity().downgrade();
        let article_scroll = self.article_scroll.clone();
        let links = Toc::new("toc-links")
            .items(disk_tree(false, None))
            .value(self.links_active.clone())
            .max_height(px(150.0))
            .on_update(move |value, _, cx| {
                let _ = links_entity.update(cx, |this, cx| {
                    this.links_active = value;
                    cx.notify();
                });
            })
            .on_navigate(move |href, window, _| {
                if let Some(fragment) = href.strip_prefix('#')
                    && let Some(index) = SECTIONS.iter().position(|(id, _, _)| *id == fragment)
                {
                    article_scroll.scroll_to_top_of_item(index);
                    window.refresh();
                }
            });
        let article = gravity_uikit::ScrollContainer::new("toc-linked-sections")
            .height(px(184.0))
            .with_scroll_handle(self.article_scroll.clone())
            .children(SECTIONS.into_iter().map(|(_, title, description)| {
                v_flex()
                    .flex_shrink_0()
                    .min_h(px(184.0))
                    .gap(px(8.0))
                    .pr(px(16.0))
                    .child(caption(title))
                    .child(Text::new(description).color(TextColor::Secondary))
            }));

        h_flex()
            .flex_wrap()
            .items_start()
            .gap(px(32.0))
            .child(
                v_flex()
                    .w(px(416.0))
                    .max_w_full()
                    .gap(px(8.0))
                    .child(caption("Default"))
                    .child(main)
                    .child(div().mt(px(16.0)).child(caption("Right to left")))
                    .child(rtl),
            )
            .child(
                v_flex().gap(px(8.0)).child(caption("With links")).child(
                    h_flex()
                        .flex_wrap()
                        .items_start()
                        .gap(px(20.0))
                        .child(div().w(px(280.0)).child(links))
                        .child(div().w(px(300.0)).max_w_full().child(article)),
                ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-toc", cx, |_, _| TocDemo {
        active: "disk-controls".into(),
        rtl_active: "disk-controls".into(),
        links_active: "vm-create".into(),
        article_scroll: ScrollHandle::new(),
    })
}

#[cfg(test)]
#[gpui::test]
fn gallery_scroll_preserves_article_targets(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let scroll = ScrollHandle::new();
    let (_, cx) = cx.add_window_view(|_, _| TocDemo {
        active: "disk-controls".into(),
        rtl_active: "disk-controls".into(),
        links_active: "vm-create".into(),
        article_scroll: scroll.clone(),
    });
    for index in [3, 5, 0] {
        cx.update(|window, _| {
            scroll.scroll_to_top_of_item(index);
            window.refresh();
        });
        cx.run_until_parked();
        assert_eq!(scroll.offset().y, px(-184.0 * index as f32));
    }
}
