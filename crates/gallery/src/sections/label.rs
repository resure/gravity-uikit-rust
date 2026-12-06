//! Gallery section: Label.
//!
//! Mirrors the Gravity UI Storybook "Label" stories: themes, sizes, the four types, icons, values,
//! interaction/disabled/loading states, plus small stateful demos of the close and copy add-ons.

use gpui::{App, Context, Div, IntoElement, Pixels, Render, Window, div, font, prelude::*, px};
use gravity_uikit::prelude::*;
use gravity_uikit::theme::direction;
use gravity_uikit::{Label, LabelSize, LabelTheme, LabelType, Link};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "theme",
        title: "Theme",
    },
    ExampleInfo {
        id: "icon",
        title: "Icon",
    },
    ExampleInfo {
        id: "interactive",
        title: "Interactive",
    },
    ExampleInfo {
        id: "copy",
        title: "Copy",
    },
    ExampleInfo {
        id: "close",
        title: "Close",
    },
    ExampleInfo {
        id: "info",
        title: "Info",
    },
    ExampleInfo {
        id: "value",
        title: "Value",
    },
    ExampleInfo {
        id: "link-wrapper",
        title: "Link Wrapper",
    },
    ExampleInfo {
        id: "loading",
        title: "Loading",
    },
    ExampleInfo {
        id: "width",
        title: "Width",
    },
    ExampleInfo {
        id: "showcase-story",
        title: "Showcase",
    },
];

const SIZES: [LabelSize; 4] = [LabelSize::X2s, LabelSize::Xs, LabelSize::S, LabelSize::M];

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let rtl = direction(cx).is_rtl();
    let showcase_row = || {
        h_flex()
            .when(rtl, Styled::flex_row_reverse)
            .w_full()
            .flex_wrap()
            .items_start()
            .gap(px(24.0))
    };
    let content = || Label::new(format!("story-label-{id}")).content("Content");
    match id {
        "default" => showcase_row().child(content()),
        "size" => showcase_row()
            .children(SIZES.map(|size| label(size.name(), &format!("Size {}", size.name()), size))),
        "theme" => showcase_row().children(
            LabelTheme::ALL
                .into_iter()
                .zip([
                    "Normal", "Info", "Success", "Warning", "Danger", "Utility", "Unknown", "Clear",
                ])
                .map(|(theme, title)| {
                    Label::new(format!("story-label-theme-{}", theme.name()))
                        .content(title)
                        .theme(theme)
                }),
        ),
        "icon" => showcase_row()
            .child(Label::new("story-label-icon-only").icon(IconName::Check))
            .child(content().icon(IconName::Check)),
        "interactive" => showcase_row()
            .child(
                Label::new("story-label-hover")
                    .content("Interactive")
                    .interactive(true),
            )
            .child(
                Label::new("story-label-click")
                    .content("With onClick")
                    .on_click(|_, _, _| {}),
            ),
        "copy" => showcase_row().child(
            content()
                .label_type(LabelType::Copy)
                .copy_text("I'm copied text"),
        ),
        "close" => showcase_row().child(content().label_type(LabelType::Close)),
        "info" => showcase_row().child(content().label_type(LabelType::Info)),
        "value" => showcase_row().child(
            Label::new("story-label-value")
                .content("Key")
                .value("Value"),
        ),
        "link-wrapper" => showcase_row().child(
            Link::new("story-label-link")
                .content(content())
                .href("https://gravity-ui.com/"),
        ),
        "loading" => showcase_row().child(content().loading(true)),
        "width" => showcase_row().child(width_story(cx, rtl)),
        "showcase-story" => div().w_full().child(showcase(window, cx, rtl)),
        _ => unreachable!(),
    }
}

