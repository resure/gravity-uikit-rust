use std::cell::Cell;

use gpui::{
    App, Context, CursorStyle, Div, DragMoveEvent, EmptyView, IntoElement, PathBuilder, Pixels,
    Render, Window, canvas, div, point, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::styling::keyed_focus_handle;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{Direction, PinInput, PinInputType, TextInputSize, ThemeProvider};

use super::{ExampleInfo, indicator_story_item};

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "length",
        title: "Length",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "type",
        title: "Type",
    },
    ExampleInfo {
        id: "initial-value",
        title: "Initial Value",
    },
    ExampleInfo {
        id: "disabled",
        title: "Disabled",
    },
    ExampleInfo {
        id: "placeholder",
        title: "Placeholder",
    },
    ExampleInfo {
        id: "mask",
        title: "Mask",
    },
    ExampleInfo {
        id: "invalid",
        title: "Invalid",
    },
    ExampleInfo {
        id: "invalid-message",
        title: "Invalid + Message",
    },
    ExampleInfo {
        id: "with-note",
        title: "With Note",
    },
    ExampleInfo {
        id: "responsive",
        title: "Responsive",
    },
    ExampleInfo {
        id: "with-label",
        title: "With Label",
    },
];

fn default_pin() -> PinInput {
    PinInput::new("default")
}

fn length_pin() -> PinInput {
    PinInput::new("length").length(6)
}

fn size_pin(rtl: bool) -> [Div; 4] {
    [
        TextInputSize::S,
        TextInputSize::M,
        TextInputSize::L,
        TextInputSize::Xl,
    ]
    .map(|size| {
        indicator_story_item(
            format!("Size {}", size.name()),
            PinInput::new(format!("pin-size-{}", size.name()))
                .size(size)
                .accessibility_label(format!("PIN code, size {}", size.name())),
            rtl,
        )
    })
}

fn type_pin(rtl: bool) -> [Div; 2] {
    [
        ("Numeric", PinInputType::Numeric),
        ("Alphanumeric", PinInputType::Alphanumeric),
    ]
    .map(|(label, kind)| {
        indicator_story_item(
            label,
            PinInput::new(kind.name())
                .input_type(kind)
                .accessibility_label(format!("{label} PIN code")),
            rtl,
        )
    })
}

fn initial_value_pin() -> PinInput {
    PinInput::new("initial-value").default_value(vec!["1", "2", "3", "4"])
}

fn disabled_pin() -> PinInput {
    PinInput::new("disabled").disabled(true)
}

fn placeholder_pin() -> PinInput {
    PinInput::new("placeholder").placeholder("●")
}

fn mask_pin() -> PinInput {
    PinInput::new("mask").mask(true)
}

fn invalid_pin() -> PinInput {
    PinInput::new("invalid").invalid(true)
}

fn invalid_message_pin() -> PinInput {
    PinInput::new("invalid-message").error("Incorrect PIN")
}

fn with_note_pin() -> PinInput {
    PinInput::new("with-note").hint("Additional info")
}

fn responsive_pin() -> PinInput {
    PinInput::new("responsive-pin-field").responsive(true)
}

fn with_label_pin(rtl: bool, window: &mut Window, cx: &mut App) -> Div {
    let (focus, _) = keyed_focus_handle("labeled-pin-story-focus".into(), window, cx);
    let label_focus = focus.clone();

    h_flex()
        .when(rtl, Styled::flex_row_reverse)
        .items_center()
        .gap(spacing::X2)
        .child(
            div()
                .id("pin-story-label")
                .on_click(move |_, window, cx| window.focus(&label_focus, cx))
                .child(Text::new("PIN code")),
        )
        .child(
            PinInput::new("with-label")
                .accessibility_label("PIN code")
                .focus_handle(focus),
        )
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let story = v_flex()
        .w_full()
        .when_else(
            rtl,
            |column| column.items_end(),
            |column| column.items_start(),
        )
        .gap(spacing::X6);
    match id {
        "default" => story.child(default_pin()),
        "length" => story.child(length_pin()),
        "size" => story.children(size_pin(rtl)),
        "type" => story.children(type_pin(rtl)),
        "initial-value" => story.child(initial_value_pin()),
        "disabled" => story.child(disabled_pin()),
        "placeholder" => story.child(placeholder_pin()),
        "mask" => story.child(mask_pin()),
        "invalid" => story.child(invalid_pin()),
        "invalid-message" => story.child(invalid_message_pin()),
        "with-note" => story.child(with_note_pin()),
        "responsive" => story.child(window.use_keyed_state("responsive-pin-demo", cx, |_, _| {
            ResponsivePinDemo { width: px(200.0) }
        })),
        "with-label" => story.child(with_label_pin(rtl, window, cx)),
        _ => unreachable!(),
    }
}

struct ResizeGrip {
    initial_width: Pixels,
    pointer_start: Cell<Pixels>,
}

struct ResponsivePinDemo {
    width: Pixels,
}

