//! Gallery section: Skeleton.
//!
//! Mirrors the Gravity UI Storybook "Skeleton" stories: rect/square/circle sizes, the text
//! variant (single line and multiline), all animations and a small profile-card showcase.

use gpui::{App, Div, FontWeight, IntoElement, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::spacing;
use gravity_uikit::{
    Avatar, Card, Skeleton, SkeletonAnimation, SkeletonSize, SkeletonVariant, User, v_flex,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "animations-gradient",
        title: "Animations/Gradient",
    },
    ExampleInfo {
        id: "animations-pulse",
        title: "Animations/Pulse",
    },
    ExampleInfo {
        id: "animations-none",
        title: "Animations/None",
    },
    ExampleInfo {
        id: "skeleton-showcase-story",
        title: "Showcase",
    },
    ExampleInfo {
        id: "sizes",
        title: "Sizes",
    },
    ExampleInfo {
        id: "text-shape",
        title: "Text variant",
    },
];

const TEXT_VARIANTS: [TextVariant; 6] = [
    TextVariant::Display1,
    TextVariant::Header1,
    TextVariant::Subheader1,
    TextVariant::Body1,
    TextVariant::Caption1,
    TextVariant::Code1,
];

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

fn size_label(size: SkeletonSize) -> impl IntoElement {
    Text::new(size.name())
        .variant(TextVariant::Caption2)
        .color(TextColor::Secondary)
}

