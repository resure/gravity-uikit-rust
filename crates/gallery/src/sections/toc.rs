//! Gallery section: Toc.
//!
//! Mirrors the Gravity UI Storybook "Toc" stories: the default nested table of contents and a flat
//! "with links" variant. The active item is controlled by the demo entity; clicking an item updates
//! it (desktop parity: no `href` navigation).

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Toc, TocItem, h_flex, v_flex};

struct TocDemo {
    active: SharedString,
    links_active: SharedString,
}

fn entry(label: &'static str, value: &'static str) -> TocItem {
    TocItem::new(div().child(label)).value(value)
}

fn disk_tree() -> Vec<TocItem> {
    vec![
        entry("Virtual machine creation", "vm-create"),
        entry(
            "Getting information about a group of virtual machines",
            "vm-info",
        ),
        entry("Disk", "disk").items([
            entry("Disk controls", "disk-controls")
                .item(entry("Floppy", "floppy"))
                .item(entry("Hard", "hard")),
            entry("Disk snapshots", "disk-snapshots").item(entry("Standard", "standard")),
        ]),
        entry("Images with preinstalled software", "images"),
    ]
}

impl TocDemo {
    fn caption(text: &'static str, theme: &Theme) -> impl IntoElement {
        div()
            .text_variant(TextVariant::Caption2, theme)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(theme.color.text_hint)
            .child(text)
    }
}

impl Render for TocDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();

        let main_entity = cx.entity().downgrade();
        let main = Toc::new("toc-main")
            .items(disk_tree())
            .value(self.active.clone())
            .on_update(move |value, _window, cx| {
                let _ = main_entity.update(cx, |this: &mut TocDemo, cx| {
                    this.active = value;
                    cx.notify();
                });
            });

        let links_entity = cx.entity().downgrade();
        let links_items = vec![
            entry("Overview", "overview"),
            entry("Getting started", "getting-started"),
            entry("API reference", "api"),
            entry("Examples", "examples"),
            entry("FAQ", "faq"),
        ];
        let links = Toc::new("toc-links")
            .items(links_items)
            .value(self.links_active.clone())
            .on_update(move |value, _window, cx| {
                let _ = links_entity.update(cx, |this: &mut TocDemo, cx| {
                    this.links_active = value;
                    cx.notify();
                });
            });

        v_flex()
            .gap(px(24.0))
            .child(
                h_flex()
                    .items_start()
                    .gap(px(64.0))
                    .child(
                        v_flex()
                            .gap(px(8.0))
                            .child(Self::caption("Default (nested, active item)", &theme))
                            .child(div().w(px(340.0)).child(main)),
                    )
                    .child(
                        v_flex()
                            .gap(px(8.0))
                            .child(Self::caption("With links (flat)", &theme))
                            .child(div().w(px(260.0)).child(links)),
                    ),
            )
            .child(
                div()
                    .text_variant(TextVariant::Body1, &theme)
                    .text_color(theme.color.text_secondary)
                    .child(format!(
                        "Active: {} — desktop parity: items call on_update, there is no href",
                        self.active
                    )),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-toc", cx, |_, _cx| TocDemo {
            active: "disk-controls".into(),
            links_active: "getting-started".into(),
        })
}
