//! Gallery section: Stepper.
//!
//! Mirrors the Gravity UI Storybook "Stepper" stories: default, views, sizes, disabled, custom
//! icons, custom separator and the interactive showcase.

use gpui::{
    App, Context, Div, IntoElement, Render, SharedString, Styled, Window, div, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{Direction, Stepper, StepperItem, StepperSize, StepperView, ThemeProvider};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "view",
        title: "View",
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
        id: "custom-icons",
        title: "Custom Icons",
    },
    ExampleInfo {
        id: "custom-separator",
        title: "Custom Separator",
    },
    ExampleInfo {
        id: "interactive-showcase",
        title: "Interactive Showcase",
    },
    ExampleInfo {
        id: "with-floating-elements",
        title: "With Floating Elements",
    },
];

const STEP_NAMES: [&str; 4] = ["Step 1", "Step 2", "Step 3", "Step 4 with very long title"];

fn story_list(stepper: Stepper, rtl: bool) -> Div {
    div()
        .w_full()
        .py(px(13.0))
        .when_else(rtl, |row| row.pr(px(40.0)), |row| row.pl(px(40.0)))
        .child(stepper)
}

fn story_steps(id: &'static str) -> Stepper {
    let mut stepper = Stepper::new(format!("stepper-story-{id}"));
    if id == "custom-separator" {
        stepper = stepper.separator(|| {
            Text::new("->")
                .color(TextColor::Secondary)
                .into_any_element()
        });
    }
    for (index, title) in STEP_NAMES.into_iter().enumerate() {
        let view = match (id, index) {
            ("view", 1 | 2)
            | ("custom-icons" | "custom-separator" | "with-floating-elements", 1) => {
                StepperView::Error
            }
            ("view", 3) | ("custom-icons" | "custom-separator" | "with-floating-elements", 2) => {
                StepperView::Success
            }
            _ => StepperView::Idle,
        };
        let mut step = StepperItem::new(title).view(view).disabled(
            (id == "disabled" && index > 0) || (id == "interactive-showcase" && index == 1),
        );
        if id == "custom-icons" && index < 3 {
            step = step.icon(IconName::Gear);
        }
        if id == "with-floating-elements" && index == 0 {
            step = step.tooltip("fancy step with tooltip");
        }
        stepper = stepper.item(step);
    }
    stepper
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let rtl = direction(cx).is_rtl();
    if id == "size" {
        return v_flex()
            .gap(spacing::X6)
            .children(StepperSize::ALL.map(|size| {
                story_list(
                    Stepper::new(format!("stepper-story-size-{}", size.name()))
                        .size(size)
                        .items(STEP_NAMES[..3].iter().copied().map(StepperItem::new)),
                    rtl,
                )
            }));
    }

    let mut stepper = story_steps(id);
    if id == "interactive-showcase" {
        let state =
            window.use_keyed_state("stepper-showcase-value", cx, |_, _| SharedString::from("0"));
        stepper = stepper
            .value(state.read(cx).clone())
            .on_change(move |id, _, cx| {
                state.update(cx, |value, cx| {
                    value.clone_from(id);
                    cx.notify();
                });
            });
    }
    story_list(stepper, rtl)
}

struct StepperDemo {
    id: &'static str,
    label: &'static str,
    value: usize,
    size: StepperSize,
}

impl Render for StepperDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut steps = Vec::new();
        for (index, name) in STEP_NAMES.iter().enumerate() {
            steps.push(
                StepperItem::new(*name)
                    .id(index.to_string())
                    .disabled(index == 1),
            );
        }
        v_flex()
            .gap(px(8.0))
            .child(
                Text::new(self.label)
                    .variant(TextVariant::Subheader1)
                    .color(TextColor::Secondary),
            )
            .child(
                Stepper::new(self.id)
                    .size(self.size)
                    .value(self.value.to_string())
                    .items(steps)
                    .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                        if let Ok(value) = id.parse::<usize>() {
                            this.value = value;
                            cx.notify();
                        }
                    })),
            )
            .child(Text::new(format!("Current step: {}", self.value + 1)).color(TextColor::Hint))
    }
}

