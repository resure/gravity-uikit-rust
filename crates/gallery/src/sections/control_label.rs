//! Gallery section: ControlLabel.
//!
//! Gravity's `ControlLabel` is the `<label>` wrapper around a control. The real controls
//! (Checkbox/Radio/Switch) are separate components of this port, so this section demonstrates the
//! label layout with simple placeholder controls so the alignment, sizes and disabled state can be
//! checked visually against the Gravity checkbox/radio/switch showcases.

use gpui::{App, IntoElement, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{ControlLabel, ControlLabelSize};

fn block(title: &'static str, children: impl IntoElement) -> gpui::Div {
    v_flex()
        .gap(px(8.0))
        .child(
            Text::new(title)
                .variant(TextVariant::Caption2)
                .color(TextColor::Hint),
        )
        .child(children)
}

fn row() -> gpui::Div {
    h_flex().flex_wrap().items_center().gap(px(24.0))
}

/// A rounded square that looks like a checkbox of the given control size
/// (Gravity checkbox indicators are 14/18/24px for m/l/xl).
fn checkbox_stub(checked: bool, size: f32, cx: &App) -> gpui::Div {
    let theme = cx.theme();
    let mut stub = div()
        .w(px(size))
        .h(px(size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius.xs)
        .border_1()
        .border_color(theme.color.line_generic);
    if checked {
        stub = stub
            .bg(theme.color.base_brand)
            .border_color(theme.color.base_brand);
    }
    stub
}

/// A pill that looks like a Gravity switch (36×20 for m, 42×24 for l).
fn switch_stub(on: bool, width: f32, height: f32, cx: &App) -> gpui::Div {
    let theme = cx.theme();
    let knob = height - 4.0;
    let mut stub = div()
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .rounded(px(height / 2.0));
    if on {
        stub = stub.bg(theme.color.base_brand).justify_end();
    } else {
        stub = stub.bg(theme.color.line_generic).justify_start();
    }
    stub.child(
        div()
            .m(px(2.0))
            .w(px(knob))
            .h(px(knob))
            .rounded(px(knob / 2.0))
            .bg(theme.color.base_float)
            .shadow(theme.shadows.float.clone()),
    )
}

pub fn section(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let sizes = row()
        .child(
            ControlLabel::new(checkbox_stub(false, 14.0, cx))
                .content("Size s")
                .size(ControlLabelSize::S),
        )
        .child(
            ControlLabel::new(checkbox_stub(true, 14.0, cx))
                .content("Size m")
                .size(ControlLabelSize::M),
        )
        .child(
            ControlLabel::new(checkbox_stub(false, 18.0, cx))
                .content("Size l")
                .size(ControlLabelSize::L),
        )
        .child(
            ControlLabel::new(checkbox_stub(true, 24.0, cx))
                .content("Size xl")
                .size(ControlLabelSize::Xl),
        );

    let tall_controls = row()
        .child(
            ControlLabel::new(switch_stub(false, 36.0, 20.0, cx))
                .content("Switch off")
                .size(ControlLabelSize::M),
        )
        .child(
            ControlLabel::new(switch_stub(true, 42.0, 24.0, cx))
                .content("Switch on")
                .size(ControlLabelSize::M),
        )
        .child(
            ControlLabel::new(checkbox_stub(false, 14.0, cx))
                .content("Long label text that wraps over multiple lines to exercise the flex layout of the control label wrapper")
                .size(ControlLabelSize::M),
        );

    let disabled = row()
        .child(
            ControlLabel::new(checkbox_stub(false, 14.0, cx))
                .content("Disabled checkbox")
                .disabled(true)
                .size(ControlLabelSize::M),
        )
        .child(
            ControlLabel::new(checkbox_stub(true, 14.0, cx))
                .content("Disabled checked")
                .disabled(true)
                .size(ControlLabelSize::M),
        )
        .child(
            ControlLabel::new(switch_stub(true, 42.0, 24.0, cx))
                .content("Disabled switch")
                .disabled(true)
                .size(ControlLabelSize::Xl),
        );

    v_flex()
        .gap(px(24.0))
        .child(block("Sizes", sizes))
        .child(block("Mixed control heights and wrapping", tall_controls))
        .child(block("Disabled", disabled))
}
