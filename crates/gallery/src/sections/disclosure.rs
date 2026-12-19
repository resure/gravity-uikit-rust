//! Gallery section: Disclosure.
//!
//! Mirrors the Gravity UI Storybook "Disclosure" stories: default, sizes, arrow position,
//! disabled and custom summaries, plus a controlled interactive example.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::direction;
use gravity_uikit::{
    Button, Disclosure, DisclosureArrowPosition, DisclosureSize, Icon, IconName, Label,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "arrow-position",
        title: "Arrow Position",
    },
    ExampleInfo {
        id: "custom",
        title: "Custom",
    },
];

fn default_summary(id: &'static str, content: &'static str) -> Disclosure {
    Disclosure::new(id)
        .summary("Default summary")
        .child(content)
}

fn custom_button() -> Disclosure {
    Disclosure::new("gallery-disclosure-custom-button")
        .summary_button(
            Button::new("gallery-disclosure-summary-button")
                .max_width_full()
                .start_icon(Icon::new(IconName::Check).size(px(14.0)))
                .label("Custom summary")
                .end_icon(Icon::new(IconName::Check).size(px(14.0))),
        )
        .child("Custom details")
        .child("More custom details")
}

fn empty_custom_button() -> Disclosure {
    Disclosure::new("gallery-disclosure-custom-empty").summary_button(
        Button::new("gallery-disclosure-summary-empty")
            .max_width_full()
            .label("Without content"),
    )
}

fn label_summary() -> Disclosure {
    Disclosure::new("gallery-disclosure-summary-label")
        .summary("Default node summary")
        .summary_element(Label::new("gallery-disclosure-label").content("Default node summary"))
        .child("Default content")
}

fn sizes() -> [Disclosure; 3] {
    [
        ("gallery-disclosure-size-m", "m", DisclosureSize::M),
        ("gallery-disclosure-size-l", "l", DisclosureSize::L),
        ("gallery-disclosure-size-xl", "xl", DisclosureSize::Xl),
    ]
    .map(|(key, label, size)| default_summary(key, label).size(size))
}

fn arrow_positions() -> [Disclosure; 2] {
    [
        (
            "gallery-disclosure-arrow-start",
            DisclosureArrowPosition::Start,
        ),
        ("gallery-disclosure-arrow-end", DisclosureArrowPosition::End),
    ]
    .map(|(key, position)| default_summary(key, "Default content").arrow_position(position))
}

pub fn example(id: &'static str, _: &mut Window, _: &mut App) -> gpui::Div {
    let story = v_flex().w_full().gap(px(10.0));
    match id {
        "default" => story.child(default_summary(
            "gallery-disclosure-collapsed",
            "Default content",
        )),
        "size" => story.children(sizes()),
        "arrow-position" => story.children(arrow_positions()),
        "custom" => story
            .child(custom_button())
            .child(empty_custom_button())
            .child(
                default_summary("gallery-disclosure-summary-composed", "Details")
                    .summary_accessory(Icon::new(IconName::Check).size(px(14.0))),
            )
            .child(label_summary()),
        _ => unreachable!(),
    }
}

struct DisclosureDemo {
    expanded: bool,
}

impl Render for DisclosureDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = if self.expanded {
            "expanded"
        } else {
            "collapsed"
        };
        v_flex()
            .gap(px(8.0))
            .child(Text::new("Controlled disclosure").variant(TextVariant::Subheader1))
            .child(
                Disclosure::new("gallery-disclosure-controlled")
                    .summary("Click to toggle the details")
                    .expanded(self.expanded)
                    .keep_mounted(true)
                    .on_update(cx.listener(|this, expanded, _, cx| {
                        this.expanded = *expanded;
                        cx.notify();
                    }))
                    .child(
                        Text::new("The app owns the expanded state and re-renders on on_update.")
                            .color(TextColor::Secondary),
                    ),
            )
            .child(
                Text::new(format!("State: {status}"))
                    .color(TextColor::Hint)
                    .variant(TextVariant::Body1),
            )
    }
}

