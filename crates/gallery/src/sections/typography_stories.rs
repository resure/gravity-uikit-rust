use std::collections::HashSet;

use gpui::{App, Context, Div, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::{
    ButtonSize, ClipboardButton, SegmentedRadioGroup, SegmentedRadioGroupOption,
    SegmentedRadioGroupSize, SegmentedRadioGroupWidth,
    prelude::*,
    theme::{FontFamily, direction, spacing},
};

use super::GROUPS;
use crate::sections::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "fonts",
        title: "Fonts",
    },
    ExampleInfo {
        id: "variants",
        title: "Variants",
    },
];

const SAMPLE: &str = "The quick brown fox jumps over the lazy dog";

const GROUP_DESCRIPTIONS: [&str; GROUPS.len()] = [
    "Used for all types of text.",
    "The smallest fonts of all available fonts. Used as styles for captions, footnotes, and any additional information.",
    "Used for page and section headings.",
    "Used for headings inside blocks and compact sections.",
    "Used for the largest expressive titles and promo text.",
    "Used for code blocks, snippets, IDs, and technical values.",
    "Used for short inline code fragments inside regular text.",
];

enum FamilySource {
    Base(FontFamily),
    Variant(TextVariant),
}

struct FontSample {
    title: &'static str,
    description: &'static str,
    token: &'static str,
    family: FamilySource,
}

const MAIN_FONTS: &[FontSample] = &[
    FontSample {
        title: "Sans",
        description: "Default font family for all text.",
        token: "font-family-sans",
        family: FamilySource::Base(FontFamily::Sans),
    },
    FontSample {
        title: "Monospace",
        description: "Code blocks, snippets, IDs.",
        token: "font-family-monospace",
        family: FamilySource::Base(FontFamily::Mono),
    },
];

const VARIANT_FONTS: &[FontSample] = &[
    FontSample {
        title: "Body",
        description: "Controls body-* text variants font.",
        token: "text-body-font-family",
        family: FamilySource::Variant(TextVariant::Body1),
    },
    FontSample {
        title: "Caption",
        description: "Controls caption-* text variants font.",
        token: "text-caption-font-family",
        family: FamilySource::Variant(TextVariant::Caption1),
    },
    FontSample {
        title: "Header",
        description: "Controls header-* text variants font.",
        token: "text-header-font-family",
        family: FamilySource::Variant(TextVariant::Header1),
    },
    FontSample {
        title: "Subheader",
        description: "Controls subheader-* text variants font.",
        token: "text-subheader-font-family",
        family: FamilySource::Variant(TextVariant::Subheader1),
    },
    FontSample {
        title: "Display",
        description: "Controls display-* text variants font.",
        token: "text-display-font-family",
        family: FamilySource::Variant(TextVariant::Display1),
    },
    FontSample {
        title: "Code",
        description: "Controls code-* and code-inline-* text variants font.",
        token: "text-code-font-family",
        family: FamilySource::Variant(TextVariant::Code1),
    },
];

const FONT_GROUPS: &[(&str, &str, &[FontSample])] = &[
    (
        "Main",
        "Base font families used across Gravity UI.",
        MAIN_FONTS,
    ),
    (
        "Variants",
        "Font family for each text variant group.",
        VARIANT_FONTS,
    ),
];

struct TypographyStory {
    fonts: bool,
    group: SharedString,
    scss: HashSet<TextVariant>,
}

