use std::cell::RefCell;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::rc::Rc;

use gpui::{
    App, Div, Entity, FontWeight, IntoElement, Pixels, WeakEntity, Window, div, prelude::*, px,
};
use gravity_uikit::prelude::*;
use gravity_uikit::styling::CornerRadii;
use gravity_uikit::{
    Button, ButtonSize, ButtonView, Checkbox, Disclosure, Icon, PasswordInput, TextArea, TextInput,
    TextInputSize, TextInputState, TextInputStyleOverrides,
};

use super::ExampleInfo;
use crate::imported_theme::ImportedTheme;

pub(super) const TEXT_INPUT_EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "showcase",
        title: "Showcase",
    },
    ExampleInfo {
        id: "custom-theme",
        title: "Custom Theme",
    },
];
pub(super) const TEXT_AREA_EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "inside-disclosure",
        title: "Inside Disclosure",
    },
    ExampleInfo {
        id: "showcase",
        title: "Showcase",
    },
    ExampleInfo {
        id: "custom-theme",
        title: "Custom Theme",
    },
];
pub(super) const PASSWORD_EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "with-generate-random-value",
        title: "With Generate Random Value",
    },
];

const CUSTOM_PALETTE: &str = include_str!("../../../../assets/gravity/text-entry-custom.css");
const ERROR: &str = "A validation error has occurred";
const LABEL: &str = "Label:";
const LONG_LABEL: &str = "Very very long label is limited by 50% width of the input control size";
const SIZES: [TextInputSize; 4] = [
    TextInputSize::S,
    TextInputSize::M,
    TextInputSize::L,
    TextInputSize::Xl,
];

struct Fields<'a> {
    window: &'a mut Window,
    cx: &'a mut App,
    linked: Rc<RefCell<Vec<WeakEntity<TextInputState>>>>,
    error: Entity<bool>,
    hidden: Entity<bool>,
}

impl<'a> Fields<'a> {
    fn new(window: &'a mut Window, cx: &'a mut App) -> Self {
        let error = window.use_keyed_state("story-error", cx, |_, _| false);
        let hidden = window.use_keyed_state("story-mask", cx, |_, _| false);
        Self {
            window,
            cx,
            linked: Rc::default(),
            error,
            hidden,
        }
    }

