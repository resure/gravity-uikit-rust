//! Gallery section: UserLabel.
//!
//! Mirrors the Gravity UI Storybook “UserLabel” stories: the `person`/`email`/`empty` types in
//! every size, the `outlined`/`clear` views, closable chips (clicking the “x” removes the chip)
//! and clickable chips with a click counter. The description is only shown for the `l`/`xl`
//! sizes, exactly like `UserLabel.tsx`.

use gpui::{App, IntoElement, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{AvatarSize, UserLabel, UserLabelSize, UserLabelType, UserLabelView};

use super::ExampleInfo;
use super::avatar::{STORY_IMAGE, showcase};

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "image",
        title: "Image",
    },
    ExampleInfo {
        id: "email",
        title: "Email",
    },
    ExampleInfo {
        id: "empty",
        title: "Empty",
    },
    ExampleInfo {
        id: "long-text",
        title: "Long Text",
    },
    ExampleInfo {
        id: "clickable",
        title: "Clickable",
    },
    ExampleInfo {
        id: "closable",
        title: "Closable",
    },
    ExampleInfo {
        id: "user-label-showcase",
        title: "Showcase",
    },
];

pub fn example(id: &'static str, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let wrap = v_flex().w_full().gap(spacing::X9).when_else(
        rtl,
        |row| row.items_end(),
        |row| row.items_start(),
    );
    let size = UserLabelSize::S;
    let label = match id {
        "default" => person_label(size),
        "image" => image_label(size),
        "email" => email_label(size),
        "empty" => empty_label(size),
        "long-text" => long_text(size),
        "clickable" => clickable(size),
        "closable" => closable(size),
        "user-label-showcase" => return label_showcase(wrap, rtl),
        _ => unreachable!(),
    };
    wrap.child(label)
}

fn image_label(size: UserLabelSize) -> UserLabel {
    UserLabel::new(format!("image-{}", size.name()), PERSON)
        .description(EMAIL)
        .avatar_url(STORY_IMAGE)
        .size(size)
}

fn long_text(size: UserLabelSize) -> UserLabel {
    UserLabel::new("long-text", PERSON.repeat(100)).size(size)
}

fn clickable(size: UserLabelSize) -> UserLabel {
    UserLabel::new("clickable", PERSON)
        .size(size)
        .on_click(|_, _, _| println!("clicked"))
}

fn closable(size: UserLabelSize) -> UserLabel {
    UserLabel::new(format!("closable-{}", size.name()), PERSON)
        .size(size)
        .description(EMAIL)
        .on_close_click(|_, _, _| println!("closed"))
}

fn view_label(view: UserLabelView, size: UserLabelSize) -> UserLabel {
    UserLabel::new(format!("view-{view:?}-{}", size.name()), PERSON)
        .description(EMAIL)
        .size(size)
        .view(view)
}

fn label_showcase(wrap: gpui::Div, rtl: bool) -> gpui::Div {
    let labels = [
        ("Person", person_label as fn(UserLabelSize) -> UserLabel),
        ("Image", image_label),
        ("Email", email_label),
        ("Empty", empty_label),
        ("Closable", closable),
    ];
    wrap.children(labels.map(|(caption, build)| {
        showcase(
            caption,
            UserLabelSize::ALL.map(|size| (size.name(), build(size))),
            rtl,
        )
    }))
    .child(showcase(
        "View",
        [
            ("outlined / s", UserLabelView::Outlined, UserLabelSize::S),
            ("outlined / l", UserLabelView::Outlined, UserLabelSize::L),
            ("clear / s", UserLabelView::Clear, UserLabelSize::S),
            ("clear / l", UserLabelView::Clear, UserLabelSize::L),
        ]
        .map(|(caption, view, size)| (caption, view_label(view, size))),
        rtl,
    ))
}

/// The person demo text/description from Gravity's story.
const PERSON: &str = "Charles Darwin";
const EMAIL: &str = "charles.darwin@gmail.com";

fn row(label: &'static str, demo: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(6.0))
        .child(
            Text::new(label)
                .variant(TextVariant::Body1)
                .color(TextColor::Secondary),
        )
        .child(demo)
}

/// A person label of `size` for the size showcase.
fn person_label(size: UserLabelSize) -> UserLabel {
    UserLabel::new(format!("person-{}", size.name()), PERSON)
        .size(size)
        .description(EMAIL)
}

/// An email label of `size`.
fn email_label(size: UserLabelSize) -> UserLabel {
    UserLabel::new(format!("email-{}", size.name()), EMAIL)
        .label_type(UserLabelType::Email)
        .size(size)
}

/// An “empty” label of `size` (no avatar).
fn empty_label(size: UserLabelSize) -> UserLabel {
    UserLabel::new(format!("empty-{}", size.name()), PERSON)
        .label_type(UserLabelType::Empty)
        .size(size)
        .description(EMAIL)
}

