//! Gallery section: Disclosure.
//!
//! Mirrors the Gravity UI Storybook "Disclosure" stories: default, sizes, arrow position,
//! disabled and custom summaries, plus a controlled interactive example.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Disclosure, DisclosureArrowPosition, DisclosureSize, Icon, IconName};

struct DisclosureDemo {
    expanded: bool,
}

impl Render for DisclosureDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = if self.expanded { "expanded" } else { "collapsed" };
        v_flex()
            .gap(px(8.0))
            .child(
                Text::new("Controlled disclosure")
                    .variant(TextVariant::Subheader1),
            )
            .child(
                Disclosure::new("gallery-disclosure-controlled")
                    .summary("Click to toggle the details")
                    .expanded(self.expanded)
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

fn row() -> gpui::Div {
    h_flex().flex_wrap().items_start().gap(px(32.0))
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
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
                        .expanded(true)
                        .child(nested),
                ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Size"))
                .child(
                    row()
                        .child(
                            Disclosure::new("gallery-disclosure-size-m")
                                .summary("Size m")
                                .size(DisclosureSize::M),
                        )
                        .child(
                            Disclosure::new("gallery-disclosure-size-l")
                                .summary("Size l")
                                .size(DisclosureSize::L),
                        )
                        .child(
                            Disclosure::new("gallery-disclosure-size-xl")
                                .summary("Size xl")
                                .size(DisclosureSize::Xl),
                        ),
                ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Arrow position"))
                .child(
                    row()
                        .child(
                            Disclosure::new("gallery-disclosure-arrow-start")
                                .summary("Arrow start")
                                .arrow_position(DisclosureArrowPosition::Start),
                        )
                        .child(
                            Disclosure::new("gallery-disclosure-arrow-end")
                                .summary("Arrow end")
                                .arrow_position(DisclosureArrowPosition::End),
                        ),
                ),
        )
        .child(
            v_flex()
                .gap(px(8.0))
                .child(label("Disabled"))
                .child(
                    row()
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
                    Disclosure::new("gallery-disclosure-custom")
                        .expanded(true)
                        .summary_element(
                            h_flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(Icon::new(IconName::Gear).size_16())
                                .child(Text::new("Custom summary with an icon"))
                                .child(Text::new("Body-1").color(TextColor::Hint)),
                        )
                        .child("Custom summary content can be any element."),
                ),
        )
}
