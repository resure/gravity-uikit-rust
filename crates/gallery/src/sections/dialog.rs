//! Gravity Dialog layouts and footer states.

use std::time::Duration;

use gpui::{App, Context, IntoElement, Render, Task, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::spacing;
use gravity_uikit::{
    Button, ButtonSize, ButtonView, ButtonWidth, Dialog, DialogInitialFocus, DialogMaxWidth, Icon,
    IconName, OverlayTransition, Select, SelectOption, TextInput, TextInputState,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Example {
    Normal,
    Large,
    WithoutHeader,
    WithoutFooter,
    EmptyBody,
    ScrollBody,
    WideBody,
    Mobile,
    RightToLeft,
    ApplyError,
    CustomFooter,
    FocusCancel,
    FocusApply,
}

impl Example {
    fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Large => "Large content",
            Self::WithoutHeader => "Without Header",
            Self::WithoutFooter => "Without Footer",
            Self::EmptyBody => "With Empty Body",
            Self::ScrollBody => "Scrollable body",
            Self::WideBody => "Wide body",
            Self::Mobile => "Mobile",
            Self::RightToLeft => "Right to left",
            Self::ApplyError => "Apply error",
            Self::CustomFooter => "Custom footer",
            Self::FocusCancel => "Focus Cancel",
            Self::FocusApply => "Focus Apply",
        }
    }
}

struct DialogDemo {
    example: Example,
    open: bool,
    pending: Option<Task<()>>,
    error: bool,
}

