//! Gallery section: Hotkey.
//!
//! Mirrors the Gravity UI Storybook "Hotkey" stories: the default value, a table of examples for
//! both platforms and the dark view on a dark surface.

use gpui::{App, IntoElement, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Hotkey, HotkeyPlatform, HotkeyView};

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

fn example_rows() -> impl IntoElement {
    const EXAMPLES: [&str; 10] = [
        "mod+a mod+c mod+v",
        "mod+alt+shift",
        "mod+shift+s",
        "alt+tab",
        "command+option+control+shift",
        "alt+f4",
        "mod+up mod+right mod+down mod+left",
        "escape",
        "alt+backspace",
        "mod+plus mod+minus",
    ];

    let mut rows = v_flex().gap(px(10.0));
    for value in EXAMPLES {
        rows = rows.child(
            h_flex()
                .items_center()
                .gap(px(20.0))
                .child(
                    div()
                        .w(px(280.0))
                        .child(Text::new(value).variant(TextVariant::Code1)),
                )
                .child(Hotkey::new(value).platform(HotkeyPlatform::Pc))
                .child(Hotkey::new(value).platform(HotkeyPlatform::Mac)),
        );
    }
    rows
}

pub fn section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let default = h_flex()
        .items_center()
        .gap(px(16.0))
        .child(Hotkey::new("mod+a mod+c mod+v"))
        .child(Hotkey::new("mod+shift+s").platform(HotkeyPlatform::Pc));

    // `view: dark` hotkeys carry light-on-dark colours, so the demo keeps a dark backdrop in
    // both themes (`base-contrast-dark` is the black contrast surface token).
    let dark_background = cx.theme().color.base_contrast_dark;
    let dark_view = h_flex()
        .items_center()
        .gap(px(16.0))
        .p(px(16.0))
        .rounded(cx.theme().radius.m)
        .bg(dark_background)
        .child(
            Hotkey::new("mod+a mod+c mod+v")
                .view(HotkeyView::Dark)
                .platform(HotkeyPlatform::Mac),
        )
        .child(
            Hotkey::new("mod+shift+s")
                .view(HotkeyView::Dark)
                .platform(HotkeyPlatform::Pc),
        );

    let platform_note = h_flex()
        .items_center()
        .gap(px(12.0))
        .child(Text::new("Current platform:").variant(TextVariant::Body1))
        .child(Hotkey::new("mod+alt+shift"));

    v_flex()
        .gap(px(24.0))
        .child(group("Default", default))
        .child(group("Examples (PC / Mac)", example_rows()))
        // The dark demo surface must shrink-wrap its hotkeys instead of stretching over the
        // whole gallery column (Gravity shows it as an inline pill).
        .child(group("View", h_flex().child(dark_view)))
        .child(group("Platform", platform_note))
}
