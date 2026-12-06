//! Gallery section: Icons.
//!
//! Mirrors the Gravity UI Storybook "Icon" stories: the default 16px icon, the size story
//! (16/24/36px gears) and the inherited text colour (the port paints icons with the surrounding
//! text colour; an explicit [`Icon::color`] is only needed on coloured surfaces). Below that it
//! shows the first N icons of the complete embedded `@gravity-ui/icons` set for visual regression.

use gpui::{App, IntoElement, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
];

pub fn example(id: &'static str, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    let frame = h_flex()
        .items_start()
        .when(rtl, |row| row.flex_row_reverse());
    match id {
        "default" => frame.child(Icon::new(IconName::Gear).size_16()),
        "size" => frame
            .gap(px(24.0))
            .children([16.0, 24.0, 36.0].map(|size| Icon::new(IconName::Gear).size(size))),
        _ => unreachable!(),
    }
}

/// How many icons to show (the set has 809; the gallery keeps the page printable).
const SHOWN: usize = 128;

fn caption(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Caption2)
        .color(TextColor::Secondary)
}

pub fn section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();

    // Gravity's `Size` story: the same icon at 16, 24 and 36px.
    let sizes = h_flex()
        .items_center()
        .gap(px(24.0))
        .child(Icon::new(IconName::Gear).size(px(16.0)))
        .child(Icon::new(IconName::Gear).size(px(24.0)))
        .child(Icon::new(IconName::Gear).size(px(36.0)));

    // Icons inherit the surrounding text colour (`currentColor` in the web component).
    let colors = h_flex()
        .items_center()
        .gap(px(24.0))
        .child(
            div()
                .text_color(theme.color.text_primary)
                .child(Icon::new(IconName::Gear).size_16()),
        )
        .child(
            div()
                .text_color(theme.color.text_brand)
                .child(Icon::new(IconName::Gear).size_16()),
        )
        .child(
            div()
                .text_color(theme.color.text_danger)
                .child(Icon::new(IconName::Gear).size_16()),
        )
        .child(
            div()
                .text_color(theme.color.text_hint)
                .child(Icon::new(IconName::Gear).size_16()),
        )
        .child(
            div()
                .p(px(4.0))
                .rounded(theme.radius.s)
                .bg(theme.color.base_brand)
                .child(
                    Icon::new(IconName::Gear)
                        .size_16()
                        .color(theme.color.text_brand_contrast),
                ),
        );

    let mut grid = h_flex().flex_wrap().gap(px(12.0));
    for icon in IconName::ALL.iter().take(SHOWN) {
        grid = grid.child(
            gravity_uikit::v_flex()
                .items_center()
                .gap(px(6.0))
                .w(px(104.0))
                .child(
                    gpui::div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(44.0))
                        .rounded(theme.radius.m)
                        .bg(theme.color.base_generic)
                        .text_color(theme.color.text_primary)
                        .child(Icon::new(*icon).size(px(20.0))),
                )
                .child(
                    Text::new(icon.name())
                        .variant(TextVariant::Caption2)
                        .color(TextColor::Hint)
                        .ellipsis(),
                ),
        );
    }

    gravity_uikit::v_flex()
        .gap(px(20.0))
        .child(
            h_flex()
                .items_start()
                .gap(px(48.0))
                .child(
                    v_flex()
                        .gap(px(8.0))
                        .child(caption("Size (16 / 24 / 36)"))
                        .child(sizes),
                )
                .child(
                    v_flex()
                        .gap(px(8.0))
                        .child(caption("Inherited text colour"))
                        .child(colors),
                ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(caption("Icon set (first 128 of 809)"))
                .child(grid),
        )
}
