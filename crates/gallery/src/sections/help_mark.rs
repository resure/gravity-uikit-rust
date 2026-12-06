//! Gallery section: HelpMark.
//!
//! Mirrors the Gravity UI Storybook "HelpMark" stories: sizes, inside text and next to controls.

use gpui::{App, Context, Div, Entity, IntoElement, Render, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::direction;
use gravity_uikit::{
    Button, ButtonView, Checkbox, HelpMark, HelpMarkSize, PopoverTrigger, Radio, Switch, TextArea,
    TextInput, TextInputState,
};

use super::{ExampleInfo, indicator_story_item, indicator_story_row};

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
        id: "inside-text",
        title: "Inside Text",
    },
    ExampleInfo {
        id: "with-controls",
        title: "With Controls",
    },
];

fn mark(id: impl Into<gpui::SharedString>) -> HelpMark {
    HelpMark::new(id, "Some content")
}

fn inline_row(rtl: bool) -> Div {
    h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .gap(px(4.0))
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let rtl = direction(cx).is_rtl();
    let row = indicator_story_row(rtl);
    match id {
        "default" => row.pt(px(1.0)).child(mark("story-help-mark")),
        "size" => row.children(HelpMarkSize::ALL.map(|size| {
            let line = h_flex()
                .when(rtl, |line| line.flex_row_reverse())
                .h(px(20.0))
                .items_center()
                .child(mark(format!("story-help-mark-{}", size.name())).size(size));
            indicator_story_item(format!("Size {}", size.name()), line, rtl)
        })),
        "inside-text" => row
            .children(
                [
                    ("Body 1", "help-mark-story-body1", TextVariant::Body1),
                    ("Body 2", "help-mark-story-body2", TextVariant::Body2),
                    ("Body 3", "help-mark-story-body3", TextVariant::Body3),
                ]
                .map(|(label, id, variant)| {
                    let text = |value| Text::new(value).variant(variant);
                    indicator_story_item(
                        label,
                        v_flex()
                            .when_else(
                                rtl,
                                |column| column.items_end(),
                                |column| column.items_start(),
                            )
                            .child(text("Lorem ipsum"))
                            .child(
                                inline_row(rtl)
                                    .items_center()
                                    .child(text("dolor"))
                                    .child(mark(id))
                                    .child(text("sit")),
                            )
                            .child(text("amet")),
                        rtl,
                    )
                }),
            )
            .child(indicator_story_item(
                "Flex Baseline",
                inline_row(rtl)
                    .items_center()
                    .child(Text::new("Property"))
                    .child(Text::new("......"))
                    .child(Text::new("Value"))
                    .child(mark("story-help-mark-flex-baseline")),
                rtl,
            )),
        "with-controls" => {
            row.child(
                window.use_keyed_state("story-help-controls", cx, |_, cx| HelpControls {
                    checks: [false; 2],
                    switches: [false; 2],
                    fields: std::array::from_fn(|index| {
                        let value = if index % 3 == 0 { "Value" } else { "" };
                        cx.new(|cx| TextInputState::new(cx, value))
                    }),
                }),
            )
        }
        _ => unreachable!(),
    }
}

struct HelpControls {
    checks: [bool; 2],
    switches: [bool; 2],
    fields: [Entity<TextInputState>; 6],
}

