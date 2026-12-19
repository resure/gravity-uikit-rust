//! Gravity UI 8.3.0 Sheet stories and the Sheet overview.

use std::sync::{Arc, OnceLock};

use gpui::{
    App, Context, Entity, FocusHandle, Image, ImageFormat, IntoElement, Pixels, Render, Window,
    div, img, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::spacing;
use gravity_uikit::{
    Button, ButtonSize, ButtonView, ButtonWidth, Checkbox, Menu, MenuItem,
    SHEET_MAX_HEIGHT_COEFFICIENT, SHEET_TOP_BAR_HEIGHT, Sheet, TextInput, TextInputState,
    TextWordBreak,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "multiple-sheets",
        title: "Multiple Sheets",
    },
    ExampleInfo {
        id: "with-menu-showcase",
        title: "With Menu Showcase",
    },
];

const STACK_TEXT: &str = "Lorem ipsum, dolor sit amet consectetur adipisicing elit. Aliquam consequatur quasi quo temporibus. Optio tenetur, aliquam ratione natus asperiores necessitatibus? Cumque nulla nesciunt esse minus cum nam rerum illum dicta.";

fn sheet_logo() -> Arc<Image> {
    // The Multiple Sheets story uses the Gravity UI avatar at https://avatars.githubusercontent.com/u/107542106.
    static LOGO: OnceLock<Arc<Image>> = OnceLock::new();
    LOGO.get_or_init(|| {
        Arc::new(Image::from_bytes(
            ImageFormat::Png,
            include_bytes!("../sheet-logo.png").to_vec(),
        ))
    })
    .clone()
}

#[derive(IntoElement)]
struct SheetMenu {
    id: &'static str,
    height: Pixels,
}

fn menu_rows(id: &'static str, height: Pixels) -> SheetMenu {
    SheetMenu { id, height }
}

impl gpui::RenderOnce for SheetMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, height } = self;
        Menu::new(id)
            .max_height(height.max(Pixels::ZERO))
            .items((1..=3).map(|index| {
                MenuItem::new(format!("first-{index}"), format!("menu item 1.{index}"))
            }))
            .divider()
            .items((0..50).map(|index| {
                MenuItem::new(format!("second-{index}"), format!("menu item 2.{index}"))
            }))
    }
}

#[derive(Clone, Copy, Default)]
enum ExtraContent {
    #[default]
    Hidden,
    Short,
    Overflow,
}

struct SheetStory {
    variant: &'static str,
    open: bool,
    more_open: bool,
    show_outer: bool,
    show_title: bool,
    extra: ExtraContent,
    input: Entity<TextInputState>,
    opener: FocusHandle,
    more_opener: FocusHandle,
}

fn example_text(length: usize) -> Text {
    let letters = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let chars: String = std::iter::successors(Some(2401_u32), |seed| {
        Some(seed.wrapping_mul(1664525).wrapping_add(1013904223))
    })
    .take(length)
    .map(|seed| char::from(letters[((seed >> 16) as usize) % letters.len()]))
    .collect();
    Text::new(chars).word_break(TextWordBreak::BreakWord)
}

fn centered_checkbox(checkbox: Checkbox) -> impl IntoElement {
    h_flex()
        .w_full()
        .h(px(40.0))
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(checkbox)
}