pub fn section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme().clone();
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();

    // "Sizes" story: rect, square and circle for every size.
    let mut rects = h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .flex_wrap()
        .items_start()
        .gap(px(16.0));
    let mut squares = h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .flex_wrap()
        .items_end()
        .gap(px(16.0));
    let mut circles = h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .flex_wrap()
        .items_end()
        .gap(px(16.0));
    for size in SkeletonSize::ALL {
        rects = rects.child(
            v_flex()
                .gap(px(4.0))
                .child(
                    Skeleton::new(format!("skeleton-rect-{}", size.name()))
                        .size(size)
                        .width(200.0),
                )
                .child(size_label(size)),
        );
        squares = squares.child(
            v_flex()
                .gap(px(4.0))
                .child(
                    Skeleton::new(format!("skeleton-square-{}", size.name()))
                        .variant(SkeletonVariant::Square)
                        .size(size),
                )
                .child(size_label(size)),
        );
        circles = circles.child(
            v_flex()
                .gap(px(4.0))
                .child(
                    Skeleton::new(format!("skeleton-circle-{}", size.name()))
                        .variant(SkeletonVariant::Circle)
                        .size(size),
                )
                .child(size_label(size)),
        );
    }

    // "Text variant" story: single lines inheriting the typography metrics.
    let mut text_rows = v_flex().gap(px(10.0));
    for variant in TEXT_VARIANTS {
        let metrics = variant.metrics(&theme);
        text_rows = text_rows.child(
            h_flex()
                .when(rtl, |row| row.flex_row_reverse())
                .items_center()
                .gap(px(16.0))
                .child(
                    v_flex().w(px(240.0)).text_metrics(metrics, &theme).child(
                        Skeleton::new(format!("skeleton-text-{}", variant.name()))
                            .variant(SkeletonVariant::Text),
                    ),
                )
                .child(Text::new(variant.name()).variant(variant)),
        );
    }

    // Multiline text: three lines inside a body-1 line box.
    let body_metrics = theme.typography.body_1;
    let multiline = v_flex()
        .w(px(420.0))
        .text_metrics(body_metrics, &theme)
        .child(
            Skeleton::new("skeleton-line-1")
                .variant(SkeletonVariant::Text)
                .width(420.0),
        )
        .child(
            Skeleton::new("skeleton-line-2")
                .variant(SkeletonVariant::Text)
                .width(420.0),
        )
        .child(
            Skeleton::new("skeleton-line-3")
                .variant(SkeletonVariant::Text)
                .width(260.0),
        );

    // "Animations" story.
    let mut animations = h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .items_start()
        .gap(px(20.0));
    for animation in SkeletonAnimation::ALL {
        animations = animations.child(
            v_flex()
                .gap(px(8.0))
                .child(
                    Skeleton::new(format!("skeleton-animation-{}", animation.name()))
                        .animation(animation)
                        .height(80.0)
                        .width(220.0),
                )
                .child(
                    Text::new(animation.name())
                        .variant(TextVariant::Caption2)
                        .color(TextColor::Secondary),
                ),
        );
    }

    // "Showcase": a profile card made of skeletons.
    let showcase = h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .items_center()
        .gap(px(12.0))
        .p(px(12.0))
        .rounded(theme.radius.s)
        .bg(theme.color.base_float)
        .shadow(theme.shadows.float.clone())
        .child(
            Skeleton::new("skeleton-avatar")
                .variant(SkeletonVariant::Circle)
                .height(32.0),
        )
        .child(
            v_flex()
                .gap(px(6.0))
                .child(
                    Skeleton::new("skeleton-name")
                        .variant(SkeletonVariant::Text)
                        .width(80.0),
                )
                .child(
                    Skeleton::new("skeleton-description")
                        .variant(SkeletonVariant::Text)
                        .width(120.0),
                ),
        );

    let info = theme.color.base_info_light;
    let relative_dimensions = h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .w_full()
        .max_w(px(400.0))
        .h(px(80.0))
        .items_start()
        .gap(px(12.0))
        .child(
            Skeleton::new("skeleton-relative-rectangle")
                .width_fraction(0.5)
                .height_fraction(0.5)
                .background(info),
        )
        .child(
            Skeleton::new("skeleton-relative-square")
                .variant(SkeletonVariant::Square)
                .height_fraction(0.5)
                .background(info),
        )
        .child(
            Skeleton::new("skeleton-relative-circle")
                .variant(SkeletonVariant::Circle)
                .width_fraction(0.1)
                .background(info),
        );

    v_flex()
        .gap(px(24.0))
        .child(group("Relative width and height", relative_dimensions))
        .child(group(
            "Circle with explicit dimensions",
            h_flex()
                .when(rtl, |row| row.flex_row_reverse())
                .w_full()
                .max_w(px(400.0))
                .child(
                    Skeleton::new("skeleton-ellipse")
                        .variant(SkeletonVariant::Circle)
                        .width(100.0)
                        .height(40.0)
                        .background(info),
                ),
        ))
        .child(group("Rect", rects))
        .child(group("Square", squares))
        .child(group("Circle", circles))
        .child(group("Text variant", text_rows))
        .child(group("Multiline", multiline))
        .child(group("Animations", animations))
        .child(group("Showcase", showcase))
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    match id {
        "default" => default_skeleton().into_any_element(),
        "animations-gradient" => gradient_skeleton().into_any_element(),
        "animations-pulse" => pulse_skeleton().into_any_element(),
        "animations-none" => none_skeleton().into_any_element(),
        "sizes" => sizes_story(rtl).into_any_element(),
        "text-shape" => text_story(cx.theme(), rtl).into_any_element(),
        "skeleton-showcase-story" => person_list_story(window, cx, rtl).into_any_element(),
        _ => unreachable!(),
    }
}

fn default_skeleton() -> Skeleton {
    Skeleton::new("default").height(30.0)
}

fn gradient_skeleton() -> Skeleton {
    Skeleton::new("animations-gradient")
        .height(30.0)
        .animation(SkeletonAnimation::Gradient)
}

fn pulse_skeleton() -> Skeleton {
    Skeleton::new("animations-pulse")
        .height(30.0)
        .animation(SkeletonAnimation::Pulse)
}

fn none_skeleton() -> Skeleton {
    Skeleton::new("animations-none")
        .height(30.0)
        .animation(SkeletonAnimation::None)
}