impl Render for HelpControls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rtl = direction(cx).is_rtl();
        let item = |title: &'static str, control: gpui::AnyElement, top: Option<f32>| {
            let help = mark(format!("story-help-{title}"));
            let row = inline_row(rtl)
                .when_else(
                    top.is_some(),
                    |row| row.items_start(),
                    |row| row.items_center(),
                )
                .child(control)
                .child(v_flex().pt(px(top.unwrap_or_default())).child(help));
            indicator_story_item(title, row, rtl)
        };

        indicator_story_row(rtl)
            .child(item(
                "Button Text",
                Button::new("story-help-button-text")
                    .label("Button")
                    .into_any_element(),
                None,
            ))
            .child(item(
                "Button Icon",
                Button::new("story-help-button-icon")
                    .start_icon(IconName::Globe)
                    .into_any_element(),
                None,
            ))
            .children(
                ["Checkbox Text", "Checkbox Standalone"]
                    .into_iter()
                    .enumerate()
                    .map(|(index, title)| {
                        let state = cx.weak_entity();
                        let checkbox = Checkbox::new(title)
                            .when(index == 0, |checkbox| checkbox.label("Checkbox"))
                            .checked(self.checks[index])
                            .on_change(move |checked, _, cx| {
                                let _ = state.update(cx, |this, cx| {
                                    this.checks[index] = checked;
                                    cx.notify();
                                });
                            });
                        item(title, checkbox.into_any_element(), None)
                    }),
            )
            .child(item(
                "Radio Text",
                Radio::new("story-help-radio-text")
                    .label("Radio")
                    .into_any_element(),
                None,
            ))
            .child(item(
                "Radio Standalone",
                Radio::new("story-help-radio-standalone").into_any_element(),
                None,
            ))
            .children(
                ["Switch Text", "Switch Standalone"]
                    .into_iter()
                    .enumerate()
                    .map(|(index, title)| {
                        let state = cx.weak_entity();
                        let switch = Switch::new(title)
                            .when(index == 0, |switch| switch.label("Switch"))
                            .checked(self.switches[index])
                            .on_change(move |checked, _, cx| {
                                let _ = state.update(cx, |this, cx| {
                                    this.switches[index] = checked;
                                    cx.notify();
                                });
                            });
                        item(title, switch.into_any_element(), None)
                    }),
            )
            .children(
                [
                    "TextInput Value",
                    "TextInput Placeholder",
                    "TextInput Empty",
                    "TextArea Value",
                    "TextArea Placeholder",
                    "TextArea Empty",
                ]
                .into_iter()
                .enumerate()
                .map(|(index, title)| {
                    let field = self.fields[index].clone();
                    let input = if index < 3 {
                        TextInput::new(title, field)
                            .read_only(index == 0)
                            .when(index == 1, |input| input.placeholder("Placeholder"))
                            .into_any_element()
                    } else {
                        TextArea::new(title, field)
                            .min_rows(2)
                            .read_only(index == 3)
                            .when(index == 4, |input| input.placeholder("Placeholder"))
                            .into_any_element()
                    };
                    item(
                        title,
                        v_flex().w(px(150.0)).child(input).into_any_element(),
                        (index >= 3).then_some(6.0),
                    )
                }),
            )
    }
}

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

pub fn section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let mut sizes = h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .items_center()
        .gap(px(28.0));
    for size in HelpMarkSize::ALL {
        sizes = sizes.child(
            v_flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    HelpMark::new(
                        format!("help-mark-{}", size.name()),
                        "How long the data is kept, in days.",
                    )
                    .size(size),
                )
                .child(
                    Text::new(size.name())
                        .variant(TextVariant::Caption2)
                        .color(TextColor::Secondary),
                ),
        );
    }

    let inside_text = v_flex()
        .gap(px(12.0))
        .child(
            h_flex()
                .when(rtl, |row| row.flex_row_reverse())
                .items_center()
                .gap(px(6.0))
                .child(Text::new("Retention period").variant(TextVariant::Body1))
                .child(HelpMark::new(
                    "help-mark-inline",
                    "How long the data is kept, in days.",
                )),
        )
        .child(
            h_flex()
                .when(rtl, |row| row.flex_row_reverse())
                .items_center()
                .gap(px(6.0))
                .child(Text::new("Body 2 text").variant(TextVariant::Body2))
                .child(
                    HelpMark::new("help-mark-body-2", "Explains the value next to it.")
                        .size(HelpMarkSize::S),
                ),
        );

    let with_controls = h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .items_center()
        .gap(px(12.0))
        .child(
            Button::new("help-mark-button")
                .label("Button")
                .view(ButtonView::Normal),
        )
        .child(HelpMark::new(
            "help-mark-with-button",
            "A short explanation of the button.",
        ));

    let rich_help = h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .gap(px(6.0))
        .child(Text::new("Retention period"))
        .child(
            HelpMark::new("help-mark-rich", "")
                .icon_size(px(26.0))
                .trigger_mode(PopoverTrigger::Click)
                .sheet(|sheet| sheet.title("Retention period"))
                .content(|_, _| {
                    v_flex()
                        .items_start()
                        .gap(px(8.0))
                        .child(Text::new("How long the data is kept, in days."))
                        .child(Button::new("copy-help").label("Copy explanation").on_click(
                            |_, _, cx| {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                    "How long the data is kept, in days.".into(),
                                ))
                            },
                        ))
                        .into_any_element()
                }),
        );

    v_flex()
        .gap(px(24.0))
        .child(group("Interactive help", rich_help))
        .child(group(
            "Mobile sheet",
            h_flex()
                .when(rtl, |row| row.flex_row_reverse())
                .items_center()
                .gap(px(6.0))
                .child(Text::new("Retention period"))
                .child(
                    HelpMark::new("help-mark-mobile", "How long the data is kept, in days.")
                        .mobile(true)
                        .sheet(|sheet| sheet.title("Retention period")),
                ),
        ))
        .child(group("Size", sizes))
        .child(group("Inside text", inside_text))
        .child(group("With controls", with_controls))
}
