use std::{
    collections::HashMap,
    fmt::Write as _,
    hash::{BuildHasher, RandomState},
};

use gpui::{
    App, Context, Div, Hsla, IntoElement, Render, SharedString, Window, div, prelude::*, px, rgb,
};
use gravity_uikit::{
    Button, ButtonSize, ButtonView, Card, CardTheme, CardView, Checkbox, CheckboxSize,
    ClipboardButton, IconName, Link, Loader, LoaderSize, Radio, RadioSize, Spin, Switch, TabItem,
    Table, TableCell, TableColumn, TableRow, Tabs, TabsOverflow, ThemeProvider,
    prelude::*,
    theme::{Shadows, direction},
};

use super::{ExampleInfo, initial_brand_seed};

pub const EXAMPLES: &[ExampleInfo] = &[ExampleInfo {
    id: "example",
    title: "Example",
}];

const LINK_SAMPLE: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.";
const ROWS: [[&str; 3]; 3] = [
    ["Alice", "20", "Designer"],
    ["Bob", "22", "Engineer"],
    ["Eve", "21", "Florist"],
];
const EXPORT_TOKENS: [&str; 9] = [
    "base-brand",
    "base-brand-hover",
    "base-selection",
    "base-selection-hover",
    "line-brand",
    "text-brand",
    "text-brand-heavy",
    "text-link",
    "text-link-hover",
];

type Channels = [f64; 3];

struct BrandScale {
    seed: Channels,
    samples: HashMap<u16, Channels>,
}

impl BrandScale {
    fn sample(&mut self, t: f64) -> Channels {
        let key = (t * 10000.0) as u16;
        *self.samples.entry(key).or_insert_with(|| {
            let (from, to, t) = if t <= 0.5 {
                ([255.0; 3], self.seed, t * 2.0)
            } else {
                (self.seed, [51.0; 3], (t - 0.5) * 2.0)
            };
            std::array::from_fn(|index| from[index] + (to[index] - from[index]) * t)
        })
    }

    fn correct_lightness(&mut self, fraction: f64, white: f64, gray: f64) -> Channels {
        let ideal = white + (gray - white) * fraction;
        let (mut lower, mut upper, mut t) = (0.0, 1.0, fraction);
        for _ in 0..20 {
            let actual = lightness(self.sample(t));
            if (actual - ideal).abs() <= 0.01 {
                break;
            }
            if actual > ideal {
                lower = t;
            } else {
                upper = t;
            }
            t = (lower + upper) * 0.5;
        }
        self.sample(t)
    }
}

fn lightness(channels: Channels) -> f64 {
    let [r, g, b] = channels.map(|component| {
        let value = component / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    });
    let luminance = 0.21267285140562253 * r + 0.715152155287818 * g + 0.07217499330655958 * b;
    if luminance > 216.0 / 24389.0 {
        116.0 * luminance.powf(1.0 / 3.0) - 16.0
    } else {
        24389.0 / 27.0 * luminance
    }
}

fn brand_palette(seed: u32) -> [u32; 16] {
    let mut scale = BrandScale {
        seed: [16, 8, 0].map(|offset| f64::from((seed >> offset) & 0xff)),
        samples: HashMap::new(),
    };
    let white = lightness(scale.sample(0.0));
    let gray = lightness(scale.sample(1.0));
    std::array::from_fn(|index| {
        scale
            .correct_lightness((index + 1) as f64 / 17.0, white, gray)
            .into_iter()
            .fold(0, |hex, component| (hex << 8) | component.round() as u32)
    })
}

fn theme_values(palette: &[u32; 16], mode: ThemeMode) -> [u32; 9] {
    let contrast = |index| if mode.is_dark() { 15 - index } else { index };
    [
        7,
        8,
        contrast(0),
        contrast(1),
        7,
        contrast(10),
        contrast(12),
        contrast(10),
        contrast(12),
    ]
    .map(|index| palette[index])
}

fn css_values(values: [u32; 9], mode: ThemeMode) -> String {
    let mode = match mode {
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
        ThemeMode::LightHighContrast => "light-hc",
        ThemeMode::DarkHighContrast => "dark-hc",
    };
    let mut css = format!(".g-root_theme_{mode} {{\n");
    for (token, value) in EXPORT_TOKENS.into_iter().zip(values) {
        let _ = writeln!(css, "    --g-color-{token}: #{value:06x};");
    }
    css.push('}');
    css
}

fn preview_theme(mut theme: Theme, values: [u32; 9]) -> Theme {
    let [
        base_brand,
        base_brand_hover,
        base_selection,
        base_selection_hover,
        line_brand,
        text_brand,
        text_brand_heavy,
        text_link,
        text_link_hover,
    ] = values.map(rgb);
    let colors = &mut theme.color;
    colors.base_brand = base_brand;
    colors.base_brand_hover = base_brand_hover;
    colors.base_selection = base_selection;
    colors.base_selection_hover = base_selection_hover;
    colors.line_brand = line_brand;
    colors.text_brand = text_brand;
    colors.text_brand_heavy = text_brand_heavy;
    colors.text_link = text_link;
    colors.text_link_hover = text_link_hover;
    theme.shadows.focus_ring_brand = Shadows::new(colors).focus_ring_brand;
    theme
}