impl DialogDemo {
    fn new() -> Self {
        Self {
            example: Example::Normal,
            open: true,
            pending: None,
            error: false,
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        self.pending = None;
        self.error = false;
        cx.notify();
    }

    fn apply(&mut self, cx: &mut Context<Self>) {
        if self.example != Example::ApplyError {
            self.close(cx);
            return;
        }

        self.error = false;
        self.pending = Some(cx.spawn(async |demo, cx| {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            demo.update(cx, |demo, cx| {
                demo.error = true;
                demo.pending = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

fn preview_width(window: &Window, cx: &App) -> gpui::Pixels {
    (window.viewport_size().width - cx.theme().modal.margin * 2.).max(px(1.))
}

fn sample_width(window: &Window, cx: &App) -> gpui::Pixels {
    (preview_width(window, cx) - px(64.)).clamp(px(0.), px(302.))
}

impl Render for DialogDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let example = self.example;
        let close = cx.entity();
        let cancel = cx.entity();
        let apply = cx.entity();
        let mut dialog = Dialog::new("gallery-dialog")
            .open(self.open)
            .close_button(example != Example::WithoutHeader)
            .when(example == Example::Mobile, |dialog| dialog.mobile(true))
            .body_scrollable(matches!(example, Example::ScrollBody | Example::WideBody))
            .body_borders(matches!(example, Example::ScrollBody | Example::WideBody))
            .loading(self.pending.is_some())
            .on_close(move |_, cx| close.update(cx, DialogDemo::close))
            .when(self.error, |dialog| dialog.apply_error("Error text"));

        if example != Example::WithoutHeader {
            dialog = dialog.caption(if example == Example::ScrollBody {
                "A long dialog caption that wraps across multiple lines when the body is taller than the available viewport"
            } else {
                "Header"
            });
        }

        dialog = match example {
            Example::EmptyBody => dialog.body(div()),
            Example::RightToLeft => dialog
                .width(px(366.).min(preview_width(window, cx)))
                .header_before(Icon::new(IconName::Gear).size(px(16.0)))
                .header_after(Icon::new(IconName::CircleInfo).size(px(16.0)))
                .body(div().min_h(px(82.0)).child(Text::new("Dialog content")))
                .footer(Text::new("Settings").color(TextColor::Secondary)),
            Example::WideBody => dialog.full_width(true).max_width(DialogMaxWidth::S).body(
                v_flex()
                    .w(px(720.0))
                    .gap(px(8.0))
                    .children((1..=30).map(|row| {
                        h_flex()
                            .justify_between()
                            .p(px(8.0))
                            .child(Text::new(format!("Row {row}")))
                            .child(Text::new("Last column").color(TextColor::Secondary))
                    })),
            ),
            Example::Large | Example::ScrollBody => dialog
                .full_width(true)
                .max_width(DialogMaxWidth::S)
                .body(v_flex().gap(px(12.0)).children((1..=30).map(|line| {
                    div()
                        .p(px(10.0))
                        .child(Text::new(format!("Dialog content line {line}")))
                }))),
            _ => dialog.body(
                div()
                    .debug_selector(|| "dialog-sample".into())
                    .min_w(sample_width(window, cx))
                    .min_h(px(82.0))
                    .p(px(10.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.0))
                    .border_1()
                    .border_dashed()
                    .border_color(cx.theme().color.line_generic)
                    .bg(cx.theme().color.base_generic)
                    .child(Text::new("Content")),
            ),
        };

        if example != Example::WithoutFooter {
            dialog = dialog
                .cancel_button("Cancel", move |_, cx| cancel.update(cx, DialogDemo::close))
                .apply_button("Apply", move |_, cx| apply.update(cx, DialogDemo::apply));
        }
        if example == Example::CustomFooter {
            let help = cx.entity();
            dialog = dialog.render_buttons(move |apply, cancel| {
                h_flex()
                    .flex_wrap()
                    .justify_end()
                    .gap(px(8.0))
                    .children(cancel)
                    .child(
                        Button::new("dialog-custom-action")
                            .label("Done later")
                            .view(ButtonView::Flat)
                            .size(ButtonSize::L)
                            .on_click(move |_, _, cx| help.update(cx, DialogDemo::close)),
                    )
                    .children(apply)
            });
        }

        let focus = match example {
            Example::FocusCancel => Some(DialogInitialFocus::Cancel),
            Example::FocusApply => Some(DialogInitialFocus::Apply),
            _ => None,
        };
        dialog = dialog.when_some(focus, Dialog::initial_focus);
        let dialog = if example == Example::RightToLeft {
            ThemeProvider::new(cx.theme().clone())
                .id("rtl-dialog")
                .direction(Direction::Rtl)
                .child(dialog)
                .into_any_element()
        } else {
            dialog.into_any_element()
        };

        v_flex()
            .gap(px(20.0))
            .child(
                h_flex().gap(px(8.0)).flex_wrap().children(
                    [
                        Example::Normal,
                        Example::Large,
                        Example::WithoutHeader,
                        Example::WithoutFooter,
                        Example::EmptyBody,
                        Example::ScrollBody,
                        Example::WideBody,
                        Example::Mobile,
                        Example::RightToLeft,
                        Example::ApplyError,
                        Example::CustomFooter,
                        Example::FocusCancel,
                        Example::FocusApply,
                    ]
                    .into_iter()
                    .map(|example| {
                        Button::new(example.label())
                            .label(example.label())
                            .on_click(cx.listener(move |demo, _, _, cx| {
                                demo.example = example;
                                demo.open = true;
                                cx.notify();
                            }))
                    }),
                ),
            )
            .child(dialog)
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-dialog", cx, |_window, _cx| DialogDemo::new())
}

pub(super) const EXAMPLES: &[super::ExampleInfo] = &[
    super::ExampleInfo {
        id: "default",
        title: "Default",
    },
    super::ExampleInfo {
        id: "showcase",
        title: "Showcase",
    },
];

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let showcase = id == "showcase";
    let key = if showcase {
        "dialog-showcase-story"
    } else {
        "dialog-default-story"
    };
    window.use_keyed_state(key, cx, |_, cx| DialogStories::new(showcase, cx))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DialogPreview {
    Normal,
    Large,
    NoHeader,
    NoFooter,
    EmptyBody,
    Regular,
    Custom,
    Instant,
}

impl DialogPreview {
    fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Large => "Large content",
            Self::NoHeader => "Without Header",
            Self::NoFooter => "Without Footer",
            Self::EmptyBody => "With Empty Body",
            Self::Regular => "show Dialog",
            Self::Custom => "dialog with custom buttons renderer",
            Self::Instant => "dialog without transition",
        }
    }
}

struct DialogStories {
    showcase: bool,
    active: Option<DialogPreview>,
    closing: Option<DialogPreview>,
    select_open: bool,
    selection: Vec<gpui::SharedString>,
    pending: Option<Task<()>>,
    error: bool,
    applied: bool,
    input: gpui::Entity<TextInputState>,
}

impl DialogStories {
    const DEFAULT: [DialogPreview; 5] = [
        DialogPreview::Normal,
        DialogPreview::Large,
        DialogPreview::NoHeader,
        DialogPreview::NoFooter,
        DialogPreview::EmptyBody,
    ];
    const SHOWCASE: [DialogPreview; 3] = [
        DialogPreview::Regular,
        DialogPreview::Custom,
        DialogPreview::Instant,
    ];

    fn new(showcase: bool, cx: &mut Context<Self>) -> Self {
        Self {
            showcase,
            active: None,
            closing: None,
            select_open: false,
            selection: Vec::new(),
            pending: None,
            error: false,
            applied: false,
            input: cx.new(|cx| TextInputState::new(cx, "")),
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.closing = self
            .active
            .take()
            .filter(|preview| *preview != DialogPreview::Custom);
        self.select_open = false;
        self.pending = None;
        self.error = false;
        cx.notify();
    }

    fn apply(&mut self, cx: &mut Context<Self>) {
        if !self.showcase {
            self.applied = true;
            cx.notify();
            return;
        }
        if self.pending.is_none() {
            self.pending = Some(cx.spawn(async |story, cx| {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let _ = story.update(cx, |story, cx| {
                    story.pending = None;
                    story.error = true;
                    cx.notify();
                });
            }));
        }
        cx.notify();
    }

    fn default_dialog(
        &self,
        preview: DialogPreview,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Dialog {
        let close = cx.entity();
        let mut dialog = Dialog::new(format!("dialog-default-{}", preview.label()))
            .open(self.active == Some(preview))
            .body_scrollable(false)
            .on_close(move |_, cx| close.update(cx, Self::close));
        dialog = if preview == DialogPreview::NoHeader {
            dialog.close_button(false)
        } else {
            dialog.caption("Header")
        };
        let theme = cx.theme();
        let content = v_flex()
            .min_w(sample_width(window, cx))
            .min_h(px(82.0))
            .p(px(10.0))
            .items_center()
            .justify_center()
            .rounded(px(5.0))
            .border_1()
            .border_dashed()
            .border_color(theme.color.line_generic)
            .bg(theme.color.base_generic);
        dialog = match preview {
            DialogPreview::EmptyBody => dialog.body(div()),
            DialogPreview::Large => dialog.width(preview_width(window, cx)).body(
                content.children(
                    include_str!("../../../../assets/gravity/dialog-story-paragraphs.txt")
                        .lines()
                        .map(|line| div().p(px(10.0)).child(Text::new(line))),
                ),
            ),
            _ => dialog.body(content.child(Text::new("Content"))),
        };
        if preview != DialogPreview::NoFooter {
            let cancel = cx.entity();
            let apply = cx.entity();
            dialog = dialog
                .cancel_button("Cancel", move |_, cx| cancel.update(cx, Self::close))
                .apply_button("Apply", move |_, cx| apply.update(cx, Self::apply));
        }
        dialog
    }

    fn showcase_dialog(
        &self,
        preview: DialogPreview,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Dialog {
        let close = cx.entity();
        let cancel = cx.entity();
        let apply = cx.entity();
        let open = self.active == Some(preview);
        let dialog = Dialog::new(format!("dialog-showcase-{}", preview.label()))
            .open(open)
            .body_scrollable(false)
            .on_close(move |_, cx| close.update(cx, Self::close))
            .cancel_button(
                if preview == DialogPreview::Instant {
                    "Close"
                } else {
                    "fend off attack"
                },
                move |_, cx| cancel.update(cx, Self::close),
            );
        if preview == DialogPreview::Instant {
            return dialog
                .disable_transition(true)
                .full_width(true)
                .max_width(DialogMaxWidth::S)
                .caption("Dialog without transition")
                .body(Text::new(
                    "This dialog opens and closes immediately. It contains a header, body, and footer, just like a regular dialog.",
                ));
        }
        let dialog = dialog
            .apply_button("attack", move |_, cx| apply.update(cx, Self::apply))
            .loading(open && self.pending.is_some())
            .when(open && self.error, |dialog| {
                dialog.apply_error("Ooops! You lose...")
            });
        let art = |cx: &App| {
            v_flex()
                .my(px(13.0))
                .font_mono(cx.theme())
                .text_size(px(13.0))
                .line_height(px(18.0))
                .children(
                    include_str!("../../../../assets/gravity/dialog-showcase-ascii.txt")
                        .lines()
                        .skip(1)
                        .map(|line| div().h(px(18.0)).whitespace_nowrap().child(line)),
                )
        };
        if preview == DialogPreview::Regular {
            return dialog
                .width(preview_width(window, cx))
                .caption("Episode VII THE FORCE AWAKENS")
                .header_before(Text::new("🔥"))
                .header_after(Text::new("🔥"))
                .initial_focus(DialogInitialFocus::Apply)
                .body(v_flex()
                    .pt(px(13.0))
                    .gap(px(13.0))
                    .children([
                        "Luke Skywalker has vanished. In his absence, the sinister FIRST ORDER has risen from the ashes of the Empire and will not rest until Skywalker, the last Jedi, has been destroyed.",
                        "With the support of the REPUBLIC, General Leia Organa leads a brave RESISTANCE. She is desperate to find her brother Luke and gain his help in restoring peace and justice to the galaxy.",
                        "Leia has sent her most daring pilot on a secret mission to Jakku, where an old ally has discovered a clue to Luke’s whereabouts….",
                    ].map(Text::new))
                    .child(art(cx)))
                .footer(div().font_weight(gpui::FontWeight::BOLD).child("StarWars"));
        }

        let options = || {
            [
                SelectOption::new("dark", "Dark side"),
                SelectOption::new("some", "Something in the middle"),
                SelectOption::new("light", "Light side"),
            ]
        };
        let close_custom = cx.entity();
        let select = cx.entity();
        let submit = cx.entity();
        let popup = cx.weak_entity();
        dialog
            .width(px(384.).min(preview_width(window, cx)))
            .keep_mounted(true)
            .on_transition(move |event, _, cx| {
                if event == OverlayTransition::Opened {
                    select.update(cx, |story, cx| {
                        if story.active == Some(DialogPreview::Custom) {
                            story.select_open = true;
                            cx.notify();
                        }
                    });
                }
            })
            .body(
                v_flex().pt(px(18.0)).child(art(cx)).child(
                    v_flex()
                        .gap(spacing::X3)
                        .child(
                            TextInput::new("dialog-showcase-input", self.input.clone())
                                .on_submit(move |_, _, cx| submit.update(cx, Self::apply)),
                        )
                        .child(
                            h_flex()
                                .gap(spacing::X2)
                                .child(
                                    Select::new("dialog-showcase-select")
                                        .filterable(true)
                                        .filter_placeholder("")
                                        .inline(true)
                                        .placement(gravity_uikit::PopupPlacement::BottomStart)
                                        .render_popup(|parts, _| {
                                            v_flex()
                                                .max_h(px(84.0))
                                                .overflow_hidden()
                                                .children(parts.filter)
                                                .child(parts.list)
                                                .into_any_element()
                                        })
                                        .open(self.select_open)
                                        .on_open_change(move |open, _, cx| {
                                            let _ = popup.update(cx, |story, cx| {
                                                story.select_open = open;
                                                cx.notify();
                                            });
                                        })
                                        .options(options())
                                        .value(self.selection.clone())
                                        .on_change(cx.listener(
                                            |story, values: &[gpui::SharedString], _, cx| {
                                                story.selection = values.to_vec();
                                                cx.notify();
                                            },
                                        )),
                                )
                                .child(
                                    Select::new("dialog-showcase-other-select")
                                        .filterable(true)
                                        .filter_placeholder("")
                                        .options(options())
                                        .default_value([] as [&str; 0]),
                                ),
                        ),
                ),
            )
            .render_buttons(move |apply, cancel| {
                h_flex()
                    .flex_wrap()
                    .justify_end()
                    .gap(spacing::X2)
                    .children(cancel)
                    .child(
                        Button::new("dialog-showcase-force")
                            .label("use the force")
                            .view(ButtonView::Flat)
                            .size(ButtonSize::L)
                            .on_click(move |_, _, cx| close_custom.update(cx, Self::close)),
                    )
                    .children(apply)
            })
    }
}

impl Render for DialogStories {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let previews: &[DialogPreview] = if self.showcase {
            &Self::SHOWCASE
        } else {
            &Self::DEFAULT
        };
        let triggers = v_flex()
            .gap(if self.showcase { px(10.0) } else { spacing::X5 })
            .items_center()
            .children(previews.iter().copied().map(|preview| {
                let button = Button::new(preview.label())
                    .label(preview.label())
                    .on_click(cx.listener(move |story, _, _, cx| {
                        story.closing = None;
                        story.active = Some(preview);
                        cx.notify();
                    }));
                if self.showcase {
                    button.view(ButtonView::Outlined).size(ButtonSize::L)
                } else {
                    button.width(ButtonWidth::Max)
                }
            }));
        let acknowledge = cx.entity();
        div()
            .child(triggers.when(!self.showcase, |layout| layout.w(px(130.0))))
            .children(previews.iter().copied().filter_map(|preview| {
                if preview == DialogPreview::Custom {
                    return Some(self.showcase_dialog(preview, window, cx));
                }
                if self.active != Some(preview) && self.closing != Some(preview) {
                    return None;
                }
                let dialog = if self.showcase {
                    self.showcase_dialog(preview, window, cx)
                } else {
                    self.default_dialog(preview, window, cx)
                };
                let story = cx.weak_entity();
                Some(dialog.on_transition(move |event, _, cx| {
                    if event == OverlayTransition::Closed {
                        let _ = story.update(cx, |story, cx| {
                            if story.closing == Some(preview) {
                                story.closing = None;
                                cx.notify();
                            }
                        });
                    }
                }))
            }))
            .child(
                Dialog::new("dialog-apply-result")
                    .open(self.applied)
                    .close_button(false)
                    .body(Text::new("onApply"))
                    .on_close({
                        let close = acknowledge.clone();
                        move |_, cx| {
                            close.update(cx, |story, cx| {
                                story.applied = false;
                                cx.notify();
                            })
                        }
                    })
                    .apply_button("OK", move |_, cx| {
                        acknowledge.update(cx, |story, cx| {
                            story.applied = false;
                            cx.notify();
                        })
                    }),
            )
    }
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn dialog_preview_preserves_margins_on_resize(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (demo, cx) = cx.add_window_view(|_, _| DialogDemo::new());
    for width in [800., 320., 800., 320.] {
        cx.simulate_resize(gpui::size(px(width), px(550.)));
        cx.run_until_parked();
        let body = cx.debug_bounds("dialog-sample").unwrap();
        assert_eq!(body.size.width, px((width - 104.).min(302.)));
        assert!((body.center().x - px(width / 2.)).abs() <= px(1.));
    }
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    let body = cx.debug_bounds("dialog-sample").unwrap();
    cx.simulate_click(
        gpui::point(body.right() - px(30.), body.bottom() + px(46.)),
        Default::default(),
    );
    cx.run_until_parked();
    cx.update(|_, cx| assert!(!demo.read(cx).open));
}

#[cfg(test)]
#[gpui::test]
#[ignore]
fn dialog_preview_redraw(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    for showcase in [false, true] {
        let (story, cx) = cx.add_window_view(|_, cx| DialogStories::new(showcase, cx));
        cx.run_until_parked();
        let mut samples = Vec::new();
        for _ in 0..100 {
            let start = std::time::Instant::now();
            cx.update(|_, cx| story.update(cx, |_, cx| cx.notify()));
            cx.run_until_parked();
            samples.push(start.elapsed());
        }
        samples.sort();
        eprintln!(
            "Dialog showcase={showcase} median {:?}, p95 {:?}",
            samples[50], samples[94]
        );
    }
}

#[cfg(test)]
#[gpui::test]
fn dialog_story_releases_previews_after_the_exit_transition(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    for showcase in [false, true] {
        let (page, cx) = cx.add_window_view(|_, cx| DialogStories::new(showcase, cx));
        let frame = |cx: &mut gpui::VisualTestContext, ms| {
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        };
        let previews: &[DialogPreview] = if showcase {
            &[DialogPreview::Regular, DialogPreview::Instant]
        } else {
            &DialogStories::DEFAULT
        };
        for &preview in previews {
            cx.update(|_, cx| {
                page.update(cx, |story, cx| {
                    story.active = Some(preview);
                    cx.notify();
                })
            });
            frame(cx, 0);
            frame(cx, 180);
            cx.simulate_keystrokes("escape");
            frame(cx, 0);
            cx.update(|_, cx| {
                let story = page.read(cx);
                assert!(story.active.is_none(), "{}", preview.label());
                assert_eq!(
                    story.closing.is_some(),
                    preview != DialogPreview::Instant,
                    "{}",
                    preview.label()
                );
            });
            frame(cx, 180);
            cx.update(|_, cx| assert!(page.read(cx).closing.is_none(), "{}", preview.label()));
        }
    }
}

#[cfg(test)]
#[gpui::test]
fn dialog_story_escape_dismisses_the_filter_before_the_dialog(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    let (page, cx) = cx.add_window_view(|_, cx| DialogStories::new(true, cx));
    let frame = |cx: &mut gpui::VisualTestContext, ms| {
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    };
    for _ in 0..2 {
        cx.update(|_, cx| {
            page.update(cx, |story, cx| {
                story.active = Some(DialogPreview::Custom);
                cx.notify();
            })
        });
        frame(cx, 0);
        cx.update(|_, cx| assert!(!page.read(cx).select_open));
        frame(cx, 180);
        frame(cx, 120);
        cx.update(|_, cx| assert!(page.read(cx).select_open));
        cx.simulate_keystrokes("escape");
        frame(cx, 120);
        cx.update(|_, cx| {
            let story = page.read(cx);
            assert!(story.active == Some(DialogPreview::Custom));
            assert!(!story.select_open);
        });
        cx.simulate_keystrokes("escape");
        frame(cx, 180);
        cx.update(|_, cx| assert!(page.read(cx).active.is_none()));
    }
}
