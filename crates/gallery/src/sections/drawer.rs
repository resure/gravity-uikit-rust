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
                v_flex()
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
}

impl Render for DrawerStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let close = cx.weak_entity();
        let mut drawer = Drawer::new("example-drawer")
            .open(self.open)
            .placement(self.placement)
            .on_close(move |_, cx| {
                let _ = close.update(cx, |story, cx| {
                    story.open = false;
                    cx.notify();
                });
            });
        if self.story == Story::InitialAutoFocus {
            return self.auto_focus(drawer, window, cx);
        }
        let sample = self.story.sample();
        if matches!(self.story, Story::Default | Story::ContentOverflow) {
            let content = div()
                .flex_shrink_0()
                .px(spacing::X4)
                .py(if self.story == Story::Default {
                    spacing::X2
                } else {
                    spacing::X4
                })
                .child(Text::new(sample));
            return div().child(
                Drawer::new("example-drawer")
                    .open(true)
                    .placement(self.placement)
                    .scrollable(true)
                    .child(content),
            );
        }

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
        let brand = cx.theme().color.line_brand;
        let header = h_flex()
            .when(rtl, |row| row.flex_row_reverse())
            .items_center()
            .flex_wrap()
            .gap(spacing::X2)
            .p(spacing::X5)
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
            );

        let vertical = matches!(
            self.placement,
            DrawerPlacement::Top | DrawerPlacement::Bottom
        );
        match story {
            Story::DisableTransition => drawer = drawer.disable_transition(self.checked),
            Story::DisablePortal => {
                drawer = drawer.scrollable(true);
                if vertical {
                    drawer = drawer.size(px(300.0));
                }
                if self.checked
                    && let Some(bounds) = self.container.get()
                {
                    drawer = drawer.container(bounds);
                }
            }
            Story::HideVeil => drawer = drawer.hide_veil(self.checked),
            Story::Resizable if self.checked => {
                let resize = cx.weak_entity();
                drawer = drawer
                    .resizable(true)
                    .size(self.size)
                    .on_resize(move |size, _, cx| {
                        let _ = resize.update(cx, |story, cx| {
                            story.size = size;
                            cx.notify();
                        });
                    });
            }
            _ => {}
        }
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
        let drawer = drawer.child(content.flex_shrink_0());
        let root = v_flex().child(header);
        if story != Story::DisablePortal {
            return root.child(drawer);
        }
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
        let veil = cx.weak_entity();
        let keep_mounted = cx.weak_entity();
        let overflow = cx.weak_entity();
        let wide = cx.weak_entity();
        let panel = v_flex()
            .gap(spacing::X3)
            .p(spacing::X5)
            .child(Text::new("Drawer").variant(TextVariant::Subheader3))
            .child(Text::new("Drag the edge to resize the drawer.").color(TextColor::Secondary))
            .child(
                Checkbox::new("drawer-resizable")
                    .label("Resizable")
                    .checked(self.resizable)
                    .on_change(move |value, _, cx| {
                        let _ = resizable.update(cx, |this, cx| {
                            this.resizable = value;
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
                    .open(self.open)
                    .placement(self.placement)
                    .size(self.size)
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
        hide_veil: false,
        keep_mounted: false,
        long_content: false,
        wide_content: false,
    })
}
