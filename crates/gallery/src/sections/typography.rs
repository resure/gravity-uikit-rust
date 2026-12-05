//! Gallery section: Typography.

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;

pub fn section(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let variants = [
        (TextVariant::Display4, "display-4"),
        (TextVariant::Display3, "display-3"),
        (TextVariant::Display2, "display-2"),
        (TextVariant::Display1, "display-1"),
        (TextVariant::Header2, "header-2"),
        (TextVariant::Header1, "header-1"),
        (TextVariant::Subheader3, "subheader-3"),
        (TextVariant::Subheader2, "subheader-2"),
        (TextVariant::Subheader1, "subheader-1"),
        (TextVariant::Body3, "body-3"),
        (TextVariant::Body2, "body-2"),
        (TextVariant::Body1, "body-1"),
        (TextVariant::BodyShort, "body-short"),
        (TextVariant::Caption2, "caption-2"),
        (TextVariant::Caption1, "caption-1"),
        (TextVariant::Code3, "code-3"),
        (TextVariant::Code2, "code-2"),
        (TextVariant::Code1, "code-1"),
        (TextVariant::CodeInline1, "code-inline-1"),
    ];
    // The display variants are large enough that the full pangram overflows the gallery window,
    // so they get a shorter sample (the metrics are what the section demonstrates).
    let sample = |variant: TextVariant| {
        if matches!(
            variant,
            TextVariant::Display1
                | TextVariant::Display2
                | TextVariant::Display3
                | TextVariant::Display4
                | TextVariant::Header1
                | TextVariant::Header2
        ) {
            "The quick brown fox jumps over the lazy dog."
        } else {
            "Almost before we knew it, we had left the ground."
        }
    };
    let mut list = gravity_uikit::v_flex().gap(px(8.0));
    for (variant, name) in variants {
        list = list.child(
            h_flex()
                .items_baseline()
                .gap(px(16.0))
                .child(
                    gpui::div().w(px(120.0)).flex_shrink_0().child(
                        Text::new(name)
                            .variant(TextVariant::Caption2)
                            .color(TextColor::Hint),
                    ),
                )
                .child(Text::new(sample(variant)).variant(variant)),
        );
    }

    let mut accents = h_flex().flex_wrap().gap(px(16.0));
    for variant in [
        TextVariant::Body1,
        TextVariant::Body2,
        TextVariant::Subheader1,
        TextVariant::Subheader2,
        TextVariant::Header1,
        TextVariant::Header2,
    ] {
        accents = accents.child(
            Text::new(format!("{} accent", variant.name()))
                .variant(variant)
                .weight(gpui::FontWeight::SEMIBOLD),
        );
    }

    gravity_uikit::v_flex()
        .gap(px(16.0))
        .child(list)
        .child(
            Text::new("Accent weights")
                .variant(TextVariant::Subheader2)
                .color(TextColor::Secondary),
        )
        .child(accents)
}
