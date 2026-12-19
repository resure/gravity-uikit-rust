use gpui::Focusable as _;
use gpui::{App, Div, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{ButtonWidth, TextInput, TextInputState, TextWordBreak, Tooltip};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "using-text-utilities",
        title: "Using Text Utilities",
    },
    ExampleInfo {
        id: "ellipsis",
        title: "Ellipsis",
    },
    ExampleInfo {
        id: "word-break",
        title: "Word Break",
    },
    ExampleInfo {
        id: "label-with-controlled-focus",
        title: "Label With Controlled Focus",
    },
    ExampleInfo {
        id: "with-custom-element-render",
        title: "With Custom Element Render",
    },
];

const LOREM: &str = concat!(
    "Lorem ipsum dolor sit, amet consectetur adipisicing elit. Voluptates asperiores ",
    "accusamus est, ab rerum harum hic delectus fuga veniam! Hic, atque, quia sunt ",
    "consectetur eius corrupti, expedita sapiente exercitationem aperiam quibusdam libero ",
    "ipsa veritatis quisquam! Debitis eos unde, blanditiis ipsam adipisci, soluta incidunt ",
    "architecto quidem, repellat commodi tempore! Enim assumenda nam esse laudantium sequi ",
    "quaerat maiores, voluptatum quibusdam temporibus nulla perspiciatis! Corrupti error ",
    "aliquid iure asperiores voluptate. Nisi temporibus nesciunt quasi animi, accusamus ",
    "officia debitis voluptatum ratione ullam delectus, adipisci, repellendus vitae in amet ",
    "sit magni iste impedit? Exercitationem rerum impedit sed earum iusto modi et officia ",
    "aspernatur quibusdam? Fugit.",
);

fn ellipsis_example(title: &'static str, body: Text) -> Div {
    v_flex()
        .gap(spacing::X5)
        .child(
            Text::new(title)
                .variant(TextVariant::Header1)
                .word_break(TextWordBreak::Normal),
        )
        .child(body)
}

fn custom_element_button() -> Button {
    Button::new("text-story-custom-button")
        .label("Hello World!")
        .label_variant(TextVariant::Header1)
        .action()
        .width(ButtonWidth::Max)
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let rtl = direction(cx).is_rtl();
    let theme = cx.theme();
    let frame = v_flex().w_full().when(rtl, |frame| frame.text_right());
    match id {
        "default" => frame
            .when_else(rtl, |frame| frame.items_end(), |frame| frame.items_start())
            .child(Tooltip::new("Lorem ipsum").trigger(
                "text-story-title",
                Text::new("display-1 text").variant(TextVariant::Display1),
            )),
        "using-text-utilities" => frame.child(
            div()
                .text_variant(TextVariant::Body2, theme)
                .text_color(theme.color.text_secondary)
                .child(
                    Text::new("some custom or existing element with text utilities")
                        .inherit_typography()
                        .inherit_color(),
                ),
        ),
        "ellipsis" => frame
            .gap(spacing::X5)
            .when(rtl, |frame| frame.items_end())
            .child(
                ellipsis_example(
                    "With fixed container size (ellipsis=true)",
                    Text::new(LOREM).ellipsis(),
                )
                .w(px(200.0))
                .max_w_full(),
            )
            .child(
                ellipsis_example(
                    "With text utility and fixed container size (ellipsis=true)",
                    Text::new(LOREM).ellipsis(),
                )
                .w(px(200.0))
                .max_w_full(),
            )
            .child(
                ellipsis_example(
                    "With text utility (ellipsisLines=true, style: WebkitLineClamp: 3)",
                    Text::new(LOREM).line_clamp(3),
                )
                .w_full(),
            )
            .child(
                ellipsis_example(
                    "With line clamp property (ellipsisLines=3)",
                    Text::new(LOREM).line_clamp(3),
                )
                .w_full(),
            ),
        "word-break" => frame.when(rtl, |frame| frame.items_end()).child(
            div()
                .w(px(204.0))
                .h(px(204.0))
                .border_2()
                .border_color(theme.color.base_contrast_dark)
                .child(Text::new(LOREM).word_break(TextWordBreak::BreakAll)),
        ),
        "label-with-controlled-focus" => {
            let input =
                window.use_keyed_state("text-story-input", cx, |_, cx| TextInputState::empty(cx));
            let field = input.clone();
            frame.child(
                h_flex()
                    .items_start()
                    .gap(spacing::X5)
                    .when(rtl, |row| row.flex_row_reverse())
                    .child(
                        div()
                            .id("text-story-input-label")
                            .h(px(36.0))
                            .min_w(px(70.0))
                            .flex_shrink(1.0)
                            .on_click(move |_, window, cx| {
                                field.read(cx).focus_handle(cx).focus(window, cx)
                            })
                            .child(
                                Text::new("Click on label to control text input")
                                    .word_break(TextWordBreak::Normal),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex_shrink(1.0)
                            .min_w_0()
                            .child(TextInput::new("text-story-field", input)),
                    ),
            )
        }
        "with-custom-element-render" => frame
            .gap(spacing::X5)
            .when_some(
                crate::rust_examples::source("text", Some(id)),
                |frame, source| {
                    frame.child(crate::component_docs::rust_code(
                        "custom-element-source",
                        source.entry,
                        window,
                        cx,
                    ))
                },
            )
            .child(custom_element_button()),
        _ => unreachable!(),
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> Div {
    example("default", window, cx)
}
