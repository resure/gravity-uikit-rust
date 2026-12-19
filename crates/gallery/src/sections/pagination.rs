//! Pagination stories from Gravity UI's gallery.

use gpui::{App, Context, ElementId, Entity, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Direction, Pagination, PaginationSize, PaginationView, ThemeProvider};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "total-unknown",
        title: "Total Unknown",
    },
    ExampleInfo {
        id: "compact",
        title: "Compact",
    },
    ExampleInfo {
        id: "hide-pages",
        title: "Hide Pages",
    },
    ExampleInfo {
        id: "pages-set",
        title: "Pages Set",
    },
    ExampleInfo {
        id: "view",
        title: "View",
    },
    ExampleInfo {
        id: "with-custom-component",
        title: "With Custom Component",
    },
    ExampleInfo {
        id: "with-anchor-component",
        title: "With Anchor Component",
    },
];

struct PaginationDemo {
    id: &'static str,
    page: usize,
    page_size: usize,
    reload_on_change: bool,
    build: Box<dyn Fn(&PaginationDemo) -> Pagination>,
}

impl Render for PaginationDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let demo = cx.weak_entity();
        let reload = self.reload_on_change;
        let pagination = (self.build)(self).on_update(move |page, page_size, window, cx| {
            if reload {
                window.blur(cx);
            }
            let _ = demo.update(cx, |this, cx| {
                this.page = page;
                this.page_size = page_size;
                cx.notify();
            });
        });

        let id = self.id;
        crate::viewport::horizontal_preview(
            id,
            div()
                .flex_shrink_0()
                .debug_selector(move || id.into())
                .id(if reload {
                    ElementId::NamedInteger("pagination-anchor-route".into(), self.page as u64)
                } else {
                    "pagination-controls".into()
                })
                .child(pagination),
        )
    }
}

struct Stories<'a> {
    window: &'a mut Window,
    cx: &'a mut App,
}

impl Stories<'_> {
    fn demo(
        &mut self,
        id: &'static str,
        page_size: usize,
        build: impl Fn(&PaginationDemo) -> Pagination + 'static,
    ) -> Entity<PaginationDemo> {
        self.window
            .use_keyed_state(id, self.cx, |_, _| PaginationDemo {
                id,
                page: 1,
                page_size,
                reload_on_change: false,
                build: Box::new(build),
            })
    }

    fn default_pages(&mut self, id: &'static str) -> Entity<PaginationDemo> {
        self.demo(id, 100, |state| {
            Pagination::new(state.id, state.page)
                .page_size(state.page_size)
                .total(950)
                .page_size_options([20, 50, 100])
                .show_input(true)
                .compact(false)
        })
    }

    fn total_unknown(&mut self, id: &'static str) -> Entity<PaginationDemo> {
        self.demo(id, 100, |state| {
            Pagination::new(state.id, state.page)
                .page_size(state.page_size)
                .total_unknown()
                .page_size_options([20, 50, 100])
                .show_input(true)
                .compact(false)
        })
    }

    fn compact(&mut self, id: &'static str) -> Entity<PaginationDemo> {
        self.demo(id, 1, |state| {
            Pagination::new(state.id, state.page).total(5).compact(true)
        })
    }

    fn hide_pages(&mut self) -> [Entity<PaginationDemo>; 2] {
        [
            self.demo("story-pagination-hidden", 100, |state| {
                Pagination::new(state.id, state.page)
                    .page_size(state.page_size)
                    .total_unknown()
                    .show_pages(false)
                    .show_input(true)
                    .compact(false)
            }),
            self.demo("story-pagination-hidden-with-sizes", 100, |state| {
                Pagination::new(state.id, state.page)
                    .page_size(state.page_size)
                    .total(1000)
                    .show_pages(false)
                    .page_size_options([100, 200, 500])
            }),
        ]
    }

    fn pages_set(&mut self) -> [Entity<PaginationDemo>; 6] {
        [
            ("story-pagination-set-1", 1),
            ("story-pagination-set-2", 2),
            ("story-pagination-set-3", 3),
            ("story-pagination-set-5", 5),
            ("story-pagination-set-6", 6),
            ("story-pagination-set-10", 10),
        ]
        .map(|(id, total)| {
            self.demo(id, 1, move |state| {
                Pagination::new(state.id, state.page).total(total)
            })
        })
    }

    fn view(&mut self) -> [Entity<PaginationDemo>; 2] {
        [
            ("story-pagination-outlined", PaginationView::Outlined),
            ("story-pagination-clear", PaginationView::Clear),
        ]
        .map(|(id, view)| {
            self.demo(id, 100, move |state| {
                Pagination::new(state.id, state.page)
                    .page_size(state.page_size)
                    .total(950)
                    .show_input(true)
                    .page_size_options([10])
                    .view(view)
            })
        })
    }

    fn custom_component(&mut self) -> Entity<PaginationDemo> {
        self.demo("with-custom-component", 100, |state| {
            Pagination::new(state.id, state.page)
                .page_size(state.page_size)
                .total(1000)
                .show_input(true)
                .compact(false)
        })
    }

    fn anchor_component(&mut self) -> Entity<PaginationDemo> {
        self.window
            .use_keyed_state("with-anchor-component", self.cx, |_, _| PaginationDemo {
                id: "with-anchor-component",
                page: 1,
                page_size: 100,
                reload_on_change: true,
                build: Box::new(|state| {
                    Pagination::new(state.id, state.page)
                        .page_size(state.page_size)
                        .total(1000)
                        .show_input(true)
                        .compact(false)
                }),
            })
    }
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let mut stories = Stories { window, cx };
    let frame = v_flex().gap(px(18.0));
    match id {
        "default" => frame.child(stories.default_pages("story-pagination-default")),
        "total-unknown" => frame.child(stories.total_unknown("story-pagination-unknown")),
        "compact" => frame.child(stories.compact("story-pagination-compact")),
        "hide-pages" => frame.children(stories.hide_pages()),
        "pages-set" => frame.children(stories.pages_set()),
        "view" => frame.children(stories.view()),
        "with-custom-component" => frame.child(stories.custom_component()),
        "with-anchor-component" => frame.child(stories.anchor_component()),
        _ => unreachable!(),
    }
}

