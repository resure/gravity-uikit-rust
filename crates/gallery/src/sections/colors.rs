//! Gallery section: Colors.
//!
//! Mirrors the Gravity UI Storybook "Colors" stories: the colour token swatches (`--g-color-*`)
//! and the complete "Texts" page — main, semantic (including the heavy variants), brand/link,
//! always-dark, always-light and inverted text colours — with the title coloured in its own token
//! and a secondary description, like the web `ColorPanel`.
//!
//! The "always light" and "inversion" panels are rendered on a dark surface (the same `#444`
//! hardcoded demo surface as Gravity's `ColorPanel.scss`), because those colours are meant for
//! dark backgrounds in both themes.

use gpui::{App, Hsla, IntoElement, Window, div, prelude::*, px, rgb};

use gravity_uikit::prelude::*;
use gravity_uikit::v_flex;

use TextColor::*;

/// One `ColorPanel` item: a swatch in the token colour, the coloured title and a description.
fn text_item(color: TextColor, theme: &Theme) -> impl IntoElement {
    let value: Hsla = color.color(theme);
    v_flex()
        .gap(px(2.0))
        .child(
            h_flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .flex_shrink_0()
                        .size(px(16.0))
                        .rounded(px(4.0))
                        .border_1()
                        .border_color(theme.color.line_generic)
                        .bg(value),
                )
                .child(
                    Text::new(color.name())
                        .variant(TextVariant::Body2)
                        .color(color),
                ),
        )
        .child(
            Text::new(match color {
                Primary => "Primary text on the page.",
                Complementary => "Complementary text on the page.",
                Secondary => "Secondary text, captions.",
                Hint => "Control hint.",
                _ => "The quick brown fox jumps over the lazy dog.",
            })
            .variant(TextVariant::Body1)
            .color(TextColor::Secondary),
        )
}

fn text_panel(
    title: &'static str,
    description: &'static str,
    colors: &[TextColor],
    on_dark: bool,
    theme: &Theme,
) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .p(px(16.0))
        .rounded(px(8.0))
        .when(on_dark, |panel| panel.bg(rgb(0x444444)))
        .child(
            Text::new(title)
                .variant(TextVariant::Subheader1)
                .color(if on_dark {
                    TextColor::LightPrimary
                } else {
                    TextColor::Primary
                }),
        )
        .child(
            Text::new(description)
                .variant(TextVariant::Body1)
                .color(if on_dark {
                    TextColor::LightSecondary
                } else {
                    TextColor::Secondary
                }),
        )
        .child(
            h_flex()
                .flex_wrap()
                .gap(px(24.0))
                .children(colors.iter().map(|color| text_item(*color, theme))),
        )
}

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
        ("text-hint", theme.color.text_hint),
        ("text-brand", theme.color.text_brand),
        ("text-link", theme.color.text_link),
        ("text-danger", theme.color.text_danger),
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
                    div()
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

    v_flex()
        .gap(px(20.0))
        .child(Text::new("Colour tokens").variant(TextVariant::Subheader2))
        .child(grid)
        .child(Text::new("Texts").variant(TextVariant::Subheader2))
        .child(text_panel(
            "Main",
            "Majority of all texts.",
            &[Primary, Complementary, Secondary, Hint],
            false,
            theme,
        ))
        .child(text_panel(
            "Semantic",
            "Texts with semantic meaning.",
            &[
                Info,
                InfoHeavy,
                Positive,
                PositiveHeavy,
                Warning,
                WarningHeavy,
                Danger,
                DangerHeavy,
                Utility,
                UtilityHeavy,
                Misc,
                MiscHeavy,
            ],
            false,
            theme,
        ))
        .child(text_panel(
            "Brand",
            "Links and usernames.",
            &[
                Brand,
                TextColor::Link,
                TextColor::LinkHover,
                TextColor::LinkVisited,
                TextColor::LinkVisitedHover,
            ],
            false,
            theme,
        ))
        .child(text_panel(
            "Always dark",
            "Dark text in both themes.",
            &[DarkPrimary, DarkComplementary, DarkSecondary],
            false,
            theme,
        ))
        .child(text_panel(
            "Always light",
            "Texts over special backgrounds (blue, red, etc.).",
            &[LightPrimary, LightComplementary, LightSecondary, LightHint],
            true,
            theme,
        ))
        .child(text_panel(
            "Main inversion",
            "Use with backgrounds that flip contrast.",
            &[
                InvertedPrimary,
                InvertedComplementary,
                InvertedSecondary,
                InvertedHint,
            ],
            true,
            theme,
        ))
}
