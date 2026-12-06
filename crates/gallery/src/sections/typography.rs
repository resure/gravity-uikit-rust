//! Gallery section: Typography.

use std::collections::HashSet;

use gpui::{App, Context, IntoElement, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::spacing;
use gravity_uikit::{
    ButtonSize, ButtonView, ClipboardButton, SegmentedRadioGroup, SegmentedRadioGroupOption,
    SegmentedRadioGroupSize,
};

#[path = "typography_stories.rs"]
mod stories;
pub use stories::{EXAMPLES, example};

const GROUPS: &[(&str, &[(TextVariant, &str)])] = &[
    (
        "Body",
        &[
            (TextVariant::Body1, "Body 1"),
            (TextVariant::Body2, "Body 2"),
            (TextVariant::Body3, "Body 3"),
            (TextVariant::BodyShort, "Body Short"),
        ],
    ),
    (
        "Caption",
        &[
            (TextVariant::Caption1, "Caption 1"),
            (TextVariant::Caption2, "Caption 2"),
        ],
    ),
    (
        "Header",
        &[
            (TextVariant::Header1, "Header 1"),
            (TextVariant::Header2, "Header 2"),
        ],
    ),
    (
        "Subheader",
        &[
            (TextVariant::Subheader1, "Subheader 1"),
            (TextVariant::Subheader2, "Subheader 2"),
            (TextVariant::Subheader3, "Subheader 3"),
        ],
    ),
    (
        "Display",
        &[
            (TextVariant::Display1, "Display 1"),
            (TextVariant::Display2, "Display 2"),
            (TextVariant::Display3, "Display 3"),
            (TextVariant::Display4, "Display 4"),
        ],
    ),
    (
        "Code",
        &[
            (TextVariant::Code1, "Code 1"),
            (TextVariant::Code2, "Code 2"),
            (TextVariant::Code3, "Code 3"),
        ],
    ),
    (
        "Code Inline",
        &[
            (TextVariant::CodeInline1, "Code Inline 1"),
            (TextVariant::CodeInline2, "Code Inline 2"),
            (TextVariant::CodeInline3, "Code Inline 3"),
        ],
    ),
];

struct TypographyDemo {
    group: SharedString,
    show_metrics: HashSet<TextVariant>,
}

impl Render for TypographyDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let demo = cx.entity();
        let theme = cx.theme();
        let (title, variants) = GROUPS
            .iter()
            .find(|(title, _)| *title == self.group.as_ref())
            .copied()
            .unwrap_or(GROUPS[0]);
        let variants_panel = v_flex()
            .w_full()
            .max_w(px(802.0))
            .gap(spacing::X5)
            .p(spacing::X5)
            .rounded(theme.radius.l)
            .border_1()
            .border_color(theme.color.line_generic)
            .child(
                div()
                    .pb(spacing::X3)
                    .border_b_1()
                    .border_color(theme.color.line_generic)
                    .child(Text::new(title).variant(TextVariant::Header1)),
            )
            .children(variants.iter().map(|&(variant, label)| {
                let show_metrics = self.show_metrics.contains(&variant);
                let sample = "The quick brown fox jumps over the lazy dog";
                let code = if show_metrics {
                    let metrics = variant.metrics(theme);
                    let family = theme.text_font_family(variant);
                    format!(
                        "{}\n{} · Weight {}\nFont size {}\nLine height {}",
                        variant.name(),
                        family,
                        metrics.font_weight.0,
                        metrics.font_size,
                        metrics.line_height
                    )
                } else {
                    format!("Text::new(\n    \"{sample}\",\n)\n.variant(TextVariant::{variant:?})")
                };
                let demo = demo.clone();
                v_flex()
                    .gap(spacing::X3)
                    .child(Text::new(label).variant(TextVariant::Subheader2))
                    .child(
                        h_flex()
                            .min_h(px(28.0))
                            .items_center()
                            .pl(spacing::X3)
                            .border_l(px(3.0))
                            .border_color(theme.color.line_generic)
                            .child(
                                Text::new("The quick brown fox jumps over the lazy dog")
                                    .variant(variant),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap(spacing::X2)
                            .child(
                                h_flex().child(
                                    SegmentedRadioGroup::new(format!(
                                        "typography-format-{}",
                                        variant.name()
                                    ))
                                    .size(SegmentedRadioGroupSize::S)
                                    .value(if show_metrics { "metrics" } else { "rust" })
                                    .options(vec![
                                        SegmentedRadioGroupOption::new("rust", "Rust"),
                                        SegmentedRadioGroupOption::new("metrics", "Metrics"),
                                    ])
                                    .on_change(
                                        move |value, _, cx| {
                                            demo.update(cx, |this, cx| {
                                                if value.as_ref() == "metrics" {
                                                    this.show_metrics.insert(variant);
                                                } else {
                                                    this.show_metrics.remove(&variant);
                                                }
                                                cx.notify();
                                            });
                                        },
                                    ),
                                ),
                            )
                            .child(
                                h_flex()
                                    .items_start()
                                    .justify_between()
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
                                        ClipboardButton::new(
                                            format!("typography-copy-{}", variant.name()),
                                            code,
                                        )
                                        .size(ButtonSize::Xs)
                                        .view(ButtonView::Flat),
                                    ),
                            ),
                    )
            }));

        v_flex()
            .gap(spacing::X6)
            .child(
                h_flex().id("typography-groups").overflow_x_scroll().child(
                    SegmentedRadioGroup::new("typography-group")
                        .size(SegmentedRadioGroupSize::M)
                        .value(self.group.clone())
                        .options(
                            GROUPS
                                .iter()
                                .map(|(title, _)| SegmentedRadioGroupOption::new(*title, *title))
                                .chain([SegmentedRadioGroupOption::new("Overflow", "Overflow")])
                                .collect(),
                        )
                        .on_change(move |value, _, cx| {
                            demo.update(cx, |this, cx| {
                                this.group = value;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(if self.group.as_ref() == "Overflow" {
                overflow_panel(cx.theme()).into_any_element()
            } else {
                variants_panel.into_any_element()
            })
    }
}

fn overflow_panel(theme: &gravity_uikit::theme::Theme) -> impl IntoElement {
    let sample = "Lorem ipsum dolor sit, amet consectetur adipisicing elit. Voluptates asperiores accusamus est, ab rerum harum hic delectus fuga veniam!";
    v_flex()
        .w_full()
        .max_w(px(802.0))
        .gap(spacing::X5)
        .p(spacing::X5)
        .rounded(theme.radius.l)
        .border_1()
        .border_color(theme.color.line_generic)
        .child(
            div()
                .pb(spacing::X3)
                .border_b_1()
                .border_color(theme.color.line_generic)
                .child(Text::new("Overflow").variant(TextVariant::Header1)),
        )
        .children(
            [
                ("Single-line ellipsis", Text::new(sample).ellipsis()),
                ("Three-line clamp", Text::new(sample).line_clamp(3)),
                (
                    "Clamp across line breaks",
                    Text::new("First line\nSecond line\nThird line").line_clamp(2),
                ),
                (
                    "Short text",
                    Text::new("Fits within the limit.").line_clamp(2),
                ),
                (
                    "Preserved spaces with ellipsis",
                    Text::new("First    second    third\n\nAntidisestablishmentarianismWithoutSeparators\nLast line")
                        .white_space(TextWhiteSpace::BreakSpaces)
                        .ellipsis(),
                ),
            ]
            .map(|(title, sample)| {
                v_flex()
                    .gap(spacing::X2)
                    .child(Text::new(title).variant(TextVariant::Subheader2))
                    .child(div().w_full().max_w(px(200.0)).child(sample))
            }),
        )
}

pub fn wrapping_section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let sentence = "Lorem ipsum dolor sit, amet consectetur adipisicing elit. Voluptates asperiores accusamus est, ab rerum harum hic delectus fuga veniam!";
    let long_word =
        "Short words antidisestablishmentarianismWithoutSeparators takes the next line.";
    let whitespace = "First    second    third\n    Indented line with spaces.";
    h_flex()
        .items_start()
        .flex_wrap()
        .gap(spacing::X5)
        .children(
            [
                (
                    "Break all",
                    Text::new(sentence).word_break(TextWordBreak::BreakAll),
                ),
                (
                    "Break word",
                    Text::new(long_word).word_break(TextWordBreak::BreakWord),
                ),
                (
                    "Break spaces",
                    Text::new(whitespace).white_space(TextWhiteSpace::BreakSpaces),
                ),
                (
                    "Two-line clamp",
                    Text::new(long_word)
                        .word_break(TextWordBreak::BreakWord)
                        .line_clamp(2),
                ),
            ]
            .map(|(label, sample)| {
                v_flex()
                    .w(px(200.0))
                    .max_w_full()
                    .gap(spacing::X2)
                    .child(Text::new(label).variant(TextVariant::Subheader2))
                    .child(
                        div()
                            .border_1()
                            .border_color(theme.color.line_generic)
                            .child(sample),
                    )
            }),
        )
        .child(
            v_flex()
                .gap(spacing::X2)
                .child(Text::new("Nonbreaking space").variant(TextVariant::Subheader2))
                .child(
                    h_flex().items_start().gap(spacing::X4).children(
                        [
                            ("Break all", TextWordBreak::BreakAll),
                            ("Break word", TextWordBreak::BreakWord),
                        ]
                        .map(|(label, mode)| {
                            v_flex()
                                .gap(spacing::X2)
                                .child(Text::new(label).color(TextColor::Secondary))
                                .child(
                                    div()
                                        .w(px(27.0))
                                        .border_1()
                                        .border_color(theme.color.line_generic)
                                        .child(Text::new("ab\u{00a0}defgh").word_break(mode)),
                                )
                        }),
                    ),
                ),
        )
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-typography", cx, |_, _| TypographyDemo {
        group: GROUPS[0].0.into(),
        show_metrics: HashSet::new(),
    })
}
