//! Gallery section: Avatar.
//!
//! Mirrors the Gravity UI Storybook “Avatar / Showcase” story: every size in the `image`,
//! `icon`, `text` and `square` groups, the bordered variant, and the `normal`/`brand` themes in
//! `filled`/`outlined` views. Gravity's showcase uses photographs for the image group; since the
//! crate deliberately has no image loader, the image group renders the documented neutral
//! placeholder instead.

use gpui::{AnyElement, App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Avatar, AvatarShape, AvatarSize, AvatarTheme, AvatarView};

/// The caption under a showcase cell.
fn size_label(size: AvatarSize) -> impl IntoElement {
    Text::new(size.name())
        .variant(TextVariant::Body1)
        .color(TextColor::Secondary)
}

/// One showcase cell: the size caption above the avatar, like `ShowcaseItem` in Gravity's demo
/// pages.
fn avatar_cell(size: AvatarSize, avatar: Avatar) -> AnyElement {
    v_flex()
        .items_center()
        .gap(px(6.0))
        .child(size_label(size))
        .child(avatar.size(size))
        .into_any_element()
}

/// A titled group of showcase cells (`Showcase` + `ShowcaseItem` in Gravity's demo pages).
fn group(title: &'static str, cells: Vec<AnyElement>) -> impl IntoElement {
    v_flex()
        .gap(px(10.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(
            h_flex()
                .items_end()
                .gap(px(18.0))
                .children(cells),
        )
}

/// The theme/view demonstration cell: an avatar plus a small caption underneath.
fn theme_cell(caption: &'static str, avatar: Avatar) -> AnyElement {
    v_flex()
        .items_center()
        .gap(px(6.0))
        .child(
            Text::new(caption)
                .variant(TextVariant::Caption1)
                .color(TextColor::Hint),
        )
        .child(avatar.size(AvatarSize::L))
        .into_any_element()
}

pub fn section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let border = theme.color.line_generic_solid;

    let image_group = group(
        "Image",
        AvatarSize::ALL
            .into_iter()
            .map(|size| {
                avatar_cell(
                    size,
                    Avatar::img_url("https://example.com/gravity-avatar.png"),
                )
            })
            .collect(),
    );
    let icon_group = group(
        "Icon",
        AvatarSize::ALL
            .into_iter()
            .map(|size| {
                avatar_cell(
                    size,
                    Avatar::icon(IconName::FaceRobot).theme(AvatarTheme::Brand),
                )
            })
            .collect(),
    );

    let text_group = group(
        "Text",
        AvatarSize::ALL
            .into_iter()
            .map(|size| avatar_cell(size, Avatar::text("Charles Darwin")))
            .collect(),
    );
    let square_group = group(
        "Square",
        AvatarSize::ALL
            .into_iter()
            .map(|size| avatar_cell(size, Avatar::text("Charles Darwin").shape(AvatarShape::Square)))
            .collect(),
    );

    let bordered_group = group(
        "With border",
        AvatarSize::ALL
            .into_iter()
            .map(|size| {
                avatar_cell(size, Avatar::text("Charles Darwin").border_color(border))
            })
            .collect(),
    );
    let theme_group = v_flex().gap(px(10.0)).child(Text::new("Theme / view")).child(
        h_flex().items_end().gap(px(18.0)).children(vec![
            theme_cell(
                "normal / filled",
                Avatar::icon(IconName::FaceRobot).theme(AvatarTheme::Normal),
            ),
            theme_cell(
                "brand / filled",
                Avatar::icon(IconName::FaceRobot).theme(AvatarTheme::Brand),
            ),
            theme_cell(
                "normal / outlined",
                Avatar::icon(IconName::FaceRobot)
                    .theme(AvatarTheme::Normal)
                    .view(AvatarView::Outlined),
            ),
            theme_cell(
                "brand / outlined",
                Avatar::icon(IconName::FaceRobot)
                    .theme(AvatarTheme::Brand)
                    .view(AvatarView::Outlined),
            ),
            theme_cell(
                "normal / filled text",
                Avatar::text("Charles Darwin").theme(AvatarTheme::Normal),
            ),
            theme_cell(
                "brand / filled text",
                Avatar::text("Charles Darwin").theme(AvatarTheme::Brand),
            ),
        ]),
    );

    v_flex()
        .gap(px(24.0))
        .child(
            h_flex()
                .items_start()
                .gap(px(72.0))
                .child(image_group)
                .child(icon_group),
        )
        .child(
            h_flex()
                .items_start()
                .gap(px(72.0))
                .child(text_group)
                .child(square_group),
        )
        .child(
            h_flex()
                .items_start()
                .gap(px(72.0))
                .child(bordered_group)
                .child(theme_group),
        )
}