struct BrandingExample {
    mode: ThemeMode,
    seed: u32,
    palette: [u32; 16],
    switch: bool,
    checkbox: bool,
    tab: SharedString,
    selected: [bool; 3],
}

impl BrandingExample {
    fn new(mode: ThemeMode) -> Self {
        let seed = initial_brand_seed();
        Self {
            mode,
            seed,
            palette: brand_palette(seed),
            switch: true,
            checkbox: true,
            tab: "overview".into(),
            selected: [false, true, false],
        }
    }

    fn regenerate(&mut self) {
        let next = RandomState::new().hash_one(self.seed) as u32 & 0xffffff;
        self.seed = if next == self.seed {
            (next + 1) & 0xffffff
        } else {
            next
        };
        self.palette = brand_palette(self.seed);
    }

    fn table(&self, theme: &Theme, cx: &mut Context<Self>) -> Table {
        let checked = self.selected.iter().all(|selected| *selected);
        let all_rows = cx.weak_entity();
        let selection = Checkbox::new("branding-table-all")
            .size(CheckboxSize::L)
            .checked(checked)
            .indeterminate(!checked && self.selected.contains(&true))
            .on_change(move |checked, _, cx| {
                let _ = all_rows.update(cx, |this, cx| {
                    this.selected.fill(checked);
                    cx.notify();
                });
            });
        let font_size = theme.typography.body_2.font_size;
        let cell_text = move |label: &'static str| {
            div()
                .text_size(font_size)
                .line_height(px(18.0))
                .child(label)
        };
        let rows = ROWS.into_iter().enumerate().map(|(index, columns)| {
            let row = cx.weak_entity();
            let selection = Checkbox::new(format!("branding-row-{index}"))
                .size(CheckboxSize::L)
                .checked(self.selected[index])
                .on_change(move |checked, _, cx| {
                    let _ = row.update(cx, |this, cx| {
                        this.selected[index] = checked;
                        cx.notify();
                    });
                });
            TableRow::new(columns[0])
                .interactive(true)
                .selected(self.selected[index])
                .cells(
                    std::iter::once(TableCell::element(selection))
                        .chain(columns.map(|label| TableCell::element(cell_text(label)))),
                )
        });