fn width_story(cx: &App, rtl: bool) -> Div {
    v_flex()
        .w(px(108.0))
        .items_start()
        .when(rtl, Styled::items_end)
        .gap(px(13.0))
        .py(px(15.0))
        .px(px(2.0))
        .border_2()
        .border_dashed()
        .border_color(cx.theme().color.text_secondary)
        .overflow_hidden()
        .children(
            [
                ("none none none", None, px(160.0)),
                ("none", Some("none none"), px(160.0)),
                ("auto auto auto", None, px(100.0)),
                ("auto", Some("auto auto"), px(100.0)),
            ]
            .into_iter()
            .enumerate()
            .map(|(index, (key, value, width))| {
                h_flex()
                    .w(width)
                    .flex_shrink_0()
                    .when(rtl, Styled::flex_row_reverse)
                    .child(
                        Label::new(format!("story-label-width-{index}"))
                            .content(key)
                            .when_some(value, Label::value),
                    )
            }),
        )
}

fn showcase(window: &mut Window, cx: &App, rtl: bool) -> impl IntoElement {
    let theme = cx.theme();
    let layout_width = |text: &'static str, variant: TextVariant| {
        let metrics = variant.metrics(theme);
        let mut font = font(theme.font_family(metrics.font_family));
        font.weight = metrics.font_weight;
        window
            .text_system()
            .shape_line(
                text.into(),
                metrics.font_size,
                &[gpui::TextRun {
                    len: text.len(),
                    font,
                    color: theme.color.text_primary.into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }],
                None,
            )
            .width
            .ceil()
    };
    let gap = px(10.0);
    let pair_width = |size: LabelSize| {
        let text = layout_width("Key", TextVariant::BodyShort)
            + layout_width("Value", TextVariant::BodyShort)
            + layout_width(":", TextVariant::BodyShort)
            + px(8.0);
        let first = text + size.margin_addon_start() + size.margin_addon_end();
        let second = text + size.margin_inline() + size.margin_addon_end();
        (first, second)
    };
    let (first, second) = pair_width(LabelSize::M);
    let section_width = first + second + gap;
    let header_width = SIZES
        .into_iter()
        .map(|size| layout_width(size.name(), TextVariant::Header1))
        .fold(px(0.0), Pixels::max);
    let matrix_row = || {
        h_flex()
            .when(rtl, Styled::flex_row_reverse)
            .items_start()
            .gap(px(30.0))
    };
    let header_cell = |width, title| {
        div()
            .w(width)
            .flex_shrink_0()
            .when(rtl, Styled::text_right)
            .child(Text::new(title).variant(TextVariant::Header1))
    };
    let grid = v_flex()
        .flex_shrink_0()
        .w(header_width + (section_width + px(30.0)) * LabelTheme::ALL.len() as f32)
        .gap(px(30.0))
        .child(
            matrix_row()
                .child(div().w(header_width).flex_shrink_0())
                .children(LabelTheme::ALL.map(|theme| header_cell(section_width, theme.name()))),
        )
        .children(SIZES.map(|size| {
            let (min_first, min_second) = pair_width(size);
            let half = (section_width - gap) / 2.0;
            let first_width = half.max(min_first).min(section_width - gap - min_second);
            matrix_row()
                .child(header_cell(header_width, size.name()))
                .children(LabelTheme::ALL.map(|theme| {
                    v_flex()
                        .w(section_width)
                        .flex_shrink_0()
                        .gap(gap)
                        .children((0..10).map(|index| {
                            let cell = |with_icon, width| {
                                h_flex()
                                    .w(width)
                                    .flex_shrink_0()
                                    .when(rtl, Styled::flex_row_reverse)
                                    .child(matrix_label(theme, size, index, with_icon))
                            };
                            h_flex()
                                .when(rtl, Styled::flex_row_reverse)
                                .gap(gap)
                                .child(cell(true, first_width))
                                .children(
                                    (index < 9)
                                        .then(|| cell(false, section_width - gap - first_width)),
                                )
                        }))
                }))
        }));
    div()
        .id("story-label-showcase")
        .flex()
        .flex_shrink_0()
        .w_full()
        .overflow_x_scroll()
        .child(grid)
}

