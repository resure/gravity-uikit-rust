use std::time::Duration;

use gpui::{
    AnyElement, App, Context, ElementId, Focusable, IntoElement, Render, Window, div, prelude::*,
    px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::styling::keyed_focus_handle;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{
    Button, Link, Popover, PopoverTrigger, PopupPlacement, Text, TextInput, TextInputState,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "delay",
        title: "Delay",
    },
    ExampleInfo {
        id: "only-click",
        title: "Only Click",
    },
    ExampleInfo {
        id: "disabled",
        title: "Disabled",
    },
    ExampleInfo {
        id: "safe-polygon",
        title: "Safe Polygon",
    },
    ExampleInfo {
        id: "focus-management",
        title: "Focus Management",
    },
];

fn story_popover(id: &'static str, label: &'static str) -> Popover {
    Popover::new(id)
        .accessibility_label(label)
        .trigger_button(Button::new(format!("{id}-trigger")).label(label))
        .trigger_mode(PopoverTrigger::All)
        .placement(PopupPlacement::Bottom)
        .focus_on_activation(false)
        .content(content)
}

fn delayed_popovers() -> [Popover; 2] {
    [
        story_popover("popover-story-delay-open", "Open Delay: 1000ms")
            .open_delay(Duration::from_secs(1)),
        story_popover("popover-story-delay-close", "Close Delay: 2000ms")
            .close_delay(Duration::from_secs(2)),
    ]
}

fn click_popover() -> Popover {
    story_popover("popover-story-only-click", "Anchor")
        .trigger_mode(PopoverTrigger::Click)
        .click_after_release()
}

fn disabled_popover() -> Popover {
    story_popover("popover-story-disabled", "Anchor").disabled(true)
}

fn safe_polygon_popover() -> Popover {
    story_popover("popover-story-safe-polygon", "Anchor")
        .open_delay(Duration::ZERO)
        .close_delay(Duration::ZERO)
        .gap(px(50.0))
        .enable_safe_polygon(true)
}

fn focus_story_popover(
    id: &'static str,
    label: &'static str,
    modal: bool,
    initial: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) -> Popover {
    let link = keyed_focus_handle(
        ElementId::Name(format!("{id}-link-focus").into()),
        window,
        cx,
    )
    .0;
    let button = keyed_focus_handle(
        ElementId::Name(format!("{id}-button-focus").into()),
        window,
        cx,
    )
    .0;
    let mut popover = story_popover(id, label)
        .modal(modal)
        .tab_after_trigger(true);
    if let Some(index) = initial {
        let focus = if index == 0 {
            link.clone()
        } else {
            button.clone()
        };
        popover = popover.initial_focus(focus);
    }
    popover.content(move |_, cx| {
        h_flex()
            .items_center()
            .when(direction(cx).is_rtl(), Styled::flex_row_reverse)
            .gap(px(3.5))
            .p(px(10.0))
            .child("Content with")
            .child(
                Link::new(format!("{id}-link"))
                    .with_focus_handle(link.clone())
                    .content("Link")
                    .on_click(|_, _, _| {}),
            )
            .child("and")
            .child(
                Button::new(format!("{id}-button"))
                    .with_focus_handle(button.clone())
                    .label("Button"),
            )
            .into_any_element()
    })
}

pub fn example(example_id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let row = h_flex()
        .justify_center()
        .flex_wrap()
        .when(direction(cx).is_rtl(), Styled::flex_row_reverse)
        .gap(spacing::X3);
    match example_id {
        "default" => row.child(story_popover("popover-story-default", "Anchor")),
        "delay" => row.children(delayed_popovers()),
        "only-click" => row.child(click_popover()),
        "disabled" => row.child(disabled_popover()),
        "safe-polygon" => row.child(safe_polygon_popover()),
        "focus-management" => row.children(
            [
                ("popover-story-focus-default", "Default", false, None),
                (
                    "popover-story-focus-modal",
                    "Modal (Focus container + trap)",
                    true,
                    None,
                ),
                (
                    "popover-story-focus-first",
                    "Focus first tabbable",
                    false,
                    Some(0),
                ),
                (
                    "popover-story-focus-second",
                    "Focus second tabbable",
                    false,
                    Some(1),
                ),
            ]
            .map(|(id, label, modal, focus)| {
                focus_story_popover(id, label, modal, focus, window, cx)
            }),
        ),
        _ => unreachable!(),
    }
}

