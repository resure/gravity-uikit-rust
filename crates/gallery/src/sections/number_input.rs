use gpui::{App, Div, IntoElement, Window, prelude::*, px};

use gravity_uikit::{
    Button, IconName, NumberInput, Text, TextInputSize, TextInputView, TextVariant, Tooltip,
    h_flex, theme::spacing, v_flex,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "behaviour",
        title: "Behaviour",
    },
    ExampleInfo {
        id: "sizes",
        title: "Sizes",
    },
    ExampleInfo {
        id: "errors",
        title: "Errors",
    },
    ExampleInfo {
        id: "view",
        title: "View",
    },
    ExampleInfo {
        id: "controls",
        title: "Controls",
    },
    ExampleInfo {
        id: "additional-content",
        title: "Additional Content",
    },
    ExampleInfo {
        id: "step",
        title: "Step",
    },
    ExampleInfo {
        id: "min-max",
        title: "Min Max",
    },
    ExampleInfo {
        id: "text-hints",
        title: "Text Hints",
    },
];

fn field(id: &'static str, placeholder: &'static str) -> NumberInput {
    NumberInput::new(id).placeholder(placeholder)
}

fn content_button(id: &'static str) -> Button {
    Button::icon(id, IconName::ArrowShapeUpToLine)
        .flat()
        .tooltip(|window, cx| Tooltip::new("example button").build(window, cx))
}

fn step_fields() -> Vec<NumberInput> {
    vec![
        field("step-default", "default [step=1]"),
        field("step-five", "step=5").step(5.0),
        field("shift-multiplier", "shiftMultiplier=50").shift_multiplier(50.0),
        field("step-minimum", "step=5 min=2").step(5.0).min(2.0),
        field("step-decimal", "step=1.25 with allowDecimal")
            .allow_decimal(true)
            .step(1.25),
    ]
}

fn fields(id: &str, window: &mut Window, cx: &mut App) -> Vec<NumberInput> {
    match id {
        "default" => vec![NumberInput::new("default")],
        "behaviour" => {
            let controlled = window.use_keyed_state("number-controlled", cx, |_, _| None);
            vec![
                field("controlled", "controlled")
                    .value(*controlled.read(cx))
                    .on_change(move |value, _, cx| {
                        controlled.update(cx, |current, cx| {
                            *current = *value;
                            cx.notify();
                        });
                    }),
                field("uncontrolled", "uncontrolled"),
            ]
        }
        "sizes" => vec![
            field("size-s", "size=s").size(TextInputSize::S),
            field("size-m", "size=m").size(TextInputSize::M),
            field("size-l", "size=l").size(TextInputSize::L),
            field("size-xl", "size=xl").size(TextInputSize::Xl),
        ],
        "errors" => vec![
            field("invalid", "without message").invalid(true),
            field("error-inside", "inside error placement")
                .error("A validation error has occurred")
                .error_inside(true),
            field("error-outside", "outside error placement")
                .error("A validation error has occurred"),
        ],
        "view" => vec![
            field("normal", "view=normal"),
            field("normal-disabled", "view=normal disabled").disabled(true),
            field("clear", "view=clear").view(TextInputView::Clear),
            field("clear-disabled", "view=clear disabled")
                .view(TextInputView::Clear)
                .disabled(true),
        ],
        "controls" => vec![
            field("with-controls", "with controls"),
            field("without-controls", "without controls").hidden_controls(true),
            field("clearable", "has clear")
                .default_value(Some(123.0))
                .clearable(true),
        ],
        "additional-content" => vec![
            field("text-start", "without start content").start_content(Text::new("$")),
            field("text-end", "without end content").end_content(Text::new("$")),
            field("button-start", "without button start content")
                .start_content(content_button("example-start")),
            field("button-end", "without button end content")
                .end_content(content_button("example-end")),
        ],
        "step" => step_fields(),
        "min-max" => vec![
            field("min-max", "min=-1000 max=1000")
                .min(-1000.0)
                .max(1000.0),
            field("min-max-decimal", "min=-10.25 max=1000 with allowDecimal")
                .min(-10.25)
                .max(1000.0)
                .allow_decimal(true),
        ],
        "text-hints" => vec![
            field("label", "with label").label("Label:"),
            field("note", "with note").hint("Additional"),
        ],
        _ => unreachable!(),
    }
}

pub fn example(id: &str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    gravity_uikit::components::text_input::init(cx);
    v_flex()
        .w_full()
        .gap(spacing::X6)
        .children(fields(id, window, cx))
}

fn showcase(ids: &[&str], window: &mut Window, cx: &mut App) -> Div {
    v_flex().gap(spacing::X6).children(ids.iter().map(|id| {
        let story = EXAMPLES.iter().find(|story| story.id == *id).unwrap();
        v_flex()
            .w(px(304.0))
            .max_w_full()
            .gap(spacing::X6)
            .child(Text::new(story.title).variant(TextVariant::Subheader1))
            .children(fields(id, window, cx))
    }))
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    gravity_uikit::components::text_input::init(cx);
    h_flex()
        .flex_wrap()
        .items_start()
        .gap(spacing::X6)
        .child(showcase(
            &["default", "behaviour", "sizes", "additional-content"],
            window,
            cx,
        ))
        .child(showcase(&["view", "controls", "errors"], window, cx))
        .child(showcase(&["step", "min-max", "text-hints"], window, cx))
}
