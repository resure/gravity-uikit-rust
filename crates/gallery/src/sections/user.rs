//! Gallery section: User.
//!
//! Mirrors the Gravity UI Storybook “User” stories: every size of the avatar + name +
//! description layout, and the avatar variations (initials, icon, image placeholder). The
//! description is hidden for the compact sizes `3xs`/`2xs`/`xs`, exactly like `User.tsx`.
//!
//! Gravity's stories use photographs for the avatars; the gallery uses themed initials and the
//! icon/image variants instead (see the `avatar` module docs for the image-loader deviation).

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Avatar, AvatarSize, AvatarTheme, User};

/// A small caption above a demo cell.
fn caption(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Body1)
        .color(TextColor::Secondary)
}

/// One size demo: the size caption above the user.
fn size_cell(size: AvatarSize) -> impl IntoElement {
    v_flex()
        .gap(px(6.0))
        .child(caption(size.name()))
        .child(
            User::new()
                .size(size)
                .avatar(Avatar::text("Isaac"))
                .name("Isaac")
                .description("user@gravity-ui.com"),
        )
}

pub fn section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();

    let sizes = h_flex().flex_wrap().items_start().gap(px(36.0)).children(
        AvatarSize::ALL
            .into_iter()
            .map(size_cell)
            .collect::<Vec<_>>(),
    );

    let avatar_variants = h_flex()
        .items_start()
        .gap(px(48.0))
        .child(
            v_flex()
                .gap(px(6.0))
                .child(caption("icon avatar"))
                .child(
                    User::new()
                        .size(AvatarSize::L)
                        .avatar(Avatar::icon(IconName::FaceRobot).theme(AvatarTheme::Brand))
                        .name("Robot")
                        .description("service account"),
                ),
        )
        .child(
            v_flex().gap(px(6.0)).child(caption("image placeholder")).child(
                User::new()
                    .size(AvatarSize::L)
                    .avatar("https://example.com/isaac.png")
                    .name("Isaac")
                    .description("user@gravity-ui.com"),
            ),
        )
        .child(
            v_flex().gap(px(6.0)).child(caption("bordered initials")).child(
                User::new()
                    .size(AvatarSize::L)
                    .avatar(Avatar::text("Isaac").border_color(theme.color.line_generic_solid))
                    .name("Isaac")
                    .description("user@gravity-ui.com"),
            ),
        );

    let content_variants = h_flex()
        .items_start()
        .gap(px(48.0))
        .child(
            v_flex()
                .gap(px(6.0))
                .child(caption("name only"))
                .child(User::new().name("Isaac")),
        )
        .child(
            v_flex()
                .gap(px(6.0))
                .child(caption("name + description, no avatar"))
                .child(
                    User::new()
                        .name("Isaac")
                        .description("user@gravity-ui.com"),
                ),
        )
        .child(
            v_flex()
                .gap(px(6.0))
                .child(caption("xl typography"))
                .child(
                    User::new()
                        .size(AvatarSize::Xl)
                        .avatar(Avatar::text("Isaac"))
                        .name("Isaac")
                        .description("user@gravity-ui.com"),
                ),
        );

    v_flex()
        .gap(px(24.0))
        .child(
            v_flex().gap(px(12.0)).child(caption("Size")).child(sizes),
        )
        .child(
            v_flex()
                .gap(px(12.0))
                .child(caption("Avatar"))
                .child(avatar_variants),
        )
        .child(
            v_flex()
                .gap(px(12.0))
                .child(caption("Content"))
                .child(content_variants),
        )
}
