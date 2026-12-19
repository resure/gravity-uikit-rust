//! Gallery section: Avatar.
//!
//! Mirrors the Gravity UI Storybook “Avatar / Showcase” story: every size in the `image`,
//! `icon`, `text` and `square` groups, the bordered variant, and the `normal`/`brand` themes in
//! `filled`/`outlined` views, with the portrait from the pinned AvatarStack story.

use gpui::{AnyElement, App, Div, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{Avatar, AvatarShape, AvatarSize, AvatarTheme, AvatarView};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "image",
        title: "Image",
    },
    ExampleInfo {
        id: "image-src-set",
        title: "Image Src Set",
    },
    ExampleInfo {
        id: "image-fallback",
        title: "Image Fallback",
    },
    ExampleInfo {
        id: "icon",
        title: "Icon",
    },
    ExampleInfo {
        id: "text",
        title: "Text",
    },
    ExampleInfo {
        id: "text-initials",
        title: "Text Initials",
    },
    ExampleInfo {
        id: "with-border",
        title: "With Border",
    },
    ExampleInfo {
        id: "avatar-showcase",
        title: "Showcase",
    },
];

pub(super) const STORY_IMAGE: &str = include_str!("avatar-story-image.data-url");
const STORY_IMAGE_1X: &str = include_str!("avatar-story-image-1x.data-url");