        Table::new("branding-table")
            .columns(
                [
                    ("", 37.0),
                    ("Name", 58.39),
                    ("Age", 44.95),
                    ("Occupation", 103.84),
                ]
                .map(|(label, width)| TableColumn::new(label).width(px(width))),
            )
            .header_cell(0, selection)
            .header_cell(1, cell_text("Name"))
            .header_cell(2, cell_text("Age"))
            .header_cell(3, cell_text("Occupation"))
            .fit_columns(true)
            .rows(rows)
            .on_row_click(|_, _, _| {})
    }

    fn preview(&self, theme: Theme, rtl: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let links = div()
            .flex()
            .flex_wrap()
            .gap_x(px(3.5))
            .w_full()
            .max_w(px(300.0))
            .when(rtl, Styled::justify_end)
            .text_variant(TextVariant::Body2, &theme)
            .children(LINK_SAMPLE.split_whitespace().map(|word| {
                if matches!(word, "consectetur" | "nostrud") {
                    Link::new(format!("branding-{word}"))
                        .content(word)
                        .on_click(|_, _, _| {})
                        .into_any_element()
                } else {
                    word.into_any_element()
                }
            }));
        let buttons = controls(rtl)
            .child(
                Button::new("branding-action")
                    .view(ButtonView::Action)
                    .label("Action"),
            )
            .child(
                Button::new("branding-loading")
                    .view(ButtonView::Action)
                    .label("Loading")
                    .loading(true),
            )
            .child(
                Button::new("branding-selected")
                    .label("Selected")
                    .selected(true),
            );
        let change_switch = cx.weak_entity();
        let change_checkbox = cx.weak_entity();
        let form_controls = controls(rtl)
            .min_h(px(24.0))
            .child(
                Switch::new("branding-switch")
                    .checked(self.switch)
                    .on_change(move |checked, _, cx| {
                        let _ = change_switch.update(cx, |this, cx| {
                            this.switch = checked;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Checkbox::new("branding-checkbox")
                    .size(CheckboxSize::L)
                    .checked(self.checkbox)
                    .on_change(move |checked, _, cx| {
                        let _ = change_checkbox.update(cx, |this, cx| {
                            this.checkbox = checked;
                            cx.notify();
                        });
                    }),
            )
            .child(
                Radio::new("branding-radio")
                    .size(RadioSize::L)
                    .default_checked(true),
            );
        let async_state = controls(rtl)
            .child(Loader::new("branding-loader").size(LoaderSize::M))
            .child(Spin::new("branding-spin"));
        let tabs = Tabs::new("branding-tabs")
            .items([
                TabItem::new("overview", "Overview"),
                TabItem::new("settings", "Settings"),
            ])
            .overflow(TabsOverflow::Scroll)
            .active(self.tab.clone())
            .on_change(cx.listener(|this, tab: &SharedString, _, cx| {
                this.tab = tab.clone();
                cx.notify();
            }));
        let table = self.table(&theme, cx);
        ThemeProvider::new(theme)
            .id("branding-preview")
            .bg(Hsla::transparent_black())
            .w_full()
            .flex()
            .flex_col()
            .gap(px(40.0))
            .child(preview_row("Links", rtl, links))
            .child(preview_row("Buttons", rtl, buttons))
            .child(preview_row("Form Controls", rtl, form_controls))
            .child(preview_row("Async State", rtl, async_state))
            .child(preview_row("Tabs", rtl, div().w(px(134.0)).child(tabs)))
            .child(preview_row("Table", rtl, table))
    }
}

fn controls(rtl: bool) -> Div {
    h_flex()
        .items_center()
        .gap(px(24.0))
        .when(rtl, Styled::flex_row_reverse)
}

fn preview_row(label: &'static str, rtl: bool, body: impl IntoElement) -> Div {
    h_flex()
        .items_start()
        .gap(px(40.0))
        .when(rtl, Styled::flex_row_reverse)
        .child(
            div()
                .w(px(113.515625))
                .flex_shrink_0()
                .when(rtl, Styled::text_right)
                .child(Text::new(label).variant(TextVariant::Body3)),
        )
        .child(div().flex_1().min_w_0().child(body))
}

fn title(label: &'static str, rtl: bool) -> impl IntoElement {
    div()
        .w_full()
        .when(rtl, Styled::text_right)
        .mb(px(16.0))
        .child(Text::new(label).variant(TextVariant::Display1))
}

impl Render for BrandingExample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        if self.mode != theme.mode {
            self.mode = theme.mode;
            self.seed = initial_brand_seed();
            self.palette = brand_palette(self.seed);
        }
        let rtl = direction(cx).is_rtl();
        let values = theme_values(&self.palette, theme.mode);
        let css = css_values(values, theme.mode);

        let swatches = h_flex()
            .gap(px(10.0))
            .flex_shrink_0()
            .when(rtl, Styled::flex_row_reverse)
            .children(self.palette[1..15].iter().copied().map(|color| {
                div()
                    .size(px(28.0))
                    .rounded(px(5.0))
                    .border_2()
                    .border_color(theme.color.line_generic)
                    .child(div().size_full().rounded(px(3.0)).bg(rgb(color)))
            }));
        let palette = h_flex()
            .items_center()
            .gap(px(40.0))
            .when(rtl, |row| row.flex_row_reverse().pr(px(10.0)))
            .when(!rtl, |row| row.pl(px(10.0)))
            .child(
                Button::icon("branding-regenerate-colors", IconName::ArrowsRotateRight)
                    .view(ButtonView::Outlined)
                    .size(ButtonSize::Xl)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.regenerate();
                        cx.notify();
                    })),
            )
            .child(swatches);
        let result = Card::new("branding-result")
            .view(CardView::Filled)
            .theme(CardTheme::Normal)
            .w(px(500.0))
            .p(px(16.0))
            .child(Text::new(css.clone()).variant(TextVariant::Code1))
            .child(
                div()
                    .absolute()
                    .top(px(12.0))
                    .when(rtl, |copy| copy.left(px(12.0)))
                    .when(!rtl, |copy| copy.right(px(12.0)))
                    .child(
                        ClipboardButton::new("branding-copy", css)
                            .size(ButtonSize::Xs)
                            .automatic_feedback(),
                    ),
            );

        v_flex()
            .w_full()
            .child(title("Palette", rtl))
            .child(palette)
            .child(div().mt(px(32.0)).child(title("Preview", rtl)))
            .child(self.preview(preview_theme(theme, values), rtl, cx))
            .child(div().mt(px(32.0)).child(title("Result Code", rtl)))
            .child(result)
    }
}

pub fn example(_: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let mode = cx.theme().mode;
    window.use_keyed_state("branding-example", cx, |_, _| BrandingExample::new(mode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_brand_scale_and_css_match_the_pinned_example() {
        let palette = brand_palette(0xffbe5c);
        assert_eq!(
            palette,
            [
                0xfff0d9, 0xffe0b2, 0xffd089, 0xffbf5e, 0xefb359, 0xdea755, 0xcd9c52, 0xbd914f,
                0xac864b, 0x9c7b48, 0x8d7045, 0x7d6542, 0x6e5b3f, 0x5f513c, 0x504739, 0x413d36,
            ]
        );
        assert_eq!(
            css_values(theme_values(&palette, ThemeMode::Dark), ThemeMode::Dark),
            ".g-root_theme_dark {\n    --g-color-base-brand: #bd914f;\n    --g-color-base-brand-hover: #ac864b;\n    --g-color-base-selection: #413d36;\n    --g-color-base-selection-hover: #504739;\n    --g-color-line-brand: #bd914f;\n    --g-color-text-brand: #dea755;\n    --g-color-text-brand-heavy: #ffbf5e;\n    --g-color-text-link: #dea755;\n    --g-color-text-link-hover: #ffbf5e;\n}"
        );
    }
}