impl SheetStory {
    fn default_sheet(&self, cx: &mut Context<Self>) -> Sheet {
        let sheet = self.sheet(cx);
        let extra_state = cx.weak_entity();
        let overflow_state = cx.weak_entity();
        let extra_text = match self.extra {
            ExtraContent::Hidden => None,
            ExtraContent::Short => Some(example_text(500)),
            ExtraContent::Overflow => Some(example_text(3000)),
        };
        let sheet = if self.show_title {
            sheet.title("Sheet title")
        } else {
            sheet.accessibility_label("Sheet content options")
        };
        sheet
            .child(
                div()
                    .pb(px(15.0))
                    .child(TextInput::new("sheet-story-input", self.input.clone())),
            )
            .child(
                centered_checkbox(
                    Checkbox::new("sheet-story-extra")
                        .label("Extra content")
                        .checked(matches!(self.extra, ExtraContent::Short))
                        .on_change(move |value, _, cx| {
                            let _ = extra_state.update(cx, |this, cx| {
                                this.extra = if value {
                                    ExtraContent::Short
                                } else {
                                    ExtraContent::Hidden
                                };
                                cx.notify();
                            });
                        }),
                )
                .into_any_element(),
            )
            .child(
                div().pt(px(15.0)).pb(px(15.0)).child(centered_checkbox(
                    Checkbox::new("sheet-story-overflow")
                        .label("Extra content more then viewport")
                        .checked(matches!(self.extra, ExtraContent::Overflow))
                        .on_change(move |value, _, cx| {
                            let _ = overflow_state.update(cx, |this, cx| {
                                this.extra = if value {
                                    ExtraContent::Overflow
                                } else {
                                    ExtraContent::Hidden
                                };
                                cx.notify();
                            });
                        }),
                )),
            )
            .children(
                extra_text.map(|text| div().px(px(10.0)).pt(px(5.0)).pb(px(15.0)).child(text)),
            )
            .child(
                div().pb(px(25.0)).child(
                    Button::new("sheet-story-action")
                        .label("Action")
                        .view(ButtonView::Action)
                        .size(ButtonSize::S)
                        .width(ButtonWidth::Max)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open = false;
                            cx.notify();
                        })),
                ),
            )
    }

    fn default_controls(&self, height: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let outer_state = cx.weak_entity();
        let title_state = cx.weak_entity();
        let controls = v_flex()
            .w_full()
            .gap(px(15.0))
            .child(centered_checkbox(
                Checkbox::new("sheet-story-outer-content")
                    .label("Show extra content")
                    .checked(self.show_outer)
                    .on_change(move |checked, _, cx| {
                        let _ = outer_state.update(cx, |this, cx| {
                            this.show_outer = checked;
                            cx.notify();
                        });
                    }),
            ))
            .child(centered_checkbox(
                Checkbox::new("sheet-story-title")
                    .label("Show title in sheet")
                    .checked(self.show_title)
                    .on_change(move |checked, _, cx| {
                        let _ = title_state.update(cx, |this, cx| {
                            this.show_title = checked;
                            cx.notify();
                        });
                    }),
            ));
        if self.show_outer {
            ScrollContainer::new("sheet-story-outer-scroll")
                .max_height((height - px(148.0)).max(px(100.0)))
                .child(
                    controls.flex_shrink_0().child(
                        div()
                            .pt(px(5.0))
                            .pb(px(20.0))
                            .px(px(10.0))
                            .child(example_text(8000)),
                    ),
                )
                .into_any_element()
        } else {
            controls.into_any_element()
        }
    }

    fn sheet(&self, cx: &Context<Self>) -> Sheet {
        let close_main = cx.weak_entity();
        Sheet::new("sheet-story")
            .open(self.open)
            .return_focus(self.opener.clone())
            .on_close(move |_, cx| {
                let _ = close_main.update(cx, |this, cx| {
                    this.open = false;
                    this.more_open = false;
                    cx.notify();
                });
            })
    }

    fn multiple_sheets(&self, width: Pixels, cx: &mut Context<Self>) -> gpui::Div {
        let close_more = cx.weak_entity();
        v_flex()
            .w_full()
            .child(
                self.sheet(cx)
                    .accessibility_label("Gravity UI illustration")
                    .child(
                        img(sheet_logo())
                            .size((width - px(20.0)).max(px(0.0)))
                            .flex_shrink_0(),
                    )
                    .child(
                        div().py(px(20.0)).child(
                            Button::new("sheet-story-more-opener")
                                .label("Show one more modal")
                                .size(ButtonSize::Xl)
                                .width(ButtonWidth::Max)
                                .with_focus_handle(self.more_opener.clone())
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.more_open = true;
                                    cx.notify();
                                })),
                        ),
                    ),
            )
            .child(
                Sheet::new("sheet-story-more")
                    .accessibility_label("Additional details")
                    .open(self.more_open)
                    .return_focus(self.more_opener.clone())
                    .on_close(move |_, cx| {
                        let _ = close_more.update(cx, |this, cx| {
                            this.more_open = false;
                            cx.notify();
                        });
                    })
                    .child(Text::new(STACK_TEXT).word_break(TextWordBreak::Normal))
                    .child(
                        div().py(px(20.0)).child(
                            Button::new("sheet-story-more-close")
                                .label("Close")
                                .size(ButtonSize::Xl)
                                .width(ButtonWidth::Max)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.more_open = false;
                                    cx.notify();
                                })),
                        ),
                    ),
            )
    }

    fn with_menu(&self, height: Pixels, cx: &Context<Self>) -> Sheet {
        let margin = px(10.0);
        let body = height * SHEET_MAX_HEIGHT_COEFFICIENT - SHEET_TOP_BAR_HEIGHT;
        self.sheet(cx)
            .accessibility_label("Menu")
            .content_padding(margin - spacing::X1)
            .child(
                div()
                    .pt(margin + px(1.0))
                    .child(menu_rows("sheet-story-menu", body - margin - px(1.0))),
            )
    }
}

