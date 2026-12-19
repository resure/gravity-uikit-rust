//! Gallery section: SegmentedRadioGroup.
//!
//! Mirrors the Gravity UI Storybook "SegmentedRadioGroup" stories: default, icons, all four sizes,
//! disabled, widths and a live controlled group.

use gpui::{App, Context, Div, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Direction, SegmentedRadioGroup, SegmentedRadioGroupOption, SegmentedRadioGroupSize,
    SegmentedRadioGroupWidth, Text, TextColor, TextVariant, ThemeProvider,
};

use super::{ExampleInfo, indicator_story_item, indicator_story_row};

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "icons",
        title: "Icons",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "disabled",
        title: "Disabled",
    },
    ExampleInfo {
        id: "with-tooltip",
        title: "With Tooltip",
    },
    ExampleInfo {
        id: "showcase-story",
        title: "Showcase",
    },
];

pub(super) fn example(id: &'static str, _: &mut Window, cx: &mut App) -> Div {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    let row = indicator_story_row(rtl);
    match id {
        "default" => row.child(default()),
        "icons" => row.child(icons()),
        "size" => size(row, rtl),
        "disabled" => row.child(disabled()),
        "with-tooltip" => row.child(with_tooltip()),
        "showcase-story" => showcase(rtl, cx),
        _ => unreachable!(),
    }
}

fn default() -> SegmentedRadioGroup {
    SegmentedRadioGroup::new("segment-story-default")
        .accessibility_label("Default")
        .options(
            ["Value 1", "Value 2", "Value 3"]
                .map(|v| SegmentedRadioGroupOption::new(v, v))
                .into(),
        )
        .default_value("Value 1")
}

fn icons() -> SegmentedRadioGroup {
    SegmentedRadioGroup::new("segment-story-icons")
        .accessibility_label("Icons")
        .options(vec![
            SegmentedRadioGroupOption::new("Value 1", "Warning")
                .icon(IconName::TriangleExclamationFill),
            SegmentedRadioGroupOption::icon_only("Value 2", IconName::CircleInfoFill)
                .accessibility_label("Info"),
            SegmentedRadioGroupOption::new("Value 3", "Value 3"),
        ])
        .default_value("Value 1")
}

fn size(row: Div, rtl: bool) -> Div {
    row.children(SegmentedRadioGroupSize::ALL.map(|size| {
        let label = format!("Size {}", size.name());
        let group = SegmentedRadioGroup::new(format!("segment-story-size-{}", size.name()))
            .accessibility_label(label.clone())
            .options(
                ["Value 1", "Value 2", "Value 3"]
                    .map(|v| SegmentedRadioGroupOption::new(v, v))
                    .into(),
            )
            .default_value("Value 1")
            .size(size);
        indicator_story_item(label, group, rtl)
    }))
}

fn disabled() -> SegmentedRadioGroup {
    SegmentedRadioGroup::new("segment-story-disabled")
        .accessibility_label("Disabled")
        .options(
            ["Value 1", "Value 2", "Value 3"]
                .map(|v| SegmentedRadioGroupOption::new(v, v))
                .into(),
        )
        .default_value("Value 1")
        .disabled(true)
}

fn with_tooltip() -> SegmentedRadioGroup {
    SegmentedRadioGroup::new("segment-story-tooltips")
        .accessibility_label("With tooltips")
        .options(
            ["Value 1", "Value 2", "Value 3"]
                .into_iter()
                .zip(["First option", "Second option", "Third option"])
                .map(|(v, tooltip)| SegmentedRadioGroupOption::new(v, v).tooltip(tooltip))
                .collect(),
        )
        .default_value("Value 1")
}