/// The demo state: closable members and the clickable counter.
struct UserLabelDemo {
    members: Vec<SharedString>,
    clicks: usize,
    rtl_visible: bool,
}

impl Render for UserLabelDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sizes_row = h_flex().flex_wrap().items_start().gap(px(12.0)).children(
            AvatarSize::ALL
                .into_iter()
                .map(person_label)
                .collect::<Vec<_>>(),
        );

        let email_row = h_flex().flex_wrap().items_start().gap(px(12.0)).children(
            [AvatarSize::Xs, AvatarSize::M, AvatarSize::L, AvatarSize::Xl]
                .into_iter()
                .map(email_label)
                .collect::<Vec<_>>(),
        );

        let empty_row = h_flex().flex_wrap().items_start().gap(px(12.0)).children(
            [AvatarSize::S, AvatarSize::M, AvatarSize::L, AvatarSize::Xl]
                .into_iter()
                .map(empty_label)
                .collect::<Vec<_>>(),
        );

        let portrait = UserLabel::new("portrait-label", PERSON)
            .size(UserLabelSize::L)
            .description(EMAIL)
            .avatar_url(super::avatar::PORTRAIT_DATA_URL);

        let view_row = h_flex()
            .flex_wrap()
            .items_center()
            .gap(px(16.0))
            .child(
                v_flex()
                    .gap(px(4.0))
                    .child(
                        Text::new("outlined / s")
                            .variant(TextVariant::Caption1)
                            .color(TextColor::Hint),
                    )
                    .child(view_label(UserLabelView::Outlined, UserLabelSize::S)),
            )
            .child(
                v_flex()
                    .gap(px(4.0))
                    .child(
                        Text::new("outlined / l")
                            .variant(TextVariant::Caption1)
                            .color(TextColor::Hint),
                    )
                    .child(view_label(UserLabelView::Outlined, UserLabelSize::L)),
            )
            .child(
                v_flex()
                    .gap(px(4.0))
                    .child(
                        Text::new("clear / s")
                            .variant(TextVariant::Caption1)
                            .color(TextColor::Hint),
                    )
                    .child(view_label(UserLabelView::Clear, UserLabelSize::S)),
            )
            .child(
                v_flex()
                    .gap(px(4.0))
                    .child(
                        Text::new("clear / l")
                            .variant(TextVariant::Caption1)
                            .color(TextColor::Hint),
                    )
                    .child(view_label(UserLabelView::Clear, UserLabelSize::L)),
            );

        let members = self.members.clone();
        let mut closable_row = h_flex().flex_wrap().items_center().gap(px(12.0));
        for (index, _) in members.iter().enumerate() {
            let name = members[index].clone();
            closable_row = closable_row.child(
                UserLabel::new(format!("member-{index}"), name)
                    .size(UserLabelSize::L)
                    .description("member@gravity-ui.com")
                    .on_close_click(cx.listener(move |this, _, _, cx| {
                        if index < this.members.len() {
                            this.members.remove(index);
                        }
                        cx.notify();
                    })),
            );
        }

        let clickable = h_flex()
            .items_center()
            .gap(px(16.0))
            .child(
                UserLabel::new("clickable-label", PERSON)
                    .size(UserLabelSize::L)
                    .description(EMAIL)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
            .child(
                Text::new(format!("clicked {} time(s)", self.clicks))
                    .variant(TextVariant::Body1)
                    .color(TextColor::Secondary),
            );

        // The label truncates long text with an ellipsis when the container is narrow
        // (`@include mixins.overflow-ellipsis()` on `&__text`).
        let long_text = div().w(px(300.0)).child(
            UserLabel::new("long-label", PERSON.repeat(8))
                .size(UserLabelSize::M)
                .description(EMAIL.repeat(4)),
        );
        let rtl = ThemeProvider::new(cx.theme().clone())
            .id("rtl-user-labels")
            .direction(Direction::Rtl)
            .children(self.rtl_visible.then(|| {
                UserLabel::new("rtl-member", PERSON)
                    .size(UserLabelSize::L)
                    .description(EMAIL)
                    .on_close_click(cx.listener(|this, _, _, cx| {
                        this.rtl_visible = false;
                        cx.notify();
                    }))
            }));

        v_flex()
            .gap(px(18.0))
            .child(row("Person", sizes_row))
            .child(row("Email", email_row))
            .child(row("Empty", empty_row))
            .child(row("View", view_row))
            .child(row("Closable", closable_row))
            .child(row("Clickable", clickable))
            .child(row("Long text (300px)", long_text))
            .child(row("Image avatar", h_flex().child(portrait)))
            .child(row("Right to left", rtl))
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-user-label", cx, |_, _| UserLabelDemo {
        members: vec![
            "Charles Darwin".into(),
            "Isaac Newton".into(),
            "Ada Lovelace".into(),
        ],
        clicks: 0,
        rtl_visible: true,
    })
}