    fn link(
        &self,
        state: Entity<TextInputState>,
    ) -> impl Fn(&str, &mut Window, &mut App) + 'static {
        self.linked.borrow_mut().push(state.downgrade());
        let source = state.entity_id();
        let linked = self.linked.clone();
        move |value, _, cx| {
            for peer in linked.borrow().iter().filter_map(WeakEntity::upgrade) {
                if peer.entity_id() != source && peer.read(cx).value() != value {
                    peer.update(cx, |editor, cx| editor.set_value(value, cx));
                }
            }
        }
    }

    fn text(&mut self, id: &str, value: Option<&str>) -> TextInput {
        let state = TextInputState::keyed(id, value.unwrap_or(""), self.window, self.cx);
        let input = TextInput::new(id.to_owned(), state.clone());
        match value {
            Some(_) => input,
            None => input.on_change(self.link(state)),
        }
    }

    fn area(&mut self, id: &str, value: Option<&str>) -> TextArea {
        let state = TextInputState::keyed(id, value.unwrap_or(""), self.window, self.cx);
        let input = TextArea::new(id.to_owned(), state.clone());
        match value {
            Some(_) => input,
            None => input.on_change(self.link(state)),
        }
    }

    fn error_row(&self, id: &str, field: impl IntoElement) -> Div {
        let error = self.error.clone();
        self.row(px(10.0))
            .child(div().flex_1().min_w_0().child(field))
            .child(
                Checkbox::new(format!("{id}-toggle-error"))
                    .checked(*error.read(self.cx))
                    .on_change(move |checked, _, cx| {
                        error.update(cx, |error, cx| {
                            *error = checked;
                            cx.notify();
                        });
                    }),
            )
    }

    fn with_accessories(
        &self,
        input: TextInput,
        id: &str,
        size: TextInputSize,
        disabled: bool,
    ) -> TextInput {
        let hidden = self.hidden.clone();
        let masked = *hidden.read(self.cx);
        let icon = if masked {
            IconName::Eye
        } else {
            IconName::EyeSlash
        };
        let icon_size = if size == TextInputSize::S {
            px(12.0)
        } else {
            px(16.0)
        };
        let button_size = match size {
            TextInputSize::Xs | TextInputSize::S => ButtonSize::Xs,
            TextInputSize::M => ButtonSize::S,
            TextInputSize::L => ButtonSize::M,
            TextInputSize::Xl => ButtonSize::L,
        };
        input
            .mask(masked)
            .start_content(Icon::new(IconName::Key).size(icon_size))
            .end_content(
                Button::icon(format!("{id}-eye"), Icon::new(icon).size(icon_size))
                    .view(ButtonView::Flat)
                    .size(button_size)
                    .disabled(disabled)
                    .on_click(move |_, _, cx| {
                        hidden.update(cx, |hidden, cx| {
                            *hidden = !*hidden;
                            cx.notify();
                        });
                    }),
            )
    }

    fn row(&self, gap: Pixels) -> Div {
        h_flex().gap(gap).items_start().when(
            gravity_uikit::theme::direction(self.cx).is_rtl(),
            Styled::flex_row_reverse,
        )
    }

    fn custom_style(&mut self, multiline: bool) -> TextInputStyleOverrides {
        let palette = self
            .window
            .use_keyed_state("text-story-palette", self.cx, |_, _| {
                ImportedTheme::parse(CUSTOM_PALETTE, &[]).expect("bundled text entry palette")
            });
        let colors = palette.read(self.cx).theme(self.cx.theme().mode).color;
        TextInputStyleOverrides {
            text: Some(colors.text_primary.into()),
            placeholder: Some(colors.text_hint.into()),
            background: Some(colors.base_background.into()),
            border: Some(colors.base_background.into()),
            border_hover: Some(colors.line_generic_hover.into()),
            border_active: Some(colors.line_generic_active.into()),
            border_width: Some(px(2.0)),
            corners: Some(if multiline {
                CornerRadii::all(px(20.0))
            } else {
                CornerRadii {
                    top_left: px(40.0),
                    top_right: px(20.0),
                    bottom_right: px(40.0),
                    bottom_left: px(20.0),
                }
            }),
            ..Default::default()
        }
    }
}

fn note() -> Text {
    Text::new("Additional").color(TextColor::Secondary).nowrap()
}

fn column(title: &'static str) -> Div {
    v_flex().flex_1().min_w_0().gap(px(20.0)).child(
        div()
            .mb(px(-10.0))
            .text_center()
            .font_weight(FontWeight::BOLD)
            .text_size(px(15.2))
            .child(title),
    )
}

fn pair(fields: &Fields<'_>, left: Div, right: Div) -> Div {
    fields.row(px(20.0)).w_full().child(left).child(right)
}

fn titled_group(title: &'static str, content: Div) -> Div {
    v_flex()
        .p(px(20.0))
        .gap(px(20.0))
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .text_size(px(19.5))
                .child(title),
        )
        .child(content)
}

#[derive(Clone, Copy)]
enum TextShowcase {
    Basic,
    Label,
    Accessories,
    Error,
    InlineError,
}

fn input_label(input: TextInput, label: Option<&'static str>) -> TextInput {
    match label {
        Some(label) => input.label(label),
        None => input,
    }
}

fn field_id(prefix: &str, label: &str) -> String {
    format!("{prefix}-{label}")
}

fn showcase_sizes(fields: &mut Fields<'_>, prefix: &str, kind: TextShowcase) -> Div {
    column("Sizes:").children(SIZES.map(|size| {
        let id = field_id(prefix, size.name());
        let input = fields.text(&id, None).size(size).placeholder(size.name());
        match kind {
            TextShowcase::Basic => input,
            TextShowcase::Label => input.label(LABEL),
            TextShowcase::Accessories => {
                let input = input_label(input, (size == TextInputSize::Xl).then_some(LABEL));
                fields.with_accessories(input, &id, size, false)
            }
            TextShowcase::Error | TextShowcase::InlineError => input
                .error(ERROR)
                .error_inside(matches!(kind, TextShowcase::InlineError)),
        }
    }))
}