fn showcase(rtl: bool, cx: &App) -> Div {
    fn story_options() -> Vec<SegmentedRadioGroupOption> {
        ["Value 1", "Value 2", "Value 3"]
            .into_iter()
            .enumerate()
            .map(|(index, value)| SegmentedRadioGroupOption::new(value, value).disabled(index == 2))
            .collect()
    }

    fn story_group(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        options: Vec<SegmentedRadioGroupOption>,
    ) -> SegmentedRadioGroup {
        SegmentedRadioGroup::new(id)
            .accessibility_label(label)
            .options(options)
            .default_value("Value 1")
    }

    fn story_icons() -> Vec<SegmentedRadioGroupOption> {
        vec![
            SegmentedRadioGroupOption::new("Value 1", "Warning")
                .icon(IconName::TriangleExclamationFill),
            SegmentedRadioGroupOption::icon_only("Value 2", IconName::CircleInfoFill)
                .accessibility_label("Info"),
        ]
    }

    fn showcase_widths(rtl: bool, cx: &App) -> Div {
        let group = |id, first, second, width| {
            SegmentedRadioGroup::new(id)
                .accessibility_label(format!("Width {first}"))
                .options(vec![
                    SegmentedRadioGroupOption::new("1", first),
                    SegmentedRadioGroupOption::new("2", second),
                ])
                .width(width)
        };
        v_flex()
            .items_start()
            .gap(px(13.0))
            .w(px(144.0))
            .py(px(13.0))
            .border_2()
            .border_dashed()
            .border_color(cx.theme().color.text_secondary)
            .child(
                h_flex()
                    .w_full()
                    .when(rtl, Styled::flex_row_reverse)
                    .child(group(
                        "segment-story-width-none",
                        "none",
                        "none********",
                        SegmentedRadioGroupWidth::Intrinsic,
                    )),
            )
            .child(group(
                "segment-story-width-auto",
                "auto",
                "auto********",
                SegmentedRadioGroupWidth::Auto,
            ))
            .child(group(
                "segment-story-width-max",
                "max",
                "max",
                SegmentedRadioGroupWidth::Max,
            ))
    }

    indicator_story_row(rtl)
        .child(indicator_story_item(
            "Default",
            story_group("segment-story-showcase-default", "Default", story_options()),
            rtl,
        ))
        .child(indicator_story_item(
            "Icons",
            story_group("segment-story-showcase-icons", "Icons", story_icons()),
            rtl,
        ))
        .child(indicator_story_item(
            "disabled",
            story_group(
                "segment-story-showcase-disabled",
                "Disabled",
                story_options(),
            )
            .disabled(true),
            rtl,
        ))
        .child(indicator_story_item(
            "size",
            v_flex()
                .when_else(
                    rtl,
                    |column| column.items_end(),
                    |column| column.items_start(),
                )
                .children(SegmentedRadioGroupSize::ALL.map(|size| {
                    v_flex()
                        .when_else(
                            rtl,
                            |column| column.items_end(),
                            |column| column.items_start(),
                        )
                        .child(
                            div()
                                .pt(px(if size == SegmentedRadioGroupSize::S {
                                    0.0
                                } else {
                                    13.0
                                }))
                                .pb(px(13.0))
                                .child(Text::new(size.name())),
                        )
                        .child(
                            story_group(
                                format!("segment-story-showcase-{}", size.name()),
                                format!("Size {}", size.name()),
                                story_options(),
                            )
                            .size(size),
                        )
                })),
            rtl,
        ))
        .child(indicator_story_item("width", showcase_widths(rtl, cx), rtl))
}

/// A controlled segmented group demonstrating the `value` + `on_change` loop.
struct SegmentedDemo {
    value: SharedString,
}

struct WarningOption;

impl Render for WarningOption {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .when(
                gravity_uikit::theme::direction(cx).is_rtl(),
                Styled::flex_row_reverse,
            )
            .items_center()
            .gap(px(8.0))
            .child(Icon::new(IconName::TriangleExclamationFill).size(px(16.0)))
            .child("Warning")
    }
}

impl SegmentedDemo {
    fn new() -> Self {
        Self {
            value: "value-1".into(),
        }
    }
}

impl Render for SegmentedDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let demo = cx.entity();
        SegmentedRadioGroup::new("controlled-segmented")
            .accessibility_label("Controlled")
            .options(options())
            .value(self.value.clone())
            .on_change(move |value, _window, cx| {
                demo.update(cx, |this, cx| {
                    this.value = value;
                    cx.notify();
                });
            })
    }
}

fn caption(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader3)
        .color(TextColor::Secondary)
}

fn options() -> Vec<SegmentedRadioGroupOption> {
    vec![
        SegmentedRadioGroupOption::new("value-1", "Value 1"),
        SegmentedRadioGroupOption::new("value-2", "Value 2"),
        SegmentedRadioGroupOption::new("value-3", "Value 3").disabled(true),
    ]
}

