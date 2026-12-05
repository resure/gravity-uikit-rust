//! Gallery section: Stepper.
//!
//! Mirrors the Gravity UI Storybook "Stepper" stories: default, views, sizes, disabled, custom
//! icons, custom separator and the interactive showcase.

use gpui::{App, Context, IntoElement, Render, SharedString, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Stepper, StepperItem, StepperSize, StepperView};

struct StepperDemo {
    value: usize,
    size: StepperSize,
}

impl Render for StepperDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let names = ["Step 1", "Step 2", "Step 3", "Step 4 with very long title"];
        let mut steps = Vec::new();
        for (index, name) in names.iter().enumerate() {
            steps.push(
                StepperItem::new(*name)
                    .id(index.to_string())
                    .disabled(index == 1),
            );
        }
        v_flex()
            .gap(px(8.0))
            .child(
                Text::new("Interactive showcase")
                    .variant(TextVariant::Subheader1)
                    .color(TextColor::Secondary),
            )
            .child(
                Stepper::new("gallery-stepper-interactive")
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
            .child(
                Text::new(format!("Current step: {}", self.value + 1)).color(TextColor::Hint),
            )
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
        value: 2,
        size: StepperSize::S,
    });

    v_flex()
        .gap(px(24.0))
        .child(demo)
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Default"))
                .child(default_stepper("gallery-stepper-default")),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("View"))
                .child(
                    Stepper::new("gallery-stepper-view")
                        .item(StepperItem::new("Step 1"))
                        .item(StepperItem::new("Step 2").view(StepperView::Error))
                        .item(StepperItem::new("Step 3").view(StepperView::Error))
                        .item(StepperItem::new("Step 4 with very long title").view(StepperView::Success)),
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
            v_flex()
                .gap(px(8.0))
                .child(label("Disabled"))
                .child(
                    Stepper::new("gallery-stepper-disabled")
                        .item(StepperItem::new("Step 1"))
                        .item(StepperItem::new("Step 2").disabled(true))
                        .item(StepperItem::new("Step 3").disabled(true))
                        .item(StepperItem::new("Step 4 with very long title").disabled(true)),
                ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Custom icons"))
                .child(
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