impl Render for TypographyStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rtl = direction(cx).is_rtl();
        let theme = cx.theme().clone();
        let (group, description, rows, options) = if self.fonts {
            let (group, description, samples) = FONT_GROUPS
                .iter()
                .find(|(group, _, _)| *group == self.group.as_ref())
                .copied()
                .unwrap_or(FONT_GROUPS[0]);
            (
                group,
                description,
                samples
                    .iter()
                    .map(|sample| font_row(sample, &theme, rtl))
                    .collect::<Vec<_>>(),
                FONT_GROUPS
                    .iter()
                    .map(|(group, _, _)| SegmentedRadioGroupOption::new(*group, *group))
                    .collect::<Vec<_>>(),
            )
        } else {
            let index = GROUPS
                .iter()
                .position(|(group, _)| *group == self.group.as_ref())
                .unwrap_or_default();
            let (group, variants) = GROUPS[index];
            (
                group,
                GROUP_DESCRIPTIONS[index],
                variants
                    .iter()
                    .map(|&(variant, label)| self.variant_row(variant, label, &theme, rtl, cx))
                    .collect::<Vec<_>>(),
                GROUPS
                    .iter()
                    .map(|(group, _)| SegmentedRadioGroupOption::new(*group, *group))
                    .collect::<Vec<_>>(),
            )
        };
        let state = cx.weak_entity();
        v_flex()
            .w_full()
            .gap(spacing::X6)
            .when_else(
                rtl,
                |column| column.items_end().text_right(),
                |column| column.items_start(),
            )
            .child(
                h_flex()
                    .id("typography-story-tabs")
                    .max_w_full()
                    .overflow_x_scroll()
                    .when(rtl, |tabs| tabs.flex_row_reverse())
                    .child(
                        SegmentedRadioGroup::new("typography-story-group")
                            .width(SegmentedRadioGroupWidth::Intrinsic)
                            .value(self.group.clone())
                            .options(options)
                            .on_change(move |value, _, cx| {
                                let _ = state.update(cx, |story, cx| {
                                    story.group = value;
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(
                v_flex()
                    .w_full()
                    .max_w(px(802.0))
                    .gap(spacing::X3)
                    .p(spacing::X5)
                    .rounded(theme.radius.l)
                    .border_1()
                    .border_color(theme.color.line_generic)
                    .bg(theme.color.base_background)
                    .child(
                        v_flex()
                            .gap(spacing::X3)
                            .pb(spacing::X3)
                            .border_b_1()
                            .border_color(theme.color.line_generic)
                            .child(Text::new(group).variant(TextVariant::Header1))
                            .child(Text::new(description)),
                    )
                    .child(v_flex().gap(spacing::X5).children(rows)),
            )
    }
}

impl TypographyStory {
    fn variant_row(
        &self,
        variant: TextVariant,
        title: &'static str,
        theme: &Theme,
        rtl: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let name = variant.name();
        let code = if self.scss.contains(&variant) {
            format!(
                "@use '@gravity-ui/uikit/styles/mixins' as *;\n\n.text-container {{\n  @include text-{name}();\n}}"
            )
        } else {
            let group = if name.starts_with("code-inline") {
                "code"
            } else {
                name.split_once('-').map_or(name, |(group, _)| group)
            };
            format!(
                "font-family: var(--g-text-{group}-font-family);\nfont-weight: var(--g-text-{group}-font-weight);\nfont-size: var(--g-text-{name}-font-size);\nline-height: var(--g-text-{name}-line-height);"
            )
        };
        let state = cx.weak_entity();
        v_flex()
            .gap(spacing::X3)
            .child(Text::new(title).variant(TextVariant::Subheader2))
            .child(sample(Text::new(SAMPLE).variant(variant), theme, rtl))
            .child(
                v_flex()
                    .gap(spacing::X2)
                    .child(
                        h_flex().when(rtl, |row| row.flex_row_reverse()).child(
                            SegmentedRadioGroup::new(format!("typography-story-format-{name}"))
                                .size(SegmentedRadioGroupSize::S)
                                .value(if self.scss.contains(&variant) {
                                    "scss"
                                } else {
                                    "css"
                                })
                                .options(vec![
                                    SegmentedRadioGroupOption::new("css", "CSS"),
                                    SegmentedRadioGroupOption::new("scss", "SCSS"),
                                ])
                                .on_change(move |format, _, cx| {
                                    let _ = state.update(cx, |story, cx| {
                                        if format.as_ref() == "scss" {
                                            story.scss.insert(variant);
                                        } else {
                                            story.scss.remove(&variant);
                                        }
                                        cx.notify();
                                    });
                                }),
                        ),
                    )
                    .child(code_block(name, code, theme, rtl)),
            )
    }
}

fn font_row(font: &FontSample, theme: &Theme, rtl: bool) -> Div {
    let metrics = theme.typography.body_2;
    let font_family = match font.family {
        FamilySource::Base(family) => theme.font_family(family),
        FamilySource::Variant(variant) => theme.text_font_family(variant),
    };
    let sample_text = div()
        .text_metrics(metrics, theme)
        .font_family(font_family)
        .text_color(theme.color.text_primary)
        .child(SAMPLE);
    v_flex()
        .gap(spacing::X3)
        .child(Text::new(font.title).variant(TextVariant::Subheader2))
        .child(Text::new(font.description))
        .child(sample(sample_text, theme, rtl))
        .child(code_block(
            font.token,
            format!("font-family: var(--g-{});", font.token),
            theme,
            rtl,
        ))
}

fn sample(content: impl IntoElement, theme: &Theme, rtl: bool) -> Div {
    h_flex()
        .items_center()
        .min_h(px(28.0))
        .when_else(
            rtl,
            |row| row.flex_row_reverse().pr(spacing::X3).border_r(px(3.0)),
            |row| row.pl(spacing::X3).border_l(px(3.0)),
        )
        .border_color(theme.color.line_generic)
        .child(content)
}

fn code_block(id: &'static str, code: String, theme: &Theme, rtl: bool) -> Div {
    h_flex()
        .items_start()
        .justify_between()
        .when(rtl, |row| row.flex_row_reverse())
        .gap(spacing::X2)
        .p(spacing::X3)
        .rounded(theme.radius.l)
        .bg(theme.color.base_generic)
        .child(
            div().flex_1().min_w_0().child(
                Text::new(code.clone())
                    .variant(TextVariant::Code1)
                    .white_space(TextWhiteSpace::BreakSpaces),
            ),
        )
        .child(
            ClipboardButton::new(format!("typography-story-copy-{id}"), code)
                .size(ButtonSize::Xs)
                .automatic_feedback(),
        )
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fonts = id == "fonts";
    window.use_keyed_state(
        SharedString::from(format!("typography-story-{id}")),
        cx,
        |_, _| TypographyStory {
            fonts,
            group: if fonts { "Main" } else { "Body" }.into(),
            scss: HashSet::new(),
        },
    )
}
