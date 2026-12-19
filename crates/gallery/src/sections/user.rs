//! Gallery section: User.
//!
//! Mirrors the Gravity UI Storybook “User” stories: every size of the avatar + name +
//! description layout and the initials, icon and image avatar variations. The
//! description is hidden for the compact sizes `3xs`/`2xs`/`xs`, exactly like `User.tsx`.

use gpui::{App, Context, IntoElement, Render, Window, prelude::*, px};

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

pub fn example(id: &'static str, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let wrap = v_flex()
        .w_full()
        .when_else(rtl, |row| row.items_end(), |row| row.items_start());
    match id {
        "default" => wrap.child(default_user("isaac")),
        "user-showcase" => wrap.child(user_showcase(rtl)),
        _ => unreachable!(),
    }
}

fn default_user(id: &'static str) -> User {
    User::new()
        .avatar(Avatar::img_url(STORY_IMAGE).accessible_image(id, "Isaac's avatar"))
        .name("Isaac")
        .description("user@gravity-ui.com")
}

fn user_showcase(rtl: bool) -> impl IntoElement {
    showcase(
        "Size",
        AvatarSize::ALL.map(|size| (size.name(), default_user(size.name()).size(size))),
        rtl,
    )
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

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn user_sizes_fit_the_canvas_and_recover_their_natural_width(cx: &mut gpui::TestAppContext) {
    struct Page;
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            user_showcase(false)
        }
    }
    cx.update(gravity_uikit::init);
    let (_, cx) = cx.add_window_view(|_, _| Page);
    let measure = |cx: &mut gpui::VisualTestContext, width| {
        cx.simulate_resize(gpui::size(px(width), px(900.)));
        cx.run_until_parked();
        cx.debug_bounds("showcase-Size-xl").unwrap()
    };
    let wide = measure(cx, 1100.);
    let narrow = measure(cx, 158.);
    assert!(wide.size.width > narrow.size.width);
    assert!(narrow.right() <= px(158.));
    assert_eq!(measure(cx, 1100.).size.width, wide.size.width);
}
