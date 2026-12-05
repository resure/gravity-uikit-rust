//! Gallery section: ArrowToggle.
//!
//! Mirrors the Gravity UI Storybook "ArrowToggle" stories: directions, sizes and the interactive
//! direction cycling demo.

use gpui::{App, Context, IntoElement, Render, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{ArrowToggle, ArrowToggleDirection, Button, ButtonSize};

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

struct ArrowToggleDemo {
    direction_index: usize,
}

impl Render for ArrowToggleDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let direction = ArrowToggleDirection::ALL[self.direction_index % ArrowToggleDirection::ALL.len()];
        h_flex()
            .items_center()
            .gap(px(16.0))
            .child(
                Button::new("arrow-toggle-next")
                    .label("Next direction")
                    .view(ButtonView::Action)
                    .size(ButtonSize::S)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.direction_index += 1;
                        cx.notify();
                    })),
            )
            .child(ArrowToggle::new().size(32.0).direction(direction))
            .child(Text::new(direction.name()).variant(TextVariant::Body1))
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let mut directions = h_flex().flex_wrap().items_center().gap(px(20.0));
    for direction in ArrowToggleDirection::ALL {
        directions = directions.child(
            h_flex()
                .items_center()
                .gap(px(6.0))
                .child(ArrowToggle::new().direction(direction))
                .child(Text::new(direction.name()).variant(TextVariant::Body1)),
        );
    }

    let mut sizes = h_flex().items_end().gap(px(20.0));
    for size in [12.0f32, 16.0, 20.0, 24.0, 32.0, 40.0] {
        sizes = sizes.child(
            v_flex()
                .items_center()
                .gap(px(6.0))
                .child(ArrowToggle::new().size(size))
                .child(
                    Text::new(format!("{size:.0}"))
                        .variant(TextVariant::Caption2)
                        .color(TextColor::Secondary),
                ),
        );
    }

    let interactive = window.use_keyed_state(
        "section-arrow-toggle",
        cx,
        |_, _| ArrowToggleDemo { direction_index: 0 },
    );

    v_flex()
        .gap(px(24.0))
        .child(group("Directions", directions))
        .child(group("Sizes", sizes))
        .child(group("Interactive", interactive))
}
