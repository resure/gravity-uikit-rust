//! Gallery section: DefinitionList.
//!
//! Mirrors the Gravity UI Storybook "DefinitionList" stories: the horizontal list with the dotted
//! term leader, copy buttons and notes, the vertical list, the responsive mode and custom term /
//! content widths.

use gpui::{App, FontWeight, IntoElement, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    DefinitionList, DefinitionListDirection, DefinitionListItem, Label, Link, LinkView,
};

fn block(title: &'static str, children: impl IntoElement) -> gpui::Div {
    v_flex()
        .gap(px(8.0))
        .child(
            Text::new(title)
                .variant(TextVariant::Caption2)
                .color(TextColor::Hint),
        )
        .child(children)
}

fn item(name: impl IntoElement) -> DefinitionListItem {
    DefinitionListItem::new(name)
}

pub fn section(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    // The Storybook "Default" story passes `contentMaxWidth: 480`.
    let horizontal = DefinitionList::new()
        .content_max_width(px(480.0))
        .item(
            item(
                Link::new("dl-link")
                    .child("String value")
                    .view(LinkView::Normal),
            )
            .content(Text::new("value"))
            .note("link"),
        )
        .item(
            item(Text::new("Number value"))
                .content(Text::new("2"))
                .note("This is value"),
        )
        .item(
            item(Text::new("Node value")).content(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(Text::new("value")),
            ),
        )
        .item(item(Text::new("Empty value")))
        .item(
            item(Text::new("String value with copy"))
                .content(Text::new("value"))
                .copy_text("value")
                .id("dl-copy"),
        )
        .item(
            item(Text::new("Number value with copy"))
                .content(Text::new("two"))
                .copy_text("two")
                .id("dl-copy-number"),
        )
        .item(
            item(Text::new("String value with tooltip"))
                .content(Text::new("value"))
                .note("This is a simple string value"),
        )
        .item(
            item(Text::new("Label value")).content(
                Label::new("dl-label-value")
                    .content("label")
                    .size(gravity_uikit::LabelSize::Xs),
            ),
        )
        .item(item(Text::new("String long value")).content(Text::new(
            "The HTML <dl> element represents a description list. The element encloses a \
                 list of groups of terms and descriptions. Common uses are glossaries or \
                 metadata (a list of key-value pairs).",
        )))
        .item(
            item(Text::new(
                "Very long term that is longer than the 300px term column so that the \
                           dotted leader wraps onto the next line",
            ))
            .content(Text::new("value")),
        );

    let vertical = DefinitionList::new()
        .direction(DefinitionListDirection::Vertical)
        .item(item(Text::new("String value")).content(Text::new("value")))
        .item(
            item(Text::new("Node value")).content(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(Text::new("value")),
            ),
        )
        .item(
            item(Text::new("With copy"))
                .content(Text::new("value"))
                .copy_text("value")
                .id("dl-vertical-copy"),
        )
        .item(
            item(Text::new("With tooltip"))
                .content(Text::new("value"))
                .note("This is a note"),
        );

    let responsive = DefinitionList::new()
        .responsive(true)
        .item(item(Text::new("Responsive name")).content(Text::new("value")))
        .item(
            item(Text::new("Responsive long name that grows with the row"))
                .content(Text::new("value")),
        );

    let custom_width = DefinitionList::new()
        .name_max_width(px(150.0))
        .content_max_width(px(240.0))
        .item(item(Text::new("Name max width 150")).content(Text::new("Content max width 240")))
        .item(item(Text::new("Second item")).content(Text::new("value")));

    v_flex()
        .gap(px(24.0))
        .child(block("Horizontal", horizontal))
        .child(block("Vertical", vertical))
        .child(block("Responsive", responsive))
        .child(block("Custom name/content widths", custom_width))
}
