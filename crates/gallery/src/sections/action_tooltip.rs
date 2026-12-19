use gpui::{App, IntoElement, Window, prelude::*, px};
use gravity_uikit::prelude::*;
use gravity_uikit::{ActionTooltip, Button, ButtonView, IconName, TooltipDelayGroup};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "hotkey",
        title: "Hotkey",
    },
    ExampleInfo {
        id: "description",
        title: "Description",
    },
    ExampleInfo {
        id: "toolbar",
        title: "Toolbar",
    },
];

const DESCRIPTION: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua";
const TOOLBAR: [(&str, &str, IconName); 5] = [
    ("Bold", "mod+b", IconName::Bold),
    ("Italic", "mod+i", IconName::Italic),
    ("Underline", "mod+u", IconName::Underline),
    ("Strikethrough", "mod+shift+x", IconName::Strikethrough),
    ("Link", "mod+k", IconName::Link),
];

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let row = h_flex().when(
        gravity_uikit::theme::direction(cx).is_rtl(),
        gpui::Styled::flex_row_reverse,
    );
    match id {
        "default" => row.child(default_tooltip()),
        "hotkey" => row.child(hotkey()),
        "description" => row.child(description()),
        "toolbar" => toolbar(row, window, cx),
        _ => unreachable!(),
    }
}

fn default_tooltip() -> impl IntoElement {
    ActionTooltip::new("Save").trigger(
        "default",
        Button::icon("action-tooltip-story-save", IconName::FloppyDisk).accessibility_label("Save"),
    )
}

fn hotkey() -> impl IntoElement {
    ActionTooltip::new("Save").hotkey("mod+s").trigger(
        "hotkey",
        Button::icon("action-tooltip-story-save", IconName::FloppyDisk).accessibility_label("Save"),
    )
}

fn description() -> impl IntoElement {
    ActionTooltip::new("Save").description(DESCRIPTION).trigger(
        "description",
        Button::icon("action-tooltip-story-save", IconName::FloppyDisk).accessibility_label("Save"),
    )
}

fn toolbar(row: gpui::Div, window: &mut Window, cx: &mut App) -> gpui::Div {
    let group = window
        .use_keyed_state("action-tooltip-story-toolbar", cx, |_, _| {
            TooltipDelayGroup::default()
        })
        .read(cx)
        .clone();
    row.gap(px(4.0))
        .children(TOOLBAR.map(|(title, hotkey, icon)| {
            ActionTooltip::new(title)
                .hotkey(hotkey)
                .trigger(
                    title,
                    Button::icon(title, icon)
                        .accessibility_label(title)
                        .view(ButtonView::Flat),
                )
                .delay_group(group.clone())
        }))
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let group = window
        .use_keyed_state("gallery-action-tooltip-toolbar", cx, |_, _| {
            TooltipDelayGroup::default()
        })
        .read(cx)
        .clone();
    v_flex()
        .items_start()
        .gap(px(36.0))
        .child(
            h_flex().gap(px(24.0)).children(
                [
                    ("Default", ActionTooltip::new("Save")),
                    ("Hotkey", ActionTooltip::new("Save").hotkey("mod+s")),
                    (
                        "Description",
                        ActionTooltip::new("Save").description(DESCRIPTION),
                    ),
                ]
                .into_iter()
                .map(|(label, tooltip)| {
                    v_flex()
                        .items_start()
                        .gap(px(8.0))
                        .child(Text::new(label).variant(TextVariant::Subheader2))
                        .child(
                            tooltip.trigger(
                                label,
                                Button::new(label)
                                    .accessibility_label("Save")
                                    .start_icon(IconName::FloppyDisk),
                            ),
                        )
                }),
            ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(Text::new("Toolbar").variant(TextVariant::Subheader2))
                .child(h_flex().gap(px(4.0)).children(TOOLBAR.into_iter().map(
                    |(title, hotkey, icon)| {
                        ActionTooltip::new(title)
                            .hotkey(hotkey)
                            .trigger(
                                title,
                                Button::new(title)
                                    .accessibility_label(title)
                                    .view(ButtonView::Flat)
                                    .start_icon(icon),
                            )
                            .delay_group(group.clone())
                    },
                ))),
        )
}
