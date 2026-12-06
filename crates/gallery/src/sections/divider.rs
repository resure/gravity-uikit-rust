//! Gallery section: Divider.
//!
//! Mirrors the Gravity UI Storybook "Divider" stories: horizontal and vertical lists inside a
//! card, and dividers with start/center/end content alignment (text and an icon).

use gpui::{
    App, Div, IntoElement, Pixels, ScrollHandle, SharedString, Window, div, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::styling::{keyboard_focus_ring, keyed_focus_handle};
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{
    Card, CardView, Divider, DividerAlign, HorizontalScrollbar, scroll_horizontal_on_key,
};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "horizontal",
        title: "Horizontal",
    },
    ExampleInfo {
        id: "vertical",
        title: "Vertical",
    },
    ExampleInfo {
        id: "custom",
        title: "Custom",
    },
    ExampleInfo {
        id: "with-content",
        title: "With content",
    },
];

const ITEMS: [&str; 8] = [
    "one", "two", "three", "four", "five", "six", "seven", "eight",
];

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> gpui::Div {
    let rtl = direction(cx).is_rtl();
    let frame = h_flex()
        .items_start()
        .when(rtl, |row| row.flex_row_reverse());
    if id == "with-content" {
        return frame.child(
            div()
                .w(px(400.0))
                .max_w_full()
                .flex()
                .flex_col()
                .gap(spacing::X5)
                .children(
                    [DividerAlign::Start, DividerAlign::Center, DividerAlign::End]
                        .map(|align| Divider::new().align(align).content(align.name())),
                )
                .child(
                    Divider::new()
                        .align(DividerAlign::Center)
                        .content(Icon::new(IconName::Check).size_16()),
                ),
        );
    }
    let horizontal = id == "horizontal";
    let custom = id == "custom";
    let mut rows = if horizontal {
        v_flex()
    } else {
        h_flex().when(rtl, |row| row.flex_row_reverse())
    };
    for (index, label) in ITEMS.iter().enumerate() {
        rows = rows.child(item(label));
        if index + 1 < ITEMS.len() {
            let divider = if horizontal {
                Divider::new()
            } else {
                Divider::vertical()
            };
            rows = rows.child(divider.when(custom, |divider| {
                divider
                    .thickness(px(2.0))
                    .color(cx.theme().color.base_info_heavy)
            }));
        }
    }
    let width = if horizontal {
        78.0
    } else if custom {
        624.0
    } else {
        617.0
    };
    let width = px(width);
    let card = Card::new(id).view(CardView::Outlined).w(width).child(rows);
    if horizontal {
        frame.child(card.max_w_full())
    } else {
        frame.child(scrollable_card(id, width, card, window, cx))
    }
}

fn scrollable_card(id: &str, width: Pixels, card: Card, window: &mut Window, cx: &mut App) -> Div {
    let state = window.use_keyed_state(
        SharedString::from(format!("{id}-divider-scroll")),
        cx,
        |_, _| (ScrollHandle::new(), HorizontalScrollbar::default()),
    );
    let (scroll, scrollbar) = state.read(cx).clone();
    let viewport = h_flex()
        .id(SharedString::from(format!("{id}-divider-viewport")))
        .w_full()
        .min_w_0()
        .track_scroll(&scroll)
        .child(card.flex_shrink_0());
    scrollbar
        .wrap(viewport, &scroll, cx.theme(), direction(cx))
        .w(width)
        .max_w_full()
        .when(scroll.max_offset().width > px(0.0), |region| {
            let id = SharedString::from(format!("{id}-divider-focus"));
            let (focus, _) = keyed_focus_handle(id.into(), window, cx);
            let focus = focus.tab_stop(true);
            keyboard_focus_ring(
                region
                    .track_focus(&focus)
                    .on_key_down(move |event, window, cx| {
                        scroll_horizontal_on_key(&scroll, event, window, cx);
                    }),
                &focus,
                cx.theme().color.line_focus,
                px(-2.0),
                window,
                cx,
            )
        })
}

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
        .w(px(76.0))
        .min_w_0()
        .py(px(8.0))
        .flex()
        .items_center()
        .justify_center()
        .child(Text::new(text.to_owned()).variant(TextVariant::Body1))
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let horizontal_items = ITEMS;
    let mut horizontal = v_flex();
    for (index, label) in horizontal_items.iter().enumerate() {
        horizontal = horizontal.child(item(label));
        if index + 1 < horizontal_items.len() {
            horizontal = horizontal.child(Divider::new());
        }
    }
    let horizontal_card = Card::new("divider-horizontal-card")
        .view(CardView::Outlined)
        .w(px(78.0))
        .child(horizontal);

    let mut vertical = h_flex();
    let mut custom = h_flex();
    for (index, label) in horizontal_items.iter().enumerate() {
        vertical = vertical.child(item(label));
        custom = custom.child(item(label));
        if index + 1 < horizontal_items.len() {
            vertical = vertical.child(Divider::vertical());
            custom = custom.child(
                Divider::vertical()
                    .thickness(px(2.0))
                    .color(cx.theme().color.line_info),
            );
        }
    }
    let vertical_width = px(617.0);
    let vertical_card = Card::new("divider-vertical-card")
        .view(CardView::Outlined)
        .w(vertical_width)
        .child(vertical);
    let custom_width = px(624.0);
    let custom_card = Card::new("divider-custom-card")
        .view(CardView::Outlined)
        .w(custom_width)
        .child(custom);

    let content_block = div()
        .w(px(400.0))
        .max_w_full()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(Divider::new().child("start"))
        .child(Divider::new().align(DividerAlign::Center).child("center"))
        .child(Divider::new().align(DividerAlign::End).child("end"))
        .child(
            Divider::new()
                .align(DividerAlign::Center)
                .child(Icon::new(IconName::Check).size(px(16.0))),
        );

    let vertical_content = h_flex()
        .min_h(px(200.0))
        .gap(px(20.0))
        .child(Divider::vertical().child("start"))
        .child(
            Divider::vertical()
                .align(DividerAlign::Center)
                .child("center"),
        )
        .child(Divider::vertical().align(DividerAlign::End).child("end"))
        .child(
            Divider::vertical()
                .align(DividerAlign::Center)
                .child(Icon::new(IconName::Check).size(px(16.0))),
        );

    h_flex()
        .flex_wrap()
        .items_start()
        .gap(px(24.0))
        .child(block("Horizontal", horizontal_card))
        .child(
            v_flex()
                .max_w_full()
                .gap(px(24.0))
                .child(block(
                    "Vertical",
                    scrollable_card(
                        "divider-vertical-card",
                        vertical_width,
                        vertical_card,
                        window,
                        cx,
                    ),
                ))
                .child(block(
                    "Custom",
                    scrollable_card("divider-custom-card", custom_width, custom_card, window, cx),
                ))
                .child(
                    h_flex()
                        .flex_wrap()
                        .items_start()
                        .gap(px(24.0))
                        .child(block("With content (horizontal)", content_block))
                        .child(block("With content (vertical)", vertical_content)),
                ),
        )
}
