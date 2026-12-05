//! Gallery section: Label.
//!
//! Mirrors the Gravity UI Storybook "Label" stories: themes, sizes, the four types, icons, values,
//! interaction/disabled/loading states, plus small stateful demos of the close and copy add-ons.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Label, LabelSize, LabelTheme, LabelType};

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
    h_flex().flex_wrap().items_center().gap(px(10.0))
}

struct ClosableLabels {
    count: usize,
}

impl Render for ClosableLabels {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut row = row();
        let themes = [LabelTheme::Info, LabelTheme::Success, LabelTheme::Unknown];
        for index in 0..self.count {
            let theme = themes[index % themes.len()];
            row = row.child(
                Label::new(format!("closable-label-{index}"))
                    .content(format!("Tag {}", index + 1))
                    .size(LabelSize::S)
                    .theme(theme)
                    .label_type(LabelType::Close)
                    .on_close_click(cx.listener(move |this, _, _, cx| {
                        this.count -= 1;
                        cx.notify();
                    })),
            );
        }
        row
    }
}

struct CopyDemo {
    copied: usize,
}

impl Render for CopyDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        row()
            .child(
                Label::new("copy-label")
                    .content("Copy me")
                    .size(LabelSize::S)
                    .label_type(LabelType::Copy)
                    .copy_text("I'm copied text")
                    .on_copy(move |_text: &str, _window, cx| {
                        this.update(cx, |this, cx| {
                            this.copied += 1;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Text::new(format!("copied {} times", self.copied))
                    .variant(TextVariant::Caption2)
                    .color(TextColor::Secondary),
            )
    }
}

fn label(id: &str, content: &str, size: LabelSize) -> Label {
    Label::new(format!("label-{id}"))
        .content(content.to_owned())
        .size(size)
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let closable =
        window.use_keyed_state("section-label-closable", cx, |_, _cx| ClosableLabels { count: 3 });
    let copy_demo =
        window.use_keyed_state("section-label-copy", cx, |_, _cx| CopyDemo { copied: 0 });

    let mut sizes = row();
    for size in [LabelSize::X2s, LabelSize::Xs, LabelSize::S, LabelSize::M] {
        sizes = sizes.child(
            label(
                &format!("size-{}", size.name()),
                &format!("Size {}", size.name()),
                size,
            ),
        );
    }

    let mut themes = row();
    for theme in LabelTheme::ALL {
        themes = themes.child(
            Label::new(format!("label-theme-{}", theme.name()))
                .content(theme.name())
                .theme(theme)
                .size(LabelSize::Xs),
        );
    }

    let types = row()
        .child(label("type-default", "Default", LabelSize::S))
        .child(
            Label::new("label-type-icon")
                .content("Icon")
                .icon(IconName::Check)
                .size(LabelSize::S),
        )
        .child(
            Label::new("label-type-info")
                .content("Info")
                .label_type(LabelType::Info)
                .size(LabelSize::S),
        )
        .child(
            Label::new("label-type-copy")
                .content("Copy")
                .label_type(LabelType::Copy)
                .copy_text("Copy")
                .size(LabelSize::S),
        )
        .child(
            Label::new("label-type-close")
                .content("Close")
                .label_type(LabelType::Close)
                .size(LabelSize::S),
        )
        .child(
            Label::new("label-type-value")
                .content("Key")
                .value("Value")
                .size(LabelSize::S),
        )
        .child(
            Label::new("label-type-interactive")
                .content("Interactive")
                .interactive(true)
                .size(LabelSize::S),
        )
        .child(
            Label::new("label-type-disabled")
                .content("Disabled")
                .disabled(true)
                .size(LabelSize::S),
        )
        .child(
            Label::new("label-type-loading")
                .content("Loading")
                .loading(true)
                .theme(LabelTheme::Clear)
                .size(LabelSize::S),
        );

    let mut icon_only = row();
    for size in [LabelSize::X2s, LabelSize::Xs, LabelSize::S, LabelSize::M] {
        icon_only = icon_only.child(
            Label::new(format!("label-icon-{}", size.name()))
                .icon(IconName::Gear)
                .theme(LabelTheme::Info)
                .size(size),
        );
    }

    let mut values = row();
    for size in [LabelSize::X2s, LabelSize::Xs, LabelSize::S, LabelSize::M] {
        values = values.child(
            Label::new(format!("label-value-{}", size.name()))
                .content("Key")
                .value("Value")
                .theme(LabelTheme::Utility)
                .size(size),
        );
    }

    let clear = row()
        .child(
            Label::new("label-clear-icon")
                .content("Clear")
                .icon(IconName::Check)
                .theme(LabelTheme::Clear)
                .size(LabelSize::S),
        )
        .child(
            Label::new("label-clear-close")
                .content("Clear")
                .label_type(LabelType::Close)
                .theme(LabelTheme::Clear)
                .size(LabelSize::S),
        )
        .child(
            Label::new("label-disabled-close")
                .content("Disabled")
                .label_type(LabelType::Close)
                .disabled(true)
                .size(LabelSize::S),
        )
        .child(
            Label::new("label-disabled-loading")
                .content("Loading")
                .loading(true)
                .disabled(true)
                .size(LabelSize::S),
        );

    v_flex()
        .gap(px(20.0))
        .child(block("Sizes", sizes))
        .child(block("Themes", themes))
        .child(block("Types and states", types))
        .child(block("Icon only", icon_only))
        .child(block("Value", values))
        .child(block("Clear theme and disabled", clear))
        .child(block("Close add-on (click × to remove)", closable))
        .child(block("Copy add-on (click the copy icon)", copy_demo))
}
