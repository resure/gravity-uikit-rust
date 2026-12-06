//! Gallery section: ControlLabel.
//!
//! Gravity's `ControlLabel` is the `<label>` wrapper around a control. It is not a standalone
//! Storybook page — it is exercised through the Checkbox/Radio/Switch showcases — so this section
//! pairs the real controls of this port with the label layout: the `m`/`l`/`xl` sizes, the 8px
//! control–text gap, wrapping text, mixed control heights and the disabled state.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Checkbox, CheckboxSize, ControlLabel, ControlLabelSize, Radio, RadioSize, Switch, SwitchSize,
};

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

const WRAPPED: &str = "The label stays beside its control when the text wraps over several lines.";

#[derive(Default)]
struct WrappedLabel {
    checked: bool,
}

impl Render for WrappedLabel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = cx.entity();
        div().w(px(180.0)).max_w_full().child(
            ControlLabel::new(
                Checkbox::new("control-label-wrapping")
                    .checked(self.checked)
                    .on_change(move |checked, _, cx| {
                        state.update(cx, |this, cx| {
                            this.checked = checked;
                            cx.notify();
                        });
                    }),
            )
            .content(WRAPPED)
            .on_label_click(
                "control-label-wrapping-text",
                cx.listener(|this, _, _, cx| {
                    this.checked = !this.checked;
                    cx.notify();
                }),
            ),
        )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // The label sizes track the control sizes of the checkbox/radio stories (`m`/`l`/`xl`).
    let checkbox_sizes = row()
        .child(
            ControlLabel::new(Checkbox::new("control-label-checkbox-m").size(CheckboxSize::M))
                .content("Size m")
                .size(ControlLabelSize::M),
        )
        .child(
            ControlLabel::new(
                Checkbox::new("control-label-checkbox-l")
                    .size(CheckboxSize::L)
                    .checked(true),
            )
            .content("Size l")
            .size(ControlLabelSize::L),
        )
        .child(
            ControlLabel::new(
                Checkbox::new("control-label-checkbox-xl")
                    .size(CheckboxSize::Xl)
                    .indeterminate(true),
            )
            .content("Size xl")
            .size(ControlLabelSize::Xl),
        );

    // Radios use the same `m`/`l`/`xl` scale; the xl label switches to body-2.
    let radio_sizes = row()
        .child(
            ControlLabel::new(Radio::new("control-label-radio-m").size(RadioSize::M))
                .content("Radio m")
                .size(ControlLabelSize::M),
        )
        .child(
            ControlLabel::new(
                Radio::new("control-label-radio-l")
                    .size(RadioSize::L)
                    .checked(true),
            )
            .content("Radio l")
            .size(ControlLabelSize::L),
        )
        .child(
            ControlLabel::new(Radio::new("control-label-radio-xl").size(RadioSize::Xl))
                .content("Radio xl")
                .size(ControlLabelSize::Xl),
        );

    // Taller controls (switches) set the row height; the text follows the control height.
    let switch_sizes = row()
        .child(
            ControlLabel::new(Switch::new("control-label-switch-s").size(SwitchSize::S))
                .content("Switch s")
                .size(ControlLabelSize::M),
        )
        .child(
            ControlLabel::new(
                Switch::new("control-label-switch-m")
                    .size(SwitchSize::M)
                    .checked(true),
            )
            .content("Switch m")
            .indicator_height(SwitchSize::M.control_height())
            .size(ControlLabelSize::M),
        )
        .child(
            ControlLabel::new(
                Switch::new("control-label-switch-l")
                    .size(SwitchSize::L)
                    .checked(true),
            )
            .content("Switch l")
            .indicator_height(SwitchSize::L.control_height())
            .size(ControlLabelSize::L),
        );

    let wrapping = row()
        .items_start()
        .child(window.use_keyed_state("wrapped-control-label", cx, |_, _| WrappedLabel::default()))
        .child(
            div().w(px(180.0)).max_w_full().child(
                Radio::new("control-label-wrapping-radio")
                    .size(RadioSize::Xl)
                    .checked(true)
                    .label(WRAPPED),
            ),
        )
        .child(
            div().w(px(180.0)).max_w_full().child(
                Switch::new("control-label-wrapping-switch")
                    .size(SwitchSize::L)
                    .label(WRAPPED),
            ),
        );

    let disabled = row()
        .child(
            ControlLabel::new(
                Checkbox::new("control-label-disabled")
                    .size(CheckboxSize::M)
                    .disabled(true),
            )
            .content("Disabled checkbox")
            .disabled(true),
        )
        .child(
            ControlLabel::new(
                Checkbox::new("control-label-disabled-checked")
                    .size(CheckboxSize::M)
                    .checked(true)
                    .disabled(true),
            )
            .content("Disabled checked")
            .disabled(true),
        )
        .child(
            ControlLabel::new(
                Switch::new("control-label-disabled-switch")
                    .size(SwitchSize::L)
                    .checked(true)
                    .disabled(true),
            )
            .content("Disabled switch")
            .indicator_height(SwitchSize::L.control_height())
            .size(ControlLabelSize::L)
            .disabled(true),
        );

    let rtl = ThemeProvider::new(cx.theme().clone())
        .id("rtl-control-labels")
        .direction(Direction::Rtl)
        .child(
            row()
                .child(Checkbox::new("checkbox").label("Checkbox").checked(true))
                .child(Radio::new("radio").label("Radio").checked(true))
                .child(Switch::new("switch-off").label("Off"))
                .child(Switch::new("switch-on").label("On").checked(true)),
        );

    v_flex()
        .gap(px(24.0))
        .child(block("Checkbox (sizes m / l / xl)", checkbox_sizes))
        .child(block("Radio (sizes m / l / xl)", radio_sizes))
        .child(block("Switch (mixed control heights)", switch_sizes))
        .child(block("Wrapping content", wrapping))
        .child(block("Disabled", disabled))
        .child(block("Right to left", rtl))
}
