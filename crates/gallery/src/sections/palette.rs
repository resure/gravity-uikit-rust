use gpui::{App, Axis, Div, IntoElement, Pixels, ScrollHandle, Window, canvas, prelude::*, px};

use gravity_uikit::styling::keyboard_focus_ring;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{
    ActiveTheme, IconName, Palette, PaletteOption, PaletteSize, ScrollAxes, ScrollContainerState,
    Text, TextVariant, h_flex, scroll_horizontal_on_key, v_flex,
};

use super::{ExampleInfo, indicator_story_item, indicator_story_row};

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "single-select",
        title: "Single Select",
    },
    ExampleInfo {
        id: "disabled",
        title: "Disabled",
    },
    ExampleInfo {
        id: "sizes",
        title: "Sizes",
    },
    ExampleInfo {
        id: "columns",
        title: "Columns",
    },
    ExampleInfo {
        id: "icons",
        title: "Icons",
    },
    ExampleInfo {
        id: "alphabet",
        title: "Alphabet",
    },
];

fn emoji_palette(id: &'static str) -> Palette {
    Palette::new(id)
        .accessibility_label("Emoji")
        .options(emoji_options(0))
}

fn single_palette(id: &'static str) -> Palette {
    Palette::new(id)
        .accessibility_label("Choose one emoji")
        .multiple(false)
        .options(emoji_options(0))
}

fn icon_palette(id: &'static str) -> Palette {
    Palette::new(id)
        .accessibility_label("Arrow icons")
        .options(icon_options())
}

fn alphabet_palette(id: &'static str) -> Palette {
    Palette::new(id)
        .accessibility_label("Alphabet")
        .options(alphabet_options())
}

fn disabled_story(story: Div, rtl: bool) -> Div {
    story
        .child(indicator_story_item(
            "All disabled",
            Palette::new("palette-story-disabled")
                .accessibility_label("All disabled")
                .disabled(true)
                .options(emoji_options(0)),
            rtl,
        ))
        .child(indicator_story_item(
            "Some disabled",
            Palette::new("palette-story-some-disabled")
                .accessibility_label("Some disabled")
                .options(emoji_options(5)),
            rtl,
        ))
}

fn sizes_story(story: Div, rtl: bool) -> Div {
    story.children(PaletteSize::ALL.map(|size| {
        let title = format!("Size {}", size.name());
        indicator_story_item(
            title.clone(),
            Palette::new(format!("palette-story-size-{}", size.name()))
                .accessibility_label(title)
                .size(size)
                .options(emoji_options(0)),
            rtl,
        )
    }))
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let story = indicator_story_row(rtl);
    match id {
        "default" => story.child(emoji_palette("palette-story-default")),
        "single-select" => story.child(single_palette("palette-story-single")),
        "disabled" => disabled_story(story, rtl),
        "sizes" => sizes_story(story, rtl),
        "columns" => columns_story(story, window, cx),
        "icons" => story.child(icon_palette("palette-story-icons")),
        "alphabet" => story.child(alphabet_palette("palette-story-alphabet")),
        _ => unreachable!(),
    }
}

fn palette_width(columns: usize) -> Pixels {
    (PaletteSize::M.height() + spacing::X2) * columns as f32 - spacing::X2
}

fn columns_story(story: Div, window: &mut Window, cx: &mut App) -> Div {
    let direction = direction(cx);
    let rtl = direction.is_rtl();
    let (scroll, scrollbar, focus) = window
        .use_keyed_state("palette-columns-scroll", cx, |_, cx| {
            (
                ScrollHandle::new(),
                ScrollContainerState::default(),
                cx.focus_handle(),
            )
        })
        .read(cx)
        .clone();
    let measured_width = scroll.bounds().size.width;
    let wrapping_width = if measured_width > Pixels::ZERO {
        measured_width
    } else {
        window.viewport_size().width
    };
    let palettes = story.w(wrapping_width).flex_shrink_0().children(
        [(1, "1 column"), (10, "10 columns"), (20, "20 columns")].map(|(columns, title)| {
            indicator_story_item(
                title,
                Palette::new(format!("palette-story-columns-{columns}"))
                    .accessibility_label(title)
                    .columns(columns)
                    .options(emoji_options(0)),
                rtl,
            )
            .min_w(palette_width(columns))
            .flex_shrink_0()
        }),
    );
    let measurement = scroll.clone();
    let overflowing = scroll.max_offset().x > Pixels::ZERO;
    let focus = focus.tab_stop(overflowing);
    let viewport = h_flex()
        .id("palette-columns-viewport")
        .relative()
        .w_full()
        .min_w_0()
        .when(overflowing, |viewport| {
            let scroll = scroll.clone();
            let focus = focus.clone();
            viewport
                .track_focus(&focus)
                .on_key_down(move |event, window, cx| {
                    if focus.is_focused(window) {
                        scroll_horizontal_on_key(&scroll, event, window, cx);
                    }
                })
        })
        .child(
            h_flex()
                .w_full()
                .min_w(palette_width(20))
                .flex_shrink_0()
                .when(rtl, |canvas| canvas.justify_end())
                .child(palettes),
        )
        .child(crate::viewport::focus_scroll_marker(
            &scroll,
            Axis::Horizontal,
        ))
        .child(
            canvas(
                move |_, window, cx| {
                    if measurement.bounds().size.width != measured_width {
                        window.defer(cx, |window, _| window.refresh());
                    }
                },
                |_, (), _, _| {},
            )
            .absolute()
            .size_0(),
        );
    let theme = cx.theme();
    let region = scrollbar.wrap(viewport, &scroll, ScrollAxes::Horizontal, cx);
    keyboard_focus_ring(region, &focus, theme.color.line_focus, px(-2.0), window, cx)
}

