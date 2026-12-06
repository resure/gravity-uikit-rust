//! Gravity UI v8.3.0's `useColorGenerator` story, using native controls and sample token sources.

use std::{
    hash::{BuildHasher, RandomState},
    sync::LazyLock,
};

use gpui::{
    AnyElement, App, Context, ElementId, Entity, FontWeight, Hsla, Pixels, Render, Rgba,
    SharedString, Window, div,
};
use gravity_uikit::{
    Avatar, AvatarSize, Card, Popover, PopoverTrigger, PopupPlacement, Select, SelectOption,
    SelectWidth, Slider, SliderSize, SliderStyleOverrides, SliderTooltipDisplay, Switch, TextArea,
    TextInputState,
    prelude::*,
    styling::{keyboard_focus_ring, keyed_focus_handle},
    theme::{direction, spacing},
};

use super::ExampleInfo;
use crate::imported_theme::ImportedTheme;

pub(super) const EXAMPLES: &[ExampleInfo] = &[ExampleInfo {
    id: "default",
    title: "Default",
}];

static RANGE_PALETTE: LazyLock<ImportedTheme> = LazyLock::new(|| {
    ImportedTheme::parse(
        include_str!("../../../../assets/gravity/color-generator-range.css"),
        &[],
    )
    .expect("bundled Color Generator range palette")
});

const WORDS: &[&str] = &[
    "accept",
    "anchor",
    "answer",
    "balance",
    "bold",
    "branch",
    "bright",
    "breeze",
    "bloom",
    "calculate",
    "calm",
    "capture",
    "ceiling",
    "change",
    "close",
    "cluster",
    "copper",
    "crisp",
    "dawn",
    "drift",
    "echo",
    "fable",
    "field",
    "float",
    "glow",
    "guide",
    "harbor",
    "hollow",
    "indigo",
    "island",
    "ivory",
    "jade",
    "light",
    "linen",
    "lunar",
    "meadow",
    "moss",
    "north",
    "nutmeg",
    "opal",
    "orbit",
    "pebble",
    "pine",
    "quiet",
    "reed",
    "river",
    "robin",
    "root",
    "sable",
    "saffron",
    "silk",
    "slate",
    "spring",
    "stone",
    "sugar",
    "tide",
    "valley",
    "wave",
    "willow",
    "winter",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum TokenSource {
    Strings,
    Uids,
    Numbers,
    Usernames,
    Custom,
}

impl TokenSource {
    const ALL: [Self; 5] = [
        Self::Strings,
        Self::Uids,
        Self::Numbers,
        Self::Usernames,
        Self::Custom,
    ];

    fn option(self) -> (&'static str, &'static str) {
        match self {
            Self::Strings => ("strings", "Strings"),
            Self::Uids => ("uids", "UIDs"),
            Self::Numbers => ("numbers", "Numbers"),
            Self::Usernames => ("usernames", "Usernames"),
            Self::Custom => ("custom", "Custom Tokens"),
        }
    }

    fn tokens(self, count: usize, custom: &str) -> Vec<SharedString> {
        if self == Self::Custom && !custom.is_empty() {
            return custom
                .lines()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|token| SharedString::from(token.to_owned()))
                .collect();
        }
        let random = RandomState::new();
        (0..count)
            .map(|index| {
                let first = random.hash_one((index, 0u8));
                let second = random.hash_one((index, 1u8));
                let word = |bits: u64| WORDS[(bits % WORDS.len() as u64) as usize];
                match self {
                    Self::Strings | Self::Custom => word(first).into(),
                    Self::Uids => uuid(first, second).into(),
                    Self::Numbers => ((first % 999_999_999) + 1).to_string().into(),
                    Self::Usernames => {
                        format!("{}.{}{}", word(first), word(second), first % 100).into()
                    }
                }
            })
            .collect()
    }
}

fn uuid(first: u64, second: u64) -> String {
    let a = (first >> 32) as u32;
    let b = (first >> 16) as u16;
    let c = (first as u16 & 0x0fff) | 0x4000;
    let d = ((second >> 48) as u16 & 0x3fff) | 0x8000;
    let e = second & 0x0000_ffff_ffff_ffff;
    format!("{a:08x}-{b:04x}-{c:04x}-{d:04x}-{e:012x}")
}

