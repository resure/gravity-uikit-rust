//! Gallery section: Palette.
//!
//! Mirrors the Gravity UI Storybook "Palette" stories: the default emoji palette, all five sizes,
//! `columns`, single-select and disabled variants. Selection is controlled by the demo entity.

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Palette, PaletteOption, PaletteSize, h_flex, v_flex};

const EMOJIS: [&str; 20] = [
    "😀", "❤️", "👍", "😂", "🥰", "😎", "😘", "😍", "🥳", "😊", "🌈", "😋", "😜", "😢", "😭", "😡",
    "🤩", "😴", "😇", "😈",
];
const LETTERS: [&str; 12] = [
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L",
];

fn emoji_options() -> Vec<PaletteOption> {
    EMOJIS
        .iter()
        .map(|emoji| PaletteOption::new(*emoji))
        .collect()
}

fn letter_options() -> Vec<PaletteOption> {
    LETTERS
        .iter()
        .map(|letter| PaletteOption::new(*letter))
        .collect()
}

struct PaletteDemo {
    multiple: Vec<SharedString>,
    single: Vec<SharedString>,
    sized: Vec<SharedString>,
}

impl PaletteDemo {
    fn caption(text: &'static str, theme: &Theme) -> impl IntoElement {
        div()
            .text_variant(TextVariant::Caption2, theme)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(theme.color.text_hint)
            .child(text)
    }
}

impl Render for PaletteDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();

        let multiple_entity = cx.entity().downgrade();
        let multiple = Palette::new("palette-multiple")
            .options(emoji_options())
            .value(self.multiple.clone())
            .on_update(move |value, _window, cx| {
                let _ = multiple_entity.update(cx, |this: &mut PaletteDemo, cx| {
                    this.multiple = value;
                    cx.notify();
                });
            });

        let single_entity = cx.entity().downgrade();
        let single = Palette::new("palette-single")
            .columns(4)
            .options(letter_options())
            .multiple(false)
            .value(self.single.clone())
            .on_update(move |value, _window, cx| {
                let _ = single_entity.update(cx, |this: &mut PaletteDemo, cx| {
                    this.single = value;
                    cx.notify();
                });
            });

        let mut sizes = h_flex().items_end().gap(px(24.0));
        for size in PaletteSize::ALL {
            let options = EMOJIS[..6]
                .iter()
                .map(|emoji| PaletteOption::new(*emoji))
                .collect::<Vec<_>>();
            let entity = cx.entity().downgrade();
            sizes = sizes.child(
                v_flex()
                    .gap(px(6.0))
                    .child(Self::caption(size.name(), &theme))
                    .child(
                        Palette::new(format!("palette-size-{}", size.name()))
                            .options(options)
                            .size(size)
                            .on_update(move |value, _window, cx| {
                                let _ = entity.update(cx, |this: &mut PaletteDemo, cx| {
                                    this.sized = value;
                                    cx.notify();
                                });
                            }),
                    ),
            );
        }

        let columns_entity = cx.entity().downgrade();
        let columns = Palette::new("palette-columns")
            .columns(3)
            .options(emoji_options())
            .size(PaletteSize::L)
            .value(self.sized.clone())
            .on_update(move |value, _window, cx| {
                let _ = columns_entity.update(cx, |this: &mut PaletteDemo, cx| {
                    this.sized = value;
                    cx.notify();
                });
            });

        let disabled = Palette::new("palette-disabled")
            .options(emoji_options())
            .size(PaletteSize::M)
            .disabled(true);

        let disabled_options = Palette::new("palette-disabled-options")
            .options(
                EMOJIS[..6]
                    .iter()
                    .enumerate()
                    .map(|(index, emoji)| PaletteOption::new(*emoji).disabled(index % 2 == 0))
                    .collect::<Vec<_>>(),
            )
            .size(PaletteSize::M);

        v_flex()
            .gap(px(24.0))
            .child(
                h_flex()
                    .items_start()
                    .gap(px(48.0))
                    .child(
                        v_flex()
                            .gap(px(8.0))
                            .child(Self::caption(
                                "Multiple selection (default, columns=6)",
                                &theme,
                            ))
                            .child(multiple),
                    )
                    .child(
                        v_flex()
                            .gap(px(8.0))
                            .child(Self::caption("Single selection, columns=4", &theme))
                            .child(single),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Sizes xs / s / m / l / xl", &theme))
                    .child(sizes),
            )
            .child(
                h_flex()
                    .items_start()
                    .gap(px(48.0))
                    .child(
                        v_flex()
                            .gap(px(8.0))
                            .child(Self::caption("columns=3, size l", &theme))
                            .child(columns),
                    )
                    .child(
                        v_flex()
                            .gap(px(8.0))
                            .child(Self::caption("Disabled palette", &theme))
                            .child(disabled),
                    )
                    .child(
                        v_flex()
                            .gap(px(8.0))
                            .child(Self::caption("Disabled options", &theme))
                            .child(disabled_options),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-palette", cx, |_, _cx| PaletteDemo {
            multiple: vec!["😀".into(), "❤️".into(), "😎".into()],
            single: vec!["C".into()],
            sized: vec!["😀".into()],
        })
}
