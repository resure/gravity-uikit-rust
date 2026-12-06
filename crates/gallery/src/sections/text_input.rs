use gpui::{
    App, Context, Div, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Direction, Icon, IconName, PasswordInput, Text, TextArea, TextColor, TextInput, TextInputPin,
    TextInputSize, TextInputState, TextInputView, TextVariant,
};

/// A labelled demo row: small caption above the control.
fn field(label: &'static str, control: impl IntoElement) -> Div {
    v_flex()
        .gap(px(4.0))
        .child(
            Text::new(label)
                .variant(TextVariant::Caption2)
                .color(TextColor::Secondary),
        )
        .child(div().w(px(340.0)).child(control))
}

fn heading(title: &'static str) -> impl IntoElement {
    div().pt(px(4.0)).child(
        Text::new(title)
            .variant(TextVariant::Subheader1)
            .color(TextColor::Secondary),
    )
}

struct TextInputDemo {
    sizes: Vec<Entity<TextInputState>>,
    states: Vec<Entity<TextInputState>>,
    live: Entity<TextInputState>,
    live_value: SharedString,
    submitted: SharedString,
    password: Entity<TextInputState>,
    disabled_password: Entity<TextInputState>,
    accessories: Entity<TextInputState>,
    validation: Entity<TextInputState>,
    pins: Vec<Entity<TextInputState>>,
    areas: Vec<Entity<TextInputState>>,
    rtl_name: Entity<TextInputState>,
    rtl_note: Entity<TextInputState>,
}

impl TextInputDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut field = |initial: &str| cx.new(|cx| TextInputState::new(cx, initial));
        let sizes = (0..TextInputSize::ALL.len())
            .map(|_| field(""))
            .collect::<Vec<_>>();
        let states = vec![
            field(""),
            field(""),
            field("readonlyValue"),
            field("defaultValue"),
            field(""),
            field(""),
            field(""),
        ];
        let live = field("");
        let password = field("example-passphrase");
        let disabled_password = field("example-passphrase");
        let accessories = field("");
        let validation = field("");
        let pins = TextInputPin::ALL
            .iter()
            .map(|_| field(""))
            .collect::<Vec<_>>();
        let areas = vec![
            field(""),
            field(""),
            field("One\nTwo\nThree\nFour\nFive\nSix\nSeven"),
            field("defaultValue"),
            field(""),
            field(""),
        ];
        Self {
            sizes,
            states,
            live,
            live_value: SharedString::default(),
            submitted: SharedString::default(),
            password,
            disabled_password,
            accessories,
            validation,
            pins,
            areas,
            rtl_name: field("Latin: 42 مرحبا !"),
            rtl_note: field(
                "Latin: 42 مرحبا !\nمرحبا بالعالم هذا نص عربي يلتف على سطور متعددة ونختبر حركة المؤشر من سطر إلى آخر ونرى موضعه",
            ),
        }
    }

    fn on_change_listener(
        cx: &mut Context<Self>,
    ) -> impl Fn(&str, &mut Window, &mut App) + 'static {
        let weak = cx.entity().downgrade();
        move |value, _window, cx| {
            if let Some(demo) = weak.upgrade() {
                demo.update(cx, |demo, cx| {
                    demo.live_value = value.to_string().into();
                    cx.notify();
                });
            }
        }
    }

    fn on_submit_listener(
        cx: &mut Context<Self>,
    ) -> impl Fn(&str, &mut Window, &mut App) + 'static {
        let weak = cx.entity().downgrade();
        move |value, _window, cx| {
            if let Some(demo) = weak.upgrade() {
                demo.update(cx, |demo, cx| {
                    demo.submitted = if value.is_empty() {
                        "—".into()
                    } else {
                        value.to_string().into()
                    };
                    cx.notify();
                });
            }
        }
    }
}

