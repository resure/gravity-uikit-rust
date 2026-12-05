//! Gallery section: Layout primitives (Flex/Container/Box).

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::v_flex;
use gravity_uikit::{Container, Flex, LayoutBox};

fn cell(label: &'static str, width: f32, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    LayoutBox::new()
        .h(px(40.0))
        .w(px(width))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius.m)
        .bg(theme.color.base_generic)
        .child(Text::new(label).variant(TextVariant::Body1))
}

pub fn section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    v_flex()
        .gap(px(20.0))
        .child(Text::new("Flex::row — gap 12, centered items").variant(TextVariant::Subheader2))
        .child(
            Flex::row()
                .gap(px(12.0))
                .child(cell("one", 120.0, cx))
                .child(cell("two", 120.0, cx))
                .child(cell("three", 120.0, cx)),
        )
        .child(Text::new("Flex::column — gap 8").variant(TextVariant::Subheader2))
        .child(
            Flex::column()
                .gap(px(8.0))
                .child(cell("row 1", 260.0, cx))
                .child(cell("row 2", 260.0, cx)),
        )
        .child(
            Text::new("Container — centered, max width, gutter").variant(TextVariant::Subheader2),
        )
        .child(
            Container::new()
                .max_width(px(420.0))
                .gutter(px(16.0))
                .p(px(12.0))
                .rounded(theme.radius.m)
                .border_1()
                .border_color(theme.color.line_generic)
                .child(
                    Text::new(
                        "Layout wrappers are thin conveniences over GPUI's flex layout; \
                         the same result is available with div().flex() and style helpers.",
                    )
                    .color(TextColor::Secondary),
                ),
        )
}
