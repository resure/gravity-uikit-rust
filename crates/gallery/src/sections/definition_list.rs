//! Gravity UI's horizontal, responsive and vertical DefinitionList stories.

use gpui::{
    App, FontWeight, HighlightStyle, InteractiveText, IntoElement, StyledText, TextAlign,
    UnderlineStyle, Window, div, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::direction;
use gravity_uikit::{
    Avatar, AvatarTheme, DefinitionList, DefinitionListDirection, DefinitionListItem, Label, Link,
    User, UserSize,
};

use super::ExampleInfo;

const DESCRIPTION: &str = "The HTML <dl> element represents a description list. The element encloses a list of groups of terms (specified using the <dt> element) and descriptions (provided by <dd> elements). Common uses for this element are to implement a glossary or to display metadata (a list of key-value pairs)";
const LONG_URL: &str = "https://example.com/long-long/like/beyond/the/farthest/lands/long/path/to/handle?and=some&list=of&query=parameters&that=is&overcomplicated=maybe&with=some&token=inside&not=really&readable=but&sometimes=useful";

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "responsive-list",
        title: "Responsive List",
    },
    ExampleInfo {
        id: "vertical-list",
        title: "Vertical List",
    },
];

pub fn example(id: &'static str, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let list = DefinitionList::new()
        .id(format!("story-definition-list-{id}"))
        .items(story_items(cx));
    match id {
        "default" => list.content_max_width(px(480.0)),
        "responsive-list" => list.responsive(true),
        "vertical-list" => list.direction(DefinitionListDirection::Vertical),
        _ => unreachable!(),
    }
}

fn story_items(cx: &App) -> [DefinitionListItem; 24] {
    let strong_value = || div().font_weight(FontWeight::BOLD).child("value");
    let url_term = "String long value without whitespace";
    let long_term = "String long looooooooooooooong looooooooooooooong looooooooooooooong looooooooooooooong value without multiline and with copy icon";
    let long_key = "String value with very very very looooooooooooooong key";
    [
        item(
            Link::new("story-definition-link")
                .content("String value")
                .href("https://cloud.yandex.ru/docs"),
        )
        .content("value")
        .note("link"),
        item(darwin()).content("value"),
        item("Number value").content("2").note("This is value"),
        item("Node value").content(strong_value()),
        item("Empty value"),
        item("String value with copy")
            .content("value")
            .copy_text("value"),
        item("Number value with copy").content("2").copy_text("two"),
        item("Node value with copy")
            .content(strong_value())
            .copy_text("value"),
        item("Empty value with copy").copy_text("nothing to copy"),
        item("String value with custom title").content("value"),
        item("Number value with custom title").content("2"),
        item("Node value with custom title").content(strong_value()),
        item("Empty value with custom title"),
        item("String long value").content(DESCRIPTION),
        item("String long value with copy")
            .content(DESCRIPTION)
            .copy_text(DESCRIPTION),
        item("Number long value").content("1.2345678901234568e+79"),
        item("Node long value").content(linked_description(cx)),
        item(url_term).content(LONG_URL),
        item(long_term)
            .content(LONG_URL)
            .copy_text(LONG_URL)
            .note("This is multiline value"),
        item("String value with tooltip")
            .content("value")
            .note("This is simple string value"),
        item(long_key).content("value"),
        item("String value with very very very looooooooooooooong key and tooltip")
            .content("value")
            .note("This is simple string value"),
        item("Avatar with tooltip")
            .content(darwin())
            .copy_text(DESCRIPTION)
            .note("This is avatar"),
        item("Label").content(Label::new("story-definition-label").content("label")),
    ]
}