struct ColorGenerator {
    source: TokenSource,
    count: usize,
    show_tokens: bool,
    tokens: Vec<SharedString>,
    editor: Entity<TextInputState>,
}

impl ColorGenerator {
    fn new(cx: &mut Context<Self>) -> Self {
        let source = TokenSource::Strings;
        let count = 20;
        let tokens = source.tokens(count, "");
        let value = tokens.join("\n");
        Self {
            source,
            count,
            show_tokens: false,
            tokens,
            editor: cx.new(|cx| TextInputState::new(cx, value)),
        }
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.tokens = self.source.tokens(self.count, self.editor.read(cx).value());
        if self.source != TokenSource::Custom {
            let text = self.tokens.join("\n");
            self.editor
                .update(cx, |editor, cx| editor.set_value(text, cx));
        }
        cx.notify();
    }

    fn select_source(&mut self, source: TokenSource, cx: &mut Context<Self>) {
        if source == self.source {
            return;
        }
        if source == TokenSource::Custom {
            let text = self.tokens.join("\n");
            self.editor
                .update(cx, |editor, cx| editor.set_value(text, cx));
            self.show_tokens = true;
        }
        self.source = source;
        self.refresh(cx);
    }

    fn controls(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let rtl = direction(cx).is_rtl();
        let custom = self.source == TokenSource::Custom;
        let group = || v_flex().w_full().max_w(px(200.0));
        let source = Select::new("color-generator-source")
            .width(SelectWidth::Fixed(px(200.0)))
            .match_popup_width()
            .value([self.source.option().0])
            .options(TokenSource::ALL.map(|option| {
                let (value, label) = option.option();
                SelectOption::new(value, label)
            }))
            .on_change(cx.listener(|this, value: &[SharedString], _, cx| {
                if let Some(source) = TokenSource::ALL.into_iter().find(|source| {
                    value
                        .first()
                        .is_some_and(|value| value.as_ref() == source.option().0)
                }) {
                    this.select_source(source, cx);
                }
            }));
        let range_colors = RANGE_PALETTE.theme(cx.theme().mode).color;
        let count = Slider::new("color-generator-count")
            .min(5.0)
            .max(50.0)
            .step(1.0)
            .marks(0)
            .value(self.count as f32)
            .size(SliderSize::S)
            .style_overrides(SliderStyleOverrides {
                rail_height: Some(px(8.0)),
                rail_inset: Some(px(2.0)),
                rail_background: Some(range_colors.base_generic.into()),
                rail_border: Some(range_colors.line_generic.into()),
                fill_background: Some(range_colors.base_brand.into()),
                fill_border: Some(range_colors.line_brand.into()),
                thumb_diameter: Some(px(16.0)),
                thumb_background: Some(range_colors.base_brand.into()),
                thumb_border_width: Some(Pixels::ZERO),
            })
            .tooltip_display(SliderTooltipDisplay::Off)
            .rtl(rtl)
            .on_change(
                cx.listener(|this, value: &gravity_uikit::SliderValue, _, cx| {
                    this.count = value.end() as usize;
                    this.refresh(cx);
                }),
            );
        let editor = TextArea::new("color-generator-tokens", self.editor.clone())
            .read_only(!custom)
            .when(custom, |editor| {
                editor.placeholder("Enter custom tokens, one per line...")
            })
            .on_change(cx.listener(|this, value: &str, _, cx| {
                this.tokens = this.source.tokens(this.count, value);
                cx.notify();
            }));
        let owner = cx.weak_entity();
        let show_tokens = Switch::new("color-generator-show-tokens")
            .label("Show Tokens List")
            .checked(self.show_tokens)
            .on_change(move |show, _, cx| {
                let _ = owner.update(cx, |story, cx| {
                    story.show_tokens = show;
                    cx.notify();
                });
            });
        Card::new("color-generator-controls").w_full().child(
            v_flex()
                .w_full()
                .p(spacing::X4)
                .gap(spacing::X3)
                .when(rtl, |controls| controls.items_end().text_right())
                .child(
                    group()
                        .gap(px(2.0))
                        .child(
                            Text::new("Token Source:")
                                .variant(TextVariant::Body2)
                                .weight(FontWeight::SEMIBOLD),
                        )
                        .child(source),
                )
                .child(
                    group()
                        .gap(px(2.0))
                        .child(
                            Text::new(format!("Token Count: {}", self.count))
                                .variant(TextVariant::Body2),
                        )
                        .child(
                            v_flex()
                                .relative()
                                .h(px(20.0))
                                .justify_center()
                                .when_else(
                                    rtl,
                                    |range| range.right(spacing::HALF),
                                    |range| range.left(spacing::HALF),
                                )
                                .child(count),
                        ),
                )
                .when(!custom, |controls| {
                    controls.child(
                        group()
                            .when_else(rtl, Styled::items_end, Styled::items_start)
                            .pt(spacing::X2)
                            .child(
                                Button::new("color-generator-regenerate")
                                    .label("Regenerate Tokens")
                                    .view(ButtonView::Outlined)
                                    .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
                            ),
                    )
                })
                .child(group().child(show_tokens))
                .when(custom || self.show_tokens, |controls| {
                    controls.child(div().w_full().child(editor))
                }),
        )
    }
}

