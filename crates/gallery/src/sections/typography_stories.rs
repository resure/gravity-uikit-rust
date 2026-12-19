use std::collections::HashSet;

use gpui::{
    App, Context, Div, IntoElement, Render, SharedString, StyledText, Window, div, prelude::*, px,
};

use gravity_uikit::{
    ButtonSize, ClipboardButton, SegmentedRadioGroup, SegmentedRadioGroupOption,
    SegmentedRadioGroupSize, SegmentedRadioGroupWidth,
    prelude::*,
    theme::{FontFamily, direction, spacing},
};

use super::GROUPS;
use crate::sections::ExampleInfo;
use crate::viewport::horizontal_preview;
use gravity_uikit::typography::selectable_styled_text;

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
    show_metrics: HashSet<TextVariant>,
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
                    .map(|&(variant, label)| {
                        let state = cx.weak_entity();
                        variant_row(
                            variant,
                            label,
                            &theme,
                            rtl,
                            self.show_metrics.contains(&variant),
                            move |show, cx| {
                                let _ = state.update(cx, |story, cx| {
                                    set_metrics(&mut story.show_metrics, variant, show);
                                    cx.notify();
                                });
                            },
                        )
                    })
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
                div().w_full().min_w_0().child(horizontal_preview(
                    "typography-story-tabs",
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
                )),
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

pub(super) fn set_metrics(metrics: &mut HashSet<TextVariant>, variant: TextVariant, show: bool) {
    if show {
        metrics.insert(variant);
    } else {
        metrics.remove(&variant);
    }
}

pub(super) fn variant_row(
    variant: TextVariant,
    title: &'static str,
    theme: &Theme,
    rtl: bool,
    show_metrics: bool,
    on_change: impl Fn(bool, &mut App) + 'static,
) -> Div {
    let name = variant.name();
    let code = if show_metrics {
        let metrics = variant.metrics(theme);
        format!(
            "{}\n{} · Weight {}\nFont size {}\nLine height {}",
            name,
            theme.text_font_family(variant),
            metrics.font_weight.0,
            metrics.font_size,
            metrics.line_height
        )
    } else {
        format!(
            "Text::new(\n    {SAMPLE:?},\n)\n.variant(TextVariant::{variant:?})\n.white_space(TextWhiteSpace::Normal)"
        )
    };
    v_flex()
        .gap(spacing::X3)
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(sample(
            Text::new(SAMPLE)
                .variant(variant)
                .white_space(TextWhiteSpace::Normal),
            theme,
            rtl,
        ))
        .child(
            v_flex()
                .gap(spacing::X2)
                .child(
                    h_flex().when(rtl, |row| row.flex_row_reverse()).child(
                        SegmentedRadioGroup::new(format!("typography-story-format-{name}"))
                            .size(SegmentedRadioGroupSize::S)
                            .value(if show_metrics { "metrics" } else { "rust" })
                            .options(vec![
                                SegmentedRadioGroupOption::new("rust", "Rust"),
                                SegmentedRadioGroupOption::new("metrics", "Metrics"),
                            ])
                            .on_change(move |value, _, cx| {
                                on_change(value.as_ref() == "metrics", cx)
                            }),
                    ),
                )
                .child(code_block(name, code, theme, rtl)),
        )
}

fn font_row(font: &FontSample, theme: &Theme, rtl: bool) -> Div {
    let metrics = theme.typography.body_2;
    let (font_family, expression) = match font.family {
        FamilySource::Base(family) => (
            theme.font_family(family),
            format!("theme.font_family(FontFamily::{family:?})"),
        ),
        FamilySource::Variant(variant) => (
            theme.text_font_family(variant),
            format!("theme.text_font_family(TextVariant::{variant:?})"),
        ),
    };
    let import = match font.family {
        FamilySource::Base(_) => "use gravity_uikit::theme::FontFamily;\n\n",
        FamilySource::Variant(_) => "",
    };
    let sample_text = div()
        .text_metrics(metrics, theme)
        .font_family(font_family)
        .text_color(theme.color.text_primary)
        .child(selectable_styled_text(font.token, StyledText::new(SAMPLE)));
    v_flex()
        .gap(spacing::X3)
        .child(Text::new(font.title).variant(TextVariant::Subheader2))
        .child(Text::new(font.description))
        .child(sample(sample_text, theme, rtl))
        .child(code_block(
            font.token,
            format!("{import}let theme = cx.theme();\nlet family = {expression};\ndiv()\n    .text_metrics(theme.typography.body_2, theme)\n    .font_family(family)\n    .child({SAMPLE:?})"),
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
        .child(div().flex_1().min_w_0().child(content))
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
            div()
                .flex_1()
                .min_w_0()
                .text_left()
                .text_variant(TextVariant::Code1, theme)
                .text_color(theme.color.text_primary)
                .child(selectable_styled_text(
                    SharedString::from(format!("typography-code-{id}")),
                    StyledText::new(code.clone()),
                )),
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
            show_metrics: HashSet::new(),
        },
    )
}
