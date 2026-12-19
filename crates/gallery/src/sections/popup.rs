//! Gravity UI 8.3.0 Popup stories from `Popup.stories.tsx`.

use gpui::{
    App, Bounds, Context, Div, Hsla, IntoElement, Pixels, Point, Render, Window, div, prelude::*,
    px, size,
};

use gravity_uikit::popup::{PopupAutoAlignment, PopupPlacement};
use gravity_uikit::prelude::*;
use gravity_uikit::{Button, Popup, Switch, TextInput, TextInputState};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "placement",
        title: "Placement",
    },
    ExampleInfo {
        id: "position",
        title: "Position",
    },
];

fn popup_content(text: &'static str) -> Div {
    div().p(px(10.0)).child(Text::new(text))
}

fn board_color(cx: &App) -> Hsla {
    let theme = cx.theme();
    if theme.mode.is_dark() {
        theme.color.text_primary.into()
    } else {
        theme.color.private_black_1000_solid.into()
    }
}

fn placement_board(open: bool, color: Hsla, toggle: Button, window: &Window, cx: &App) -> Div {
    let viewport = window.viewport_size();
    let width = (viewport.width - px(232.)).clamp(px(88.), px(304.));
    let height = (viewport.height - px(200.)).clamp(px(136.), px(204.));
    let spread = (px(304.) - width)
        * if gravity_uikit::theme::direction(cx).is_rtl() {
            -0.5
        } else {
            0.5
        };
    h_flex()
        .relative()
        .w(width)
        .h(height)
        .items_center()
        .justify_center()
        .border_2()
        .border_dashed()
        .border_color(color)
        .children(PopupPlacement::ALL.map(|placement| {
            let shift = match placement {
                PopupPlacement::TopStart | PopupPlacement::BottomStart => -spread,
                PopupPlacement::TopEnd | PopupPlacement::BottomEnd => spread,
                _ => Pixels::ZERO,
            };
            div().absolute().top(px(-2.0)).left(px(-2.0)).child(
                Popup::new(placement.name())
                    .open(open)
                    .focus_on_open(false)
                    .placement(placement)
                    .offset(gpui::point(shift, Pixels::ZERO))
                    .trigger(div().w(width).h(height))
                    .child(
                        popup_content(placement.name())
                            .when(width < px(304.), |label| label.px(px(5.)))
                            .debug_selector(move || placement.name().into()),
                    ),
            )
        }))
        .child(toggle.when(width < px(116.), |button| button.label("Toggle")))
}

fn default_popup(window: &mut Window, cx: &mut App) -> Div {
    let open = window.use_keyed_state("popup-default-open", cx, |_, _| false);
    let showing = *open.read(cx);
    let toggle = open.clone();
    h_flex()
        .w_full()
        .h(px(200.0))
        .items_center()
        .justify_center()
        .child(
            Popup::new("popup-default")
                .open(showing)
                .trigger(
                    Button::new("popup-default-trigger")
                        .label(if showing { "Hide" } else { "Show" })
                        .on_click(move |_, _, cx| {
                            toggle.update(cx, |open, cx| {
                                *open = !*open;
                                cx.notify();
                            });
                        }),
                )
                .on_dismiss(move |_, cx| {
                    open.update(cx, |open, cx| {
                        *open = false;
                        cx.notify();
                    });
                })
                .child(popup_content("Popup content")),
        )
}