fn rtl_row(rtl: bool) -> Div {
    h_flex().when(rtl, |row| row.flex_row_reverse())
}

fn showcase_group(title: &'static str, body: impl IntoElement) -> Div {
    v_flex()
        .gap(spacing::X5)
        .child(Text::new(title).variant(TextVariant::Display2))
        .child(body)
}

fn showcase_item(title: &'static str, body: impl IntoElement) -> Div {
    v_flex()
        .items_start()
        .gap(spacing::X3)
        .child(Text::new(title).variant(TextVariant::Subheader3))
        .child(body)
}

fn sizes_story(rtl: bool) -> Div {
    v_flex().gap(spacing::X9).children(
        [
            (SkeletonVariant::Rect, "Rect (default)"),
            (SkeletonVariant::Square, "Square"),
            (SkeletonVariant::Circle, "Circle"),
        ]
        .map(|(variant, title)| {
            let row = rtl_row(rtl).items_start().flex_wrap().gap(spacing::X6);
            showcase_group(
                title,
                row.children(SkeletonSize::ALL.map(|size| {
                    let skeleton =
                        Skeleton::new(format!("sizes-{}-{}", variant.name(), size.name()))
                            .variant(variant)
                            .size(size);
                    showcase_item(
                        size.name(),
                        if variant == SkeletonVariant::Rect {
                            skeleton.width(200.0)
                        } else {
                            skeleton
                        },
                    )
                    .pb(spacing::X1)
                    .when(rtl, |item| item.items_end())
                })),
            )
        }),
    )
}

fn text_lines(
    id: &'static str,
    widths: &[f32],
    variant: TextVariant,
    theme: &Theme,
    rtl: bool,
) -> Div {
    let metrics = variant.metrics(theme);
    let leading = (metrics.line_height - metrics.font_size) / 2.0;
    v_flex()
        .when(rtl, |column| column.items_end())
        .text_metrics(metrics, theme)
        .children(widths.iter().enumerate().map(|(index, width)| {
            div().when(index > 0, |line| line.mt(-leading)).child(
                Skeleton::new(format!("text-{id}-{index}"))
                    .variant(SkeletonVariant::Text)
                    .width(*width),
            )
        }))
}

fn text_story(theme: &Theme, rtl: bool) -> Div {
    let single = v_flex()
        .items_start()
        .when(rtl, |column| column.items_end())
        .gap(spacing::X6)
        .children(TEXT_VARIANTS.map(|variant| {
            showcase_item(
                variant.name(),
                rtl_row(rtl)
                    .items_center()
                    .gap(spacing::X6)
                    .child(text_lines(variant.name(), &[200.0], variant, theme, rtl))
                    .child(Text::new("placeholder text").variant(variant)),
            )
            .when(rtl, |item| item.items_end())
        }));
    let multiline = rtl_row(rtl)
        .items_start()
        .flex_wrap()
        .gap(spacing::X6)
        .children(
            [
                showcase_item(
                    "body-1 × 3",
                    text_lines("body-three", &[400.0; 3], TextVariant::Body1, theme, rtl),
                ),
                showcase_item(
                    "body-2 × 5 (with shorter last line)",
                    text_lines(
                        "body-five",
                        &[360.0, 360.0, 360.0, 360.0, 180.0],
                        TextVariant::Body2,
                        theme,
                        rtl,
                    ),
                ),
                showcase_item(
                    "header-1 × 2 + body-1 × 4 (mixed)",
                    v_flex()
                        .when(rtl, |column| column.items_end())
                        .gap(spacing::X2)
                        .child(text_lines(
                            "mixed-header",
                            &[280.0; 2],
                            TextVariant::Header1,
                            theme,
                            rtl,
                        ))
                        .child(text_lines(
                            "mixed-body",
                            &[400.0, 400.0, 400.0, 300.0],
                            TextVariant::Body1,
                            theme,
                            rtl,
                        )),
                ),
            ]
            .map(|item| item.when(rtl, |item| item.items_end())),
        );
    v_flex()
        .gap(spacing::X9)
        .child(showcase_group(
            "Single line — inherits from wrapping Text",
            single,
        ))
        .child(showcase_group("Multiline", multiline))
}