fn label(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader1)
        .color(TextColor::Secondary)
}

fn default_stepper(id: &'static str) -> Stepper {
    Stepper::new(id)
        .item(StepperItem::new("Step 1"))
        .item(StepperItem::new("Step 2"))
        .item(StepperItem::new("Step 3"))
        .item(StepperItem::new("Step 4 with very long title"))
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("section-stepper", cx, |_window, _cx| StepperDemo {
        id: "gallery-stepper-interactive",
        label: "Interactive showcase",
        value: 0,
        size: StepperSize::S,
    });

    let rtl_demo = window.use_keyed_state("section-stepper-rtl", cx, |_window, _cx| StepperDemo {
        id: "gallery-stepper-rtl-interactive",
        label: "Right to left",
        value: 0,
        size: StepperSize::S,
    });

    v_flex()
        .gap(px(24.0))
        .child(demo)
        .child(
            ThemeProvider::new(cx.theme().clone())
                .id("gallery-stepper-rtl")
                .direction(Direction::Rtl)
                .child(rtl_demo),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Default"))
                .child(default_stepper("gallery-stepper-default")),
        )
        .child(
            v_flex().gap(px(8.0)).child(label("View")).child(
                Stepper::new("gallery-stepper-view")
                    .item(StepperItem::new("Step 1"))
                    .item(StepperItem::new("Step 2").view(StepperView::Error))
                    .item(StepperItem::new("Step 3").view(StepperView::Error))
                    .item(
                        StepperItem::new("Step 4 with very long title").view(StepperView::Success),
                    ),
            ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Size"))
                .child(
                    Stepper::new("gallery-stepper-size-s")
                        .size(StepperSize::S)
                        .item(StepperItem::new("Step 1"))
                        .item(StepperItem::new("Step 2"))
                        .item(StepperItem::new("Step 3")),
                )
                .child(
                    Stepper::new("gallery-stepper-size-m")
                        .size(StepperSize::M)
                        .item(StepperItem::new("Step 1"))
                        .item(StepperItem::new("Step 2"))
                        .item(StepperItem::new("Step 3")),
                )
                .child(
                    Stepper::new("gallery-stepper-size-l")
                        .size(StepperSize::L)
                        .item(StepperItem::new("Step 1"))
                        .item(StepperItem::new("Step 2"))
                        .item(StepperItem::new("Step 3")),
                ),
        )
        .child(
            v_flex().gap(px(8.0)).child(label("Disabled")).child(
                Stepper::new("gallery-stepper-disabled")
                    .item(StepperItem::new("Step 1"))
                    .item(StepperItem::new("Step 2").disabled(true))
                    .item(StepperItem::new("Step 3").disabled(true))
                    .item(StepperItem::new("Step 4 with very long title").disabled(true)),
            ),
        )
        .child(
            v_flex().gap(px(8.0)).child(label("Custom icons")).child(
                Stepper::new("gallery-stepper-custom-icons")
                    .item(StepperItem::new("Step 1").icon(IconName::Gear))
                    .item(
                        StepperItem::new("Step 2")
                            .view(StepperView::Error)
                            .icon(IconName::Gear),
                    )
                    .item(
                        StepperItem::new("Step 3")
                            .view(StepperView::Success)
                            .icon(IconName::Gear),
                    )
                    .item(StepperItem::new("Step 4 with very long title")),
            ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("With floating elements"))
                .child(
                    Stepper::new("gallery-stepper-floating")
                        .item(StepperItem::new("Step 1").tooltip("fancy step with tooltip"))
                        .item(StepperItem::new("Step 2").view(StepperView::Error))
                        .item(StepperItem::new("Step 3").view(StepperView::Success))
                        .item(StepperItem::new("Step 4 with very long title")),
                ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Custom separator"))
                .child(
                    Stepper::new("gallery-stepper-custom-separator")
                        .separator_text("->")
                        .item(StepperItem::new("Step 1"))
                        .item(StepperItem::new("Step 2").view(StepperView::Error))
                        .item(StepperItem::new("Step 3").view(StepperView::Success))
                        .item(StepperItem::new("Step 4 with very long title")),
                ),
        )
}