fn linked_description(cx: &App) -> InteractiveText {
    let description = format!("{DESCRIPTION}.");
    let span = |text: &str| {
        let start = description.find(text).unwrap();
        start..start + text.len()
    };
    let link = HighlightStyle {
        color: Some(cx.theme().color.text_link.into()),
        underline: Some(UnderlineStyle {
            color: Some(cx.theme().color.text_link.into()),
            thickness: px(1.0),
            wavy: false,
        }),
        ..Default::default()
    };
    let terms = [span("<dt>"), span("<dd>")];
    let text = StyledText::new(description.clone()).with_highlights([
        (
            span("HTML <dl>"),
            HighlightStyle {
                font_weight: Some(FontWeight::BOLD),
                ..Default::default()
            },
        ),
        (terms[0].clone(), link),
        (terms[1].clone(), link),
    ]);
    InteractiveText::new("story-definition-description", text).on_click(
        terms.into(),
        |index, _, cx| {
            cx.open_url(
                [
                    "https://developer.mozilla.org/en-US/docs/Web/HTML/Element/dt",
                    "https://developer.mozilla.org/en-US/docs/Web/HTML/Element/dd",
                ][index],
            )
        },
    )
}

fn block(title: &'static str, rtl: bool, children: impl IntoElement) -> gpui::Div {
    v_flex()
        .min_w_0()
        .gap(px(8.0))
        .child(
            Text::new(title)
                .variant(TextVariant::Caption2)
                .color(TextColor::Hint)
                .when(rtl, |text| text.align(TextAlign::Right)),
        )
        .child(children)
}

fn item(name: impl IntoElement) -> DefinitionListItem {
    DefinitionListItem::new(name)
}

fn darwin() -> User {
    User::new()
        .name("Charles Darwin")
        .description("Adventurer")
        .avatar(Avatar::text("Charles Darwin").theme(AvatarTheme::Brand))
        .size(UserSize::Xl)
}

pub fn section(_: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let horizontal = DefinitionList::new()
        .content_max_width(px(480.0))
        .item(
            item(Link::new("dl-link").child("String value"))
                .content("value")
                .note("link"),
        )
        .item(item(darwin()).content("value"))
        .item(item("Number value").content("2").note("This is value"))
        .item(item("Node value").content(div().font_weight(FontWeight::BOLD).child("value")))
        .item(item("Empty value"))
        .item(
            item("String value with copy")
                .content("value")
                .copy_text("value")
                .id("dl-copy"),
        )
        .item(
            item("Number value with copy")
                .content("2")
                .copy_text("two")
                .id("dl-copy-number"),
        )
        .item(item("Empty value with copy").copy_text("nothing to copy"))
        .item(item("String long value").content(DESCRIPTION))
        .item(
            item("String long value without whitespace")
                .content(LONG_URL)
                .copy_text(LONG_URL),
        )
        .item(
            item("String value with tooltip")
                .content("value")
                .note_content(|_, _| {
                    div()
                        .max_w(px(220.0))
                        .child("This is simple string value")
                        .into_any_element()
                }),
        )
        .item(item("Label").content(Label::new("dl-label-value").content("label")));

    let vertical = DefinitionList::new()
        .direction(DefinitionListDirection::Vertical)
        .item(item("String value").content("value"))
        .item(item("Node value").content(div().font_weight(FontWeight::BOLD).child("value")))
        .item(
            item("String value with copy")
                .content("value")
                .copy_text("value"),
        )
        .item(
            item("String value with tooltip")
                .content("value")
                .note("This is simple string value"),
        );

    let responsive = DefinitionList::new()
        .responsive(true)
        .item(item("String value").content("value"))
        .item(
            item("String long value without whitespace")
                .content(LONG_URL)
                .copy_text(LONG_URL),
        );

    let custom_width = DefinitionList::new()
        .name_max_width(px(150.0))
        .content_max_width(px(240.0))
        .item(item("Name max width 150").content("Content max width 240"))
        .item(item("Second item").content("value"));

    v_flex()
        .gap(px(24.0))
        .child(block("Horizontal", rtl, horizontal))
        .child(block("Vertical", rtl, vertical))
        .child(
            div().flex().when(rtl, |row| row.flex_row_reverse()).child(
                block("Responsive", rtl, responsive)
                    .w(px(420.0))
                    .max_w_full(),
            ),
        )
        .child(block("Custom name/content widths", rtl, custom_width))
}