fn sample(title: &'static str, popover: impl IntoElement) -> impl IntoElement {
    v_flex()
        .items_start()
        .gap(spacing::X2)
        .min_h(px(104.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(popover)
}

fn content(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .p(px(10.0))
        .child(Text::new("Content"))
        .into_any_element()
}

fn modal_example(window: &mut Window, cx: &mut App) -> Popover {
    let first =
        window.use_keyed_state("popover-focus-first", cx, |_, cx| TextInputState::empty(cx));
    let last = window.use_keyed_state("popover-focus-last", cx, |_, cx| TextInputState::empty(cx));
    let initial = last.read(cx).focus_handle(cx);
    Popover::new("popover-modal")
        .accessibility_label("Modal popover")
        .trigger_button(Button::new("popover-modal-trigger").label("Open modal popover"))
        .modal(true)
        .initial_focus(initial)
        .width(px(240.0))
        .content(move |_, _| {
            v_flex()
                .p(spacing::X3)
                .gap(spacing::X2)
                .child(TextInput::new("popover-first", first.clone()).placeholder("First field"))
                .child(
                    TextInput::new("popover-last", last.clone())
                        .placeholder("Initially focused field"),
                )
                .into_any_element()
        })
}

#[derive(Default)]
struct ControlledExample {
    open: bool,
}

impl Render for ControlledExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        h_flex()
            .gap(spacing::X3)
            .child(
                Popover::new("popover-controlled")
                    .accessibility_label("Controlled popover")
                    .trigger_button(Button::new("popover-controlled-trigger").label("Anchor"))
                    .open(self.open)
                    .on_open_change(move |open, _, cx| {
                        let _ = owner.update(cx, |this, cx| {
                            this.open = open;
                            cx.notify();
                        });
                    })
                    .content(content),
            )
            .children(
                [
                    ("popover-controlled-show", "Open externally", true),
                    ("popover-controlled-hide", "Close externally", false),
                ]
                .into_iter()
                .map(|(id, label, open)| {
                    Button::new(id)
                        .label(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open = open;
                            cx.notify();
                        }))
                }),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let controlled = window.use_keyed_state("popover-controlled-demo", cx, |_, _| {
        ControlledExample::default()
    });
    v_flex()
        .gap(spacing::X6)
        .child(
            h_flex()
                .items_start()
                .flex_wrap()
                .gap(spacing::X8)
                .child(sample(
                    "Default",
                    Popover::new("popover-default")
                        .accessibility_label("Default popover")
                        .trigger_button(Button::new("popover-default-trigger").label("Anchor"))
                        .trigger_mode(PopoverTrigger::All)
                        .content(content),
                ))
                .child(sample(
                    "Click",
                    Popover::new("popover-click")
                        .accessibility_label("Click popover")
                        .trigger_button(Button::new("popover-click-trigger").label("Anchor"))
                        .content(content),
                ))
                .child(sample(
                    "Disabled",
                    Popover::new("popover-disabled")
                        .accessibility_label("Disabled popover")
                        .trigger_button(Button::new("popover-disabled-trigger").label("Anchor"))
                        .trigger_mode(PopoverTrigger::All)
                        .disabled(true)
                        .content(content),
                )),
        )
        .child(sample(
            "Delay",
            h_flex()
                .items_start()
                .flex_wrap()
                .gap(spacing::X3)
                .child(
                    Popover::new("popover-delay-open")
                        .accessibility_label("Open delay")
                        .trigger_button(
                            Button::new("popover-delay-open-trigger").label("Open delay: 1000 ms"),
                        )
                        .trigger_mode(PopoverTrigger::All)
                        .open_delay(Duration::from_secs(1))
                        .content(content),
                )
                .child(
                    Popover::new("popover-delay-close")
                        .accessibility_label("Close delay")
                        .trigger_button(
                            Button::new("popover-delay-close-trigger")
                                .label("Close delay: 2000 ms"),
                        )
                        .trigger_mode(PopoverTrigger::All)
                        .close_delay(Duration::from_secs(2))
                        .content(content),
                ),
        ))
        .child(
            h_flex()
                .items_start()
                .flex_wrap()
                .gap(spacing::X8)
                .child(sample("Controlled visibility", controlled))
                .child(sample(
                    "Open only",
                    Popover::new("popover-open-only")
                        .accessibility_label("Open only")
                        .trigger_button(Button::new("popover-open-only-trigger").label("Anchor"))
                        .toggle(false)
                        .content(content),
                ))
                .child(sample(
                    "Pointer rest",
                    Popover::new("popover-pointer-rest")
                        .accessibility_label("Pointer rest")
                        .trigger_button(
                            Button::new("popover-pointer-rest-trigger").label("Rest for 350 ms"),
                        )
                        .trigger_mode(PopoverTrigger::All)
                        .open_delay(Duration::ZERO)
                        .rest(Duration::from_millis(350))
                        .content(content),
                )),
        )
        .child(sample(
            "Safe polygon",
            Popover::new("popover-safe-polygon")
                .accessibility_label("Safe polygon")
                .trigger_button(Button::new("popover-safe-trigger").label("Anchor"))
                .trigger_mode(PopoverTrigger::All)
                .open_delay(Duration::ZERO)
                .close_delay(Duration::ZERO)
                .gap(px(50.0))
                .enable_safe_polygon(true)
                .content(|_, _| {
                    div()
                        .p(px(10.0))
                        .child(Text::new("You can move diagonally into this panel."))
                        .into_any_element()
                }),
        ))
        .child(sample(
            "Keep mounted",
            Popover::new("popover-draft")
                .accessibility_label("Edit a draft")
                .trigger_button(Button::new("popover-draft-trigger").label("Edit a draft"))
                .keep_mounted(true)
                .width(px(240.0))
                .content(|window, cx| {
                    let draft = window.use_keyed_state("popover-draft-state", cx, |_, cx| {
                        TextInputState::empty(cx)
                    });
                    div()
                        .p(spacing::X3)
                        .child(TextInput::new("popover-draft-input", draft).label("Draft name"))
                        .into_any_element()
                }),
        ))
        .child(sample(
            "Focus management",
            h_flex()
                .gap(spacing::X3)
                .child(modal_example(window, cx))
                .child(
                    Popover::new("popover-focus")
                        .accessibility_label("Popover controls")
                        .trigger_button(Button::new("popover-focus-trigger").label("With controls"))
                        .arrow(true)
                        .content(|_, _| {
                            v_flex()
                                .items_start()
                                .gap(spacing::X2)
                                .p(px(10.0))
                                .child(Text::new("Content with a button"))
                                .child(
                                    Button::new("popover-inner-button")
                                        .label("Button")
                                        .size(ButtonSize::S),
                                )
                                .into_any_element()
                        })
                        .default_open(true),
                ),
        ))
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn popover_story_pointer_triggers(cx: &mut gpui::TestAppContext) {
    struct Page(&'static str);
    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().w_full().child(example(self.0, window, cx))
        }
    }
    cx.update(gravity_uikit::init);
    let open = |cx: &mut gpui::VisualTestContext, ms: u64| {
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.run_until_parked();
        cx.update(|window, _| {
            window
                .debug_a11y_tree_json()
                .unwrap()
                .contains(r#""role": "Dialog""#)
        })
    };
    for id in ["only-click", "disabled", "delay", "safe-polygon"] {
        let (_, cx) = cx.add_window_view(|_, _| Page(id));
        cx.simulate_resize(gpui::size(px(600.), px(300.)));
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        let anchor = gpui::point(px(if id == "delay" { 220. } else { 300. }), px(14.));
        cx.simulate_mouse_move(anchor, None, Default::default());
        if id == "safe-polygon" {
            assert!(open(cx, 0));
            for y in [26., 34., 52., 74., 90.] {
                cx.simulate_mouse_move(gpui::point(px(300.), px(y)), None, Default::default());
                assert!(open(cx, 8), "closed at {y}");
            }
            assert!(open(cx, 500));
            cx.simulate_mouse_move(gpui::point(px(550.), px(90.)), None, Default::default());
            assert!(!open(cx, 0));
            continue;
        }
        assert!(!open(cx, 999), "{id}");
        if id == "delay" {
            assert!(open(cx, 1));
            cx.simulate_mouse_move(gpui::point(px(380.), px(14.)), None, Default::default());
            assert!(!open(cx, 300));
            assert!(open(cx, 200));
            cx.simulate_mouse_move(gpui::point(px(550.), px(14.)), None, Default::default());
            assert!(open(cx, 1999));
            assert!(!open(cx, 1));
        } else {
            cx.simulate_mouse_down(anchor, gpui::MouseButton::Left, Default::default());
            assert!(!open(cx, 0));
            cx.simulate_mouse_up(anchor, gpui::MouseButton::Left, Default::default());
            assert_eq!(open(cx, 0), id == "only-click");
        }
    }
}