impl Render for ColorGenerator {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let rtl = direction(cx).is_rtl();
        let controls = self.controls(cx);
        let samples: Vec<_> = self
            .tokens
            .iter()
            .map(|token| (token, ColorSample::generate(token, theme.mode.is_dark())))
            .collect();
        let mut story = v_flex()
            .w_full()
            .child(div().px(spacing::X6).mb(spacing::X8).child(controls));
        for treatment in Treatment::ALL {
            let mut group = h_flex()
                .flex_wrap()
                .gap(px(10.0))
                .px(spacing::X2)
                .py(spacing::X3)
                .when(rtl, Styled::flex_row_reverse);
            for (index, (token, sample)) in samples.iter().enumerate() {
                group = group.child(treatment.avatar(
                    index,
                    (*token).clone(),
                    *sample,
                    &theme,
                    window,
                    cx,
                ));
            }
            story = story
                .child(
                    div()
                        .when(treatment != Treatment::Normal, |label| label.mt(px(16.18)))
                        .mb(px(16.18))
                        .text_size(px(19.5))
                        .line_height(px(18.0))
                        .font_weight(FontWeight::BOLD)
                        .when(rtl, Styled::text_right)
                        .child(treatment.label()),
                )
                .child(group);
        }
        story
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Treatment {
    Normal,
    Outlined,
    Filled,
}

impl Treatment {
    const ALL: [Self; 3] = [Self::Normal, Self::Outlined, Self::Filled];

    fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Outlined => "Outlined",
            Self::Filled => "Filled",
        }
    }

    fn avatar(
        self,
        index: usize,
        token: SharedString,
        sample: ColorSample,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let mut initials = [0u16; 2];
        let mut count = 0;
        for (output, character) in initials.iter_mut().zip(token.encode_utf16()) {
            *output = character;
            count += 1;
        }
        let avatar = Avatar::text(String::from_utf16_lossy(&initials[..count])).size(AvatarSize::L);
        let color = sample.rgba();
        let avatar = match self {
            Self::Normal => avatar
                .text_color(color)
                .background_color(Rgba { a: 0.1, ..color }),
            Self::Outlined => avatar
                .text_color(color)
                .border_color(color)
                .background_color(Hsla::transparent_black()),
            Self::Filled => avatar
                .text_color(theme.color.text_inverted_primary)
                .background_color(color),
        };
        let id = format!("generated-color-{}-{index}", self.label());
        let trigger_id = ElementId::Name(format!("{id}-trigger").into());
        let focus = keyed_focus_handle(trigger_id.clone(), window, cx)
            .0
            .tab_stop(true);
        Popover::new(id)
            .trigger_mode(PopoverTrigger::Click)
            .click_after_release()
            .enable_safe_polygon(true)
            .focus_on_activation(false)
            .arrow(true)
            .placement(PopupPlacement::Top)
            .width(px(324.0))
            .trigger(keyboard_focus_ring(
                div()
                    .id(trigger_id)
                    .rounded_full()
                    .cursor_pointer()
                    .track_focus(&focus)
                    .child(avatar),
                &focus,
                theme.color.line_focus,
                spacing::HALF,
                window,
                cx,
            ))
            .content(move |window, cx| {
                self.details(&token, sample, window, cx.theme())
                    .into_any_element()
            })
    }

    fn contrast(self, sample: ColorSample, theme: &Theme) -> ([u8; 3], [u8; 3]) {
        let page = channels(theme.color.base_background);
        match self {
            Self::Normal => (sample.rgb, blend(sample.rgb, page, 0.1)),
            Self::Outlined => (sample.rgb, page),
            Self::Filled => {
                let color = theme.color.text_inverted_primary;
                let opacity = (f64::from(color.a) * 1000.0).round() / 1000.0;
                (blend(channels(color), sample.rgb, opacity), sample.rgb)
            }
        }
    }

    fn details(
        self,
        token: &SharedString,
        sample: ColorSample,
        window: &Window,
        theme: &Theme,
    ) -> AnyElement {
        let hue = sample.hue();
        let [r, g, b] = sample.rgb;
        let (front, back) = self.contrast(sample, theme);
        let mut content = v_flex()
            .id("color-info-content")
            .w_full()
            .max_h(window.viewport_size().height * 0.8)
            .overflow_y_scroll()
            .p(spacing::X3)
            .gap(spacing::X3)
            .child(
                h_flex()
                    .items_center()
                    .justify_between()
                    .gap(spacing::X2)
                    .child(Text::new("Color Information").variant(TextVariant::Subheader3))
                    .child(
                        div()
                            .size(px(26.0))
                            .rounded(theme.radius.m)
                            .border_1()
                            .border_color(theme.color.line_generic)
                            .bg(sample.rgba()),
                    ),
            )
            .child(
                v_flex().gap(spacing::X2).children(
                    [
                        ("Source string:", token.to_string()),
                        ("Hash:", sample.hash.to_string()),
                        (
                            "OKLCH:",
                            format!("oklch({}.0% {}.0% {hue}°)", sample.lightness, sample.chroma),
                        ),
                        ("RGB:", format!("rgb({r}, {g}, {b})")),
                        ("HEX:", hex(sample.rgb)),
                        (
                            "WCAG contrast:",
                            format!(
                                "{} ({} / {})",
                                contrast_ratio(front, back),
                                hex(front),
                                hex(back)
                            ),
                        ),
                    ]
                    .map(|(label, value)| {
                        v_flex()
                            .gap(spacing::X1)
                            .child(
                                Text::new(label)
                                    .variant(TextVariant::Body2)
                                    .weight(FontWeight::SEMIBOLD),
                            )
                            .child(
                                div()
                                    .rounded(theme.radius.xs)
                                    .border_1()
                                    .border_color(theme.color.line_generic)
                                    .bg(theme.color.base_generic)
                                    .px(spacing::X2)
                                    .py(spacing::X1)
                                    .child(
                                        Text::new(value)
                                            .variant(TextVariant::Code1)
                                            .word_break(TextWordBreak::BreakAll),
                                    ),
                            )
                    }),
                ),
            )
            .child(
                v_flex()
                    .pt(spacing::X2)
                    .gap(spacing::X1)
                    .border_t_1()
                    .border_color(theme.color.line_generic)
                    .child(
                        Text::new(format!(
                            "L: {}.0% • C: {}.0% • H: {hue}°",
                            sample.lightness, sample.chroma
                        ))
                        .variant(TextVariant::Caption2)
                        .color(TextColor::Secondary),
                    )
                    .child(
                        Text::new(format!("RGB: {r}, {g}, {b}"))
                            .variant(TextVariant::Caption2)
                            .color(TextColor::Secondary),
                    ),
            );
        content.style().restrict_scroll_to_axis = Some(true);
        content.into_any_element()
    }
}

#[derive(Clone, Copy)]
struct ColorSample {
    hash: i32,
    hue: f64,
    lightness: u32,
    chroma: u32,
    rgb: [u8; 3],
}

impl ColorSample {
    fn generate(token: &str, dark: bool) -> Self {
        let hash = token_hash(token);
        let hue = f64::from((hash as i32).unsigned_abs() % 36000) / 100.0;
        let (lightness_base, chroma_base) = if dark { (75, 12) } else { (55, 20) };
        let lightness = lightness_base + mix_hash(hash ^ 0x9e37_79b9) % 6;
        let chroma = chroma_base + mix_hash(hash) % 6;
        Self {
            hash: hash as i32,
            hue,
            lightness,
            chroma,
            rgb: oklch_rgb(f64::from(lightness) / 100.0, f64::from(chroma) / 100.0, hue),
        }
    }

