use std::fmt::Write as _;

use gpui::{
    App, Context, Div, Entity, IntoElement, Render, Rgba, Window, div, prelude::*, px, rgb,
};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::{Colors, direction, spacing};
use gravity_uikit::{
    Button, ButtonSize, ButtonView, Card, CardView, ClipboardButton, ColorPicker, ColorPickerSize,
    Icon, IconName, TextInput, TextInputState,
};

use super::{ExampleInfo, initial_brand_seed};
#[path = "branding_palette_color.rs"]
mod color;
use color::PaletteColor;

pub(super) const EXAMPLES: &[ExampleInfo] = &[ExampleInfo {
    id: "default",
    title: "Palette Generator",
}];

const TONE_OPACITIES: [f64; 20] = [
    0.1, 0.15, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2,
    0.15,
];

impl PaletteColor {
    fn from_rgba(Rgba { r, g, b, a }: Rgba) -> Self {
        Self {
            channels: [r, g, b].map(|channel| f64::from((channel * 255.0).round())),
            alpha: f64::from(a),
        }
    }

    fn rgba(self) -> Rgba {
        let [r, g, b] = self
            .channels
            .map(|channel| f32::from(channel.round() as u8) / 255.0);
        Rgba {
            r,
            g,
            b,
            a: self.alpha as f32,
        }
    }
}

fn theme_name(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
        ThemeMode::LightHighContrast => "light-hc",
        ThemeMode::DarkHighContrast => "dark-hc",
    }
}

fn contrast_bases(mode: ThemeMode) -> [PaletteColor; 2] {
    let light = PaletteColor::from_rgba(Colors::light().base_background);
    // PaletteGenerator.tsx defines demo-specific contrast bases independently of the page background.
    let dark = PaletteColor::from_rgba(rgb(match mode {
        ThemeMode::Light | ThemeMode::Dark => 0x2d2c33,
        ThemeMode::LightHighContrast | ThemeMode::DarkHighContrast => 0x222326,
    }));
    if mode.is_dark() {
        [dark, light]
    } else {
        [light, dark]
    }
}

struct Tone {
    step: u16,
    solid: PaletteColor,
    translucent: Option<PaletteColor>,
}

fn palette(main: PaletteColor, bases: [PaletteColor; 2]) -> impl Iterator<Item = Tone> {
    TONE_OPACITIES
        .into_iter()
        .enumerate()
        .map(move |(index, opacity)| {
            let high_contrast = index >= 10;
            Tone {
                step: (index as u16 + 1) * 50,
                solid: main.mix(bases[usize::from(high_contrast)], 1.0 - opacity),
                translucent: (!high_contrast).then_some(PaletteColor {
                    alpha: opacity,
                    ..main
                }),
            }
        })
}

fn scss(name: &str, mode: ThemeMode, tones: &[Tone]) -> String {
    let mut result = format!("@mixin g-colors-private-{name}-{} {{\n", theme_name(mode));
    for tone in tones {
        if let Some(color) = tone.translucent {
            writeln!(
                result,
                "    --g-color-private-{name}-{}: {};",
                tone.step,
                color.css()
            )
            .unwrap();
        }
    }
    result.push('\n');
    for tone in tones {
        writeln!(
            result,
            "    --g-color-private-{name}-{}-solid: {};",
            tone.step,
            tone.solid.css()
        )
        .unwrap();
    }
    result.push('}');
    result
}

struct PaletteGenerator {
    name: Entity<TextInputState>,
    main_input: Entity<TextInputState>,
    main: PaletteColor,
    bases: [PaletteColor; 2],
    theme_mode: ThemeMode,
}

#[derive(Clone, Copy)]
enum Swatch {
    Main,
    Low,
    High,
}

impl Swatch {
    fn id(self) -> &'static str {
        match self {
            Self::Main => "branding-palette-main-swatch",
            Self::Low => "branding-palette-low-swatch",
            Self::High => "branding-palette-high-swatch",
        }
    }
}

impl PaletteGenerator {
    fn picker(&self, swatch: Swatch, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let color = match swatch {
            Swatch::Main => self.main,
            Swatch::Low => self.bases[0],
            Swatch::High => self.bases[1],
        };
        let state = cx.weak_entity();
        let picker = ColorPicker::new(swatch.id())
            .compact(true)
            .size(ColorPickerSize::Xl)
            .value(color.hex())
            .with_alpha(color.alpha < 1.0)
            .on_update(move |value, _, cx| {
                let Some(color) = PaletteColor::parse(&value) else {
                    return;
                };
                let _ = state.update(cx, |story, cx| {
                    match swatch {
                        Swatch::Main => {
                            story.main = color;
                            story.main_input.update(cx, |editor, cx| {
                                editor.set_value(value.as_ref(), cx);
                            });
                        }
                        Swatch::Low => story.bases[0] = color,
                        Swatch::High => story.bases[1] = color,
                    }
                    cx.notify();
                });
            });
        div()
            .size(px(44.0))
            .flex_shrink_0()
            .rounded(px(5.0))
            .border(px(2.0))
            .border_color(theme.color.line_generic)
            .cursor_pointer()
            .child(
                h_flex()
                    .relative()
                    .size_full()
                    .items_center()
                    .justify_center()
                    .rounded(px(3.0))
                    .bg(color.rgba())
                    .child(picker)
                    .when(color.alpha < 1.0, |swatch| {
                        swatch.child(
                            div()
                                .absolute()
                                .inset_0()
                                .rounded(px(3.0))
                                .bg(theme.color.base_background.blend(color.rgba())),
                        )
                    }),
            )
    }
}