fn label(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader1)
        .color(TextColor::Secondary)
}

fn row(rtl: bool) -> gpui::Div {
    h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .flex_wrap()
        .items_start()
        .gap(px(32.0))
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let demo = window.use_keyed_state("section-disclosure", cx, |_window, _cx| DisclosureDemo {
        expanded: true,
    });

    let nested = div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(Text::new("Details content"))
        .child(Text::new("With secondary description").color(TextColor::Secondary));

    v_flex()
        .gap(px(24.0))
        .child(demo)
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Default and expanded"))
                .child(
                    Disclosure::new("gallery-disclosure-collapsed")
                        .summary("Default summary")
                        .child("Default content"),
                )
                .child(
                    Disclosure::new("gallery-disclosure-expanded")
                        .summary("Expanded summary")
                        .default_expanded(true)
                        .child(nested),
                ),
        )
        .child(
            v_flex().gap(px(8.0)).child(label("Size")).child(
                row(rtl)
                    .child(
                        Disclosure::new("gallery-disclosure-size-m")
                            .summary("Default summary")
                            .default_expanded(false)
                            .child("m")
                            .size(DisclosureSize::M),
                    )
                    .child(
                        Disclosure::new("gallery-disclosure-size-l")
                            .summary("Default summary")
                            .default_expanded(false)
                            .child("l")
                            .size(DisclosureSize::L),
                    )
                    .child(
                        Disclosure::new("gallery-disclosure-size-xl")
                            .summary("Default summary")
                            .default_expanded(false)
                            .child("xl")
                            .size(DisclosureSize::Xl),
                    ),
            ),
        )
        .child(
            v_flex().gap(px(8.0)).child(label("Arrow position")).child(
                row(rtl)
                    .child(
                        Disclosure::new("gallery-disclosure-arrow-start")
                            .summary("Default summary")
                            .default_expanded(false)
                            .child("Default content")
                            .arrow_position(DisclosureArrowPosition::Start),
                    )
                    .child(
                        Disclosure::new("gallery-disclosure-arrow-end")
                            .summary("Default summary")
                            .default_expanded(false)
                            .child("Default content")
                            .arrow_position(DisclosureArrowPosition::End),
                    ),
            ),
        )
        .child(
            v_flex().gap(px(8.0)).child(label("Disabled")).child(
                row(rtl)
                    .child(
                        Disclosure::new("gallery-disclosure-disabled")
                            .summary("Disabled summary")
                            .disabled(true),
                    )
                    .child(
                        Disclosure::new("gallery-disclosure-disabled-expanded")
                            .summary("Disabled, expanded")
                            .disabled(true)
                            .expanded(true)
                            .child("Details are still visible while disabled."),
                    ),
            ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Custom summary"))
                .child(
                    Disclosure::new("gallery-disclosure-custom-button")
                        .summary_button(
                            Button::new("gallery-disclosure-summary-button")
                                .max_width_full()
                                .start_icon(IconName::Check)
                                .label("Custom summary")
                                .end_icon(IconName::Check),
                        )
                        .default_expanded(true)
                        .child(Text::new("Custom details"))
                        .child(Text::new("More custom details")),
                )
                .child(
                    Disclosure::new("gallery-disclosure-custom-empty").summary_button(
                        Button::new("gallery-disclosure-summary-empty")
                            .max_width_full()
                            .label("Without content"),
                    ),
                )
                .child(
                    Disclosure::new("gallery-disclosure-custom")
                        .default_expanded(true)
                        .summary_element(
                            h_flex()
                                .when(rtl, |summary| summary.flex_row_reverse())
                                .items_center()
                                .gap(px(8.0))
                                .child(Icon::new(IconName::Gear).size_16())
                                .child(Text::new("Custom summary with an icon"))
                                .child(Text::new("Body-1").color(TextColor::Hint)),
                        )
                        .child("Custom summary content can be any element."),
                )
                .child(
                    Disclosure::new("gallery-disclosure-summary-label").summary_element(
                        Label::new("gallery-disclosure-label").content("Default node summary"),
                    ),
                ),
        )
}