fn person_card(
    index: usize,
    name: &'static str,
    role: &'static str,
    visible: bool,
    rtl: bool,
) -> Card {
    let content = if visible {
        User::new()
            .avatar(Avatar::text(name))
            .name(name)
            .description(role)
            .into_any_element()
    } else {
        rtl_row(rtl)
            .items_center()
            .gap(spacing::X2)
            .child(
                Skeleton::new(format!("person-avatar-{index}"))
                    .variant(SkeletonVariant::Circle)
                    .height(32.0),
            )
            .child(v_flex().when(rtl, |column| column.items_end()).children(
                [(80.0, "name"), (120.0, "description")].map(|(width, slot)| {
                    Skeleton::new(format!("person-{slot}-{index}"))
                        .variant(SkeletonVariant::Text)
                        .text_variant(TextVariant::BodyShort)
                        .size(SkeletonSize::S)
                        .width(width)
                }),
            ))
            .into_any_element()
    };
    Card::new(format!("skeleton-person-{index}"))
        .p(spacing::X3)
        .child(div().w_full().child(content))
}

fn person_list_story(window: &mut Window, cx: &mut App, rtl: bool) -> Div {
    let state = window.use_keyed_state("skeleton-showcase-list-visible", cx, |_, _| false);
    let visible = *state.read(cx);
    let base = cx.theme().typography.body_1;
    let heading = |label: &'static str, scale: f32| {
        div()
            .font_weight(FontWeight::BOLD)
            .text_size(base.font_size * scale)
            .line_height(base.line_height)
            .when(rtl, |text| text.text_right())
            .child(label)
    };
    let heading_margin = base.font_size * (1.5 * 0.83);
    let cards = v_flex().gap(spacing::X2).children(
        [
            ("Joey", "Lead Developer"),
            ("Monica", "Product Owner"),
            ("David", "Head of Design"),
        ]
        .into_iter()
        .enumerate()
        .map(|(index, (name, role))| person_card(index, name, role, visible, rtl)),
    );
    let list = v_flex().gap(spacing::X3).child(cards).child(
        Button::new("skeleton-toggle-list")
            .label("Toggle list")
            .view(ButtonView::Action)
            .width(ButtonWidth::Max)
            .on_click(move |_, _, cx| {
                state.update(cx, |visible, cx| {
                    *visible = !*visible;
                    cx.notify();
                });
            }),
    );
    let animations = rtl_row(rtl).items_start().gap(spacing::X5).children(
        [
            ("Gradient (default)", SkeletonAnimation::Gradient),
            ("Pulse", SkeletonAnimation::Pulse),
            ("None", SkeletonAnimation::None),
        ]
        .map(|(label, animation)| {
            v_flex()
                .flex_shrink_0()
                .gap(spacing::X2)
                .child(Text::new(label))
                .child(
                    Skeleton::new(format!("showcase-{}", animation.name()))
                        .width(200.0)
                        .height(100.0)
                        .animation(animation),
                )
        }),
    );
    v_flex()
        .pt(base.font_size * (2.0 * 0.67))
        .child(heading("Skeleton", 2.0).mb(base.font_size * (2.0 * 0.67)))
        .child(heading("List", 1.5).mb(heading_margin))
        .child(list)
        .child(heading("Styled with inline prop", 1.5).my(heading_margin))
        .child(rtl_row(rtl).child(Skeleton::new("showcase-inline").width(200.0).height(100.0)))
        .child(
            heading("Animation Types", 1.5)
                .mt(heading_margin + spacing::X1)
                .mb(heading_margin),
        )
        .child(animations)
}
