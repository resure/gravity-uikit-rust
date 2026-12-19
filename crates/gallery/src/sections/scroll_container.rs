use gpui::{App, IntoElement, Window, div, prelude::*, px};
use gravity_uikit::{ActiveTheme, ScrollAxes, ScrollContainer, Text, TextVariant, h_flex, v_flex};

pub fn section(_: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    let border = theme.color.line_generic;
    v_flex()
        .when(rtl, Styled::text_right)
        .w(px(540.0))
        .max_w_full()
        .min_w_0()
        .gap(px(12.0))
        .child(Text::new("Nested scrolling").variant(TextVariant::Subheader2))
        .child(
            v_flex()
                .w_full()
                .border_1()
                .border_color(border)
                .rounded(theme.radius.m)
                .child(
                    ScrollContainer::new("project").height(px(300.0)).child(
                        v_flex()
                            .w_full()
                            .gap(px(12.0))
                            .p(px(12.0))
                            .flex_shrink_0()
                            .child(Text::new("Recent activity").variant(TextVariant::Body2))
                            .child(
                                ScrollContainer::new("week")
                                    .axes(ScrollAxes::Horizontal)
                                    .height(px(64.0))
                                    .child(
                                        h_flex()
                                            .when(rtl, Styled::flex_row_reverse)
                                            .gap(px(8.0))
                                            .min_w(px(720.0))
                                            .children(
                                                ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
                                                    .into_iter()
                                                    .zip([12, 6, 18, 14, 9, 2, 3])
                                                    .map(|(day, count)| {
                                                        v_flex()
                                                            .w(px(96.0))
                                                            .flex_shrink_0()
                                                            .p(px(8.0))
                                                            .rounded(theme.radius.s)
                                                            .bg(theme.color.base_generic)
                                                            .child(
                                                                Text::new(day).variant(
                                                                    TextVariant::Subheader1,
                                                                ),
                                                            )
                                                            .child(Text::new(format!(
                                                                "{count} updates"
                                                            )))
                                                    }),
                                            ),
                                    ),
                            )
                            .child(v_flex().w_full().border_1().border_color(border).child(
                                ScrollContainer::new("activity").height(px(132.0)).children(
                                    (1..=15).map(|index| {
                                        div()
                                            .px(px(8.0))
                                            .py(px(4.0))
                                            .child(Text::new(format!("Activity {index}")))
                                    }),
                                ),
                            ))
                            .children(
                                (1..=15).map(|index| Text::new(format!("Project note {index}"))),
                            ),
                    ),
                ),
        )
        .child(Text::new("Two-axis scrolling").variant(TextVariant::Subheader2))
        .child(
            v_flex()
                .w_full()
                .border_1()
                .border_color(border)
                .rounded(theme.radius.m)
                .child(
                    ScrollContainer::new("data")
                        .axes(ScrollAxes::Both)
                        .height(px(132.0))
                        .children((1..=12).map(|row| {
                            h_flex()
                                .when(rtl, Styled::flex_row_reverse)
                                .min_w(px(960.0))
                                .children((1..=8).map(|column| {
                                    div()
                                        .w(px(120.0))
                                        .px(px(8.0))
                                        .py(px(4.0))
                                        .child(Text::new(format!("Row {row}, col {column}")))
                                }))
                        })),
                ),
        )
}
