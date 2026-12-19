//! Gallery section: Spin sizes, right-to-left placement and a custom ring color.

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::spacing;
use gravity_uikit::{Spin, SpinSize};

use super::{ExampleInfo, indicator_story_item, indicator_story_row};
use crate::imported_theme::ImportedTheme;

const CUSTOM_PALETTE: &str = include_str!("../../../../assets/gravity/spin-custom.css");

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "custom",
        title: "Custom",
    },
];

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    match id {
        "default" => indicator_story_row(rtl).child(default_spin()),
        "size" => size_story(rtl),
        "custom" => indicator_story_row(rtl).child(indicator_story_item(
            "Custom color",
            custom_spin(window, cx),
            rtl,
        )),
        _ => unreachable!(),
    }
}

fn default_spin() -> Spin {
    Spin::new("spin-story-default")
}

fn size_story(rtl: bool) -> gpui::Div {
    indicator_story_row(rtl).children(SpinSize::ALL.map(|size| {
        indicator_story_item(
            format!("Size {}", size.name()),
            Spin::new(size.name()).size(size),
            rtl,
        )
    }))
}

fn custom_spin(window: &mut Window, cx: &mut App) -> Spin {
    let palette = window.use_keyed_state("spin-custom-palette", cx, |_, _| {
        ImportedTheme::parse(CUSTOM_PALETTE, &[]).expect("bundled Spin palette")
    });
    Spin::new("spin-custom").color(palette.read(cx).theme(cx.theme().mode).color.base_brand)
}

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(spacing::X2)
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

fn sizes(rtl: bool) -> impl IntoElement {
    h_flex()
        .items_end()
        .flex_wrap()
        .gap(spacing::X8)
        .children(SpinSize::ALL.into_iter().map(|size| {
            v_flex()
                .items_center()
                .gap(spacing::X2)
                .child(
                    Spin::new(format!("spin-{rtl}-{}", size.name()))
                        .size(size)
                        .rtl(rtl),
                )
                .child(
                    Text::new(size.name())
                        .variant(TextVariant::Caption2)
                        .color(TextColor::Secondary),
                )
        }))
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    v_flex()
        .max_w(px(560.0))
        .gap(spacing::X5)
        .child(group("Sizes", sizes(false)))
        .child(group("Right to left", sizes(true)))
        .child(group("Custom color", custom_spin(window, cx)))
}
