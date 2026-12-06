//! Gallery section: Hotkey.
//!
//! Mirrors the Gravity UI Storybook "Hotkey" stories: the default value, a table of examples for
//! both platforms and the dark view on a dark surface.

use gpui::{App, IntoElement, ScrollHandle, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::styling::{keyboard_focus_ring, keyed_focus_handle};
use gravity_uikit::{
    HorizontalScrollbar, Hotkey, HotkeyPlatform, HotkeyView, Table, TableCell, TableColumn,
    TableRow, scroll_horizontal_on_key,
};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "examples",
        title: "Examples",
    },
];

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    let frame = h_flex().when(rtl, |row| row.flex_row_reverse());
    match id {
        "default" => frame.child(Hotkey::new("mod+a mod+c mod+v")),
        "examples" => frame.child(example_rows(window, cx)),
        _ => unreachable!(),
    }
}

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

fn example_rows(window: &mut Window, cx: &mut App) -> gpui::Div {
    const EXAMPLES: [&str; 14] = [
        "mod+a mod+c mod+v",
        "mod+alt+shift",
        "mod+shift+s",
        "alt+tab",
        "command+option+control+shift",
        "alt+f4",
        "mod+up mod+right mod+down mod+left",
        "escape",
        "control+space",
        "alt+backspace",
        "alt+s+alt+s",
        "mod+[ mod+]",
        "mod+plus",
        "mod+minus",
    ];

    let rows = EXAMPLES.map(|value| {
        TableRow::new(value).cells([
            TableCell::element(Text::new(value).variant(TextVariant::Code1).nowrap()),
            TableCell::element(Hotkey::new(value).platform(HotkeyPlatform::Pc)),
            TableCell::element(Hotkey::new(value).platform(HotkeyPlatform::Mac)),
        ])
    });
    let state = window.use_keyed_state("hotkey-examples-scroll", cx, |_, _| {
        (ScrollHandle::new(), HorizontalScrollbar::default())
    });
    let (scroll, scrollbar) = state.read(cx).clone();
    let viewport = h_flex()
        .id("hotkey-examples")
        .w_full()
        .min_w_0()
        .track_scroll(&scroll)
        .child(
            div().w(px(708.0)).flex_shrink_0().child(
                Table::new("hotkey-platform-table")
                    .columns([
                        TableColumn::new("Value").width(px(285.0)),
                        TableColumn::new("PC").width(px(225.0)),
                        TableColumn::new("Mac"),
                    ])
                    .hoverable(false)
                    .rows(rows),
            ),
        );
    scrollbar
        .wrap(
            viewport,
            &scroll,
            cx.theme(),
            gravity_uikit::theme::direction(cx),
        )
        .w(px(708.0))
        .max_w_full()
        .when(scroll.max_offset().width > px(0.0), |region| {
            let (focus, _) = keyed_focus_handle("hotkey-examples-focus".into(), window, cx);
            let focus = focus.tab_stop(true);
            keyboard_focus_ring(
                region
                    .track_focus(&focus)
                    .on_key_down(move |event, window, cx| {
                        scroll_horizontal_on_key(&scroll, event, window, cx);
                    }),
                &focus,
                cx.theme().color.line_focus,
                px(-2.0),
                window,
                cx,
            )
        })
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let default = h_flex()
        .items_center()
        .flex_wrap()
        .gap(px(16.0))
        .child(Hotkey::new("mod+a mod+c mod+v"))
        .child(Hotkey::new("mod+shift+s").platform(HotkeyPlatform::Pc));

    let dark_background = cx.theme().color.base_contrast_dark;
    let dark_view = h_flex()
        .items_center()
        .flex_wrap()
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
        .child(group("View", h_flex().child(dark_view)))
        .child(group("Platform", platform_note))
        .child(group("Examples", example_rows(window, cx)))
}
