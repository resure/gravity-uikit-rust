//! Gallery section: Tooltip.

use std::time::Duration;

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::spacing;
use gravity_uikit::{
    Button, ButtonView, PopupAutoAlignment, PopupPlacement, Tooltip, TooltipDelayGroup,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "delay",
        title: "Delay",
    },
    ExampleInfo {
        id: "delay-group",
        title: "Delay Group",
    },
    ExampleInfo {
        id: "only-focus",
        title: "Only Focus",
    },
    ExampleInfo {
        id: "disabled",
        title: "Disabled",
    },
    ExampleInfo {
        id: "long-text",
        title: "Long Text",
    },
];

const LONG_CONTENT: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.";

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let row = h_flex().flex_wrap().justify_center().when(
        gravity_uikit::theme::direction(cx).is_rtl(),
        gpui::Styled::flex_row_reverse,
    );
    match id {
        "default" => row.child(default_tooltip()),
        "delay" => delay(row),
        "delay-group" => delay_group(row, window, cx),
        "only-focus" => row.child(only_focus()),
        "disabled" => row.child(disabled()),
        "long-text" => row.child(long_text()),
        _ => unreachable!(),
    }
}

fn delay(row: gpui::Div) -> gpui::Div {
    row.gap(spacing::X3)
        .child(
            Tooltip::new("Content")
                .trigger(
                    "tooltip-story-open-delay",
                    Button::new("open-delay").label("Open Delay: 500ms"),
                )
                .open_delay(Duration::from_millis(500)),
        )
        .child(
            Tooltip::new("Content")
                .trigger(
                    "tooltip-story-close-delay",
                    Button::new("close-delay").label("Close Delay: 500ms"),
                )
                .close_delay(Duration::from_millis(500)),
        )
}

fn delay_group(row: gpui::Div, window: &mut Window, cx: &mut App) -> gpui::Div {
    let group = window
        .use_keyed_state("tooltip-story-delay-group", cx, |_, _| {
            TooltipDelayGroup::default()
        })
        .read(cx)
        .clone();
    row.gap(spacing::X2)
        .children(["Edit", "Duplicate", "Preview", "Delete"].map(|label| {
            Tooltip::new(label)
                .trigger(
                    label,
                    Button::new(label).label(label).view(ButtonView::Outlined),
                )
                .delay_group(group.clone())
        }))
}

fn default_tooltip() -> impl IntoElement {
    Tooltip::new("Content").trigger(
        "default",
        Button::new("tooltip-story-anchor").label("Anchor"),
    )
}

fn only_focus() -> impl IntoElement {
    Tooltip::new("Content")
        .trigger(
            "only-focus",
            Button::new("tooltip-story-anchor").label("Anchor"),
        )
        .focus_only(true)
}

fn disabled() -> impl IntoElement {
    Tooltip::new("Content")
        .trigger(
            "disabled",
            Button::new("tooltip-story-anchor").label("Anchor"),
        )
        .disabled(true)
}

fn long_text() -> impl IntoElement {
    Tooltip::new(LONG_CONTENT).trigger(
        "long-text",
        Button::new("tooltip-story-anchor").label("Anchor"),
    )
}

fn caption(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader3)
        .color(TextColor::Secondary)
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let group = window
        .use_keyed_state("gallery-tooltip-delay-group", cx, |_, _| {
            TooltipDelayGroup::default()
        })
        .read(cx)
        .clone();
    let anchors = h_flex()
        .gap(spacing::X3)
        .flex_wrap()
        .child(Tooltip::new("Content").trigger(
            "tooltip-default",
            Button::new("tooltip-anchor").label("Anchor"),
        ))
        .child(
            Tooltip::new("Content")
                .trigger(
                    "tooltip-focus",
                    Button::new("tooltip-anchor-focus").label("Focus only"),
                )
                .focus_only(true),
        )
        .child(
            Tooltip::new("Content")
                .trigger(
                    "tooltip-disabled",
                    Button::new("tooltip-anchor-disabled").label("Tooltip disabled"),
                )
                .disabled(true),
        )
        .child(Tooltip::new(LONG_CONTENT).trigger(
            "tooltip-long",
            Button::new("tooltip-anchor-long").label("Long text"),
        ));
    let timings = h_flex()
        .gap(spacing::X3)
        .flex_wrap()
        .child(
            Tooltip::new("Content")
                .trigger(
                    "tooltip-open-delay",
                    Button::new("tooltip-anchor-open-delay").label("Open Delay: 500ms"),
                )
                .open_delay(Duration::from_millis(500)),
        )
        .child(
            Tooltip::new("Content")
                .trigger(
                    "tooltip-close-delay",
                    Button::new("tooltip-anchor-close-delay").label("Close Delay: 500ms"),
                )
                .close_delay(Duration::from_millis(500)),
        );
    let group_anchors = ["Edit", "Duplicate", "Preview", "Delete"]
        .into_iter()
        .map(|label| {
            Tooltip::new(label)
                .trigger(
                    format!("tooltip-group-{label}"),
                    Button::new(label).view(ButtonView::Outlined).label(label),
                )
                .delay_group(group.clone())
        });
    let placements = h_flex()
        .gap(spacing::X3)
        .flex_wrap()
        .child(
            Tooltip::new("Bottom start, then top end")
                .trigger(
                    "tooltip-ordered",
                    Button::new("tooltip-ordered-anchor").label("Ordered"),
                )
                .placements([PopupPlacement::BottomStart, PopupPlacement::TopEnd])
                .alignment_offset(px(6.0)),
        )
        .child(
            Tooltip::from_content(|| {
                v_flex()
                    .gap(spacing::X1)
                    .child(Text::new("Workspace").variant(TextVariant::Subheader3))
                    .child(Text::new("Visible to team members").color(TextColor::Secondary))
            })
            .trigger(
                "tooltip-auto",
                Button::new("tooltip-auto-anchor").label("Automatic"),
            )
            .auto_placement(PopupAutoAlignment::Start),
        );

    v_flex()
        .gap(spacing::X5)
        .child(anchors)
        .child(
            v_flex()
                .gap(spacing::X2)
                .child(caption("Delays"))
                .child(timings),
        )
        .child(
            v_flex()
                .gap(spacing::X2)
                .child(caption("Delay group"))
                .child(h_flex().gap(spacing::X2).children(group_anchors)),
        )
        .child(
            v_flex()
                .gap(spacing::X2)
                .child(caption("Placement"))
                .child(placements),
        )
        .child(
            v_flex()
                .gap(spacing::X2)
                .items_start()
                .child(caption("Appearance"))
                .child(Tooltip::new("Content").build(window, cx)),
        )
}
