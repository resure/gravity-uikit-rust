//! Gallery section: Icons.
//!
//! Shows the first N icons of the complete embedded `@gravity-ui/icons` set. The gallery CLI
//! can select this section for a full visual regression shot.

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;

/// How many icons to show (the set has 809; the gallery keeps the page printable).
const SHOWN: usize = 128;

pub fn section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let mut grid = h_flex().flex_wrap().gap(px(12.0));
    for icon in IconName::ALL.iter().take(SHOWN) {
        grid = grid.child(
            gravity_uikit::v_flex()
                .items_center()
                .gap(px(6.0))
                .w(px(104.0))
                .child(
                    gpui::div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(44.0))
                        .rounded(theme.radius.m)
                        .bg(theme.color.base_generic)
                        .text_color(theme.color.text_primary)
                        .child(Icon::new(*icon).size(px(20.0))),
                )
                .child(
                    Text::new(icon.name())
                        .variant(TextVariant::Caption2)
                        .color(TextColor::Hint)
                        .ellipsis(),
                ),
        );
    }
    grid
}