fn icon_options() -> Vec<SegmentedRadioGroupOption> {
    vec![
        SegmentedRadioGroupOption::new("value-1", "Warning")
            .icon(IconName::TriangleExclamationFill),
        SegmentedRadioGroupOption::new("value-2", "Info").icon(IconName::CircleInfoFill),
    ]
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    let demo = window.use_keyed_state("section-segmented-radio-group", cx, |_, _| {
        SegmentedDemo::new()
    });
    let warning = window.use_keyed_state("segmented-warning-option", cx, |_, _| WarningOption);

    let mut sizes = v_flex().gap(px(16.0));
    for (size, name) in [
        (SegmentedRadioGroupSize::S, "Size s"),
        (SegmentedRadioGroupSize::M, "Size m"),
        (SegmentedRadioGroupSize::L, "Size l"),
        (SegmentedRadioGroupSize::Xl, "Size xl"),
    ] {
        sizes = sizes.child(
            h_flex()
                .flex_wrap()
                .when(rtl, Styled::flex_row_reverse)
                .items_center()
                .gap(px(24.0))
                .child(caption(name))
                .child(
                    SegmentedRadioGroup::new(format!("segmented-size-{}", size.name()))
                        .accessibility_label(name)
                        .options(options())
                        .default_value("value-1")
                        .size(size),
                ),
        );
    }

    v_flex()
        .gap(px(20.0))
        .child(caption("Default"))
        .child(
            SegmentedRadioGroup::new("segmented-default")
                .accessibility_label("Default")
                .options(options())
                .default_value("value-1"),
        )
        .child(div().pt(px(8.0)).child(caption("Right to left")))
        .child(
            ThemeProvider::new(cx.theme().clone())
                .id("gallery-segmented-rtl")
                .direction(Direction::Rtl)
                .child(
                    h_flex()
                        .flex_wrap()
                        .flex_row_reverse()
                        .gap(px(16.0))
                        .child(
                            SegmentedRadioGroup::new("segmented-rtl")
                                .accessibility_label("Right to left")
                                .options(vec![
                                    SegmentedRadioGroupOption::new("value-1", "Value 1"),
                                    SegmentedRadioGroupOption::new("value-2", "Value 2")
                                        .disabled(true),
                                    SegmentedRadioGroupOption::new("value-3", "Value 3"),
                                ])
                                .default_value("value-1"),
                        )
                        .child(
                            SegmentedRadioGroup::new("segmented-rtl-icons")
                                .accessibility_label("Right to left icons")
                                .options(icon_options())
                                .default_value("value-1"),
                        ),
                ),
        )
        .child(div().pt(px(8.0)).child(caption("Icons")))
        .child(
            h_flex()
                .flex_wrap()
                .when(rtl, Styled::flex_row_reverse)
                .gap(px(16.0))
                .child(
                    SegmentedRadioGroup::new("segmented-icons")
                        .accessibility_label("Icons with text")
                        .options(icon_options())
                        .default_value("value-1"),
                )
                .child(
                    SegmentedRadioGroup::new("segmented-icon-only")
                        .accessibility_label("Icons only")
                        .options(vec![
                            SegmentedRadioGroupOption::icon_only(
                                "warning",
                                IconName::TriangleExclamationFill,
                            )
                            .accessibility_label("Warning"),
                            SegmentedRadioGroupOption::icon_only("info", IconName::CircleInfoFill)
                                .accessibility_label("Info"),
                        ])
                        .default_value("warning"),
                ),
        )
        .child(div().pt(px(8.0)).child(caption("With tooltips")))
        .child(
            SegmentedRadioGroup::new("segmented-tooltips")
                .accessibility_label("With tooltips")
                .options(vec![
                    SegmentedRadioGroupOption::new("warning", "Warning")
                        .content_view(warning)
                        .accessibility_label("Warning")
                        .tooltip("Warning"),
                    SegmentedRadioGroupOption::icon_only("info", IconName::CircleInfoFill)
                        .accessibility_label("Information")
                        .tooltip("Information"),
                    SegmentedRadioGroupOption::new("all", "All").tooltip("Show all messages"),
                ])
                .default_value("warning"),
        )
        .child(div().pt(px(8.0)).child(caption("Size")))
        .child(sizes)
        .child(div().pt(px(8.0)).child(caption("Disabled")))
        .child(
            h_flex()
                .flex_wrap()
                .when(rtl, Styled::flex_row_reverse)
                .items_center()
                .gap(px(24.0))
                .child(
                    SegmentedRadioGroup::new("segmented-disabled")
                        .accessibility_label("Disabled with selection")
                        .options(options())
                        .value("value-1")
                        .disabled(true),
                )
                .child(
                    SegmentedRadioGroup::new("segmented-disabled-nothing-selected")
                        .accessibility_label("Disabled without selection")
                        .options(options())
                        .disabled(true),
                ),
        )
        .child(div().pt(px(8.0)).child(caption("Width")))
        .child(
            v_flex()
                .gap(px(12.0))
                .child(
                    h_flex()
                        .flex_wrap()
                        .when(rtl, Styled::flex_row_reverse)
                        .items_center()
                        .gap(px(16.0))
                        .child(caption("auto"))
                        .child(
                            div().w(px(220.0)).child(
                                SegmentedRadioGroup::new("segmented-width-auto")
                                    .accessibility_label("Width auto")
                                    .options(vec![
                                        SegmentedRadioGroupOption::new("1", "auto"),
                                        SegmentedRadioGroupOption::new("2", "auto********"),
                                    ])
                                    .width(SegmentedRadioGroupWidth::Auto),
                            ),
                        ),
                )
                .child(
                    h_flex()
                        .flex_wrap()
                        .when(rtl, Styled::flex_row_reverse)
                        .items_center()
                        .gap(px(16.0))
                        .child(caption("max"))
                        .child(
                            div().w(px(220.0)).child(
                                SegmentedRadioGroup::new("segmented-width-max")
                                    .accessibility_label("Width max")
                                    .options(vec![
                                        SegmentedRadioGroupOption::new("1", "max")
                                            .accessibility_label("max, first option"),
                                        SegmentedRadioGroupOption::new("2", "max")
                                            .accessibility_label("max, second option"),
                                    ])
                                    .width(SegmentedRadioGroupWidth::Max),
                            ),
                        ),
                ),
        )
        .child(div().pt(px(8.0)).child(caption("Controlled")))
        .child(demo)
}