impl Render for TextInputDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let on_change = Self::on_change_listener(cx);
        let on_submit = Self::on_submit_listener(cx);

        let sizes = v_flex().gap(px(10.0)).children(
            TextInputSize::ALL
                .into_iter()
                .zip(self.sizes.iter())
                .map(|(size, state)| {
                    TextInput::new(format!("size-{}", size.name()), state.clone())
                        .size(size)
                        .placeholder(size.name())
                }),
        );

        let mut states = v_flex().gap(px(10.0));
        if let [
            error,
            disabled,
            readonly,
            clearable,
            hints,
            pinned,
            _clear_view,
        ] = self.states.as_slice()
        {
            states = states
                .child(field(
                    "state: error",
                    TextInput::new("state-error", error.clone())
                        .placeholder("error with message")
                        .error("A validation error has occurred"),
                ))
                .child(field(
                    "state: disabled",
                    TextInput::new("state-disabled", disabled.clone())
                        .placeholder("disabled")
                        .disabled(true),
                ))
                .child(field(
                    "state: read only",
                    TextInput::new("state-readonly", readonly.clone()).read_only(true),
                ))
                .child(field(
                    "state: clearable",
                    TextInput::new("state-clear", clearable.clone())
                        .placeholder("clear")
                        .clearable(true),
                ))
                .child(field(
                    "state: label + hint",
                    TextInput::new("state-hint", hints.clone())
                        .label("Label:")
                        .placeholder("with note")
                        .hint("Additional"),
                ))
                .child(field(
                    "pin: round-brick",
                    TextInput::new("state-pin", pinned.clone())
                        .pin(TextInputPin::RoundBrick)
                        .placeholder("round-brick"),
                ));
        }
        let pins = v_flex().gap(px(8.0)).children(
            TextInputPin::ALL
                .into_iter()
                .zip(self.pins.iter())
                .map(|(pin, state)| {
                    TextInput::new(format!("pin-{}", pin.name()), state.clone())
                        .pin(pin)
                        .placeholder(pin.name())
                }),
        );

        let live = field(
            "Edit, undo, or redo",
            TextInput::new("live", self.live.clone())
                .placeholder("type something…")
                .label("Live:")
                .clearable(true)
                .on_change(on_change)
                .on_submit(on_submit),
        );

        let live_readout = v_flex()
            .gap(px(2.0))
            .pt(px(6.0))
            .child(
                Text::new(format!("on_change → {:?}", self.live_value.as_ref()))
                    .variant(TextVariant::Body1)
                    .color(TextColor::Secondary),
            )
            .child(
                Text::new(format!(
                    "on_submit (Enter) → {:?}",
                    if self.submitted.is_empty() {
                        "—"
                    } else {
                        self.submitted.as_ref()
                    }
                ))
                .variant(TextVariant::Body1)
                .color(TextColor::Secondary),
            );

        let additional = field(
            "start + end content",
            TextInput::new("additional", self.accessories.clone())
                .placeholder("with icons")
                .label("Label:")
                .start_content(
                    Icon::new(IconName::Key)
                        .size_14()
                        .color(cx.theme().color.text_hint),
                )
                .end_content(
                    Icon::new(IconName::ChevronDown)
                        .size_14()
                        .color(cx.theme().color.text_hint),
                ),
        );

        let password = field(
            "Copy and reveal",
            PasswordInput::new("password", self.password.clone())
                .placeholder("Password")
                .show_action_tooltips(true, true),
        );
        let password_disabled = field(
            "Disabled",
            PasswordInput::new("password-disabled", self.disabled_password.clone()).disabled(true),
        );
        let validation = field(
            "Inside error placement",
            TextInput::new("validation-inside", self.validation.clone())
                .placeholder("inside error placement")
                .error("A validation error has occurred")
                .error_inside(true),
        );

        let in_view_clear = field(
            "view: clear",
            TextInput::new("state-view-clear", self.states[6].clone())
                .view(TextInputView::Clear)
                .placeholder("clear view"),
        );

        let mut areas = v_flex().gap(px(10.0));
        if let [auto, minmax, rows, clear, disabled, empty] = self.areas.as_slice() {
            areas = areas
                .child(field(
                    "TextArea: auto-grow",
                    TextArea::new("area-auto", auto.clone()).placeholder("auto-grow height"),
                ))
                .child(field(
                    "TextArea: minRows 2 / maxRows 4",
                    TextArea::new("area-minmax", minmax.clone())
                        .placeholder("minRows = 2, maxRows = 4")
                        .min_rows(2)
                        .max_rows(4)
                        .clearable(true),
                ))
                .child(field(
                    "Fixed rows, PageUp and PageDown scroll",
                    TextArea::new("area-rows", rows.clone())
                        .rows(3)
                        .clearable(true),
                ))
                .child(field(
                    "TextArea: clearable",
                    TextArea::new("area-clear", clear.clone())
                        .placeholder("dynamic height & clear")
                        .clearable(true),
                ))
                .child(field(
                    "TextArea: disabled",
                    TextArea::new("area-disabled", disabled.clone())
                        .placeholder("disabled")
                        .rows(2)
                        .disabled(true),
                ))
                .child(field(
                    "TextArea: error",
                    TextArea::new("area-error", empty.clone())
                        .placeholder("Summary")
                        .error("Enter a summary")
                        .note(
                            h_flex()
                                .gap(px(4.0))
                                .when(gravity_uikit::theme::direction(cx).is_rtl(), |note| {
                                    note.flex_row_reverse()
                                })
                                .child(Icon::new(IconName::CircleInfo).size(px(14.0)))
                                .child("Visible to collaborators"),
                        ),
                ));
        }

        h_flex()
            .flex_wrap()
            .items_start()
            .gap(px(40.0))
            .child(
                v_flex()
                    .gap(px(18.0))
                    .w(px(340.0))
                    .child(heading("Sizes"))
                    .child(sizes)
                    .child(heading("States"))
                    .child(states)
                    .child(in_view_clear)
                    .child(validation),
            )
            .child(
                v_flex()
                    .gap(px(18.0))
                    .w(px(340.0))
                    .child(heading("Editing"))
                    .child(live)
                    .child(live_readout)
                    .child(heading("Additional content"))
                    .child(additional)
                    .child(heading("PasswordInput"))
                    .child(password)
                    .child(password_disabled)
                    .child(heading("Pins"))
                    .child(pins),
            )
            .child(
                v_flex()
                    .gap(px(18.0))
                    .w(px(340.0))
                    .child(heading("TextArea"))
                    .child(areas)
                    .child(heading("Right to left"))
                    .child(
                        ThemeProvider::new(cx.theme().clone())
                            .id("rtl-text-input-demo")
                            .direction(Direction::Rtl)
                            .child(
                                v_flex()
                                    .gap(px(10.0))
                                    .child(
                                        TextInput::new("rtl-name", self.rtl_name.clone())
                                            .label("الاسم")
                                            .placeholder("ابحث")
                                            .clearable(true),
                                    )
                                    .child(
                                        div().w(px(220.0)).child(
                                            TextArea::new("rtl-note", self.rtl_note.clone())
                                                .placeholder("اكتب")
                                                .rows(3),
                                        ),
                                    ),
                            ),
                    ),
            )
    }
}

/// Renders the section content (the gallery wraps it with the section header).
pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // Keyboard bindings are registered by the library; the gallery calls this once. `init` is
    // idempotent, so calling it from the section is enough for the gallery binary.
    gravity_uikit::components::text_input::init(cx);
    window.use_keyed_state("section-text_input", cx, |_, cx| TextInputDemo::new(cx))
}
