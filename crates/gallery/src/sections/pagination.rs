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

#[derive(Default)]
struct Story {
    total: Option<usize>,
    page_size: usize,
    page_sizes: Option<&'static [usize]>,
    size: Option<PaginationSize>,
    view: PaginationView,
    expanded: bool,
    mobile: Option<bool>,
    hide_pages: bool,
    show_input: bool,
    reload_on_change: bool,
}

struct PaginationDemo {
    id: &'static str,
    story: Story,
    page: usize,
    page_size: usize,
}

impl Render for PaginationDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let demo = cx.weak_entity();
        let reload = self.story.reload_on_change;
        let pagination = Pagination::new(self.id, self.page)
            .page_size(self.page_size)
            .when_some(self.story.size, Pagination::size)
            .view(self.story.view)
            .compact(!self.story.expanded)
            .when_some(self.story.mobile, Pagination::mobile)
            .show_pages(!self.story.hide_pages)
            .show_input(self.story.show_input)
            .when_some(self.story.total, Pagination::total)
            .when(self.story.total.is_none(), Pagination::total_unknown)
            .when_some(self.story.page_sizes, |pagination, options| {
                pagination.page_size_options(options.iter().copied())
            })
            .on_update(move |page, page_size, window, cx| {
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

fn story(
    id: &'static str,
    story: Story,
    window: &mut Window,
    cx: &mut App,
) -> Entity<PaginationDemo> {
    window.use_keyed_state(id, cx, |_, _| PaginationDemo {
        id,
        page: 1,
        page_size: story.page_size.max(1),
        story,
    })
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let mut demo = |id, options| story(id, options, window, cx);
    let controls = || Story {
        page_size: 100,
        show_input: true,
        ..Story::default()
    };
    let expanded = || Story {
        expanded: true,
        ..controls()
    };
    let frame = v_flex().gap(px(18.0));
    match id {
        "default" => frame.child(demo(
            "story-pagination-default",
            Story {
                total: Some(950),
                page_sizes: Some(&[20, 50, 100]),
                ..expanded()
            },
        )),
        "total-unknown" => frame.child(demo(
            "story-pagination-unknown",
            Story {
                page_sizes: Some(&[20, 50, 100]),
                ..expanded()
            },
        )),
        "compact" => frame.child(demo(
            "story-pagination-compact",
            Story {
                total: Some(5),
                ..Story::default()
            },
        )),
        "hide-pages" => frame
            .child(demo(
                "story-pagination-hidden",
                Story {
                    hide_pages: true,
                    ..expanded()
                },
            ))
            .child(demo(
                "story-pagination-hidden-with-sizes",
                Story {
                    total: Some(1000),
                    page_size: 100,
                    page_sizes: Some(&[100, 200, 500]),
                    hide_pages: true,
                    ..Story::default()
                },
            )),
        "pages-set" => frame.children(
            [
                ("story-pagination-set-1", 1),
                ("story-pagination-set-2", 2),
                ("story-pagination-set-3", 3),
                ("story-pagination-set-5", 5),
                ("story-pagination-set-6", 6),
                ("story-pagination-set-10", 10),
            ]
            .map(|(key, total)| {
                demo(
                    key,
                    Story {
                        total: Some(total),
                        ..Story::default()
                    },
                )
            }),
        ),
        "view" => frame.children(
            [
                ("story-pagination-outlined", PaginationView::Outlined),
                ("story-pagination-clear", PaginationView::Clear),
            ]
            .map(|(key, view)| {
                demo(
                    key,
                    Story {
                        total: Some(950),
                        page_sizes: Some(&[10]),
                        view,
                        ..controls()
                    },
                )
            }),
        ),
        "with-custom-component" | "with-anchor-component" => frame.child(demo(
            id,
            Story {
                total: Some(1000),
                reload_on_change: id == "with-anchor-component",
                ..expanded()
            },
        )),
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
    let mut demo = |id, story_options| story(id, story_options, window, cx);
    let controls = || Story {
        total: Some(950),
        page_size: 100,
        page_sizes: Some(&[20, 50, 100]),
        show_input: true,
        ..Story::default()
    };

    v_flex()
        .gap(px(24.0))
        .child(group(
            "Default",
            [demo(
                "pagination-default",
                Story {
                    expanded: true,
                    ..controls()
                },
            )],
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
                                .child(demo(
                                    "pagination-rtl-desktop",
                                    Story {
                                        expanded: true,
                                        mobile: Some(false),
                                        ..controls()
                                    },
                                ))
                                .child(demo(
                                    "pagination-rtl-mobile",
                                    Story {
                                        mobile: Some(true),
                                        ..controls()
                                    },
                                )),
                        ),
                ),
        )
        .child(group(
            "Total unknown",
            [demo(
                "pagination-unknown",
                Story {
                    total: None,
                    expanded: true,
                    ..controls()
                },
            )],
        ))
        .child(group(
            "Compact",
            [demo(
                "pagination-compact",
                Story {
                    total: Some(5),
                    ..Story::default()
                },
            )],
        ))
        .child(
            ThemeProvider::new(theme)
                .id("gallery-pagination-mobile")
                .mobile(true)
                .child(group(
                    "Mobile context and desktop override",
                    [
                        demo("pagination-mobile", controls()),
                        demo(
                            "pagination-mobile-desktop",
                            Story {
                                expanded: true,
                                mobile: Some(false),
                                ..controls()
                            },
                        ),
                    ],
                )),
        )
        .child(group(
            "Hide pages",
            [
                demo(
                    "pagination-hide-pages",
                    Story {
                        page_size: 100,
                        hide_pages: true,
                        show_input: true,
                        expanded: true,
                        ..Story::default()
                    },
                ),
                demo(
                    "pagination-hide-page-size",
                    Story {
                        total: Some(1000),
                        page_size: 100,
                        page_sizes: Some(&[100, 200, 500]),
                        hide_pages: true,
                        ..Story::default()
                    },
                ),
            ],
        ))
        .child(group(
            "Views",
            [
                demo("pagination-outlined", controls()),
                demo(
                    "pagination-clear",
                    Story {
                        view: PaginationView::Clear,
                        ..controls()
                    },
                ),
            ],
        ))
        .child(group(
            "Page sets",
            [
                ("pagination-set-one", 1),
                ("pagination-set-two", 2),
                ("pagination-set-three", 3),
                ("pagination-set-five", 5),
                ("pagination-set-six", 6),
                ("pagination-set-ten", 10),
            ]
            .map(|(id, total)| {
                demo(
                    id,
                    Story {
                        total: Some(total),
                        ..Story::default()
                    },
                )
            }),
        ))
        .child(group(
            "Sizes",
            [
                ("pagination-size-s", PaginationSize::S),
                ("pagination-size-m", PaginationSize::M),
                ("pagination-size-l", PaginationSize::L),
                ("pagination-size-xl", PaginationSize::Xl),
            ]
            .map(|(id, size)| {
                demo(
                    id,
                    Story {
                        size: Some(size),
                        ..controls()
                    },
                )
            }),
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