fn matrix_label(theme: LabelTheme, size: LabelSize, row: usize, with_icon: bool) -> Label {
    let base = Label::new(format!(
        "story-label-matrix-{}-{}-{row}-{with_icon}",
        size.name(),
        theme.name()
    ))
    .theme(theme)
    .size(size)
    .when(with_icon, |label| label.icon(IconName::Check));
    if row == 9 {
        return base;
    }
    let label_type = [
        LabelType::Default,
        LabelType::Copy,
        LabelType::Close,
        LabelType::Info,
    ][row % 4];
    base.label_type(label_type)
        .content(match row {
            0..=3 => "Label",
            4..=7 => "Key",
            _ => "Loading",
        })
        .when((4..=7).contains(&row), |label| label.value("Value"))
        .when(label_type == LabelType::Copy, |label| {
            label.copy_text(if row < 4 { "Label" } else { "Value" })
        })
        .when(row == 8, |label| {
            label.label_type(LabelType::Info).loading(true)
        })
}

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
    visible: [bool; 3],
    rtl_visible: bool,
}

impl Render for ClosableLabels {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut row = row();
        let themes = [LabelTheme::Info, LabelTheme::Success, LabelTheme::Unknown];
        for (index, theme) in themes.into_iter().enumerate() {
            if !self.visible[index] {
                continue;
            }
            row = row.child(
                Label::new(format!("closable-label-{index}"))
                    .content(format!("Tag {}", index + 1))
                    .size(LabelSize::S)
                    .theme(theme)
                    .label_type(LabelType::Close)
                    .on_close_click(cx.listener(move |this, _, _, cx| {
                        this.visible[index] = false;
                        cx.notify();
                    })),
            );
        }
        v_flex().gap(px(20.0)).child(row).child(block(
            "Right to left",
            ThemeProvider::new(cx.theme().clone())
                .id("rtl-labels")
                .direction(Direction::Rtl)
                .children(self.rtl_visible.then(|| {
                    Label::new("rtl-tag")
                        .content("Status")
                        .value("Ready")
                        .icon(IconName::Check)
                        .size(LabelSize::S)
                        .theme(LabelTheme::Info)
                        .label_type(LabelType::Close)
                        .on_close_click(cx.listener(|this, _, _, cx| {
                            this.rtl_visible = false;
                            cx.notify();
                        }))
                })),
        ))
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
    let closable = window.use_keyed_state("section-label-closable", cx, |_, _cx| ClosableLabels {
        visible: [true; 3],
        rtl_visible: true,
    });
    let copy_demo =
        window.use_keyed_state("section-label-copy", cx, |_, _cx| CopyDemo { copied: 0 });

    let mut sizes = row();
    for size in SIZES {
        sizes = sizes.child(label(
            &format!("size-{}", size.name()),
            &format!("Size {}", size.name()),
            size,
        ));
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
    for size in SIZES {
        icon_only = icon_only.child(
            Label::new(format!("label-icon-{}", size.name()))
                .icon(IconName::Gear)
                .theme(LabelTheme::Info)
                .size(size),
        );
    }

    let mut values = row();
    for size in SIZES {
        values = values.child(
            Label::new(format!("label-value-{}", size.name()))
                .content("Key")
                .value("Value")
                .theme(LabelTheme::Utility)
                .size(size),
        );
    }

    let width = row()
        .child(label("width-text", "Long label with text", LabelSize::Xs).max_width(px(100.0)))
        .child(
            label("width-value", "Key", LabelSize::Xs)
                .value("Long value")
                .max_width(px(100.0)),
        );
    let interactive = row()
        .child(label("interactive-hover", "Interactive", LabelSize::Xs).interactive(true))
        .child(label("interactive-click", "With onClick", LabelSize::Xs).on_click(|_, _, _| {}));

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
        .child(block("Width", width))
        .child(block("Interactive", interactive))
        .child(block("Clear theme and disabled", clear))
        .child(block("Close add-on (click × to remove)", closable))
        .child(block("Copy add-on (click the copy icon)", copy_demo))
}