impl Render for ResponsivePinDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rtl = direction(cx).is_rtl();
        let grip_shadow = cx.theme().color.private_black_600;
        let grip_highlight = cx.theme().color.private_white_600;
        div()
            .relative()
            .w(self.width)
            .pb(spacing::X4)
            .child(responsive_pin())
            .child(
                div()
                    .id("pin-resize-grip")
                    .absolute()
                    .bottom_0()
                    .when_else(rtl, Styled::left_0, Styled::right_0)
                    .size(px(14.0))
                    .cursor(CursorStyle::ResizeLeftRight)
                    .on_drag(
                        ResizeGrip {
                            initial_width: self.width,
                            pointer_start: Cell::new(Pixels::ZERO),
                        },
                        |drag, _, window, cx| {
                            drag.pointer_start.set(window.mouse_position().x);
                            cx.new(|_| EmptyView)
                        },
                    )
                    .on_drag_move(cx.listener(
                        move |this, event: &DragMoveEvent<ResizeGrip>, _, cx| {
                            let drag = event.drag(cx);
                            let delta = event.event.position.x - drag.pointer_start.get();
                            let width = drag.initial_width + if rtl { -delta } else { delta };
                            this.width = width.max(px(32.0));
                            cx.notify();
                        },
                    ))
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                let edge = if rtl { bounds.left() } else { bounds.right() };
                                let inward = if rtl { 1.0 } else { -1.0 };
                                let bottom = bounds.bottom();
                                for (offset, color) in [(1.0, grip_highlight), (0.0, grip_shadow)] {
                                    let mut lines = PathBuilder::stroke(px(1.0));
                                    for size in [4.0, 8.0] {
                                        lines.move_to(point(
                                            edge + px((1.0 - offset) * inward),
                                            bottom - px(size),
                                        ));
                                        lines.line_to(point(
                                            edge + px((size - offset) * inward),
                                            bottom - px(1.0),
                                        ));
                                    }
                                    if let Ok(path) = lines.build() {
                                        window.paint_path(path, color);
                                    }
                                }
                            },
                        )
                        .size_full(),
                    ),
            )
    }
}

fn sample(label: &'static str, control: impl IntoElement) -> Div {
    v_flex()
        .gap(px(6.0))
        .child(
            Text::new(label)
                .variant(TextVariant::Caption2)
                .color(TextColor::Secondary),
        )
        .child(control)
}

#[derive(Default)]
struct PinInputDemo {
    cells: Vec<String>,
    completed: Option<gpui::SharedString>,
}

impl Render for PinInputDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let controlled = PinInput::new("completed")
            .value(self.cells.clone())
            .on_change(cx.listener(|this, cells: &Vec<String>, _, cx| {
                this.cells.clone_from(cells);
                if cells.iter().any(String::is_empty) {
                    this.completed = None;
                }
                cx.notify();
            }))
            .on_complete(cx.listener(|this, cells: &Vec<String>, _, cx| {
                this.completed = Some(cells.concat().into());
                cx.notify();
            }));

        let sizes = TextInputSize::ALL.into_iter().map(|size| {
            sample(
                size.name(),
                PinInput::new(format!("size-{}", size.name())).size(size),
            )
        });

        h_flex()
            .flex_wrap()
            .items_start()
            .gap(px(40.0))
            .child(
                v_flex()
                    .gap(px(14.0))
                    .child(Text::new("Sizes").variant(TextVariant::Subheader2))
                    .children(sizes)
                    .child(sample("Length 6", PinInput::new("length-six").length(6))),
            )
            .child(
                v_flex()
                    .gap(px(14.0))
                    .child(Text::new("Input states").variant(TextVariant::Subheader2))
                    .child(sample(
                        "Initial value",
                        PinInput::new("initial").default_value(vec!["1", "2", "3", "4"]),
                    ))
                    .child(sample(
                        "Alphanumeric",
                        PinInput::new("alpha").input_type(PinInputType::Alphanumeric),
                    ))
                    .child(sample(
                        "Masked",
                        PinInput::new("masked")
                            .mask(true)
                            .default_value(vec!["1", "2", "3", "4"]),
                    ))
                    .child(sample(
                        "Disabled",
                        PinInput::new("disabled").value_text("1234").disabled(true),
                    ))
                    .child(sample(
                        "Invalid",
                        PinInput::new("invalid").error("Incorrect PIN"),
                    ))
                    .child(sample(
                        "Placeholder",
                        PinInput::new("placeholder").placeholder("●"),
                    )),
            )
            .child(
                v_flex()
                    .gap(px(14.0))
                    .child(Text::new("Responsive and controlled").variant(TextVariant::Subheader2))
                    .child(sample(
                        "200 px",
                        div().w(px(200.0)).child(
                            PinInput::new("responsive")
                                .responsive(true)
                                .hint("Additional info"),
                        ),
                    ))
                    .child(sample(
                        "Right to left",
                        ThemeProvider::new(cx.theme().clone())
                            .id("gallery-pin-input-rtl")
                            .direction(Direction::Rtl)
                            .child(
                                div().w(px(200.0)).child(
                                    PinInput::new("pin-input-rtl")
                                        .responsive(true)
                                        .default_value(vec!["1", "", "3", ""])
                                        .hint("Additional info"),
                                ),
                            ),
                    ))
                    .child(sample("Completion callback", controlled))
                    .child(
                        Text::new(self.completed.as_ref().map_or_else(
                            || "Enter or paste a four-character code".to_owned(),
                            |code| format!("Code complete: {code}"),
                        ))
                        .color(TextColor::Secondary),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-pin_input", cx, |_, _| PinInputDemo::default())
}
