//! Gallery section: ColorPicker.
//!
//! Mirrors the Gravity UI Storybook "ColorPicker" stories (default, sizes, compact) adapted to the
//! desktop panel: a swatch trigger + inline palette dropdown + HEX input. One picker is shown open
//! (controlled `open(true)`) so the panel is visible in screenshots.

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{ColorPicker, ColorPickerSize, h_flex, v_flex};

struct ColorPickerDemo {
    color: SharedString,
    panel_color: SharedString,
}

impl ColorPickerDemo {
    fn caption(text: &'static str, theme: &Theme) -> impl IntoElement {
        div()
            .text_variant(TextVariant::Caption2, theme)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(theme.color.text_hint)
            .child(text)
    }
}

impl Render for ColorPickerDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();

        let interactive_entity = cx.entity().downgrade();
        let interactive = ColorPicker::new("color-interactive")
            .value(self.color.clone())
            .on_update(move |value, _window, cx| {
                let _ = interactive_entity.update(cx, |this: &mut ColorPickerDemo, cx| {
                    this.color = value;
                    cx.notify();
                });
            });

        let size_colors = ["#ffbe5c", "#e5533d", "#36a852", "#3f7ae0"];
        let mut sizes = h_flex().items_end().gap(px(16.0));
        for (index, size) in ColorPickerSize::ALL.into_iter().enumerate() {
            let color = size_colors[index % size_colors.len()];
            sizes = sizes.child(
                v_flex()
                    .gap(px(6.0))
                    .child(Self::caption(size.name(), &theme))
                    .child(
                        ColorPicker::new(format!("color-size-{}", size.name()))
                            .size(size)
                            .value(color)
                            .on_update({
                                let entity = cx.entity().downgrade();
                                move |value, _window, cx| {
                                    let _ = entity.update(
                                        cx,
                                        |this: &mut ColorPickerDemo, cx| {
                                            this.color = value;
                                            cx.notify();
                                        },
                                    );
                                }
                            }),
                    ),
            );
        }

        let mut compact_row = h_flex().items_center().gap(px(8.0));
        for swatch in ["#ffbe5c", "#e5533d", "#36a852", "#3f7ae0", "#7a4fd1"] {
            compact_row = compact_row.child(
                ColorPicker::new(format!("color-compact-{swatch}"))
                    .compact(true)
                    .value(swatch),
            );
        }

        let panel_entity = cx.entity().downgrade();
        let open_picker = ColorPicker::new("color-open")
            .value(self.panel_color.clone())
            .size(ColorPickerSize::M)
            .open(true)
            .on_update(move |value, _window, cx| {
                let _ = panel_entity.update(cx, |this: &mut ColorPickerDemo, cx| {
                    this.panel_color = value;
                    cx.notify();
                });
            });

        let disabled = ColorPicker::new("color-disabled")
            .value("#8c8c8c")
            .disabled(true);

        v_flex()
            .gap(px(24.0))
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Default (controlled value)", &theme))
                    .child(
                        h_flex()
                            .items_center()
                            .gap(px(16.0))
                            .child(interactive)
                            .child(
                                div()
                                    .text_variant(TextVariant::Code2, &theme)
                                    .text_color(theme.color.text_secondary)
                                    .child(self.color.clone()),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Sizes s / m / l / xl", &theme))
                    .child(sizes),
            )
            .child(
                v_flex()
                    .gap(px(8.0))
                    .child(Self::caption("Compact", &theme))
                    .child(compact_row),
            )
            .child(
                h_flex()
                    .items_start()
                    .gap(px(64.0))
                    .child(
                        v_flex()
                            .gap(px(8.0))
                            .child(Self::caption(
                                "Open panel (desktop adaptation: swatch grid + HEX input)",
                                &theme,
                            ))
                            // The panel is absolutely positioned under the trigger; reserve room
                            // for it inside the gallery's scroll flow.
                            .child(div().h(px(270.0)).child(open_picker)),
                    )
                    .child(
                        v_flex()
                            .gap(px(8.0))
                            .child(Self::caption("Disabled", &theme))
                            .child(disabled),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-color-picker", cx, |_, _cx| ColorPickerDemo {
            color: "#640a14".into(),
            panel_color: "#640a14".into(),
        })
}
