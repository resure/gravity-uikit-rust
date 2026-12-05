//! Gallery section: Progress.
//!
//! Mirrors the Gravity UI Storybook "Progress" stories: default, themes, sizes, stacked bars,
//! loading and custom colours.

use gpui::{App, IntoElement, SharedString, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Progress, ProgressSize, ProgressStackItem, ProgressTheme};

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

fn bar(
    id: impl Into<SharedString>,
    value: f32,
    theme: ProgressTheme,
    text: &'static str,
) -> impl IntoElement {
    Progress::new(id).value(value).theme(theme).text(text)
}

pub fn section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    // "Default" story: `<Progress value={50} />` — the `text` prop defaults to an empty string,
    // so the default bar has no inner label.
    let default = v_flex()
        .gap(px(12.0))
        .child(Progress::new("progress-default").value(50.0));

    // "Theme" story.
    let mut themes = v_flex().gap(px(12.0));
    for theme in ProgressTheme::ALL {
        themes = themes.child(bar(
            format!("progress-theme-{}", theme.name()),
            50.0,
            theme,
            theme.name(),
        ));
    }

    // "Size" story: only `m` shows the inner text.
    let sizes = v_flex()
        .gap(px(12.0))
        .child(bar("progress-size-m", 80.0, ProgressTheme::Success, "80%"))
        .child(
            Progress::new("progress-size-s")
                .value(60.0)
                .theme(ProgressTheme::Warning)
                .size(ProgressSize::S),
        )
        .child(
            Progress::new("progress-size-xs")
                .value(70.0)
                .theme(ProgressTheme::Danger)
                .size(ProgressSize::Xs),
        );

    // "Stack" story: themed segments, per-segment content and a loading segment.
    let stack = v_flex()
        .gap(px(12.0))
        .child(Progress::new("progress-stack-themes").stack([
            ProgressStackItem::new(20.0).theme(ProgressTheme::Default),
            ProgressStackItem::new(20.0).theme(ProgressTheme::Success),
            ProgressStackItem::new(20.0).theme(ProgressTheme::Warning),
            ProgressStackItem::new(20.0).theme(ProgressTheme::Danger),
            ProgressStackItem::new(20.0).theme(ProgressTheme::Info),
        ]))
        .child(
            Progress::new("progress-stack-content").stack([
                ProgressStackItem::new(25.0)
                    .theme(ProgressTheme::Default)
                    .content("First"),
                ProgressStackItem::new(25.0)
                    .theme(ProgressTheme::Success)
                    .content("Second"),
                ProgressStackItem::new(25.0)
                    .theme(ProgressTheme::Warning)
                    .content("Third"),
                ProgressStackItem::new(25.0)
                    .theme(ProgressTheme::Danger)
                    .content("Fourth"),
            ]),
        )
        .child(Progress::new("progress-stack-mixed").stack([
            ProgressStackItem::new(40.0).theme(ProgressTheme::Info),
            ProgressStackItem::new(30.0).loading(true),
            ProgressStackItem::new(30.0).theme(ProgressTheme::Warning),
        ]));

    // "Animation"/loading: the filled part gets Gravity's diagonal stripes. The second bar
    // demonstrates the custom `color` override (Gravity's "Custom" story uses a custom CSS
    // variable; here it is a theme token).
    let custom_color = cx.theme().color.base_brand;
    let loading = v_flex()
        .gap(px(12.0))
        .child(
            Progress::new("progress-loading")
                .value(45.0)
                .theme(ProgressTheme::Info)
                .text("Loading…")
                .loading(true),
        )
        .child(
            Progress::new("progress-custom-color")
                .value(65.0)
                .color(custom_color)
                .text("Custom color"),
        );

    v_flex()
        .gap(px(24.0))
        .child(group("Default", default))
        .child(group("Theme", themes))
        .child(group("Size", sizes))
        .child(group("Stack", stack))
        .child(group("Loading", loading))
}
