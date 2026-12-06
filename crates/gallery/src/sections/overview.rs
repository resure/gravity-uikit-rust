//! Gallery section: Overview.

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::spacing;

pub fn section(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let topics = [
        (
            "Themes and colors",
            "Choose Light, Dark, or either high-contrast theme to see how the same components respond. System follows the desktop appearance. Colors shows the palette and semantic roles in the active theme.",
        ),
        (
            "Typography and icons",
            "Typography shows the Inter and monospace text scales. Icons demonstrates icon sizes and how icons inherit their text color.",
        ),
        (
            "Components",
            "Expand a category or use Find components to open a demo. Try each component with the pointer and keyboard to see its available states and interactions.",
        ),
    ];

    v_flex()
        .max_w(px(800.0))
        .gap(spacing::X5)
        .children(topics.map(|(title, text)| {
            v_flex()
                .gap(spacing::X1)
                .child(Text::new(title).variant(TextVariant::Header1))
                .child(Text::new(text).variant(TextVariant::Body2))
        }))
}
