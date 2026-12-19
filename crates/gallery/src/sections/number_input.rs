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

fn default_fields() -> Vec<NumberInput> {
    vec![NumberInput::new("default").accessibility_label("Number")]
}

fn behaviour_fields(window: &mut Window, cx: &mut App) -> Vec<NumberInput> {
    let controlled = window.use_keyed_state("number-controlled", cx, |_, _| None);
    vec![
        NumberInput::new("controlled")
            .placeholder("controlled")
            .value(*controlled.read(cx))
            .on_change(move |value, _, cx| {
                controlled.update(cx, |current, cx| {
                    *current = *value;
                    cx.notify();
                });
            }),
        NumberInput::new("uncontrolled").placeholder("uncontrolled"),
    ]
}

fn sizes_fields() -> Vec<NumberInput> {
    vec![
        NumberInput::new("size-s")
            .placeholder("size=s")
            .size(TextInputSize::S),
        NumberInput::new("size-m")
            .placeholder("size=m")
            .size(TextInputSize::M),
        NumberInput::new("size-l")
            .placeholder("size=l")
            .size(TextInputSize::L),
        NumberInput::new("size-xl")
            .placeholder("size=xl")
            .size(TextInputSize::Xl),
    ]
}

fn errors_fields() -> Vec<NumberInput> {
    vec![
        NumberInput::new("invalid")
            .placeholder("without message")
            .invalid(true),
        NumberInput::new("error-inside")
            .placeholder("inside error placement")
            .error("A validation error has occurred")
            .error_inside(true),
        NumberInput::new("error-outside")
            .placeholder("outside error placement")
            .error("A validation error has occurred"),
    ]
}

fn view_fields() -> Vec<NumberInput> {
    vec![
        NumberInput::new("normal").placeholder("view=normal"),
        NumberInput::new("normal-disabled")
            .placeholder("view=normal disabled")
            .disabled(true),
        NumberInput::new("clear")
            .placeholder("view=clear")
            .view(TextInputView::Clear),
        NumberInput::new("clear-disabled")
            .placeholder("view=clear disabled")
            .view(TextInputView::Clear)
            .disabled(true),
    ]
}

fn controls_fields() -> Vec<NumberInput> {
    vec![
        NumberInput::new("with-controls").placeholder("with controls"),
        NumberInput::new("without-controls")
            .placeholder("without controls")
            .hidden_controls(true),
        NumberInput::new("clearable")
            .placeholder("has clear")
            .default_value(Some(123.0))
            .clearable(true),
    ]
}

fn additional_content_fields() -> Vec<NumberInput> {
    fn content_button(id: &'static str) -> Button {
        Button::icon(id, IconName::ArrowShapeUpToLine)
            .accessibility_label("example button")
            .flat()
            .tooltip(|window, cx| Tooltip::new("example button").build(window, cx))
    }

    vec![
        NumberInput::new("text-start")
            .placeholder("without start content")
            .start_content(Text::new("$")),
        NumberInput::new("text-end")
            .placeholder("without end content")
            .end_content(Text::new("$")),
        NumberInput::new("button-start")
            .placeholder("without button start content")
            .start_content(content_button("example-start")),
        NumberInput::new("button-end")
            .placeholder("without button end content")
            .end_content(content_button("example-end")),
    ]
}

fn step_fields() -> Vec<NumberInput> {
    vec![
        NumberInput::new("step-default").placeholder("default [step=1]"),
        NumberInput::new("step-five")
            .placeholder("step=5")
            .step(5.0),
        NumberInput::new("shift-multiplier")
            .placeholder("shiftMultiplier=50")
            .shift_multiplier(50.0),
        NumberInput::new("step-minimum")
            .placeholder("step=5 min=2")
            .step(5.0)
            .min(2.0),
        NumberInput::new("step-decimal")
            .placeholder("step=1.25 with allowDecimal")
            .allow_decimal(true)
            .step(1.25),
    ]
}

fn min_max_fields() -> Vec<NumberInput> {
    vec![
        NumberInput::new("min-max")
            .placeholder("min=-1000 max=1000")
            .min(-1000.0)
            .max(1000.0),
        NumberInput::new("min-max-decimal")
            .placeholder("min=-10.25 max=1000 with allowDecimal")
            .min(-10.25)
            .max(1000.0)
            .allow_decimal(true),
    ]
}

fn text_hints_fields() -> Vec<NumberInput> {
    vec![
        NumberInput::new("label")
            .placeholder("with label")
            .label("Label:"),
        NumberInput::new("note")
            .placeholder("with note")
            .hint("Additional"),
    ]
}

fn fields(id: &str, window: &mut Window, cx: &mut App) -> Vec<NumberInput> {
    match id {
        "default" => default_fields(),
        "behaviour" => behaviour_fields(window, cx),
        "sizes" => sizes_fields(),
        "errors" => errors_fields(),
        "view" => view_fields(),
        "controls" => controls_fields(),
        "additional-content" => additional_content_fields(),
        "step" => step_fields(),
        "min-max" => min_max_fields(),
        "text-hints" => text_hints_fields(),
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
