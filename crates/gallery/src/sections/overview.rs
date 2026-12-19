//! Gallery section: Overview.

use crate::{Gallery, component_docs::GalleryRoute, viewport::focus_reveal};
use gpui::{App, IntoElement, WeakEntity, Window, div, prelude::*, px};
use gravity_uikit::prelude::*;
use gravity_uikit::{
    Link,
    theme::{direction, spacing},
};

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    landing(window, cx, None)
}

pub(crate) fn landing(
    window: &mut Window,
    cx: &mut App,
    gallery: Option<WeakEntity<Gallery>>,
) -> impl IntoElement {
    let rtl = direction(cx).is_rtl();
    let shortcut = if cfg!(target_os = "macos") {
        "⌘K"
    } else {
        "Ctrl+K"
    };
    let instructions = format!(
        "Use {shortcut} to find a component. Open its Rust example with the code button in the toolbar."
    );
    let topics = [
        (
            "Themes and colors",
            "Switch between light, dark and high-contrast themes in the toolbar. System follows your desktop appearance.",
            &["colors"][..],
        ),
        (
            "Typography and icons",
            "Compare Inter and monospace type scales, then see how icons inherit text color.",
            &["typography", "icons"],
        ),
        (
            "Components",
            if gallery.is_some() {
                instructions.as_str()
            } else {
                "Try the examples with a mouse or keyboard."
            },
            &["button", "text_input", "select", "scroll_container"],
        ),
    ];
    let sections = super::all();
    v_flex()
        .w_full()
        .max_w(px(800.0))
        .when(rtl, |column| column.ml_auto().text_right())
        .gap(spacing::X5)
        .children(topics.map(|(title, text, targets)| {
            v_flex()
                .gap(spacing::X1)
                .child(Text::new(title).variant(TextVariant::Header1))
                .child(Text::new(text.to_owned()).variant(TextVariant::Body2))
                .when_some(gallery.clone(), |column, gallery| {
                    column.child(
                        h_flex()
                            .when(rtl, Styled::flex_row_reverse)
                            .flex_wrap()
                            .gap_x(spacing::X4)
                            .gap_y(spacing::X2)
                            .mt(spacing::X1)
                            .children(targets.iter().filter_map(|&target| {
                                let section =
                                    sections.iter().find(|section| section.id == target)?;
                                let id = format!("overview-{target}");
                                let (focus, reveal) =
                                    focus_reveal(format!("{id}-focus"), window, cx);
                                let gallery = gallery.clone();
                                let link = Link::new(id)
                                    .content(section.title)
                                    .with_focus_handle(focus)
                                    .on_click(move |_, window, cx| {
                                        let _ = gallery.update(cx, |gallery, cx| {
                                            GalleryRoute::section(target).open(gallery, window, cx)
                                        });
                                    });
                                Some(div().relative().flex_shrink_0().child(link).child(reveal))
                            })),
                    )
                })
        }))
}
