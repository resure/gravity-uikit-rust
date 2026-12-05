//! Gallery section: Loader.
//!
//! Mirrors the Gravity UI Storybook "Loader" stories: the default loader and every size.

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Loader, LoaderSize};

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

pub fn section(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let mut sizes = h_flex().items_center().gap(px(40.0));
    for size in LoaderSize::ALL {
        sizes = sizes.child(
            v_flex()
                .items_center()
                .gap(px(8.0))
                .child(Loader::new(format!("loader-{}", size.name())).size(size))
                .child(
                    Text::new(size.name())
                        .variant(TextVariant::Caption2)
                        .color(TextColor::Secondary),
                ),
        );
    }

    v_flex()
        .gap(px(24.0))
        .child(group("Default size s", Loader::new("loader-default")))
        .child(group("Size", sizes))
}
