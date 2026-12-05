//! Gallery section: Link.
//!
//! Mirrors the Gravity UI Storybook "Link" stories: the normal/primary/secondary views,
//! underlines, inline usage and a stateful click demo (desktop links call `on_click` instead of
//! navigating).

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Link, LinkView};

fn block(title: &'static str, children: impl IntoElement) -> gpui::Div {
    v_flex()
        .gap(px(8.0))
        .child(
            Text::new(title)
                .variant(TextVariant::Caption2)
                .color(TextColor::Hint),
        )
        .child(children)
}

fn row() -> gpui::Div {
    h_flex().flex_wrap().items_center().gap(px(20.0))
}

fn link(id: &str, text: &str, view: LinkView) -> Link {
    Link::new(format!("link-{id}"))
        .child(text.to_owned())
        .view(view)
}

struct ClickDemo {
    clicks: usize,
}

impl Render for ClickDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        row()
            .child(
                Link::new("link-click-demo")
                    .child("Click me")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
            .child(
                Text::new(format!("clicked {} times", self.clicks))
                    .variant(TextVariant::Caption2)
                    .color(TextColor::Secondary),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let click_demo = window.use_keyed_state("section-link-click", cx, |_, _cx| {
        ClickDemo { clicks: 0 }
    });

    let views = row()
        .child(link("normal", "Normal", LinkView::Normal))
        .child(link("primary", "Primary", LinkView::Primary))
        .child(link("secondary", "Secondary", LinkView::Secondary));

    let underlines = row()
        .child(
            Link::new("link-underline-normal")
                .child("Normal")
                .underline(true),
        )
        .child(
            Link::new("link-underline-primary")
                .child("Primary")
                .view(LinkView::Primary)
                .underline(true),
        )
        .child(
            Link::new("link-underline-secondary")
                .child("Secondary")
                .view(LinkView::Secondary)
                .underline(true),
        );

    let inline = h_flex()
        .flex_wrap()
        .items_baseline()
        .gap(px(4.0))
        .child(Text::new("Read the"))
        .child(link("inline-docs", "documentation", LinkView::Normal))
        .child(Text::new("or the"))
        .child(link("inline-faq", "FAQ", LinkView::Primary))
        .child(Text::new("before you continue."));

    v_flex()
        .gap(px(24.0))
        .child(block("Views", views))
        .child(block("Underline", underlines))
        .child(block("Inline in text", inline))
        .child(block("Click handler (no navigation)", click_demo))
}