fn showcase_states(
    fields: &mut Fields<'_>,
    prefix: &str,
    labelled: bool,
    accessories: bool,
    custom: Option<TextInputStyleOverrides>,
) -> Div {
    let mut result = column(if custom.is_some() {
        "Themed:"
    } else if prefix == "theme-standard" {
        "Default:"
    } else {
        "States:"
    });
    if custom.is_some() || prefix == "theme-standard" {
        let field = fields
            .text(&field_id(prefix, "normal"), None)
            .placeholder("default");
        result = result.child(if let Some(style) = custom {
            field.style_overrides(style)
        } else {
            field
        });
    }
    let label = labelled.then_some(LABEL);
    let show_error = *fields.error.read(fields.cx);
    let mut make = |suffix: &str, placeholder, value, label, disabled| {
        let id = field_id(prefix, suffix);
        let input = input_label(fields.text(&id, value).placeholder(placeholder), label);
        let input = if let Some(style) = custom {
            input.style_overrides(style)
        } else {
            input
        };
        if accessories {
            fields.with_accessories(input, &id, TextInputSize::M, disabled)
        } else {
            input
        }
    };
    let error = make("error", "error with message", None, label, false);
    let error = if show_error {
        error.error(ERROR)
    } else {
        error.invalid(true)
    };
    let inside = (accessories || custom.is_some() || prefix == "theme-standard").then(|| {
        make(
            "inline",
            if accessories {
                "inside error placement"
            } else {
                "inline error"
            },
            None,
            None,
            accessories,
        )
        .error(ERROR)
        .error_inside(true)
        .clearable(accessories)
    });
    let disabled = make("disabled", "disabled", None, label, true).disabled(true);
    let readonly =
        make("readonly", "readonly", Some("readonlyValue"), label, false).read_only(true);
    let clear = make(
        "clear",
        "clear",
        None,
        (labelled || accessories).then_some(LABEL),
        false,
    )
    .clearable(true);
    let default_label = if accessories { Some(LONG_LABEL) } else { label };
    let default = make(
        "default",
        "default value",
        Some("defaultValue"),
        default_label,
        false,
    );
    let long_label = (labelled && !accessories).then(|| {
        make(
            "long",
            "default value",
            Some("defaultValue"),
            Some(LONG_LABEL),
            false,
        )
    });
    let note = make(
        "note",
        "with note",
        if labelled || accessories {
            None
        } else {
            Some("")
        },
        (labelled || accessories).then_some(LABEL),
        false,
    )
    .note(note())
    .clearable(labelled || accessories);
    result
        .child(fields.error_row(prefix, error))
        .children(inside)
        .child(disabled)
        .child(readonly)
        .child(clear)
        .child(default)
        .children(long_label)
        .child(note)
}

fn error_accessories(fields: &mut Fields<'_>, name: &str, inside: bool) -> Div {
    column("With additional content:").children(
        [
            ("clear", None, LABEL),
            ("default value", Some("defaultValue"), LONG_LABEL),
        ]
        .map(|(placeholder, value, label)| {
            let id = field_id(name, placeholder);
            let input = fields
                .text(&id, value)
                .placeholder(placeholder)
                .label(label)
                .error(ERROR)
                .error_inside(inside)
                .clearable(true);
            fields.with_accessories(input, &id, TextInputSize::M, false)
        }),
    )
}

fn default_input(window: &mut Window, cx: &mut App) -> TextInput {
    let state = TextInputState::keyed("text-input-default", "", window, cx);
    TextInput::new("text-input-default", state)
}

