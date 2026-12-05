//! Gallery section: Pagination.
//!
//! Mirrors the Gravity UI Storybook "Pagination" stories: default, compact, total unknown, page
//! sets, view and size.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Pagination, PaginationSize, PaginationView};

struct PaginationDemo {
    default_page: usize,
    compact_page: usize,
    view_page: usize,
    size_page: usize,
}

impl PaginationDemo {
    fn new() -> Self {
        Self {
            default_page: 1,
            compact_page: 1,
            view_page: 5,
            size_page: 3,
        }
    }
}

impl Render for PaginationDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap(px(24.0))
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(label("Default"))
                    .child(
                        Pagination::new("gallery-pagination-default", self.default_page)
                            .page_size(100)
                            .total(950)
                            .compact(false)
                            .on_change(cx.listener(|this, page: &usize, _, cx| {
                                this.default_page = *page;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(label("Compact"))
                    .child(
                        Pagination::new("gallery-pagination-compact", self.compact_page)
                            .page_size(1)
                            .total(5)
                            .on_change(cx.listener(|this, page: &usize, _, cx| {
                                this.compact_page = *page;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(label("Total unknown"))
                    .child(Pagination::new("gallery-pagination-unknown", 1).page_size(100)),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(label("Pages set"))
                    .child(page_set("gallery-pagination-set-1", 1))
                    .child(page_set("gallery-pagination-set-2", 2))
                    .child(page_set("gallery-pagination-set-3", 3))
                    .child(page_set("gallery-pagination-set-4", 5))
                    .child(page_set("gallery-pagination-set-5", 6))
                    .child(page_set("gallery-pagination-set-6", 10)),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(label("View"))
                    .child(
                        Pagination::new("gallery-pagination-view-outlined", self.view_page)
                            .page_size(100)
                            .total(950)
                            .view(PaginationView::Outlined)
                            .on_change(cx.listener(|this, page: &usize, _, cx| {
                                this.view_page = *page;
                                cx.notify();
                            })),
                    )
                    .child(
                        Pagination::new("gallery-pagination-view-clear", self.view_page)
                            .page_size(100)
                            .total(950)
                            .view(PaginationView::Clear)
                            .on_change(cx.listener(|this, page: &usize, _, cx| {
                                this.view_page = *page;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(label("Size"))
                    .child(
                        Pagination::new("gallery-pagination-size-s", self.size_page)
                            .size(PaginationSize::S)
                            .page_size(100)
                            .total(950)
                            .on_change(cx.listener(|this, page: &usize, _, cx| {
                                this.size_page = *page;
                                cx.notify();
                            })),
                    )
                    .child(
                        Pagination::new("gallery-pagination-size-m", self.size_page)
                            .size(PaginationSize::M)
                            .page_size(100)
                            .total(950)
                            .on_change(cx.listener(|this, page: &usize, _, cx| {
                                this.size_page = *page;
                                cx.notify();
                            })),
                    )
                    .child(
                        Pagination::new("gallery-pagination-size-l", self.size_page)
                            .size(PaginationSize::L)
                            .page_size(100)
                            .total(950)
                            .on_change(cx.listener(|this, page: &usize, _, cx| {
                                this.size_page = *page;
                                cx.notify();
                            })),
                    )
                    .child(
                        Pagination::new("gallery-pagination-size-xl", self.size_page)
                            .size(PaginationSize::Xl)
                            .page_size(100)
                            .total(950)
                            .on_change(cx.listener(|this, page: &usize, _, cx| {
                                this.size_page = *page;
                                cx.notify();
                            })),
                    ),
            )
    }
}

fn label(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader1)
        .color(TextColor::Secondary)
}

fn page_set(id: &'static str, total: usize) -> impl IntoElement {
    div().child(Pagination::new(id, 1).page_size(1).total(total))
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-pagination", cx, |_window, _cx| PaginationDemo::new())
}