impl Render for SheetStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let root = v_flex().w_full().child(
            h_flex()
                .justify_center()
                .when(self.variant == "multiple-sheets", |row| row.pt(px(20.0)))
                .when(self.variant == "default", |row| row.pb(px(20.0)))
                .child(
                    Button::new("sheet-story-opener")
                        .label("Show modal")
                        .with_focus_handle(self.opener.clone())
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.variant == "default" {
                                this.input = cx.new(TextInputState::empty);
                            }
                            this.open = true;
                            cx.notify();
                        })),
                ),
        );

        match self.variant {
            "default" => root
                .child(self.default_controls(viewport.height, cx))
                .child(self.default_sheet(cx)),
            "multiple-sheets" => root.child(self.multiple_sheets(viewport.width, cx)),
            "with-menu-showcase" => root.child(self.with_menu(viewport.height, cx)),
            _ => unreachable!(),
        }
    }
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state(id, cx, |_, cx| SheetStory {
        variant: id,
        open: false,
        more_open: false,
        show_outer: false,
        show_title: false,
        extra: ExtraContent::Hidden,
        input: cx.new(TextInputState::empty),
        opener: cx.focus_handle(),
        more_opener: cx.focus_handle(),
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SheetExample {
    Default,
    Scrollable,
    FullHeight,
    Stacked,
    Menu,
}

struct SheetDemo {
    example: SheetExample,
    open: bool,
    more_open: bool,
    extra: bool,
    long: bool,
    input: Entity<TextInputState>,
}

impl Render for SheetDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let body_height = viewport.height * SHEET_MAX_HEIGHT_COEFFICIENT - SHEET_TOP_BAR_HEIGHT;
        let illustration_height = (body_height - ButtonSize::Xl.height() - px(40.0))
            .min(viewport.width - px(20.0))
            .max(px(0.0));
        let illustration_background = cx.theme().color.base_contrast_dark;
        let show_extra = cx.weak_entity();
        let show_long = cx.weak_entity();
        let close_demo = cx.weak_entity();
        let close = move |_: &mut Window, cx: &mut App| {
            let _ = close_demo.update(cx, |this, cx| {
                this.open = false;
                this.more_open = false;
                cx.notify();
            });
        };
        let close_more = cx.weak_entity();
        let count = if self.long {
            40
        } else if self.extra {
            5
        } else {
            0
        };

        v_flex()
            .gap(px(16.0))
            .child(
                h_flex().flex_wrap().gap(px(8.0)).children(
                    [
                        ("sheet-trigger", "Open sheet", SheetExample::Default),
                        (
                            "sheet-long-trigger",
                            "Open scrollable sheet",
                            SheetExample::Scrollable,
                        ),
                        (
                            "sheet-full-trigger",
                            "Open full height",
                            SheetExample::FullHeight,
                        ),
                        (
                            "sheet-stack-trigger",
                            "Open stacked sheets",
                            SheetExample::Stacked,
                        ),
                        (
                            "sheet-menu-trigger",
                            "Open sheet with menu",
                            SheetExample::Menu,
                        ),
                    ]
                    .into_iter()
                    .map(|(id, label, example)| {
                        Button::new(id)
                            .label(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.example = example;
                                this.open = true;
                                this.extra = false;
                                this.long = example == SheetExample::Scrollable;
                                this.more_open = false;
                                cx.notify();
                            }))
                    }),
                ),
            )
            .child(
                Sheet::new("gallery-sheet")
                    .allow_hide_on_content_scroll(self.example == SheetExample::Scrollable)
                    .open(
                        self.open
                            && matches!(
                                self.example,
                                SheetExample::Default
                                    | SheetExample::Scrollable
                                    | SheetExample::FullHeight
                            ),
                    )
                    .always_full_height(self.example == SheetExample::FullHeight)
                    .title("Sheet title")
                    .on_close(close.clone())
                    .child(
                        v_flex()
                            .gap(px(12.0))
                            .child(TextInput::new("sheet-input", self.input.clone()))
                            .child(
                                Checkbox::new("sheet-extra")
                                    .label("Extra content")
                                    .checked(self.extra)
                                    .on_change(move |value, _, cx| {
                                        let _ = show_extra.update(cx, |this, cx| {
                                            this.extra = value;
                                            this.long = false;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Checkbox::new("sheet-extra-more")
                                    .label("Content taller than the viewport")
                                    .checked(self.long)
                                    .on_change(move |value, _, cx| {
                                        let _ = show_long.update(cx, |this, cx| {
                                            this.long = value;
                                            this.extra = false;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .children((1..=count).map(|index| {
                                h_flex()
                                    .h(px(32.0))
                                    .flex_shrink_0()
                                    .items_center()
                                    .child(Text::new(format!("Content item {index}")))
                            }))
                            .child(
                                Button::new("sheet-inner")
                                    .label("Action")
                                    .view(ButtonView::Action)
                                    .size(ButtonSize::S)
                                    .width(ButtonWidth::Max)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open = false;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(
                Sheet::new("gallery-sheet-stack")
                    .accessibility_label("Gravity UI illustration")
                    .open(self.open && self.example == SheetExample::Stacked)
                    .on_close(close.clone())
                    .child(
                        h_flex()
                            .h(illustration_height)
                            .w_full()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .bg(illustration_background)
                            .when(self.example == SheetExample::Stacked, |illustration| {
                                illustration.child(img(sheet_logo()).size(illustration_height))
                            }),
                    )
                    .child(
                        div().py(px(20.0)).child(
                            Button::new("sheet-more-trigger")
                                .label("Show one more modal")
                                .size(ButtonSize::Xl)
                                .width(ButtonWidth::Max)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.more_open = true;
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(
                        Sheet::new("gallery-sheet-more")
                            .accessibility_label("Additional details")
                            .open(self.more_open)
                            .on_close(move |_, cx| {
                                let _ = close_more.update(cx, |this, cx| {
                                    this.more_open = false;
                                    cx.notify();
                                });
                            })
                            .child(Text::new(STACK_TEXT))
                            .child(
                                div().py(px(20.0)).child(
                                    Button::new("sheet-more-close")
                                        .label("Close")
                                        .size(ButtonSize::Xl)
                                        .width(ButtonWidth::Max)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.more_open = false;
                                            cx.notify();
                                        })),
                                ),
                            ),
                    ),
            )
            .child(
                Sheet::new("gallery-sheet-menu")
                    .accessibility_label("Menu")
                    .open(self.open && self.example == SheetExample::Menu)
                    .content_padding(px(10.0) - spacing::X1)
                    .on_close(close)
                    .child(
                        div()
                            .pt(px(10.0))
                            .child(menu_rows("sheet-inline-menu", body_height - px(10.0))),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-sheet", cx, |_, cx| SheetDemo {
        example: SheetExample::Default,
        open: true,
        more_open: false,
        extra: false,
        long: false,
        input: cx.new(TextInputState::empty),
    })
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn sheet_menu_opens_scrolls_and_unmounts(cx: &mut gpui::TestAppContext) {
    struct Page;
    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            example("with-menu-showcase", window, cx)
        }
    }
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    let (_, cx) = cx.add_window_view(|_, _| Page);
    cx.simulate_resize(gpui::size(px(400.), px(500.)));
    cx.run_until_parked();
    let settle = |cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(320));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    };
    assert!(cx.debug_bounds("menu-row-first-1").is_none());
    cx.simulate_click(gpui::point(px(200.), px(14.)), Default::default());
    settle(cx);
    let first = cx.debug_bounds("menu-row-first-1").unwrap();
    assert!(first.top() >= px(70.) && first.bottom() <= px(500.));
    cx.simulate_event(gpui::ScrollEvent {
        position: first.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-3000.))),
        touch_phase: gpui::TouchPhase::Started,
        ..Default::default()
    });
    cx.run_until_parked();
    let last = cx.debug_bounds("menu-row-second-49").unwrap();
    assert!(
        last.top() > first.top() && last.bottom() <= px(500.),
        "{last:?}"
    );
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(cx.debug_bounds("menu-row-second-49").is_none());
}
