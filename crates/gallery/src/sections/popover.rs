//! Gallery section: Popover.
//!
//! Mirrors the Gravity UI Storybook "Popover" stories: a click-toggled popup anchored to a
//! trigger, with custom content. The default popover starts open so the screenshot captures it.

use gpui::{App, IntoElement, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::popup::PopupPlacement;
use gravity_uikit::{Button, ButtonView, Popover, Text};

fn caption(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader3)
        .color(TextColor::Secondary)
}

fn content(text: &'static str) -> impl Fn(&mut Window, &mut App) -> gpui::AnyElement {
    move |_window, _cx| {
        div()
            .p(px(10.0))
            .child(Text::new(text))
            .into_any_element()
    }
}

pub fn section(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    v_flex()
        .gap(px(20.0))
        .child(
            Text::new(
                "Click the trigger to toggle the popover; click outside or press Escape to \
                 dismiss. The panel is a Gravity Popup, so it uses the same surface tokens.",
            )
            .color(TextColor::Secondary),
        )
        .child(caption("Default (open)"))
        .child(
            Popover::new("popover-default")
                .trigger(Button::new("popover-default-trigger").label("Anchor"))
                .content(content("Popover content"))
                .placement(PopupPlacement::BottomStart)
                .arrow(true)
                .default_open(true),
        )
        .child(caption("Focus management: content with controls"))
        .child(
            Popover::new("popover-focus")
                .trigger(
                    Button::new("popover-focus-trigger")
                        .label("Content with controls")
                        .view(ButtonView::Outlined),
                )
                .content(|_window, _cx| {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .p(px(10.0))
                        .child(Text::new("Content with a link and a button"))
                        .child(
                            Button::new("popover-inner-button")
                                .label("Inner button")
                                .size(ButtonSize::S)
                                .view(ButtonView::Outlined),
                        )
                        .into_any_element()
                })
                .default_open(true),
        )
        .child(div().h(px(180.0)))
}
