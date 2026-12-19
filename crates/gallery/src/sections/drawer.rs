//! Gravity UI 8.3.0 Drawer stories and the combined gallery demo.

use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Bounds, Context, Div, ElementId, Focusable, IntoElement, Pixels, Render, RenderOnce,
    Window, canvas, div, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{
    Button, ButtonView, ButtonWidth, Checkbox, Drawer, DrawerPlacement, SegmentedRadioGroup,
    SegmentedRadioGroupOption, TextInput, TextInputState,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "disable-transition",
        title: "Disable Transition",
    },
    ExampleInfo {
        id: "disable-portal",
        title: "Disable Portal",
    },
    ExampleInfo {
        id: "hide-veil",
        title: "Hide Veil",
    },
    ExampleInfo {
        id: "resizable",
        title: "Resizable",
    },
    ExampleInfo {
        id: "content-overflow",
        title: "Content Overflow",
    },
    ExampleInfo {
        id: "initial-auto-focus",
        title: "Initial Auto Focus",
    },
];

const PLACEMENTS: [(DrawerPlacement, &str); 4] = [
    (DrawerPlacement::Left, "Left"),
    (DrawerPlacement::Right, "Right"),
    (DrawerPlacement::Top, "Top"),
    (DrawerPlacement::Bottom, "Bottom"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Story {
    Default,
    DisableTransition,
    DisablePortal,
    HideVeil,
    Resizable,
    ContentOverflow,
    InitialAutoFocus,
}

impl Story {
    fn sample(self) -> &'static str {
        include_str!("drawer_samples.txt")
            .lines()
            .nth(self as usize)
            .unwrap()
    }
}

struct DrawerStory {
    story: Story,
    open: bool,
    checked: bool,
    placement: DrawerPlacement,
    size: Pixels,
    blocks: usize,
    container: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl DrawerStory {
    fn button(label: &'static str) -> Button {
        Button::new(label).label(label).view(ButtonView::Action)
    }

    fn placements(&self, cx: &mut Context<Self>) -> SegmentedRadioGroup {
        let story = cx.weak_entity();
        SegmentedRadioGroup::new("story-drawer-placement")
            .value(self.placement.name())
            .options(
                PLACEMENTS
                    .map(|(placement, label)| {
                        SegmentedRadioGroupOption::new(placement.name(), label)
                    })
                    .to_vec(),
            )
            .on_change(move |value, _, cx| {
                if let Some((placement, _)) = PLACEMENTS
                    .iter()
                    .find(|(placement, _)| placement.name() == value.as_ref())
                {
                    let _ = story.update(cx, |story, cx| {
                        story.placement = *placement;
                        cx.notify();
                    });
                }
            })
    }

    fn auto_focus(&self, drawer: Drawer, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let input = window.use_keyed_state("story-drawer-input", cx, |_, cx| {
            TextInputState::new(cx, "")
        });
        let focus = input.read(cx).focus_handle(cx);
        let reset = input.clone();
        v_flex()
            .p(spacing::X6)
            .child(h_flex().child(Self::button("Open Drawer").on_click(
                cx.listener(move |story, _, _, cx| {
                    reset.update(cx, TextInputState::clear);
                    story.open = true;
                    cx.notify();
                }),
            )))
            .child(drawer.initial_focus(focus).child(
                v_flex().flex_shrink_0()
                    .px(spacing::X4)
                    .py(spacing::X6)
                    .gap(spacing::X4)
                    .child(Text::new("Auto Focus Example").variant(TextVariant::Header1))
                    .child(
                        Text::new("The input below receives focus automatically when the drawer opens.")
                            .color(TextColor::Secondary),
                    )
                    .child(TextInput::new("story-drawer-focus", input).placeholder("Focused automatically on open"))
                    .child(
                        Self::button("Close")
                            .width(ButtonWidth::Max)
                            .on_click(cx.listener(|story, _, _, cx| {
                                story.open = false;
                                cx.notify();
                            })),
                    ),
            ))
    }

    fn drawer(&self, cx: &Context<Self>) -> Drawer {
        let close = cx.weak_entity();
        Drawer::new("example-drawer")
            .accessibility_label(match self.story {
                Story::DisableTransition => "Drawer transitions",
                Story::DisablePortal => "Drawer placement",
                Story::HideVeil => "Drawer backdrop",
                Story::Resizable => "Resizable drawer",
                Story::InitialAutoFocus => "Auto Focus Example",
                Story::Default | Story::ContentOverflow => "Drawer",
            })
            .open(self.open)
            .scrollable(true)
            .placement(self.placement)
            .when(
                matches!(
                    self.placement,
                    DrawerPlacement::Top | DrawerPlacement::Bottom
                ),
                |drawer| match self.story {
                    Story::HideVeil => drawer.auto_size(),
                    _ => drawer.size(px(300.)),
                },
            )
            .on_close(move |_, cx| {
                let _ = close.update(cx, |story, cx| {
                    story.open = false;
                    cx.notify();
                });
            })
    }

    fn default_drawer(&self) -> Div {
        div().child(
            Drawer::new("example-drawer")
                .accessibility_label("Drawer")
                .open(true)
                .scrollable(true)
                .child(
                    div()
                        .flex_shrink_0()
                        .px(spacing::X4)
                        .py(spacing::X2)
                        .child(Text::new(Story::Default.sample())),
                ),
        )
    }

    fn content_overflow(&self) -> Div {
        div().child(
            Drawer::new("example-drawer")
                .accessibility_label("Scrollable drawer")
                .open(true)
                .placement(DrawerPlacement::Right)
                .scrollable(true)
                .child(
                    div()
                        .flex_shrink_0()
                        .p(spacing::X4)
                        .child(Text::new(Story::ContentOverflow.sample())),
                ),
        )
    }

    fn header(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let story = self.story;
        let option = match story {
            Story::DisableTransition => "Disable animation",
            Story::DisablePortal => "Disable portal",
            Story::HideVeil => "Hide veil",
            Story::Resizable => "Resizable",
            _ => unreachable!(),
        };
        let rtl = direction(cx).is_rtl();
        let line = cx.theme().color.line_generic;
        h_flex()
            .when(rtl, |row| row.flex_row_reverse())
            .items_center()
            .flex_wrap()
            .gap(spacing::X2)
            .py(spacing::X5)
            .px(if window.viewport_size().width < px(360.) {
                spacing::X2
            } else {
                spacing::X5
            })
            .border_b_1()
            .border_color(line)
            .child(
                Self::button(if self.open { "Hide" } else { "Show" }).on_click(cx.listener(
                    |story, _, _, cx| {
                        story.open = !story.open;
                        cx.notify();
                    },
                )),
            )
            .when(story != Story::DisableTransition, |row| {
                row.child(self.placements(cx))
            })
            .child(
                Checkbox::new("story-drawer-option")
                    .label(option)
                    .checked(self.checked)
                    .on_change({
                        let state = cx.weak_entity();
                        move |checked, _, cx| {
                            let _ = state.update(cx, |story, cx| {
                                story.checked = checked;
                                cx.notify();
                            });
                        }
                    }),
            )
    }

    fn content(&self, cx: &mut Context<Self>) -> Div {
        let story = self.story;
        let sample = story.sample();
        let mut content = v_flex()
            .px(spacing::X4)
            .py(spacing::X2)
            .gap(if story == Story::HideVeil {
                spacing::X4
            } else {
                spacing::X2
            })
            .children((0..self.blocks).map(|_| Text::new(sample)));
        if story == Story::DisablePortal {
            content = content.child(
                Self::button("Add text block")
                    .width(ButtonWidth::Max)
                    .on_click(cx.listener(|story, _, _, cx| {
                        story.blocks += 1;
                        cx.notify();
                    })),
            );
        }
        if story == Story::HideVeil {
            content = content.child(
                Self::button("Hide drawer")
                    .width(ButtonWidth::Max)
                    .on_click(cx.listener(|story, _, _, cx| {
                        story.open = false;
                        cx.notify();
                    })),
            );
        }
        content
            .flex_shrink_0()
            .debug_selector(|| "drawer-story-content".into())
    }

    fn disable_transition(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let drawer = self
            .drawer(cx)
            .disable_transition(self.checked)
            .child(self.content(cx));
        v_flex().child(self.header(window, cx)).child(drawer)
    }

    fn hide_veil(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let drawer = self
            .drawer(cx)
            .hide_veil(self.checked)
            .child(self.content(cx));
        v_flex().child(self.header(window, cx)).child(drawer)
    }

    fn resizable(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let resize = cx.weak_entity();
        let drawer = self
            .drawer(cx)
            .resizable(self.checked)
            .when(self.checked, |drawer| drawer.size(self.size))
            .on_resize(move |size, _, cx| {
                let _ = resize.update(cx, |story, cx| {
                    story.size = size;
                    cx.notify();
                });
            })
            .child(self.content(cx));
        v_flex().child(self.header(window, cx)).child(drawer)
    }

    fn disable_portal(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let mut drawer = self.drawer(cx).child(self.content(cx));
        if self.checked
            && let Some(bounds) = self.container.get()
        {
            drawer = drawer.container(bounds);
        }
        let brand = cx.theme().color.line_brand;
        let root = v_flex().child(self.header(window, cx));
        let container = self.container.clone();
        root.child(
            div()
                .relative()
                .w(px(634.0))
                .max_w_full()
                .h(px(434.0))
                .p(spacing::X4)
                .border_1()
                .border_color(brand)
                .child(
                    div()
                        .my(px(13.0))
                        .child(Text::new("Container area for drawer with disablePortal")),
                )
                .child(
                    canvas(
                        move |bounds, window, cx| {
                            if container.replace(Some(bounds)) != Some(bounds) {
                                window.defer(cx, |window, _| window.refresh());
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
                .when(
                    !self.checked || self.container.get().is_some(),
                    |container| container.child(drawer),
                ),
        )
    }
}

impl Render for DrawerStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.story {
            Story::Default => self.default_drawer(),
            Story::ContentOverflow => self.content_overflow(),
            Story::InitialAutoFocus => self.auto_focus(self.drawer(cx), window, cx),
            Story::DisableTransition => self.disable_transition(window, cx),
            Story::DisablePortal => self.disable_portal(window, cx),
            Story::HideVeil => self.hide_veil(window, cx),
            Story::Resizable => self.resizable(window, cx),
        }
    }
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let story = match id {
        "default" => Story::Default,
        "disable-transition" => Story::DisableTransition,
        "disable-portal" => Story::DisablePortal,
        "hide-veil" => Story::HideVeil,
        "resizable" => Story::Resizable,
        "content-overflow" => Story::ContentOverflow,
        "initial-auto-focus" => Story::InitialAutoFocus,
        _ => unreachable!(),
    };
    window.use_keyed_state(
        ElementId::Name(format!("drawer-story-{id}").into()),
        cx,
        |_, _| DrawerStory {
            story,
            open: story != Story::InitialAutoFocus,
            checked: true,
            placement: if matches!(story, Story::Default | Story::InitialAutoFocus) {
                DrawerPlacement::Left
            } else {
                DrawerPlacement::Right
            },
            size: px(500.0),
            blocks: 1,
            container: Rc::default(),
        },
    )
}

#[derive(IntoElement)]
struct DrawerDraft;

impl RenderOnce for DrawerDraft {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let draft = window.use_keyed_state("drawer-draft-state", cx, |_, cx| {
            TextInputState::new(cx, "")
        });
        TextInput::new("drawer-draft", draft).label("Draft")
    }
}

struct DrawerDemo {
    open: bool,
    placement: DrawerPlacement,
    size: Pixels,
    resizable: bool,
    auto_size: bool,
    hide_veil: bool,
    keep_mounted: bool,
    long_content: bool,
    wide_content: bool,
}

impl Render for DrawerDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rtl = direction(cx).is_rtl();
        let toggle = |button: Button| {
            button.on_click(cx.listener(|this, _, _, cx| {
                this.open = !this.open;
                cx.notify();
            }))
        };
        let placement = cx.weak_entity();
        let close = cx.weak_entity();
        let resize = cx.weak_entity();
        let resizable = cx.weak_entity();
        let fit = cx.weak_entity();
        let veil = cx.weak_entity();
        let keep_mounted = cx.weak_entity();
        let overflow = cx.weak_entity();
        let wide = cx.weak_entity();
        let panel = v_flex()
            .debug_selector(|| "demo-drawer-panel".into())
            .gap(spacing::X3)
            .p(spacing::X5)
            .child(Text::new("Drawer").variant(TextVariant::Subheader3))
            .when(self.resizable, |panel| {
                panel.child(
                    Text::new("Drag the edge to resize the drawer.").color(TextColor::Secondary),
                )
            })
            .child(
                Checkbox::new("drawer-resizable")
                    .label("Resizable")
                    .checked(self.resizable)
                    .on_change(move |value, _, cx| {
                        let _ = resizable.update(cx, |this, cx| {
                            this.resizable = value;
                            if value {
                                this.auto_size = false;
                            }
                            cx.notify();
                        });
                    }),
            )
            .child(
                Checkbox::new("drawer-fit")
                    .label("Fit content")
                    .checked(self.auto_size)
                    .on_change(move |value, _, cx| {
                        let _ = fit.update(cx, |this, cx| {
                            this.auto_size = value;
                            if value {
                                this.resizable = false;
                            }
                            cx.notify();
                        });
                    }),
            )
            .child(
                Checkbox::new("drawer-veil")
                    .label("Hide veil")
                    .checked(self.hide_veil)
                    .on_change(move |value, _, cx| {
                        let _ = veil.update(cx, |this, cx| {
                            this.hide_veil = value;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Checkbox::new("drawer-keep-mounted")
                    .label("Keep draft when closed")
                    .checked(self.keep_mounted)
                    .on_change(move |value, _, cx| {
                        let _ = keep_mounted.update(cx, |this, cx| {
                            this.keep_mounted = value;
                            cx.notify();
                        });
                    }),
            )
            .child(DrawerDraft)
            .child(
                Checkbox::new("drawer-long-content")
                    .label("Content taller than the drawer")
                    .checked(self.long_content)
                    .on_change(move |value, _, cx| {
                        let _ = overflow.update(cx, |this, cx| {
                            this.long_content = value;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Checkbox::new("drawer-wide-content")
                    .label("Content wider than the drawer")
                    .checked(self.wide_content)
                    .on_change(move |value, _, cx| {
                        let _ = wide.update(cx, |this, cx| {
                            this.wide_content = value;
                            cx.notify();
                        });
                    }),
            )
            .when(self.long_content, |panel| {
                panel.children((1..=36).map(|index| {
                    h_flex()
                        .h(px(30.0))
                        .flex_shrink_0()
                        .items_center()
                        .child(Text::new(format!("Drawer item {index}")))
                }))
            })
            .child(h_flex().child(toggle(Button::new("drawer-close").label("Close"))));

        v_flex()
            .gap(spacing::X4)
            .child(
                h_flex()
                    .gap(spacing::X2)
                    .flex_wrap()
                    .child(toggle(
                        Button::new("drawer-show")
                            .label(if self.open { "Hide" } else { "Show" })
                            .view(ButtonView::Action),
                    ))
                    .child(
                        SegmentedRadioGroup::new("drawer-placement")
                            .value(self.placement.name())
                            .options(
                                PLACEMENTS
                                    .map(|(placement, label)| {
                                        SegmentedRadioGroupOption::new(placement.name(), label)
                                    })
                                    .to_vec(),
                            )
                            .on_change(move |value, _, cx| {
                                if let Some((chosen, _)) = PLACEMENTS
                                    .iter()
                                    .find(|(item, _)| item.name() == value.as_ref())
                                {
                                    let _ = placement.update(cx, |this, cx| {
                                        this.placement = *chosen;
                                        this.open = true;
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            )
            .child(
                Drawer::new("gallery-drawer")
                    .accessibility_label("Drawer")
                    .open(self.open)
                    .placement(self.placement)
                    .size(self.size)
                    .when(self.auto_size, Drawer::auto_size)
                    .resizable(self.resizable)
                    .hide_veil(self.hide_veil)
                    .keep_mounted(self.keep_mounted)
                    .trap_focus(!self.hide_veil)
                    .dismissible(!self.hide_veil)
                    .scrollable(true)
                    .on_close(move |_, cx| {
                        let _ = close.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        });
                    })
                    .on_resize(move |size, _, cx| {
                        let _ = resize.update(cx, |this, cx| {
                            this.size = size;
                            cx.notify();
                        });
                    })
                    .child(panel)
                    .when(self.wide_content, |drawer| {
                        drawer.child(
                            v_flex()
                                .w(px(720.0))
                                .flex_shrink_0()
                                .p(spacing::X4)
                                .bg(cx.theme().color.base_generic)
                                .children((1..=6).map(|index| {
                                    h_flex()
                                        .when(rtl, |row| row.flex_row_reverse())
                                        .h(px(30.0))
                                        .items_center()
                                        .justify_between()
                                        .child(Text::new(format!("Row {index}")))
                                        .child(Text::new("Last column"))
                                })),
                        )
                    }),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-drawer", cx, |_, _| DrawerDemo {
        open: true,
        placement: DrawerPlacement::Right,
        size: px(500.0),
        resizable: true,
        auto_size: false,
        hide_veil: false,
        keep_mounted: false,
        long_content: false,
        wide_content: false,
    })
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn drawer_fit_toggle_restores_the_resize_width(cx: &mut gpui::TestAppContext) {
    struct Demo;
    impl Render for Demo {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            section(window, cx)
        }
    }
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    let (_, cx) = cx.add_window_view(|_, _| Demo);
    cx.simulate_resize(gpui::size(px(880.), px(630.)));
    cx.run_until_parked();
    for ms in [0, 320] {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(ms));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
    let original = cx.debug_bounds("demo-drawer-panel").unwrap();
    assert_eq!(original.size.width, px(500.));
    cx.simulate_click(
        original.origin + gpui::point(px(28.), px(125.)),
        Default::default(),
    );
    cx.run_until_parked();
    let fitted = cx.debug_bounds("demo-drawer-panel").unwrap();
    assert!(
        fitted.size.width < original.size.width && fitted.size.width > px(160.),
        "{fitted:?}"
    );
    cx.simulate_click(
        fitted.origin + gpui::point(px(28.), px(64.)),
        Default::default(),
    );
    cx.run_until_parked();
    assert_eq!(
        cx.debug_bounds("demo-drawer-panel").unwrap().size.width,
        original.size.width
    );
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn drawer_short_and_growing_previews_keep_actions_reachable(cx: &mut gpui::TestAppContext) {
    struct Demo(&'static str);
    impl Render for Demo {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            example(self.0, window, cx)
        }
    }
    cx.update(gravity_uikit::init);
    let settle = |cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        for _ in 0..2 {
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(350));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
    };
    let (_, inline) = cx.add_window_view(|_, _| Demo("disable-portal"));
    inline.simulate_resize(gpui::size(px(320.), px(700.)));
    settle(inline);
    let first = inline.debug_bounds("drawer-story-content").unwrap();
    for count in 1..=3 {
        inline.simulate_keystrokes("end");
        inline.run_until_parked();
        let body = inline.debug_bounds("drawer-story-content").unwrap();
        assert!(body.bottom() <= first.top() + px(434.));
        inline.simulate_click(
            gpui::point(body.center().x, body.bottom() - px(22.)),
            Default::default(),
        );
        inline.run_until_parked();
        assert!(
            inline
                .debug_bounds("drawer-story-content")
                .unwrap()
                .size
                .height
                > body.size.height,
            "block {count}"
        );
    }
    let (_, cx) = cx.add_window_view(|_, _| Demo("hide-veil"));
    cx.simulate_resize(gpui::size(px(320.), px(220.)));
    settle(cx);
    let before = cx.debug_bounds("drawer-story-content").unwrap();
    assert!(before.bottom() > px(220.));
    cx.simulate_event(gpui::ScrollEvent {
        position: gpui::point(px(160.), px(100.)),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-1000.))),
        touch_phase: gpui::TouchPhase::Started,
        ..Default::default()
    });
    cx.run_until_parked();
    let end = cx.debug_bounds("drawer-story-content").unwrap();
    assert_eq!(end.bottom(), px(220.));
    cx.simulate_click(
        gpui::point(end.center().x, end.bottom() - px(22.)),
        Default::default(),
    );
    settle(cx);
    assert!(cx.debug_bounds("drawer-story-content").is_none());
}
