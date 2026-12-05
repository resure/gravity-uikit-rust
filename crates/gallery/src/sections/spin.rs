//! Gallery section: Spin.
//!
//! Mirrors the Gravity UI Storybook "Spin" stories: the default spinner, every size and a
//! custom ring colour (Gravity's `--g-spin-color`).

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Spin, SpinSize};

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

pub fn section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let mut sizes = h_flex().items_end().gap(px(32.0));
    for size in SpinSize::ALL {
        sizes = sizes.child(
            v_flex()
                .items_center()
                .gap(px(8.0))
                .child(Spin::new(format!("spin-{}", size.name())).size(size))
                .child(
                    Text::new(size.name())
                        .variant(TextVariant::Caption2)
                        .color(TextColor::Secondary),
                ),
        );
    }

    let custom_color = cx.theme().color.text_positive;
    let custom = h_flex()
        .items_center()
        .gap(px(24.0))
        .child(
            Spin::new("spin-custom")
                .size(SpinSize::L)
                .color(custom_color),
        )
        .child(
            Text::new("Custom colour (--g-spin-color)")
                .variant(TextVariant::Body1)
                .color(TextColor::Secondary),
        );

    v_flex()
        .gap(px(24.0))
        .child(group("Default size m", Spin::new("spin-default")))
        .child(group("Size", sizes))
        .child(group("Custom", custom))
}
