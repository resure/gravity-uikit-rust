//! Gallery section: Tooltip.
//!
//! Mirrors the Gravity UI Storybook "Tooltip" stories: hover tooltips attached to anchors and
//! the static appearance of the tooltip surface (sizes, description, long text).
//!
//! GPUI renders the hover tooltips natively; the static views at the bottom show exactly what
//! the native tooltip paints.

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Button, ButtonView, Tooltip, TooltipSize};

fn caption(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader3)
        .color(TextColor::Secondary)
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let _ = cx;

    // Native hover tooltips, the way Gravity components use them.
    let anchors = h_flex()
        .gap(px(12.0))
        .items_center()
        .child(
            Button::new("tooltip-anchor")
                .label("Hover me")
                .tooltip(|window, cx| {
                    Tooltip::new("Tooltip content").build(window, cx)
                }),
        )
        .child(
            Button::new("tooltip-anchor-icon")
                .view(ButtonView::Outlined)
                .start_icon(IconName::CircleInfo)
                .tooltip(|window, cx| {
                    Tooltip::new("Icon button tooltip")
                        .description("With a secondary description line")
                        .build(window, cx)
                }),
        )
        .child(
            Button::new("tooltip-anchor-long")
                .label("Long text")
                .view(ButtonView::Outlined)
                .tooltip(|window, cx| {
                    Tooltip::new(
                        "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod \
                         tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim \
                         veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea \
                         commodo consequat.",
                    )
                    .build(window, cx)
                }),
        );

    // Static tooltip surfaces: the exact Gravity Tooltip.scss look.
    let static_views = h_flex()
        .gap(px(16.0))
        .items_start()
        .child(Tooltip::new("Content").build(window, cx))
        .child(
            Tooltip::new("Content")
                .description("Description")
                .build(window, cx),
        )
        .child(Tooltip::new("Small").size(TooltipSize::S).build(window, cx))
        .child(
            Tooltip::new("Long text is clamped to the Gravity max-width of 360px and wraps onto \
                          multiple lines, exactly like the web tooltip.")
                .build(window, cx),
        );

    v_flex()
        .gap(px(20.0))
        .child(caption("Anchor (hover to open)"))
        .child(anchors)
        .child(caption("Appearance"))
        .child(static_views)
        .child(
            Text::new(
                "Opening delays, delay groups and placement are owned by GPUI's native tooltip \
                 support; the Gravity surface styling is rendered by Tooltip.",
            )
            .color(TextColor::Secondary),
        )
}