fn group(
    label: &'static str,
    stories: impl IntoIterator<Item = Entity<PaginationDemo>>,
) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(label).variant(TextVariant::Subheader1))
        .children(stories)
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme().clone();
    let mut stories = Stories { window, cx };
    let controls = |state: &PaginationDemo| {
        Pagination::new(state.id, state.page)
            .page_size(state.page_size)
            .total(950)
            .show_input(true)
            .page_size_options([20, 50, 100])
    };
    v_flex()
        .gap(px(24.0))
        .child(group(
            "Default",
            [stories.default_pages("pagination-default")],
        ))
        .child(
            v_flex()
                .gap(px(8.0))
                .child(Text::new("Right to left").variant(TextVariant::Subheader1))
                .child(
                    ThemeProvider::new(theme.clone())
                        .id("gallery-pagination-rtl")
                        .direction(Direction::Rtl)
                        .child(
                            v_flex()
                                .gap(px(8.0))
                                .child(stories.demo("pagination-rtl-desktop", 100, move |state| {
                                    controls(state).compact(false).mobile(false)
                                }))
                                .child(stories.demo("pagination-rtl-mobile", 100, move |state| {
                                    controls(state).mobile(true)
                                })),
                        ),
                ),
        )
        .child(group(
            "Total unknown",
            [stories.total_unknown("pagination-unknown")],
        ))
        .child(group("Compact", [stories.compact("pagination-compact")]))
        .child(
            ThemeProvider::new(theme)
                .id("gallery-pagination-mobile")
                .mobile(true)
                .child(group(
                    "Mobile context and desktop override",
                    [
                        stories.demo("pagination-mobile", 100, controls),
                        stories.demo("pagination-mobile-desktop", 100, move |state| {
                            controls(state).compact(false).mobile(false)
                        }),
                    ],
                )),
        )
        .child(group("Hide pages", stories.hide_pages()))
        .child(group(
            "Views",
            [
                stories.demo("pagination-outlined", 100, controls),
                stories.demo("pagination-clear", 100, move |state| {
                    controls(state).view(PaginationView::Clear)
                }),
            ],
        ))
        .child(group("Page sets", stories.pages_set()))
        .child(group(
            "Sizes",
            [
                ("pagination-size-s", PaginationSize::S),
                ("pagination-size-m", PaginationSize::M),
                ("pagination-size-l", PaginationSize::L),
                ("pagination-size-xl", PaginationSize::Xl),
            ]
            .map(|(id, size)| stories.demo(id, 100, move |state| controls(state).size(size))),
        ))
}

#[gpui::test]
fn pagination_preview_reaches_both_ends_after_resize(cx: &mut gpui::TestAppContext) {
    struct Preview(Direction);
    impl Render for Preview {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            ThemeProvider::new(cx.theme().clone())
                .direction(self.0)
                .child(div().w_full().child(example("default", window, cx)))
        }
    }

    cx.update(gravity_uikit::init);
    for direction in [Direction::Ltr, Direction::Rtl] {
        let (_, cx) = cx.add_window_view(|_, _| Preview(direction));
        cx.simulate_resize(gpui::size(px(1000.), px(400.)));
        cx.run_until_parked();
        let id = "story-pagination-default";
        let wide = cx.debug_bounds(id).unwrap();
        let width = wide.size.width;
        assert!(width > px(320.));
        cx.simulate_resize(gpui::size(px(320.), px(400.)));
        cx.run_until_parked();
        let initial = cx.debug_bounds(id).unwrap();
        assert_eq!(initial.size.width, width);
        let rtl = direction.is_rtl();
        assert_eq!(
            if rtl { initial.right() } else { initial.left() },
            if rtl { px(320.) } else { px(0.) }
        );
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        for _ in 0..20 {
            cx.simulate_keystrokes(if rtl { "left" } else { "right" });
            cx.run_until_parked();
        }
        let end = cx.debug_bounds(id).unwrap();
        assert_eq!(
            if rtl { end.left() } else { end.right() },
            if rtl { px(0.) } else { px(320.) },
            "{direction:?} {end:?}"
        );
        cx.simulate_event(gpui::ScrollEvent {
            position: gpui::point(px(160.), end.center().y),
            delta: gpui::ScrollDelta::Pixels(gpui::point(if rtl { -width } else { width }, px(0.))),
            touch_phase: gpui::TouchPhase::Started,
            ..Default::default()
        });
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds(id).unwrap(), initial);
        cx.simulate_resize(gpui::size(px(1000.), px(400.)));
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds(id).unwrap(), wide);
    }
}
