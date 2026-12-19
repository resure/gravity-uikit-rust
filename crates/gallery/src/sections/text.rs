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

fn default_text(frame: Div, rtl: bool) -> Div {
    frame
        .when_else(rtl, |frame| frame.items_end(), |frame| frame.items_start())
        .child(Tooltip::new("Lorem ipsum").trigger(
            "text-story-title",
            Text::new("display-1 text").variant(TextVariant::Display1),
        ))
}

fn text_utilities(frame: Div, cx: &App) -> Div {
    let theme = cx.theme();
    frame.child(
        div()
            .text_variant(TextVariant::Body2, theme)
            .text_color(theme.color.text_secondary)
            .child(
                Text::new("some custom or existing element with text utilities")
                    .inherit_typography()
                    .inherit_color(),
            ),
    )
}

fn ellipsis(frame: Div, rtl: bool) -> Div {
    frame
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
        )
}

fn word_break(frame: Div, rtl: bool, cx: &App) -> Div {
    let theme = cx.theme();
    frame.when(rtl, |frame| frame.items_end()).child(
        div()
            .w(px(204.0))
            .max_w_full()
            .h(px(204.0))
            .border_2()
            .border_color(theme.color.base_contrast_dark)
            .child(Text::new(LOREM).word_break(TextWordBreak::BreakAll)),
    )
}

fn controlled_label(frame: Div, rtl: bool, window: &mut Window, cx: &mut App) -> Div {
    let input = TextInputState::keyed("text-story-input", "", window, cx);
    let field = input.read(cx).focus_handle(cx);
    let label = "Click on label to control text input";
    frame.child(
        h_flex()
            .items_start()
            .gap(spacing::X5)
            .when(rtl, |row| row.flex_row_reverse())
            .child(
                div()
                    .id("text-story-input-label")
                    .debug_selector(|| "text-story-label".into())
                    .min_w(px(70.0))
                    .flex_shrink(1.0)
                    .on_click(move |_, window, cx| field.focus(window, cx))
                    .child(Text::new(label).word_break(TextWordBreak::Normal)),
            )
            .child(
                div()
                    .w_full()
                    .flex_shrink(1.0)
                    .min_w_0()
                    .child(TextInput::new("text-story-field", input).accessibility_label(label)),
            ),
    )
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let rtl = direction(cx).is_rtl();
    let frame = v_flex().w_full().when(rtl, |frame| frame.text_right());
    match id {
        "default" => default_text(frame, rtl),
        "using-text-utilities" => text_utilities(frame, cx),
        "ellipsis" => ellipsis(frame, rtl),
        "word-break" => word_break(frame, rtl, cx),
        "label-with-controlled-focus" => controlled_label(frame, rtl, window, cx),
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

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn wrapped_label_separates_selection_from_input_focus(cx: &mut gpui::TestAppContext) {
    struct Page;
    impl gpui::Render for Page {
        fn render(
            &mut self,
            window: &mut Window,
            cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            v_flex()
                .w(px(180.))
                .child(example("label-with-controlled-focus", window, cx))
                .child(div().h(px(1.)).debug_selector(|| "after-label".into()))
        }
    }
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    let (_, cx) = cx.add_window_view(|_, _| Page);
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let bounds = cx.debug_bounds("text-story-label").unwrap();
    assert!(bounds.size.height > px(36.), "{bounds:?}");
    assert!(cx.debug_bounds("after-label").unwrap().top() >= bounds.bottom());
    let position = bounds.origin + gpui::point(px(8.), px(8.));
    cx.simulate_event(gpui::MouseDownEvent {
        position,
        click_count: 2,
        button: gpui::MouseButton::Left,
        ..Default::default()
    });
    cx.simulate_mouse_up(position, gpui::MouseButton::Left, Default::default());
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-c"
    } else {
        "ctrl-c"
    });
    let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    assert_eq!(copied.as_deref(), Some("Click"));
    cx.simulate_click(
        gpui::point(bounds.left() + px(6.), bounds.bottom() - px(8.)),
        Default::default(),
    );
    cx.simulate_keystrokes("a b");
    cx.run_until_parked();
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    assert!(
        tree.contains(r#""label": "Click on label to control text input""#),
        "{tree}"
    );
    assert!(tree.contains(r#""value": "ab""#), "{tree}");
}
