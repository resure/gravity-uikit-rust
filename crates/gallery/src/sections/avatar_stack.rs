//! Gallery section: AvatarStack.
//!
//! Mirrors the Gravity UI Storybook “AvatarStack” stories: the default stack, the `max`/`total`
//! interaction (including the “omit the +1 badge” rule), all overlap sizes, the `counter`/`dots`
//! more variants, every badge size and the clickable more button (`MoreButton`).
//!
//! Gravity's stories stack photographs; the gallery stacks themed initials/icon avatars with the
//! same 1px ring the stories pass as `borderColor`, so the overlap is clearly visible.

use gpui::{App, IntoElement, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    AVATAR_STACK_DEFAULT_MAX, Avatar, AvatarSize, AvatarStack, AvatarStackMoreVariant,
    AvatarStackOverlap, AvatarTheme,
};

/// A ringed avatar in one of the visible themes, used to make the overlap readable.
fn avatar(text: &'static str, brand: bool, ring: gpui::Rgba) -> Avatar {
    let avatar = Avatar::text(text).border_color(ring);
    if brand {
        avatar.theme(AvatarTheme::Brand)
    } else {
        avatar
    }
}

/// A labelled row: a caption on the left and the demo on the right.
fn row(label: &'static str, demo: impl IntoElement) -> impl IntoElement {
    h_flex()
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

        let default_stack =
            AvatarStack::new("stack-default").avatars(people(&[false, true, false, true, false]));
        let total_stack = AvatarStack::new("stack-total")
            .avatars(people(&[false, true, false, true, false, true]))
            .total(12);
        let omit_stack = AvatarStack::new("stack-omit")
            .avatars(people(&[false, true, false, true]))
            .max(AVATAR_STACK_DEFAULT_MAX);
        let dots_stack = AvatarStack::new("stack-dots")
            .avatars(people(&[false, true, false, true, false, true]))
            .more_variant(AvatarStackMoreVariant::Dots);

        let overlap_row = h_flex().items_center().gap(px(28.0)).children(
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

        v_flex()
            .gap(px(16.0))
            .child(row("default", default_stack))
            .child(row("total = 12", total_stack))
            .child(row("max = 3 (omit +1)", omit_stack))
            .child(row("more: dots", dots_stack))
            .child(row("overlap + size", overlap_row))
            .child(row("clickable more", clickable_stack))
            .child(
                Text::new(format!("More button clicked {} time(s)", self.clicks))
                    .variant(TextVariant::Body1)
                    .color(TextColor::Secondary),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-avatar-stack", cx, |_, _| AvatarStackDemo {
        clicks: 0,
    })
}