fn position_popup(window: &mut Window, cx: &mut App) -> Div {
    let position =
        window.use_keyed_state("popup-cursor-position", cx, |_, _| None::<Point<Pixels>>);
    let pointer = *position.read(cx);
    let update = move |next, cx: &mut App| {
        if *position.read(cx) != next {
            position.update(cx, |pointer, cx| {
                *pointer = next;
                cx.notify();
            });
        }
    };
    let moved = update.clone();
    h_flex()
        .relative()
        .w((window.viewport_size().width - px(56.)).clamp(px(100.), px(404.)))
        .max_w_full()
        .h((window.viewport_size().height - px(140.)).clamp(px(140.), px(404.)))
        .debug_selector(|| "popup-position-board".into())
        .items_center()
        .justify_center()
        .overflow_hidden()
        .border_2()
        .border_dashed()
        .border_color(board_color(cx))
        .child(Text::new("Move cursor here").color(TextColor::Complementary))
        .child(
            Popup::new("popup-cursor")
                .open(pointer.is_some())
                .anchor_to(Bounds::new(
                    pointer.unwrap_or_default(),
                    size(px(0.0), px(0.0)),
                ))
                .inline(true)
                .focus_on_open(false)
                .child(popup_content("Popup content").debug_selector(|| "position-panel".into())),
        )
        .child(
            div()
                .id("popup-cursor-area")
                .absolute()
                .inset_0()
                .on_mouse_move(move |event, _, cx| {
                    moved(Some(event.position), cx);
                })
                .on_hover(move |hovered, window, cx| {
                    update(hovered.then(|| window.mouse_position()), cx);
                }),
        )
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    match id {
        "default" => default_popup(window, cx),
        "position" => position_popup(window, cx),
        "placement" => {
            let open = window.use_keyed_state("popup-placement-open", cx, |_, _| true);
            placement_board(
                *open.read(cx),
                board_color(cx),
                Button::new("popup-placement-trigger")
                    .label("Toggle open")
                    .on_click(move |_, _, cx| {
                        open.update(cx, |open, cx| {
                            *open = !*open;
                            cx.notify();
                        });
                    }),
                window,
                cx,
            )
        }
        _ => unreachable!(),
    }
}

struct PopupDemo {
    placements_open: bool,
    arrow_open: bool,
    auto_open: bool,
    draft_open: bool,
    clip_open: bool,
    clip_inline: bool,
}

