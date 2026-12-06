//! Gallery section: User.
//!
//! Mirrors the Gravity UI Storybook “User” stories: every size of the avatar + name +
//! description layout and the initials, icon and image avatar variations. The
//! description is hidden for the compact sizes `3xs`/`2xs`/`xs`, exactly like `User.tsx`.

use gpui::{App, Context, IntoElement, Render, TextRun, Window, div, font, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::direction;
use gravity_uikit::{Avatar, AvatarSize, AvatarTheme, User};

use super::ExampleInfo;
use super::avatar::{PORTRAIT_DATA_URL, STORY_IMAGE, showcase};

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "user-showcase",
        title: "Showcase",
    },
];

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    const NAME: &str = "Isaac";
    const DESCRIPTION: &str = "user@gravity-ui.com";
    let rtl = direction(cx).is_rtl();
    let user = || {
        User::new()
            .avatar(STORY_IMAGE)
            .name(NAME)
            .description(DESCRIPTION)
    };
    let wrap = v_flex()
        .w_full()
        .when_else(rtl, |row| row.items_end(), |row| row.items_start());
    match id {
        "default" => wrap.child(user()),
        "user-showcase" => {
            let theme = cx.theme();
            let metrics = TextVariant::BodyShort.metrics(theme);
            let mut face = font(theme.font_family(metrics.font_family));
            face.weight = metrics.font_weight;
            let width = |text: &'static str| {
                window
                    .text_system()
                    .shape_line(
                        text.into(),
                        metrics.font_size,
                        &[TextRun {
                            len: text.len(),
                            font: face.clone(),
                            color: theme.color.text_primary.into(),
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        }],
                        None,
                    )
                    .width
                    .ceil()
            };
            let name = width(NAME);
            let description = width(DESCRIPTION);
            wrap.child(showcase(
                "Size",
                AvatarSize::ALL.map(|size| {
                    let width = size.size()
                        + match size {
                            AvatarSize::X3s | AvatarSize::X2s | AvatarSize::Xs => name + px(6.0),
                            AvatarSize::S => description + px(6.0),
                            AvatarSize::M => description + px(8.0),
                            AvatarSize::L | AvatarSize::Xl => description + px(12.0),
                        };
                    (size.name(), div().w(width).child(user().size(size)))
                }),
                rtl,
            ))
        }
        _ => unreachable!(),
    }
}

/// A small caption above a demo cell.
fn caption(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Body1)
        .color(TextColor::Secondary)
}

/// One size demo: the size caption above the user.
fn size_cell(size: AvatarSize) -> impl IntoElement {
    v_flex().gap(px(6.0)).child(caption(size.name())).child(
        User::new()
            .size(size)
            .avatar(Avatar::text("Isaac"))
            .name("Isaac")
            .description("user@gravity-ui.com"),
    )
}

struct VerifiedName;

impl Render for VerifiedName {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .when(direction(cx).is_rtl(), |name| name.flex_row_reverse())
            .gap(px(4.0))
            .child("Ada Lovelace")
            .child(Icon::new(IconName::CircleCheck).size(px(12.0)))
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let name = window.use_keyed_state("user-verified-name", cx, |_, _| VerifiedName);
    let theme = cx.theme();

    let sizes = h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .flex_wrap()
        .items_start()
        .gap(px(36.0))
        .children(
            AvatarSize::ALL
                .into_iter()
                .map(size_cell)
                .collect::<Vec<_>>(),
        );

    let avatar_variants = h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .items_start()
        .flex_wrap()
        .gap(px(48.0))
        .child(
            v_flex().gap(px(6.0)).child(caption("icon avatar")).child(
                User::new()
                    .size(AvatarSize::L)
                    .avatar(Avatar::icon(IconName::FaceRobot).theme(AvatarTheme::Brand))
                    .name("Robot")
                    .description("service account"),
            ),
        )
        .child(
            v_flex().gap(px(6.0)).child(caption("image avatar")).child(
                User::new()
                    .size(AvatarSize::L)
                    .avatar(PORTRAIT_DATA_URL)
                    .name("Isaac")
                    .description("user@gravity-ui.com"),
            ),
        )
        .child(
            v_flex()
                .gap(px(6.0))
                .child(caption("bordered initials"))
                .child(
                    User::new()
                        .size(AvatarSize::L)
                        .avatar(Avatar::text("Isaac").border_color(theme.color.line_generic_solid))
                        .name("Isaac")
                        .description("user@gravity-ui.com"),
                ),
        );

    let content_variants = h_flex()
        .when(rtl, |row| row.flex_row_reverse())
        .items_start()
        .flex_wrap()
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
                .child(User::new().name("Isaac").description("user@gravity-ui.com")),
        )
        .child(
            v_flex().gap(px(6.0)).child(caption("xl typography")).child(
                User::new()
                    .size(AvatarSize::Xl)
                    .avatar(Avatar::text("Isaac"))
                    .name("Isaac")
                    .description("user@gravity-ui.com"),
            ),
        )
        .child(
            User::new()
                .avatar(Avatar::text("Ada Lovelace"))
                .name_view(name)
                .description("ada@gravity-ui.com"),
        );

    v_flex()
        .gap(px(24.0))
        .child(v_flex().gap(px(12.0)).child(caption("Size")).child(sizes))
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
