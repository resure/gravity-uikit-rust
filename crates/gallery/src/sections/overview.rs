//! Gallery section: Overview.

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;

pub fn section(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let facts = [
        (
            "Reproduced 1:1",
            "Colours, typography, radii and spacing are generated from @gravity-ui/uikit 8.3.0's design tokens; component sizes, paddings and states are ported from its SCSS.",
        ),
        (
            "Fonts",
            "The UI font is Inter (the Gravity font stack), embedded in the binary and registered with GPUI. Code uses the theme's monospace stack.",
        ),
        (
            "Icons",
            "The complete @gravity-ui/icons set (809 icons, MIT) is embedded and available through the typed IconName enum.",
        ),
        (
            "Themes",
            "Exactly the Gravity light and dark themes; the OS appearance is followed by default and can be overridden.",
        ),
        (
            "Desktop interactions",
            "Hover, press, keyboard focus, tab order, Escape-dismiss, and window-level overlays behave like desktop users expect; web-only behaviour (URLs, <a> semantics) is adapted.",
        ),
    ];

    let mut list = gravity_uikit::v_flex().gap(px(14.0));
    for (title, text) in facts {
        list = list.child(
            gravity_uikit::v_flex()
                .gap(px(2.0))
                .child(Text::new(title).variant(TextVariant::Subheader2))
                .child(Text::new(text).color(TextColor::Secondary)),
        );
    }

    gravity_uikit::v_flex()
        .gap(px(16.0))
        .child(
            Text::new(
                "A native Rust reimplementation of the Gravity UI design system for GPUI desktop apps.",
            )
            .variant(TextVariant::Body2),
        )
        .child(list)
}
