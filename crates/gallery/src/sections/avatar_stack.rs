//! Gallery section: AvatarStack.
//!
//! Mirrors the Gravity UI Storybook “AvatarStack” stories: the default stack, the `max`/`total`
//! interaction (including the “omit the +1 badge” rule), all overlap sizes, the `counter`/`dots`
//! more variants, every badge size and the clickable more button (`MoreButton`).
//!
//! The default stack uses the pinned portrait. The size and overlap examples use initials.

use gpui::{App, IntoElement, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::direction;
use gravity_uikit::{
    AVATAR_STACK_DEFAULT_MAX, Avatar, AvatarSize, AvatarStack, AvatarStackMoreButton,
    AvatarStackMoreVariant, AvatarStackOverlap, AvatarTheme, Tooltip,
};

use super::ExampleInfo;
use super::avatar::{PORTRAIT_DATA_URL, STORY_IMAGE};

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "single-item",
        title: "Single Item",
    },
    ExampleInfo {
        id: "more-button",
        title: "More Button",
    },
    ExampleInfo {
        id: "total",
        title: "Total",
    },
    ExampleInfo {
        id: "more-button-omit",
        title: "More Button Omit",
    },
    ExampleInfo {
        id: "custom-more-button",
        title: "Custom More Button",
    },
];

pub fn example(id: &'static str, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let stack = match id {
        "default" => default_stack(cx),
        "single-item" => single_item(cx),
        "more-button" => more_button(cx),
        "total" => total_stack(cx),
        "more-button-omit" => omit_badge(cx),
        "custom-more-button" => custom_more(cx),
        _ => unreachable!(),
    };
    v_flex()
        .w_full()
        .when_else(rtl, |row| row.items_end(), |row| row.items_start())
        .child(stack)
}

fn portraits(count: usize, cx: &App) -> impl ExactSizeIterator<Item = Avatar> + use<> {
    let ring = cx.theme().color.line_generic_solid;
    (0..count).map(move |index| {
        Avatar::img_url(STORY_IMAGE)
            .border_color(ring)
            .accessible_image(index, format!("User {}", index + 1))
    })
}

fn default_stack(cx: &App) -> AvatarStack {
    AvatarStack::from_avatars("story-avatar-stack-default", portraits(22, cx))
}

fn single_item(cx: &App) -> AvatarStack {
    AvatarStack::from_avatars("story-avatar-stack-single-item", portraits(1, cx))
}

fn more_button(cx: &App) -> AvatarStack {
    AvatarStack::from_avatars("story-avatar-stack-more-button", portraits(6, cx))
}

fn total_stack(cx: &App) -> AvatarStack {
    AvatarStack::from_avatars("story-avatar-stack-total", portraits(6, cx)).total(12)
}

fn omit_badge(cx: &App) -> AvatarStack {
    AvatarStack::from_avatars("story-avatar-stack-more-button-omit", portraits(4, cx)).max(3)
}

fn custom_more(cx: &App) -> AvatarStack {
    AvatarStack::from_avatars("story-avatar-stack-custom-more-button", portraits(26, cx))
        .render_more(|count| {
            Tooltip::new("Somehow display list of all other items").trigger(
                "avatar-stack-more-story-tooltip",
                AvatarStackMoreButton::new("avatar-stack-more-story-button", count)
                    .accessibility_label("Rest of the users"),
            )
        })
}

/// A ringed avatar in one of the visible themes, used to make the overlap readable.
fn avatar(text: &'static str, brand: bool, ring: gpui::Rgba) -> Avatar {
    let avatar = Avatar::text(text).border_color(ring);
    if brand {
        avatar.theme(AvatarTheme::Brand)
    } else {
        avatar
    }
}

fn row(label: &'static str, demo: impl IntoElement, rtl: bool) -> impl IntoElement {
    h_flex()
        .when(rtl, |row| row.w_full().flex_row_reverse().text_right())
        .items_center()
        .gap(px(16.0))
        .child(
            div()
                .w(px(150.0))
                .flex_shrink_0()
                .child(Text::new(label).variant(TextVariant::Body2)),
        )
        .child(demo)
}

/// The demo state: counts how often the clickable more button was pressed.
struct AvatarStackDemo {
    clicks: usize,
}

