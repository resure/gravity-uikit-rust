//! Gallery section: Divider.
//!
//! Mirrors the Gravity UI Storybook "Divider" stories: horizontal and vertical lists inside a
//! card, and dividers with start/center/end content alignment (text and an icon).

use gpui::{App, IntoElement, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Card, CardView, Divider, DividerAlign, DividerOrientation};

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

fn item(text: &str) -> gpui::Div {
    div()
        .w(px(60.0))
        .py(px(8.0))
        .flex()
        .items_center()
        .justify_center()
        .child(Text::new(text.to_owned()).variant(TextVariant::Body1))
}

pub fn section(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let horizontal_items = [
        "one", "two", "three", "four", "five", "six", "seven", "eight",
    ];
    let mut horizontal = v_flex();
    for (index, label) in horizontal_items.iter().enumerate() {
        horizontal = horizontal.child(item(label));
        if index + 1 < horizontal_items.len() {
            horizontal = horizontal.child(Divider::new());
        }
    }
    let horizontal_card = Card::new("divider-horizontal-card")
        .view(CardView::Outlined)
        .child(horizontal);

    let mut vertical = h_flex();
    for (index, label) in horizontal_items.iter().enumerate() {
        vertical = vertical.child(item(label));
        if index + 1 < horizontal_items.len() {
            vertical = vertical.child(Divider::vertical());
        }
    }
    let vertical_card = Card::new("divider-vertical-card")
        .view(CardView::Outlined)
        .child(vertical);

    let content_block = div()
        .w(px(400.0))
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(Divider::new().child("start"))
        .child(Divider::new().align(DividerAlign::Center).child("center"))
        .child(Divider::new().align(DividerAlign::End).child("end"))
        .child(
            Divider::new()
                .orientation(DividerOrientation::Horizontal)
                .align(DividerAlign::Center)
                .child(Icon::new(IconName::Check).size(px(16.0))),
        );

    let vertical_content = h_flex()
        .h(px(200.0))
        .gap(px(20.0))
        .child(Divider::vertical().child("start"))
        .child(
            Divider::vertical()
                .align(DividerAlign::Center)
                .child("center"),
        )
        .child(Divider::vertical().align(DividerAlign::End).child("end"));

    v_flex()
        .gap(px(24.0))
        .child(block("Horizontal", horizontal_card))
        .child(block("Vertical", vertical_card))
        .child(block("With content (horizontal)", content_block))
        .child(block("With content (vertical)", vertical_content))
}
