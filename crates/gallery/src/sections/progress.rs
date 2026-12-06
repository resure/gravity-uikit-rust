//! Gallery section: Progress.
//!
//! Mirrors the Gravity UI Storybook "Progress" stories: default, themes, sizes, stacked bars,
//! loading and custom colours.

use std::time::Duration;

use gpui::{App, Context, IntoElement, SharedString, Task, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Progress, ProgressColorStop, ProgressSize, ProgressStackItem, ProgressTheme};

use super::ExampleInfo;
use crate::imported_theme::ImportedTheme;

const STORY_PALETTE: &str = include_str!("../../../../assets/gravity/progress-stories.css");

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "theme",
        title: "Theme",
    },
    ExampleInfo {
        id: "custom",
        title: "Custom",
    },
    ExampleInfo {
        id: "stack",
        title: "Stack",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "animation",
        title: "Animation",
    },
    ExampleInfo {
        id: "color-stops",
        title: "Color Stops",
    },
];

struct AnimationDemo {
    value: u8,
    tick: Option<Task<()>>,
}

impl Render for AnimationDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.tick.is_none() {
            self.tick = Some(cx.spawn(async |demo, cx| {
                let executor = cx.background_executor().clone();
                loop {
                    executor.timer(Duration::from_secs(2)).await;
                    if demo
                        .update(cx, |demo, cx| {
                            demo.value = if demo.value == 100 {
                                40
                            } else {
                                demo.value + 20
                            };
                            cx.notify();
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            }));
        }
        animation_bar("progress-story-animation", self.value)
    }
}

fn animation_bar(id: &'static str, value: u8) -> Progress {
    let theme = if value == 100 {
        ProgressTheme::Success
    } else {
        ProgressTheme::Info
    };
    Progress::new(id)
        .value(f32::from(value))
        .theme(theme)
        .text(format!("{value}/100"))
}

fn story_palette(window: &mut Window, cx: &mut App) -> Theme {
    window
        .use_keyed_state("progress-story-palette", cx, |_, _| {
            ImportedTheme::parse(STORY_PALETTE, &[]).expect("bundled Progress palette")
        })
        .read(cx)
        .theme(cx.theme().mode)
}

fn custom(palette: &Theme, theme: &Theme) -> Progress {
    Progress::new("progress-custom")
        .value(50.0)
        .color(palette.color.base_info_heavy)
        .track_color(palette.color.base_info_light)
        .filled_text_color(theme.color.text_light_primary)
        .text("custom")
}

fn color_stops(palette: &Theme) -> [Progress; 3] {
    let stops = [
        ProgressColorStop::new(20.0, ProgressTheme::Danger).color(palette.color.base_danger_heavy),
        ProgressColorStop::new(50.0, ProgressTheme::Warning)
            .color(palette.color.base_warning_heavy),
        ProgressColorStop::new(100.0, ProgressTheme::Success)
            .color(palette.color.base_positive_heavy),
    ];
    [10, 35, 75].map(|value| {
        Progress::new(format!("progress-stop-{value}"))
            .value(value as f32)
            .color_stops(stops)
            .text(format!("Custom color at {value}%"))
    })
}

fn themed_bars() -> impl Iterator<Item = Progress> {
    ProgressTheme::ALL.into_iter().map(|theme| {
        Progress::new(format!("progress-theme-{}", theme.name()))
            .value(50.0)
            .theme(theme)
            .text(theme.name())
    })
}

fn base_stack() -> Progress {
    Progress::new("progress-stack-themes").stack([
        ProgressStackItem::new(20.0).theme(ProgressTheme::Default),
        ProgressStackItem::new(20.0).theme(ProgressTheme::Success),
        ProgressStackItem::new(20.0).theme(ProgressTheme::Warning),
        ProgressStackItem::new(20.0).theme(ProgressTheme::Danger),
        ProgressStackItem::new(20.0).theme(ProgressTheme::Info),
    ])
}

fn content_stack() -> Progress {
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
    ])
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let story = v_flex().w_full().gap(px(18.0));
    match id {
        "default" => story.child(Progress::new("progress-story-default")),
        "theme" => story.children(themed_bars()),
        "custom" => story.child(custom(&story_palette(window, cx), cx.theme())),
        "stack" => {
            let palette = story_palette(window, cx).color;
            story
                .child(base_stack())
                .child(
                    Progress::new("progress-stack-custom")
                        .stack(
                            [
                                palette.base_danger_medium,
                                palette.base_positive_medium,
                                palette.base_danger_light,
                            ]
                            .map(|color| ProgressStackItem::new(100.0 / 3.0).color(color)),
                        )
                        .text("Progress with custom colors"),
                )
                .child(content_stack())
        }
        "size" => story.children(
            [
                (ProgressSize::M, ProgressTheme::Success, 80.0),
                (ProgressSize::S, ProgressTheme::Warning, 60.0),
                (ProgressSize::Xs, ProgressTheme::Danger, 70.0),
            ]
            .map(|(size, theme, value)| {
                Progress::new(format!("progress-story-size-{}", size.name()))
                    .value(value)
                    .size(size)
                    .theme(theme)
            }),
        ),
        "animation" => {
            story.child(
                window.use_keyed_state("progress-story-animation", cx, |_, _| AnimationDemo {
                    value: 40,
                    tick: None,
                }),
            )
        }
        "color-stops" => story.children(color_stops(&story_palette(window, cx))),
        _ => unreachable!(),
    }
}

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

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let default = v_flex()
        .gap(px(12.0))
        .child(Progress::new("progress-default").value(50.0));

    let filled_text = cx.theme().color.text_light_primary;
    let rtl = v_flex()
        .gap(px(12.0))
        .child(
            Progress::new("progress-rtl")
                .value(50.0)
                .theme(ProgressTheme::Info)
                .filled_text_color(filled_text)
                .text("50%")
                .rtl(true),
        )
        .child(
            Progress::new("progress-rtl-stack")
                .value(60.0)
                .stack([
                    ProgressStackItem::new(20.0)
                        .theme(ProgressTheme::Info)
                        .content("First")
                        .title("Ready"),
                    ProgressStackItem::new(20.0)
                        .theme(ProgressTheme::Success)
                        .content("Second")
                        .title("Complete"),
                    ProgressStackItem::new(20.0)
                        .theme(ProgressTheme::Warning)
                        .content("Third")
                        .title("Pending"),
                    ProgressStackItem::new(40.0).theme(ProgressTheme::Misc),
                ])
                .rtl(true),
        );

    let animated_value = window.use_keyed_state("progress-animated-value", cx, |_, _| 40);
    let progress = *animated_value.read(cx);
    let animation = v_flex()
        .items_start()
        .gap(px(12.0))
        .child(animation_bar("progress-animated", progress))
        .child(
            Button::new("advance-progress")
                .label("Advance")
                .on_click(move |_, _, cx| {
                    animated_value.update(cx, |value, cx| {
                        *value = if *value == 100 { 40 } else { *value + 20 };
                        cx.notify();
                    });
                }),
        );

    let themes = v_flex().gap(px(12.0)).children(themed_bars());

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

    let stack = v_flex()
        .gap(px(12.0))
        .child(base_stack())
        .child(content_stack())
        .child(Progress::new("progress-stack-mixed").stack([
            ProgressStackItem::new(40.0).theme(ProgressTheme::Info),
            ProgressStackItem::new(30.0).loading(true),
            ProgressStackItem::new(30.0).theme(ProgressTheme::Warning),
        ]))
        .child(Progress::new("progress-stack-limited").value(60.0).stack([
            ProgressStackItem::new(20.0).theme(ProgressTheme::Default),
            ProgressStackItem::new(20.0).theme(ProgressTheme::Success),
            ProgressStackItem::new(20.0).theme(ProgressTheme::Warning),
            ProgressStackItem::new(20.0).theme(ProgressTheme::Danger),
            ProgressStackItem::new(20.0).theme(ProgressTheme::Info),
        ]));

    let palette = story_palette(window, cx);
    let color_stops = v_flex().gap(px(12.0)).children(color_stops(&palette));
    let loading = v_flex()
        .gap(px(12.0))
        .child(
            Progress::new("progress-loading")
                .value(45.0)
                .theme(ProgressTheme::Info)
                .text("Loading…")
                .loading(true),
        )
        .child(custom(&palette, cx.theme()));

    v_flex()
        .gap(px(24.0))
        .child(group("Default", default))
        .child(group("Right to left", rtl))
        .child(group("Animation", animation))
        .child(group("Theme", themes))
        .child(group("Size", sizes))
        .child(group("Stack", stack))
        .child(group("Color stops", color_stops))
        .child(group("Loading", loading))
}