impl Render for AvatarStackDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let ring = theme.color.line_generic_solid;
        let rtl = direction(cx).is_rtl();

        let people = |brands: &[bool]| -> Vec<Avatar> {
            brands
                .iter()
                .enumerate()
                .map(|(index, brand)| {
                    let text = ["CD", "IN", "UI", "GW", "LG", "ZK"][index % 6];
                    avatar(text, *brand, ring)
                })
                .collect()
        };

        let default_stack = AvatarStack::new("stack-default")
            .avatars((0..5).map(|_| Avatar::img_url(PORTRAIT_DATA_URL).border_color(ring)));
        let total_stack = AvatarStack::new("stack-total")
            .avatars(people(&[false, true, false, true, false, true]))
            .total(12);
        let omit_stack = AvatarStack::new("stack-omit")
            .avatars(people(&[false, true, false, true]))
            .max(AVATAR_STACK_DEFAULT_MAX);
        let dots_stack = AvatarStack::new("stack-dots")
            .avatars(people(&[false, true, false, true, false, true]))
            .more_variant(AvatarStackMoreVariant::Dots);

        let overlap_row = h_flex().flex_wrap().items_center().gap(px(28.0)).children(
            AvatarSize::ALL
                .into_iter()
                .filter(|size| {
                    matches!(
                        size,
                        AvatarSize::Xs | AvatarSize::M | AvatarSize::L | AvatarSize::Xl
                    )
                })
                .map(|size| {
                    let overlap = match size {
                        AvatarSize::Xl => AvatarStackOverlap::L,
                        AvatarSize::L => AvatarStackOverlap::M,
                        _ => AvatarStackOverlap::S,
                    };
                    let avatars = (0..5)
                        .map(|index| {
                            let text = ["CD", "IN", "UI", "GW", "LG"][index % 5];
                            avatar(text, index % 2 == 0, ring).size(size)
                        })
                        .collect::<Vec<_>>();
                    v_flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            Text::new(size.name())
                                .variant(TextVariant::Caption1)
                                .color(TextColor::Hint),
                        )
                        .child(
                            AvatarStack::new(format!("stack-size-{}", size.name()))
                                .avatars(avatars)
                                .overlap_size(overlap)
                                .size(size)
                                .max(4),
                        )
                })
                .collect::<Vec<_>>(),
        );

        let clickable_stack = AvatarStack::new("stack-clickable")
            .avatars(people(&[false, true, false, true, false, true]))
            .on_more_click(cx.listener(|this, _, _, cx| {
                this.clicks += 1;
                cx.notify();
            }));

        let custom_badge = AvatarStack::new("stack-custom-badge")
            .avatars(people(&[false, true, false, true, false]))
            .render_more(|count| {
                Tooltip::new(format!("{count} more people")).trigger(
                    "stack-custom-tooltip",
                    AvatarStackMoreButton::new("stack-custom-button", count),
                )
            });

        let on_wide_click = cx.listener(|this, _, _, cx| {
            this.clicks += 1;
            cx.notify();
        });
        let wide_badge = AvatarStack::new("stack-wide-badge")
            .avatars(people(&[false, true, false, true, false]))
            .render_more(move |count| {
                Button::new("stack-wide-button")
                    .label(format!("{count} more people"))
                    .size(ButtonSize::L)
                    .on_click(on_wide_click)
            });
        let wide_stack = h_flex()
            .items_center()
            .gap(px(8.0))
            .when(rtl, |row| row.flex_row_reverse())
            .child(wide_badge)
            .child(Text::new(format!("{} clicks", self.clicks)).color(TextColor::Secondary));

        v_flex()
            .gap(px(16.0))
            .child(row("default", default_stack, rtl))
            .child(row("total = 12", total_stack, rtl))
            .child(row("max = 3 (omit +1)", omit_stack, rtl))
            .child(row("more: dots", dots_stack, rtl))
            .child(row("overlap + size", overlap_row, rtl))
            .child(row("custom more", custom_badge, rtl))
            .child(row("clickable more", clickable_stack, rtl))
            .child(row("wide custom more", wide_stack, rtl))
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-avatar-stack", cx, |_, _| AvatarStackDemo {
        clicks: 0,
    })
}

#[cfg(test)]
#[gpui::test]
fn avatar_stack_reading_order_follows_the_story(cx: &mut gpui::TestAppContext) {
    struct Page(&'static str);
    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            example(self.0, window, cx)
        }
    }
    cx.update(gravity_uikit::init);
    for (id, last) in [
        ("total", "and 9 more"),
        ("more-button-omit", "User 4"),
        ("custom-more-button", "Rest of the users"),
    ] {
        let (_, cx) = cx.add_window_view(|_, _| Page(id));
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
        let nodes = &tree["nodes"];
        let list = nodes
            .as_object()
            .unwrap()
            .values()
            .find(|node| node["aria"]["role"] == "List")
            .unwrap();
        let labels = list["children"]
            .as_array()
            .unwrap()
            .iter()
            .map(|key| {
                let row = &nodes[key.as_str().unwrap()];
                let content = match row["children"][0].as_str() {
                    Some(child) => &nodes[child],
                    None => row,
                };
                content["aria"]["label"].as_str().unwrap_or_default()
            })
            .collect::<Vec<_>>();
        assert_eq!(labels, ["User 1", "User 2", "User 3", last], "{tree}");
    }
}