impl Render for PopupDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let anchor_color = board_color(cx);
        let arrow_state = cx.entity();
        let auto_state = cx.entity();
        let draft_state = cx.entity();
        let clip_state = cx.entity();

        let anchor = placement_board(
            self.placements_open,
            anchor_color,
            Button::new("toggle-placements")
                .label("Toggle open")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.placements_open = !this.placements_open;
                    cx.notify();
                })),
            window,
            cx,
        );

        v_flex()
            .w_full()
            .items_center()
            .py(px(64.0))
            .gap(px(64.0))
            .child(anchor)
            .child(
                h_flex()
                    .gap(px(16.0))
                    .flex_wrap()
                    .child(
                        Popup::new("popup-arrow")
                            .open(self.arrow_open)
                            .arrow(true)
                            .trigger(
                                Button::new("toggle-arrow-popup")
                                    .label(if self.arrow_open {
                                        "Hide popup with arrow"
                                    } else {
                                        "Show popup with arrow"
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.arrow_open = !this.arrow_open;
                                        cx.notify();
                                    })),
                            )
                            .on_dismiss(move |_, cx| {
                                arrow_state.update(cx, |this, cx| {
                                    this.arrow_open = false;
                                    cx.notify();
                                });
                            })
                            .child(div().p(px(10.0)).child(Text::new("Popup content"))),
                    )
                    .child(
                        Popup::new("popup-auto")
                            .open(self.auto_open)
                            .auto_placement(PopupAutoAlignment::End)
                            .focus_on_open(false)
                            .dismiss_on_focus_out(true)
                            .trigger(
                                Button::new("toggle-auto-popup")
                                    .label(if self.auto_open {
                                        "Hide automatic popup"
                                    } else {
                                        "Show automatic popup"
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.auto_open = !this.auto_open;
                                        cx.notify();
                                    })),
                            )
                            .on_dismiss(move |_, cx| {
                                auto_state.update(cx, |this, cx| {
                                    this.auto_open = false;
                                    cx.notify();
                                });
                            })
                            .child(div().p(px(10.0)).child(Text::new("Popup content"))),
                    )
                    .child(
                        Popup::new("popup-draft")
                            .open(self.draft_open)
                            .keep_mounted(true)
                            .trigger(
                                Button::new("toggle-popup-draft")
                                    .label("Edit a draft")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.draft_open = !this.draft_open;
                                        cx.notify();
                                    })),
                            )
                            .on_dismiss(move |_, cx| {
                                draft_state.update(cx, |this, cx| {
                                    this.draft_open = false;
                                    cx.notify();
                                });
                            })
                            .content(|window, cx| {
                                let state =
                                    window.use_keyed_state("popup-draft-state", cx, |_, cx| {
                                        TextInputState::new(cx, "")
                                    });
                                div()
                                    .w(px(240.0))
                                    .p(px(12.0))
                                    .child(
                                        TextInput::new("popup-draft-input", state)
                                            .label("Draft name"),
                                    )
                                    .into_any_element()
                            }),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(12.0))
                    .child(
                        Switch::new("clip-popup")
                            .label("Clip popup to container")
                            .checked(self.clip_inline)
                            .on_change(move |checked, _, cx| {
                                clip_state.update(cx, |this, cx| {
                                    this.clip_inline = checked;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        div()
                            .w(px(260.0))
                            .h(px(104.0))
                            .overflow_hidden()
                            .border_1()
                            .border_color(theme.color.line_generic)
                            .p(px(12.0))
                            .child(
                                Popup::new("popup-clipping")
                                    .open(self.clip_open)
                                    .inline(self.clip_inline)
                                    .placements([PopupPlacement::BottomStart])
                                    .trigger(
                                        Button::new("toggle-clipping-popup")
                                            .label("Open popup")
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.clip_open = !this.clip_open;
                                                cx.notify();
                                            })),
                                    )
                                    .on_dismiss({
                                        let state = cx.entity();
                                        move |_, cx| {
                                            state.update(cx, |this, cx| {
                                                this.clip_open = false;
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .child(
                                        div()
                                            .w(px(196.0))
                                            .h(px(96.0))
                                            .p(px(12.0))
                                            .child(Text::new("Popup content")),
                                    ),
                            ),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-popup", cx, |_, _| PopupDemo {
        placements_open: true,
        arrow_open: false,
        auto_open: false,
        draft_open: false,
        clip_open: false,
        clip_inline: true,
    })
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn popup_boards_fit_after_resize(cx: &mut gpui::TestAppContext) {
    struct Page(&'static str);
    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .child(example(self.0, window, cx))
        }
    }
    cx.update(gravity_uikit::init);
    let settle = |cx: &mut gpui::VisualTestContext| {
        for _ in 0..2 {
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(250));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
    };
    for story in ["placement", "position"] {
        let (_, cx) = cx.add_window_view(|_, _| Page(story));
        for (width, height) in [(720., 600.), (320., 430.), (720., 600.)] {
            cx.simulate_resize(size(px(width), px(height)));
            cx.run_until_parked();
            if story == "position" {
                let board = cx.debug_bounds("popup-position-board").unwrap();
                assert!(board.left() >= px(0.) && board.right() <= px(width));
                assert!(board.top() >= px(0.) && board.bottom() <= px(height));
                if width > 500. {
                    assert_eq!(board.size, size(px(404.), px(404.)));
                }
                let inset = gpui::point(px(6.), px(6.));
                for pointer in [
                    board.center(),
                    board.center() + gpui::point(px(0.), px(16.)),
                    board.origin + inset,
                    gpui::point(board.right() - px(6.), board.top() + px(6.)),
                    gpui::point(board.left() + px(6.), board.bottom() - px(6.)),
                    board.bottom_right() - inset,
                ] {
                    cx.simulate_mouse_move(pointer, None, Default::default());
                    cx.run_until_parked();
                    if pointer == board.center() {
                        settle(cx);
                    }
                    let panel = cx.debug_bounds("position-panel").unwrap();
                    assert!(
                        panel.left() >= board.left()
                            && panel.right() <= board.right()
                            && panel.top() >= board.top()
                            && panel.bottom() <= board.bottom(),
                        "{pointer:?} {board:?} {panel:?}"
                    );
                    if pointer.x == board.center().x {
                        assert_eq!(panel.top(), pointer.y + px(4.));
                    }
                    assert!(!panel.contains(&pointer), "{pointer:?} {panel:?}");
                }
                cx.simulate_mouse_move(board.origin - inset, None, Default::default());
                cx.run_until_parked();
                settle(cx);
                assert!(cx.debug_bounds("position-panel").is_none());
                continue;
            }
            let panels =
                PopupPlacement::ALL.map(|placement| cx.debug_bounds(placement.name()).unwrap());
            for (i, panel) in panels.iter().enumerate() {
                assert!(
                    panel.left() >= px(0.)
                        && panel.right() <= px(width)
                        && panel.top() >= px(0.)
                        && panel.bottom() <= px(height),
                    "{panel:?}"
                );
                for other in &panels[..i] {
                    assert!(!panel.intersects(other), "{panel:?} overlaps {other:?}");
                }
            }
        }
    }
}
