use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{ColorPicker, ColorPickerSize, h_flex, v_flex};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "compact",
        title: "Compact",
    },
    ExampleInfo {
        id: "with-alpha",
        title: "With Alpha",
    },
    ExampleInfo {
        id: "sizes",
        title: "Sizes",
    },
];

pub fn example(id: &'static str, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let story =
        v_flex()
            .w_full()
            .when_else(rtl, |story| story.items_end(), |story| story.items_start());
    match id {
        "default" => story
            .child(ColorPicker::new("color-picker-story-default").default_value("rgb(100,10,20)")),
        "compact" => story.child(
            ColorPicker::new("color-picker-story-compact")
                .value("#000000")
                .compact(true),
        ),
        "with-alpha" => story.child(
            ColorPicker::new("color-picker-story-alpha")
                .value("#000000FF")
                .with_alpha(true),
        ),
        "sizes" => story.children(ColorPickerSize::ALL.map(|size| {
            div().p(spacing::X5).child(
                ColorPicker::new(format!("color-picker-story-size-{}", size.name()))
                    .size(size)
                    .default_value("#ffbe5c"),
            )
        })),
        _ => unreachable!(),
    }
}

struct ColorPickerDemo {
    color: SharedString,
}

fn labelled_picker(
    label: &'static str,
    picker: impl IntoElement,
    theme: &Theme,
) -> impl IntoElement {
    v_flex()
        .items_start()
        .gap(px(8.0))
        .child(
            div()
                .text_variant(TextVariant::Caption2, theme)
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.color.text_hint)
                .child(label),
        )
        .child(picker)
}

impl Render for ColorPickerDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let entity = cx.weak_entity();
        let default = ColorPicker::new("color-default")
            .value(self.color.clone())
            .on_update(move |value, _, cx| {
                let _ = entity.update(cx, |this, cx| {
                    this.color = value;
                    cx.notify();
                });
            });
        let sizes = h_flex().items_end().flex_wrap().gap(px(16.0)).children(
            ColorPickerSize::ALL.into_iter().map(|size| {
                labelled_picker(
                    size.name(),
                    ColorPicker::new(format!("color-size-{}", size.name()))
                        .size(size)
                        .default_value("#ffbe5c"),
                    &theme,
                )
            }),
        );

        v_flex()
            .gap(px(24.0))
            .child(
                h_flex()
                    .items_start()
                    .flex_wrap()
                    .gap(px(24.0))
                    .child(labelled_picker("Default", default, &theme))
                    .child(labelled_picker(
                        "Compact",
                        ColorPicker::new("color-compact").compact(true),
                        &theme,
                    ))
                    .child(labelled_picker(
                        "With alpha",
                        ColorPicker::new("color-alpha")
                            .with_alpha(true)
                            .default_value("#337df480"),
                        &theme,
                    ))
                    .child(labelled_picker(
                        "Disabled",
                        ColorPicker::new("color-disabled").disabled(true),
                        &theme,
                    )),
            )
            .child(sizes)
            .child(labelled_picker(
                "Open by default",
                div().h(px(310.0)).child(
                    ColorPicker::new("color-open")
                        .default_value("rgb(100,10,20)")
                        .with_alpha(true)
                        .default_open(true),
                ),
                &theme,
            ))
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-color-picker", cx, |_, _| ColorPickerDemo {
        color: "#640a14".into(),
    })
}
