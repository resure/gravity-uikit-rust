//! Gallery section: ArrowToggle.
//!
//! Mirrors the Gravity UI Storybook "ArrowToggle" stories: directions, sizes and the interactive
//! direction cycling demo.

use gpui::{App, Context, Div, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::styling::CornerRadii;
use gravity_uikit::theme::direction;
use gravity_uikit::{
    ArrowToggle, ArrowToggleDirection, Button, ButtonIcon, ButtonSize, ButtonStyleOverrides,
    ButtonWidth,
};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "playground",
        title: "ArrowToggle",
    },
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "directions",
        title: "Directions",
    },
    ExampleInfo {
        id: "sizes",
        title: "Sizes",
    },
    ExampleInfo {
        id: "interactive",
        title: "Interactive",
    },
];

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    use ArrowToggleDirection::*;
    let rtl = direction(cx).is_rtl();
    let row = || {
        h_flex()
            .w_full()
            .items_center()
            .when(rtl, |row| row.flex_row_reverse())
    };
    let item = |arrow: ArrowToggle, label| {
        h_flex()
            .items_center()
            .flex_shrink_0()
            .gap(px(4.0))
            .when(rtl, |row| row.flex_row_reverse())
            .child(arrow)
            .child(Text::new(label))
    };
    match id {
        "playground" | "default" => row().pt(px(2.5)).child(ArrowToggle::new()),
        "directions" => row().flex_wrap().pt(px(1.5)).children(
            [Top, Right, Bottom, Left]
                .map(|side| item(ArrowToggle::new().direction(side), side.name())),
        ),
        "sizes" => row().flex_wrap().children(
            [
                (10.0, "10"),
                (20.0, "20"),
                (30.0, "30"),
                (40.0, "40"),
                (50.0, "50"),
                (100.0, "100"),
            ]
            .map(|(size, label)| item(ArrowToggle::new().size(size), label)),
        ),
        "interactive" => {
            row().child(
                window.use_keyed_state("story-arrow-toggle", cx, |_, _| ArrowToggleDemo {
                    direction_index: 0,
                    story: true,
                }),
            )
        }
        _ => unreachable!(),
    }
}

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

struct ArrowToggleDemo {
    direction_index: usize,
    story: bool,
}

impl Render for ArrowToggleDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use ArrowToggleDirection::*;
        let directions = [Top, Left, Bottom, Right];
        let direction = directions[self.direction_index];
        let background = if cx.theme().mode.is_dark() {
            cx.theme().color.base_generic_medium_hover
        } else {
            cx.theme().color.base_generic
        };
        let button = Button::new("arrow-toggle-next")
            .view(if self.story {
                ButtonView::Outlined
            } else {
                ButtonView::Flat
            })
            .size(ButtonSize::M)
            .when(self.story, |button| {
                button
                    .width(ButtonWidth::Max)
                    .style_overrides(ButtonStyleOverrides {
                        height: Some(px(38.0)),
                        corners: Some(CornerRadii::all(px(2.0))),
                        background: Some(background.into()),
                        ..Default::default()
                    })
            })
            .when(!self.story, |button| button.label(direction.name()))
            .start_icon(ButtonIcon::Element(
                ArrowToggle::new()
                    .id("arrow-toggle-demo")
                    .direction(direction)
                    .size(if self.story { 32.0 } else { 16.0 })
                    .into_any_element(),
            ))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.direction_index = (this.direction_index + 1) % directions.len();
                cx.notify();
            }));
        v_flex()
            .items_start()
            .gap(px(15.0))
            .child(
                div()
                    .when(self.story, |frame| frame.w(px(48.0)))
                    .child(button),
            )
            .when(self.story, |column| {
                column.child(Text::new(direction.name()).variant(TextVariant::Subheader2))
            })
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

    let mut sizes = h_flex().flex_wrap().items_end().gap(px(20.0));
    for size in [10.0f32, 20.0, 30.0, 40.0, 50.0, 100.0] {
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

    let interactive = window.use_keyed_state("section-arrow-toggle", cx, |_, _| ArrowToggleDemo {
        direction_index: 0,
        story: false,
    });

    v_flex()
        .gap(px(24.0))
        .child(group("Directions", directions))
        .child(group("Sizes", sizes))
        .child(group("Interactive", interactive))
}
