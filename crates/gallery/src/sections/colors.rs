//! Gallery section: Colors.

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::v_flex;

pub fn section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let tokens = [
        ("base-background", theme.color.base_background),
        ("base-generic", theme.color.base_generic),
        ("base-generic-hover", theme.color.base_generic_hover),
        ("base-float", theme.color.base_float),
        ("base-brand", theme.color.base_brand),
        ("base-brand-hover", theme.color.base_brand_hover),
        ("base-selection", theme.color.base_selection),
        ("base-info-light", theme.color.base_info_light),
        ("base-positive-light", theme.color.base_positive_light),
        ("base-warning-light", theme.color.base_warning_light),
        ("base-danger-light", theme.color.base_danger_light),
        ("base-utility-light", theme.color.base_utility_light),
        ("text-primary", theme.color.text_primary),
        ("text-secondary", theme.color.text_secondary),
        ("text-complementary", theme.color.text_complementary),
        ("text-hint", theme.color.text_hint),
        ("text-brand", theme.color.text_brand),
        ("text-link", theme.color.text_link),
        ("text-danger", theme.color.text_danger),
        ("text-warning", theme.color.text_warning),
        ("text-positive", theme.color.text_positive),
        ("text-info", theme.color.text_info),
        ("text-utility", theme.color.text_utility),
        ("line-generic", theme.color.line_generic),
        ("line-brand", theme.color.line_brand),
        ("line-danger", theme.color.line_danger),
        ("sfx-shadow", theme.color.sfx_shadow),
    ];

    let mut grid = h_flex().flex_wrap().gap(px(12.0));
    for (name, color) in tokens {
        grid = grid.child(
            v_flex()
                .gap(px(6.0))
                .w(px(158.0))
                .child(
                    gpui::div()
                        .w_full()
                        .h(px(48.0))
                        .rounded(theme.radius.m)
                        .border_1()
                        .border_color(theme.color.line_generic)
                        .bg(color),
                )
                .child(
                    Text::new(name)
                        .variant(TextVariant::Caption2)
                        .color(TextColor::Secondary),
                ),
        );
    }

    let text_colors = [
        (TextColor::Primary, "primary"),
        (TextColor::Secondary, "secondary"),
        (TextColor::Complementary, "complementary"),
        (TextColor::Hint, "hint"),
        (TextColor::Brand, "brand"),
        (TextColor::Link, "link"),
        (TextColor::Danger, "danger"),
        (TextColor::Warning, "warning"),
        (TextColor::Positive, "positive"),
        (TextColor::Info, "info"),
        (TextColor::Utility, "utility"),
        (TextColor::Misc, "misc"),
        (TextColor::DangerHeavy, "danger-heavy"),
        (TextColor::InvertedPrimary, "inverted-primary"),
    ];
    let mut text_grid = h_flex().flex_wrap().gap(px(20.0));
    for (color, name) in text_colors {
        text_grid = text_grid.child(
            v_flex()
                .gap(px(2.0))
                .child(Text::new(name).color(color))
                .child(
                    Text::new("The quick brown fox")
                        .variant(TextVariant::Caption2)
                        .color(TextColor::Hint),
                ),
        );
    }

    v_flex()
        .gap(px(20.0))
        .child(Text::new("Colour tokens").variant(TextVariant::Subheader2))
        .child(grid)
        .child(Text::new("Text colours").variant(TextVariant::Subheader2))
        .child(text_grid)
}