pub(super) fn text_input_example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    if id == "default" {
        return div().child(default_input(window, cx));
    }
    let mut fields = Fields::new(window, cx);
    if id == "custom-theme" {
        let style = fields.custom_style(false);
        let normal = showcase_states(&mut fields, "theme-standard", false, false, None);
        let themed = showcase_states(&mut fields, "theme-custom", false, false, Some(style));
        return titled_group(
            "TextInput (with custom theme)",
            pair(&fields, normal, themed),
        );
    }
    assert_eq!(id, "showcase");
    v_flex().children(
        [
            ("TextInput", "basic", TextShowcase::Basic),
            ("TextInput (label)", "label", TextShowcase::Label),
            (
                "TextInput (with additional content)",
                "accessories",
                TextShowcase::Accessories,
            ),
            ("TextInput (with text error)", "error", TextShowcase::Error),
            (
                "TextInput (with inline error)",
                "inline",
                TextShowcase::InlineError,
            ),
        ]
        .map(|(title, prefix, kind)| {
            let sizes = showcase_sizes(&mut fields, &field_id(prefix, "size"), kind);
            let states = match kind {
                TextShowcase::Error | TextShowcase::InlineError => error_accessories(
                    &mut fields,
                    prefix,
                    matches!(kind, TextShowcase::InlineError),
                ),
                _ => showcase_states(
                    &mut fields,
                    prefix,
                    matches!(kind, TextShowcase::Label),
                    matches!(kind, TextShowcase::Accessories),
                    None,
                ),
            };
            titled_group(title, pair(&fields, sizes, states))
        }),
    )
}

fn area_showcase(fields: &mut Fields<'_>) -> Div {
    let sizes = column("Sizes:")
        .child(fields.area("area-auto", None).placeholder("dynamic height"))
        .child(
            fields
                .area("area-max", None)
                .max_rows(4)
                .placeholder("dynamic height & maxRows = 4"),
        )
        .child(
            fields
                .area("area-min-max", None)
                .min_rows(2)
                .max_rows(4)
                .clearable(true)
                .placeholder("dynamic height & minRows = 2 & maxRows = 4 & clear"),
        )
        .child(
            fields
                .area("area-height", None)
                .height(px(333.0))
                .placeholder("333px height from className"),
        );
    let error = fields
        .area("area-error", None)
        .placeholder("error with message");
    let error = if *fields.error.read(fields.cx) {
        error.error(ERROR)
    } else {
        error
    };
    let states = column("States:")
        .child(fields.area("area-clear", None).clearable(true).placeholder("dynamic height & clear"))
        .child(fields.error_row("area-error", error))
        .child(fields.area("area-disabled", None).disabled(true).rows(2).placeholder("disabled"))
        .child(fields.area("area-readonly", Some("readonly value")).read_only(true).rows(2).placeholder("readonly"))
        .child(fields.area("area-fixed", None).rows(4).clearable(true).placeholder("rows = 4 & clear"))
        .child(
            fields
                .area("textarea-resize", None)
                .placeholder("resize vertical")
                .rows(4)
                .resize_vertical(true),
        )
        .child(fields.area("area-note", None).rows(4).note(note()).placeholder("with note"))
        .child(fields.area("area-long-error", None).rows(4).note(note())
            .placeholder("with counter and long error message")
            .error("It happened a very very very very very very very very very very very very very very very very very very very very very long validation error"));
    pair(fields, sizes, states).p(px(20.0)).pt(px(40.0))
}

fn area_theme_column(
    fields: &mut Fields<'_>,
    prefix: &str,
    style: Option<TextInputStyleOverrides>,
) -> Div {
    let mut result = column(if style.is_some() {
        "Custom theme"
    } else {
        "Normal"
    });
    for (suffix, value) in [
        ("multiline", Some("multi\nline\nvalue")),
        ("normal", None),
        ("clear", Some("has clear")),
        ("disabled", None),
        ("readonly", Some("readonly value")),
        ("error", None),
    ] {
        let field = fields
            .area(&field_id(prefix, suffix), value)
            .placeholder("placeholder");
        let field = match suffix {
            "clear" => field.clearable(true),
            "disabled" => field.disabled(true),
            "readonly" => field.rows(2).read_only(true).placeholder("readonly"),
            "error" => field.error("Error message"),
            _ => field,
        };
        result = result.child(if let Some(style) = style {
            field.style_overrides(style)
        } else {
            field
        });
    }
    result
}

fn default_area(window: &mut Window, cx: &mut App) -> TextArea {
    let state = TextInputState::keyed("textarea-default", "", window, cx);
    TextArea::new("textarea-default", state)
}