impl Render for PaletteGenerator {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let rtl = direction(cx).is_rtl();
        if self.theme_mode != theme.mode {
            self.theme_mode = theme.mode;
            self.bases = contrast_bases(theme.mode);
        }

        let state = cx.weak_entity();
        let name = TextInput::new("branding-palette-name", self.name.clone()).on_change(
            move |_, _, cx| {
                let _ = state.update(cx, |_, cx| cx.notify());
            },
        );
        let state = cx.weak_entity();
        let main_input = TextInput::new("branding-palette-main-color", self.main_input.clone())
            .on_change(move |value, _, cx| {
                if let Some(color) = PaletteColor::parse(value) {
                    let _ = state.update(cx, |story, cx| {
                        story.main = color;
                        cx.notify();
                    });
                }
            });
        let state = cx.weak_entity();
        let swap = Button::icon(
            "branding-palette-switch-bases",
            Icon::new(IconName::ArrowUpArrowDown)
                .size(px(18.0))
                .color(theme.color.text_primary),
        )
        .view(ButtonView::Outlined)
        .size(ButtonSize::L)
        .on_click(move |_, _, cx| {
            let _ = state.update(cx, |story, cx| {
                story.bases.swap(0, 1);
                cx.notify();
            });
        });

        let main = h_flex()
            .when(rtl, |row| row.flex_row_reverse())
            .items_center()
            .gap(px(10.0))
            .child(self.picker(Swatch::Main, &theme, cx))
            .child(div().flex_1().min_w_0().child(main_input));
        let low = self.picker(Swatch::Low, &theme, cx);
        let high = self.picker(Swatch::High, &theme, cx);
        let parameters = v_flex()
            .gap(px(10.0))
            .child(parameter_row("Name", 28.0, name, rtl))
            .child(parameter_row("Main Color", 44.0, main, rtl))
            .child(parameter_row("Low Contrast Base", 49.0, low, rtl))
            .child(parameter_row("", 36.0, swap, rtl))
            .child(parameter_row("High Contrast Base", 49.0, high, rtl));

        let tones: Vec<_> = palette(self.main, self.bases).collect();
        let swatches = v_flex().children(tones.iter().map(|tone| {
            h_flex()
                .when(rtl, |row| row.flex_row_reverse())
                .h(px(40.0))
                .items_center()
                .child(
                    div()
                        .w(px(44.5))
                        .when_else(
                            rtl,
                            |label| label.pl(px(10.0)),
                            |label| label.pr(px(10.0)).text_right(),
                        )
                        .child(Text::new(tone.step.to_string()).variant(TextVariant::Body2)),
                )
                .child(palette_sample(self.bases[0], tone.solid))
                .child(palette_sample(
                    self.bases[0],
                    tone.translucent.unwrap_or(self.bases[1]),
                ))
        }));
        let result = scss(self.name.read(cx).value(), theme.mode, &tones);
        let card = Card::new("branding-palette-result")
            .view(CardView::Filled)
            .relative()
            .w(px(500.0))
            .p(spacing::X4)
            .child(
                v_flex()
                    .text_variant(TextVariant::Code1, &theme)
                    .text_color(theme.color.text_primary)
                    .children(result.lines().map(|line| {
                        div()
                            .h(theme.typography.code_1.line_height)
                            .whitespace_nowrap()
                            .child(line.to_owned())
                    })),
            )
            .child(
                div()
                    .absolute()
                    .top(spacing::X3)
                    .when_else(
                        rtl,
                        |copy| copy.left(spacing::X3),
                        |copy| copy.right(spacing::X3),
                    )
                    .child(
                        ClipboardButton::new("branding-palette-export", result)
                            .size(ButtonSize::Xs)
                            .automatic_feedback(),
                    ),
            );

        v_flex()
            .w_full()
            .when_else(
                rtl,
                |story| story.items_end().text_right(),
                |story| story.items_start(),
            )
            .child(title("Parameters", false))
            .child(parameters)
            .child(title("Palette", true))
            .child(swatches)
            .child(title("Result Code", true))
            .child(card)
    }
}

fn title(label: &'static str, separate: bool) -> Div {
    div()
        .mb(spacing::X4)
        .when(separate, |title| title.mt(spacing::X8))
        .child(Text::new(label).variant(TextVariant::Display1))
}

fn parameter_row(label: &'static str, height: f32, control: impl IntoElement, rtl: bool) -> Div {
    h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .h(px(height))
        .items_center()
        .gap(spacing::X5)
        .child(
            div().w(px(158.0)).child(
                Text::new(label)
                    .variant(TextVariant::Subheader3)
                    .white_space(TextWhiteSpace::Nowrap),
            ),
        )
        .child(
            div()
                .flex()
                .when(rtl, |control| control.flex_row_reverse())
                .w(px(220.0))
                .h_full()
                .items_start()
                .child(div().w_full().child(control)),
        )
}

fn palette_sample(base: PaletteColor, overlay: PaletteColor) -> Div {
    div()
        .w(px(80.0))
        .h_full()
        .bg(base.rgba())
        .child(div().size_full().bg(overlay.rgba()))
}

pub(super) fn example(_: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let mode = cx.theme().mode;
    window.use_keyed_state("story-branding-palette-generator", cx, |_, cx| {
        let main = PaletteColor::from_rgba(rgb(initial_brand_seed()));
        PaletteGenerator {
            name: cx.new(|cx| TextInputState::new(cx, "color")),
            main_input: cx.new(|cx| TextInputState::new(cx, main.hex())),
            main,
            bases: contrast_bases(mode),
            theme_mode: mode,
        }
    })
}