pub(super) fn showcase(
    title: &'static str,
    items: impl IntoIterator<Item = (&'static str, impl IntoElement)>,
    rtl: bool,
) -> Div {
    v_flex()
        .w_full()
        .gap(spacing::X5)
        .when(rtl, |group| group.text_right())
        .child(Text::new(title).variant(TextVariant::Display2))
        .child(
            h_flex()
                .when(rtl, |row| row.flex_row_reverse())
                .items_start()
                .flex_wrap()
                .gap(spacing::X6)
                .children(items.into_iter().map(|(caption, content)| {
                    v_flex()
                        .debug_selector(move || format!("showcase-{title}-{caption}"))
                        .flex_none()
                        .max_w_full()
                        .gap(spacing::X3)
                        .when_else(rtl, |item| item.items_end(), |item| item.items_start())
                        .child(Text::new(caption).variant(TextVariant::Subheader3))
                        .child(content)
                })),
        )
}

pub fn example(id: &'static str, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let rtl = direction(cx).is_rtl();
    let wrap = v_flex().w_full().gap(spacing::X9).when_else(
        rtl,
        |row| row.items_end(),
        |row| row.items_start(),
    );
    let image = || Avatar::img_url(STORY_IMAGE);
    let icon = || Avatar::icon(IconName::FaceRobot);
    let text = || Avatar::text("Charles Darwin");
    let border = theme.color.line_misc;

    let (avatar, label) = match id {
        "image" => (image(), "Sample avatar"),
        "image-src-set" => (
            Avatar::img_url(STORY_IMAGE_1X)
                .source_set([(2.0, STORY_IMAGE)])
                .size(AvatarSize::Xl),
            "Sample avatar",
        ),
        "image-fallback" => (
            Avatar::img_url("random_link").fallback_image(STORY_IMAGE),
            "Fallback demonstration",
        ),
        "icon" => (icon().theme(AvatarTheme::Brand), "Icon"),
        "text" => (Avatar::text("UI").theme(AvatarTheme::Brand), "UI"),
        "text-initials" => (text().theme(AvatarTheme::Brand), "CD"),
        "with-border" => (image().border_color(border), "Image with border"),
        "avatar-showcase" => {
            let colored_icon = icon()
                .background_color(theme.color.base_brand)
                .text_color(theme.color.text_brand_contrast);
            let colored_text = text()
                .background_color(theme.color.base_generic_medium)
                .text_color(theme.color.text_primary);
            let examples = [
                ("Image", image()),
                ("Icon", colored_icon),
                ("Text", colored_text.clone()),
                ("Square", colored_text.shape(AvatarShape::Square)),
            ];
            let variants = [
                (
                    "normal / filled icon",
                    AvatarTheme::Normal,
                    AvatarView::Filled,
                ),
                (
                    "brand / filled icon",
                    AvatarTheme::Brand,
                    AvatarView::Filled,
                ),
                (
                    "normal / outlined icon",
                    AvatarTheme::Normal,
                    AvatarView::Outlined,
                ),
                (
                    "brand / outlined icon",
                    AvatarTheme::Brand,
                    AvatarView::Outlined,
                ),
            ];
            return wrap
                .children(examples.map(|(caption, avatar)| {
                    let items = [false, true].into_iter().flat_map(|bordered| {
                        let avatar = avatar.clone();
                        AvatarSize::ALL.map(move |size| {
                            let mut avatar = avatar.clone().size(size);
                            if bordered {
                                avatar = avatar.border_color(border);
                            }
                            let suffix = if bordered { " and border" } else { "" };
                            let label: gpui::SharedString = format!(
                                "{caption} avatar with {} size{suffix}",
                                size.name().to_uppercase()
                            )
                            .into();
                            (
                                size.name(),
                                avatar
                                    .accessible_image(gpui::ElementId::Name(label.clone()), label),
                            )
                        })
                    });
                    showcase(caption, items, rtl)
                }))
                .children(
                    [("Theme / view icon", icon()), ("Theme / view text", text())].map(
                        |(caption, avatar)| {
                            showcase(
                                caption,
                                variants.map(|(label, theme, view)| {
                                    (
                                        label,
                                        avatar
                                            .clone()
                                            .theme(theme)
                                            .view(view)
                                            .size(AvatarSize::L)
                                            .accessible_image(
                                                gpui::ElementId::Name(
                                                    format!("{caption}-{label}").into(),
                                                ),
                                                format!(
                                                    "{caption}, {}",
                                                    label.trim_end_matches(" icon")
                                                ),
                                            ),
                                    )
                                }),
                                rtl,
                            )
                        },
                    ),
                );
        }
        _ => unreachable!(),
    };
    wrap.child(avatar.accessible_image(id, label))
}

pub(super) const PORTRAIT_DATA_URL: &str = concat!(
    "data:image/jpeg;base64,/9j/4AAQSkZJRgABAQIAcQBxAAD/2wBDAAwICQsJCAwLCgsODQwOEh4UEhEREiUbHBYeLCcuL",
    "isnKyoxN0Y7MTRCNCorPVM+QkhKTk9OLztWXFVMW0ZNTkv/2wBDAQ0ODhIQEiQUFCRLMisyS0tLS0tLS0tLS0tLS0tLS0tLS",
    "0tLS0tLS0tLS0tLS0tLS0tLS0tLS0tLS0tLS0tLS0v/wAARCAAwADADASIAAhEBAxEB/8QAGwAAAQUBAQAAAAAAAAAAAAAAB",
    "QABBAYHAgP/xAAuEAACAQIFAwMDAwUAAAAAAAABAgMEEQAFBiExEkFREzJhFCKRcYHBFiNCodH/xAAWAQEBAQAAAAAAAAAAA",
    "AAAAAADBAL/xAAeEQACAgMAAwEAAAAAAAAAAAAAAQIDERIhExQxMv/aAAwDAQACEQMRAD8Ao2lNLVmp6mWOmkjihg6TNK59o",
    "J7AcmwJ7DbkY2fItOZXkEXRl9KqyEWeZvukfi928GwNhYX7Y607ksGnsohoKduvouzyFQpkY8k2/A52AFzbEjMKwUdOZCLsT",
    "ZV8nAWW68Q1dexKZwu5IH64QN99jiqSSyVDl5mLMfwMPFPLTOHhci3a+x/bE3mln6WessBbPNOZXn8RWvpVaQLZJl+2RObWb",
    "wLk2NxftjGNV6WrNMVMcdTJHLDP1GGVD7gD3B4NiD3G/JxuVDWJWQh12Ye5fBxG1FksGocomoJ26OuzJIFBMbDgi/4PGxIuL",
    "4pqt24yOyvUIsbscVHUmYlM5SksS3pdagmy27m+La3uOAWoaP1p6Opvb0mKn4viZ9m8lFT1w0DqJPq1J+sQEf4om/8AvHLUl",
    "SZbfVIinhWILkebWwSZYqaWOSSW543AAAwkoMtWsSuMdqpoyqsxPHfbjCKMRHOYN0rUVqZ3VQVQX0gtlkAt1nkfzi4qd8Aso",
    "hL1c0wH9tWsD84OL7sYX7WA7Op5I+X10GaZdT11K3VDOgddwSPINr7g7EdiDh6iFaiB4n9ri36YyPQetpMhkWhr2aTLHbbuY",
    "CeWA7r5H7je4OuUdTT5jSRVdFMs0Eq9SOvB/wCH47YW6pt7RArsS4ys1lJNCyRzySIVO0qGwcYVFQWkl9F3lmmsOp2LdAHf4",
    "xaJIg6lZEDKexFxhRwrGLRxhR4AtgdpfMFO6wedHTpSU6wpuF5J7nucPX10GV5dUV1U3TFAhdtwCfAF7bk7AdyRh6ypp8upJ",
    "autmWGCIdTu3AH8n4HOMg1/rH+oZlo6MdOXQP1KxX7pWsR1fAsTYfNz4DU1NPaRNZYnxH//2Q==",
);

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
        .child(h_flex().items_end().gap(px(18.0)).children(cells))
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
            .map(|size| avatar_cell(size, Avatar::img_url(PORTRAIT_DATA_URL)))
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
            .map(|size| {
                avatar_cell(
                    size,
                    Avatar::text("Charles Darwin").shape(AvatarShape::Square),
                )
            })
            .collect(),
    );

    let bordered_group = group(
        "With border",
        AvatarSize::ALL
            .into_iter()
            .map(|size| avatar_cell(size, Avatar::text("Charles Darwin").border_color(border)))
            .collect(),
    );
    let theme_group = v_flex()
        .gap(px(10.0))
        .child(Text::new("Theme / view"))
        .child(h_flex().items_end().gap(px(18.0)).children(vec![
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
        ]));

    v_flex()
        .gap(px(24.0))
        .child(
            h_flex()
                .items_start()
                .flex_wrap()
                .gap(px(72.0))
                .child(image_group)
                .child(icon_group),
        )
        .child(
            h_flex()
                .items_start()
                .flex_wrap()
                .gap(px(72.0))
                .child(text_group)
                .child(square_group),
        )
        .child(
            h_flex()
                .items_start()
                .flex_wrap()
                .gap(px(72.0))
                .child(bordered_group)
                .child(theme_group),
        )
        .child(group(
            "Image fallback and border",
            vec![
                Avatar::img_url("data:image/png;base64,invalid")
                    .fallback_image(PORTRAIT_DATA_URL)
                    .with_image_border(true)
                    .size(AvatarSize::Xl)
                    .into_any_element(),
            ],
        ))
}