fn inside_disclosure(window: &mut Window, cx: &mut App) -> Disclosure {
    let state = TextInputState::keyed(
        "textarea-inside",
        "first line\nsecond line\nthird line",
        window,
        cx,
    );
    Disclosure::new("textarea-disclosure")
        .summary("TextArea inside")
        .keep_mounted(true)
        .child(TextArea::new("textarea-inside", state))
}

pub(super) fn text_area_example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    match id {
        "default" => div().child(default_area(window, cx)),
        "inside-disclosure" => div().child(inside_disclosure(window, cx)),
        "showcase" => area_showcase(&mut Fields::new(window, cx)),
        "custom-theme" => {
            let mut fields = Fields::new(window, cx);
            let style = fields.custom_style(true);
            let normal = area_theme_column(&mut fields, "area-normal", None);
            let custom = area_theme_column(&mut fields, "area-custom", Some(style));
            pair(&fields, normal, custom).p(px(20.0))
        }
        _ => unreachable!(),
    }
}

pub(super) fn password_example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    match id {
        "default" => div().child(default_password(window, cx)),
        "with-generate-random-value" => password_with_generator(window, cx),
        _ => unreachable!(),
    }
}

fn default_password(window: &mut Window, cx: &mut App) -> PasswordInput {
    let state = TextInputState::keyed("default", "", window, cx);
    PasswordInput::new("default", state)
}

fn password_with_generator(window: &mut Window, cx: &mut App) -> Div {
    let id = "with-generate-random-value";
    let state = TextInputState::keyed(id, "", window, cx);
    let control = PasswordInput::new(id, state.clone());
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    h_flex()
        .items_start()
        .gap(px(8.0))
        .when(rtl, Styled::flex_row_reverse)
        .child(div().flex_1().min_w_0().child(control))
        .child(
            Button::new("generate-password-value")
                .label("Generate random value")
                .on_click(move |_, _, cx| {
                    let alphabet =
                        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
                    let random = RandomState::new();
                    let value = (0..alphabet.len())
                        .map(|index| {
                            alphabet[(random.hash_one(index) % alphabet.len() as u64) as usize]
                                as char
                        })
                        .collect::<String>();
                    state.update(cx, |state, cx| {
                        let revealed = state.password_revealed();
                        state.set_value(value, cx);
                        state.set_password_revealed(revealed, cx);
                    });
                }),
        )
}

#[cfg(test)]
#[gpui::test]
fn disclosure_editor_retains_edits_when_reopened(cx: &mut gpui::TestAppContext) {
    struct Page;
    impl Render for Page {
        fn render(
            &mut self,
            window: &mut Window,
            cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            v_flex()
                .w(px(260.))
                .child(inside_disclosure(window, cx))
                .child(div().h(px(1.)).debug_selector(|| "after-editor".into()))
        }
    }
    cx.update(|cx| {
        gravity_uikit::init(cx);
        gravity_uikit::text_input::init(cx);
    });
    let (_, cx) = cx.add_window_view(|_, _| Page);
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    let advance = |cx: &mut gpui::VisualTestContext, ms| {
        cx.run_until_parked();
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(ms));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    };
    #[cfg(debug_assertions)]
    let collapsed = cx.debug_bounds("after-editor").unwrap().top();
    for expected in ["first line\nsecond line\nthird line", "draft"] {
        cx.simulate_keystrokes("enter");
        advance(cx, 200);
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("cmd-a cmd-c");
        let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
        assert_eq!(copied.as_deref(), Some(expected));
        cx.simulate_keystrokes("d r a f t");
        cx.update(|window, cx| window.focus_prev(cx));
        cx.run_until_parked();
        #[cfg(debug_assertions)]
        let expanded = cx.debug_bounds("after-editor").unwrap().top();
        #[cfg(debug_assertions)]
        assert!(expanded > collapsed);
        cx.simulate_keystrokes("enter");
        advance(cx, 50);
        #[cfg(debug_assertions)]
        assert_eq!(cx.debug_bounds("after-editor").unwrap().top(), expanded);
        advance(cx, 50);
        #[cfg(debug_assertions)]
        assert_eq!(cx.debug_bounds("after-editor").unwrap().top(), collapsed);
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.update(|window, _| {
            assert!(
                !window
                    .context_stack()
                    .iter()
                    .any(|context| context.contains("TextArea"))
            )
        });
    }
}