const EMOJIS: [(&str, &str); 20] = [
    ("😊", "smiling-face"),
    ("❤️", "heart"),
    ("👍", "thumbs-up"),
    ("😂", "laughing"),
    ("😍", "hearts-eyes"),
    ("😎", "cool"),
    ("😛", "tongue"),
    ("😡", "angry"),
    ("😢", "sad"),
    ("😯", "surprised"),
    ("😱", "face-screaming"),
    ("🤗", "smiling-face-with-open-hands"),
    ("🤢", "nauseated"),
    ("🤥", "lying-face"),
    ("🤩", "star-struck"),
    ("🤭", "face-with-hand-over-mouth"),
    ("🤮", "vomiting"),
    ("🥳", "partying"),
    ("🥴", "woozy"),
    ("🥶", "cold-face"),
];

const ICONS: [IconName; 15] = [
    IconName::ArrowDown,
    IconName::ArrowDownFromLine,
    IconName::ArrowDownToLine,
    IconName::ArrowDownToSquare,
    IconName::ArrowLeft,
    IconName::ArrowLeftFromLine,
    IconName::ArrowLeftToLine,
    IconName::ArrowRight,
    IconName::ArrowRightArrowLeft,
    IconName::ArrowRightFromLine,
    IconName::ArrowRightFromSquare,
    IconName::ArrowRightToLine,
    IconName::ArrowRightToSquare,
    IconName::ArrowRotateLeft,
    IconName::ArrowRotateRight,
];

fn emoji_options(disabled_count: usize) -> impl Iterator<Item = PaletteOption> {
    EMOJIS
        .iter()
        .enumerate()
        .map(move |(index, (emoji, title))| {
            PaletteOption::new(format!("value-{}", index + 1))
                .content(*emoji)
                .title(*title)
                .disabled(index < disabled_count)
        })
}

fn icon_options() -> impl Iterator<Item = PaletteOption> {
    ICONS.into_iter().map(|icon| {
        let name = format!("{icon:?}");
        PaletteOption::new(name.clone()).title(name).icon(icon)
    })
}

fn alphabet_options() -> impl Iterator<Item = PaletteOption> {
    ('A'..='Z').map(|letter| PaletteOption::new(letter.to_string()))
}

fn labelled_palette(title: impl Into<gpui::SharedString>, palette: Palette) -> impl IntoElement {
    let title = title.into();
    v_flex()
        .items_start()
        .gap(px(8.0))
        .child(Text::new(title.clone()).variant(TextVariant::Subheader1))
        .child(palette.accessibility_label(title))
}

pub fn section(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let sizes = PaletteSize::ALL.into_iter().map(|size| {
        labelled_palette(
            format!("Size {}", size.name()),
            Palette::new(format!("palette-size-{}", size.name()))
                .size(size)
                .options(emoji_options(0)),
        )
    });

    v_flex()
        .gap(px(32.0))
        .child(
            h_flex()
                .flex_wrap()
                .items_start()
                .gap(px(32.0))
                .child(labelled_palette(
                    "Default",
                    emoji_palette("palette-default"),
                ))
                .child(labelled_palette(
                    "Single Select",
                    single_palette("palette-single"),
                ))
                .child(labelled_palette("Icons", icon_palette("palette-icons")))
                .child(labelled_palette(
                    "Alphabet",
                    alphabet_palette("palette-alphabet"),
                )),
        )
        .child(
            h_flex()
                .flex_wrap()
                .items_start()
                .gap(px(32.0))
                .child(labelled_palette(
                    "All disabled",
                    Palette::new("palette-disabled")
                        .disabled(true)
                        .options(emoji_options(0)),
                ))
                .child(labelled_palette(
                    "Some disabled",
                    Palette::new("palette-some-disabled").options(emoji_options(5)),
                )),
        )
        .child(
            h_flex()
                .flex_wrap()
                .items_start()
                .gap(px(32.0))
                .children(sizes),
        )
        .child(crate::viewport::horizontal_preview(
            "palette-column-stories",
            h_flex()
                .flex_shrink_0()
                .items_start()
                .gap(px(32.0))
                .child(labelled_palette(
                    "1 column",
                    Palette::new("palette-one-column")
                        .columns(1)
                        .options(emoji_options(0)),
                ))
                .child(
                    v_flex()
                        .gap(px(32.0))
                        .child(labelled_palette(
                            "10 columns",
                            Palette::new("palette-ten-columns")
                                .columns(10)
                                .options(emoji_options(0)),
                        ))
                        .child(labelled_palette(
                            "20 columns",
                            Palette::new("palette-twenty-columns")
                                .columns(20)
                                .options(emoji_options(0)),
                        )),
                ),
        ))
}
