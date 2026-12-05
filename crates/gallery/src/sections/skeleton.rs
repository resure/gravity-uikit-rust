//! Gallery section: Skeleton.
//!
//! Mirrors the Gravity UI Storybook "Skeleton" stories: rect/square/circle sizes, the text
//! variant (single line and multiline), all animations and a small profile-card showcase.

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Skeleton, SkeletonAnimation, SkeletonSize, SkeletonVariant, v_flex};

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

    // "Sizes" story: rect, square and circle for every size.
    let mut rects = h_flex().flex_wrap().items_start().gap(px(16.0));
    let mut squares = h_flex().flex_wrap().items_end().gap(px(16.0));
    let mut circles = h_flex().flex_wrap().items_end().gap(px(16.0));
    for size in SkeletonSize::ALL {
        rects = rects.child(
            v_flex()
                .gap(px(4.0))
                .child(
                    Skeleton::new(format!("skeleton-rect-{}", size.name()))
                        .size(size)
                        .width(160.0),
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
    let variants = [
        TextVariant::Display1,
        TextVariant::Header1,
        TextVariant::Subheader1,
        TextVariant::Body1,
        TextVariant::Caption1,
        TextVariant::Code1,
    ];
    let mut text_rows = v_flex().gap(px(10.0));
    for variant in variants {
        let metrics = variant.metrics(&theme);
        text_rows = text_rows.child(
            h_flex()
                .items_center()
                .gap(px(16.0))
                .child(
                    v_flex()
                        .w(px(240.0))
                        .text_metrics(metrics, &theme)
                        .child(
                            Skeleton::new(format!("skeleton-text-{}", variant.name()))
                                .variant(SkeletonVariant::Text)
                                .text_variant(variant),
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
    let mut animations = h_flex().items_start().gap(px(20.0));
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

    v_flex()
        .gap(px(24.0))
        .child(group("Rect", rects))
        .child(group("Square", squares))
        .child(group("Circle", circles))
        .child(group("Text variant", text_rows))
        .child(group("Multiline", multiline))
        .child(group("Animations", animations))
        .child(group("Showcase", showcase))
}