    fn rgba(self) -> Rgba {
        let [r, g, b] = self.rgb.map(|channel| f32::from(channel) / 255.0);
        Rgba { r, g, b, a: 1.0 }
    }

    fn hue(self) -> String {
        let hue = self.hue;
        let rounded = if hue.fract() == 0.25 {
            hue.next_up()
        } else {
            hue
        };
        format!("{rounded:.1}")
    }
}

fn token_hash(token: &str) -> u32 {
    let utf16 = token.encode_utf16();
    let start = (0x811c_9dc5_u32 ^ utf16.clone().count() as u32).wrapping_mul(0x0100_0193);
    let hash = utf16.fold(start, |hash, unit| {
        (hash ^ u32::from(unit)).wrapping_mul(0x0100_0193)
    });
    let hash = mix_hash(hash).wrapping_mul(0x27d4_eb2d);
    hash ^ (hash >> 15)
}

fn mix_hash(mut hash: u32) -> u32 {
    hash = (hash ^ (hash >> 16)).wrapping_mul(0x85eb_ca6b);
    hash = (hash ^ (hash >> 13)).wrapping_mul(0xc2b2_ae35);
    hash ^ (hash >> 16)
}

fn oklch_rgb(l: f64, c: f64, h: f64) -> [u8; 3] {
    let h = h * std::f64::consts::PI / 180.0;
    let a = c * h.cos();
    let b = c * h.sin();
    let cube = |x| x * x * x;
    let lms_l = cube(l + 0.3963377774 * a + 0.2158037573 * b);
    let lms_m = cube(l - 0.1055613458 * a - 0.0638541728 * b);
    let lms_s = cube(l - 0.0894841775 * a - 1.291485548 * b);
    [
        4.0767416621 * lms_l - 3.3077115913 * lms_m + 0.2309699292 * lms_s,
        -1.2684380046 * lms_l + 2.6097574011 * lms_m - 0.3413193965 * lms_s,
        -0.0041960863 * lms_l - 0.7034186147 * lms_m + 1.707614701 * lms_s,
    ]
    .map(|channel| {
        let srgb = if channel <= 0.0031308 {
            channel * 12.92
        } else {
            1.055 * channel.powf(1.0 / 2.4) - 0.055
        };
        (srgb * 255.0).round() as u8
    })
}

fn channels(color: Rgba) -> [u8; 3] {
    [color.r, color.g, color.b].map(|component| (component * 255.0).round() as u8)
}

fn blend(foreground: [u8; 3], background: [u8; 3], alpha: f64) -> [u8; 3] {
    std::array::from_fn(|i| {
        let front = f64::from(foreground[i]);
        (front + (f64::from(background[i]) - front) * (1.0 - alpha)).round() as u8
    })
}

fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn contrast_ratio(foreground: [u8; 3], background: [u8; 3]) -> f64 {
    let luminance = |color: [u8; 3]| {
        let [r, g, b] = color.map(|channel| {
            let value = f64::from(channel) / 255.0;
            if value <= 0.03928 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        });
        r * 0.2126 + g * 0.7152 + b * 0.0722
    };
    let front = luminance(foreground);
    let back = luminance(background);
    (100.0 * (front.max(back) + 0.05) / (front.min(back) + 0.05)).round() / 100.0
}

pub(super) fn example(_: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("story-hook-color-generator", cx, |_, cx| {
        ColorGenerator::new(cx)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_and_contrast_match_the_pinned_popover() {
        for (theme, expected, ratios) in [
            (Theme::light(), [183, 81, 0], [4.38, 5.01, 5.01]),
            (Theme::dark(), [226, 160, 30], [6.16, 7.33, 8.35]),
        ] {
            let sample = ColorSample::generate("user_123", theme.mode.is_dark());
            assert_eq!(sample.hash, 509155716);
            assert_eq!(sample.rgb, expected);
            for (treatment, ratio) in Treatment::ALL.into_iter().zip(ratios) {
                let (front, back) = treatment.contrast(sample, &theme);
                assert_eq!(contrast_ratio(front, back), ratio);
            }
        }
    }
}
