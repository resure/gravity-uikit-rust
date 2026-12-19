//! Gallery section: Slider.
//!
//! Mirrors the Gravity UI Storybook "Slider" showcase: sizes, tooltip modes, formatted values,
//! disabled/error states, marks (numeric, explicit, none), `startPoint`, `inverted` and range
//! sliders. Every slider is live-editable.

use gpui::{App, Context, Div, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Slider, SliderMarks, SliderSize, SliderTooltipDisplay, SliderValue, Text, TextColor,
    TextVariant, Theme, v_flex,
};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "showcase",
        title: "Showcase",
    },
];

#[derive(Clone, Copy)]
enum ShowcaseStyle {
    Plain,
    Disabled,
    Error,
    Tooltip,
    AutoTooltip,
    FormattedTooltip,
    DisabledTooltip,
    ErrorTooltip,
    Marks,
    NoMarks,
    SnapToMarks,
    StartPoint,
    Inverted,
}

impl ShowcaseStyle {
    fn tooltip(self) -> SliderTooltipDisplay {
        match self {
            Self::Tooltip | Self::FormattedTooltip | Self::DisabledTooltip | Self::ErrorTooltip => {
                SliderTooltipDisplay::On
            }
            Self::AutoTooltip => SliderTooltipDisplay::Auto,
            _ => SliderTooltipDisplay::Off,
        }
    }
}

fn showcase_slider(
    name: String,
    style: ShowcaseStyle,
    size: SliderSize,
    value: SliderValue,
) -> Slider {
    let slider = Slider::new(name.clone())
        .size(size)
        .tooltip_display(style.tooltip())
        .allow_cross(true);
    let slider = match value {
        SliderValue::Single(_) => slider.accessibility_label(name),
        SliderValue::Range(_, _) => {
            slider.range_labels(format!("{name} minimum"), format!("{name} maximum"))
        }
    };
    let slider = if matches!(style, ShowcaseStyle::StartPoint) {
        slider.start_point(50.0)
    } else {
        slider.default_value(value)
    };
    match style {
        ShowcaseStyle::Disabled | ShowcaseStyle::DisabledTooltip => slider.disabled(true),
        ShowcaseStyle::Error | ShowcaseStyle::ErrorTooltip => slider.error("Error description"),
        ShowcaseStyle::FormattedTooltip => {
            slider.tooltip_format(|value| format!("Value: {value}%"))
        }
        ShowcaseStyle::Marks => slider.marks(11),
        ShowcaseStyle::NoMarks => slider.marks(0),
        ShowcaseStyle::SnapToMarks => slider
            .marks([10.0f32, 20.0, 50.0, 55.0, 65.0, 80.0])
            .step(None)
            .snap_to_marks(true),
        ShowcaseStyle::Inverted => slider.inverted(true),
        _ => slider,
    }
}

fn slider_frame(
    slider: Slider,
    size: SliderSize,
    tooltip: SliderTooltipDisplay,
    theme: &Theme,
) -> Div {
    div()
        .w_full()
        .when(tooltip == SliderTooltipDisplay::Off, |frame| {
            frame.pt(size.tooltip_area_height(theme))
        })
        .child(slider)
}

fn column_width(column: Div) -> Div {
    column.w(px(300.0)).flex_grow(1.0).min_w_0()
}

fn showcase_column(
    title: impl Into<gpui::SharedString>,
    style: ShowcaseStyle,
    value: SliderValue,
    rtl: bool,
    theme: &Theme,
) -> Div {
    let title = title.into();
    column_width(v_flex())
        .debug_selector(|| format!("slider-column-{title}"))
        .child(
            div()
                .mb(px(12.0))
                .when(rtl, Styled::text_right)
                .child(Text::new(title.clone()).variant(TextVariant::Subheader3)),
        )
        .children(SliderSize::ALL.map(|size| {
            let name = format!("{title} {}", size.name());
            let slider = showcase_slider(name, style, size, value);
            h_flex()
                .when(rtl, Styled::flex_row_reverse)
                .items_start()
                .gap(px(20.0))
                .mb(px(5.0))
                .child(
                    div()
                        .w(px(20.0))
                        .flex_shrink_0()
                        .when(rtl, Styled::text_right)
                        .child(Text::new(format!("{}:", size.name()))),
                )
                .child(div().flex_1().min_w_0().child(slider_frame(
                    slider,
                    size,
                    style.tooltip(),
                    theme,
                )))
        }))
}

fn default_slider() -> Slider {
    Slider::new("slider-default-story")
        .accessibility_label("Example slider field")
        .tooltip_display(SliderTooltipDisplay::Off)
}

pub fn example(id: &'static str, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    match id {
        "default" => slider_frame(
            default_slider(),
            SliderSize::M,
            SliderTooltipDisplay::Off,
            theme,
        ),
        "showcase" => {
            use ShowcaseStyle::*;
            let row = || {
                h_flex()
                    .when(rtl, Styled::flex_row_reverse)
                    .flex_wrap()
                    .gap_x(px(60.0))
            };
            let single = |title, style| {
                row()
                    .child(showcase_column(
                        title,
                        style,
                        SliderValue::Single(50.0),
                        rtl,
                        theme,
                    ))
                    .child(column_width(div()))
            };
            v_flex()
                .w_full()
                .px(px(40.0))
                .gap(px(24.0))
                .children(
                    [
                        ("size", Plain),
                        ("disabled", Disabled),
                        ("error", Error),
                        ("tooltip", Tooltip),
                        ("tooltip auto", AutoTooltip),
                        ("tooltip with formatted text", FormattedTooltip),
                        ("tooltip disabled", DisabledTooltip),
                        ("tooltip error", ErrorTooltip),
                        ("marks", Marks),
                        ("no marks", NoMarks),
                        ("select only marks values", SnapToMarks),
                    ]
                    .map(|(title, style)| {
                        let end = if matches!(style, SnapToMarks) {
                            50.0
                        } else {
                            40.0
                        };
                        row()
                            .gap_y(px(24.0))
                            .child(showcase_column(
                                title,
                                style,
                                SliderValue::Single(20.0),
                                rtl,
                                theme,
                            ))
                            .child(showcase_column(
                                format!("Range {title}"),
                                style,
                                SliderValue::Range(20.0, end),
                                rtl,
                                theme,
                            ))
                    }),
                )
                .child(single("custom start point", StartPoint))
                .child(div())
                .child(single("inverted", Inverted))
        }
        _ => unreachable!(),
    }
}

fn caption(text: impl Into<gpui::SharedString>) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Caption2)
        .color(TextColor::Secondary)
}

fn block(label: &'static str, slider: impl IntoElement) -> Div {
    v_flex()
        .gap(px(4.0))
        .child(caption(label))
        .child(div().w(px(300.0)).child(slider))
}

fn heading(title: &'static str) -> impl IntoElement {
    div().pt(px(4.0)).child(
        Text::new(title)
            .variant(TextVariant::Subheader1)
            .color(TextColor::Secondary),
    )
}

struct SliderDemo {
    sizes: [f32; 4],
    range_sizes: [(f32, f32); 4],
    tooltip: f32,
    formatted: f32,
    error: f32,
    inverted: f32,
    rtl_value: f32,
    rtl_range: (f32, f32),
    marks_all: f32,
    marks_selected: f32,
    unbounded: f32,
}

impl SliderDemo {
    fn new() -> Self {
        Self {
            sizes: [20.0, 30.0, 40.0, 50.0],
            range_sizes: [(20.0, 60.0), (30.0, 70.0), (10.0, 80.0), (40.0, 90.0)],
            tooltip: 20.0,
            formatted: 20.0,
            error: 20.0,
            inverted: 30.0,
            rtl_value: 20.0,
            rtl_range: (20.0, 40.0),
            marks_all: 55.0,
            marks_selected: 55.0,
            unbounded: 30.0,
        }
    }
}

impl Render for SliderDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut sizes = v_flex().gap(px(12.0));
        for (index, size) in SliderSize::ALL.into_iter().enumerate() {
            let slider = Slider::new(format!("size-{}", size.name()))
                .accessibility_label(format!("Size {}", size.name()))
                .size(size)
                .value(self.sizes[index])
                .on_change(cx.listener(move |this, value: &SliderValue, _window, cx| {
                    this.sizes[index] = value.end();
                    cx.notify();
                }));
            sizes = sizes.child(block(size.name(), slider));
        }

        let mut ranges = v_flex().gap(px(12.0));
        for (index, size) in SliderSize::ALL.into_iter().enumerate() {
            let (start, end) = self.range_sizes[index];
            let slider = Slider::new(format!("range-{}", size.name()))
                .range_labels(
                    format!("Size {} minimum", size.name()),
                    format!("Size {} maximum", size.name()),
                )
                .size(size)
                .value(SliderValue::Range(start, end))
                .allow_cross(true)
                .on_change(cx.listener(move |this, value: &SliderValue, _window, cx| {
                    this.range_sizes[index] = (value.start(), value.end());
                    cx.notify();
                }));
            ranges = ranges.child(block(size.name(), slider));
        }

        let tooltip_on = Slider::new("tooltip-on")
            .accessibility_label("Tooltip on")
            .value(self.tooltip)
            .tooltip_display(SliderTooltipDisplay::On)
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.tooltip = value.end();
                cx.notify();
            }));
        let tooltip_auto = Slider::new("tooltip-auto")
            .accessibility_label("Automatic tooltip")
            .value(self.tooltip)
            .tooltip_display(SliderTooltipDisplay::Auto)
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.tooltip = value.end();
                cx.notify();
            }));
        let formatted = Slider::new("tooltip-formatted")
            .accessibility_label("Formatted marks")
            .value(self.formatted)
            .tooltip_display(SliderTooltipDisplay::On)
            .tooltip_format(|value| format!("Value: {value}%"))
            .mark_format(|value| format!("{value}%"))
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.formatted = value.end();
                cx.notify();
            }));
        let error = Slider::new("error")
            .accessibility_label("Error")
            .value(self.error)
            .error("Error description")
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.error = value.end();
                cx.notify();
            }));
        let disabled = Slider::new("disabled")
            .accessibility_label("Disabled")
            .value(30.0)
            .disabled(true);
        let marks_all = Slider::new("marks-all")
            .accessibility_label("11 marks")
            .value(self.marks_all)
            .marks(11)
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.marks_all = value.end();
                cx.notify();
            }));
        let marks_selected = Slider::new("marks-selected")
            .accessibility_label("Marks only")
            .value(self.marks_selected)
            .marks([10.0f32, 20.0, 50.0, 55.0, 65.0, 80.0])
            .step(None)
            .snap_to_marks(true)
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.marks_selected = value.end();
                cx.notify();
            }));
        let range_marks = Slider::new("range-marks-selected")
            .range_labels("Minimum mark", "Maximum mark")
            .default_value((20.0, 50.0))
            .marks([10.0f32, 20.0, 50.0, 55.0, 65.0, 80.0])
            .step(None)
            .snap_to_marks(true)
            .allow_cross(true);
        let no_marks = Slider::new("no-marks")
            .accessibility_label("No marks")
            .value(self.unbounded)
            .marks(SliderMarks::Number(0))
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.unbounded = value.end();
                cx.notify();
            }));
        let start_point = Slider::new("start-point")
            .accessibility_label("Starts at 50")
            .start_point(50.0)
            .tooltip_display(SliderTooltipDisplay::On);
        let inverted = Slider::new("inverted")
            .accessibility_label("Inverted")
            .value(self.inverted)
            .inverted(true)
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.inverted = value.end();
                cx.notify();
            }));
        let rtl = Slider::new("rtl")
            .accessibility_label("Right to left")
            .value(self.rtl_value)
            .rtl(true)
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.rtl_value = value.end();
                cx.notify();
            }));
        let rtl_range = Slider::new("rtl-range")
            .range_labels("Right to left minimum", "Right to left maximum")
            .value(self.rtl_range)
            .rtl(true)
            .on_change(cx.listener(|this, value: &SliderValue, _window, cx| {
                this.rtl_range = (value.start(), value.end());
                cx.notify();
            }));

        h_flex()
            .flex_wrap()
            .items_start()
            .gap(px(40.0))
            .child(
                v_flex()
                    .gap(px(16.0))
                    .w(px(300.0))
                    .child(heading("Sizes"))
                    .child(sizes)
                    .child(heading("Range sizes"))
                    .child(ranges),
            )
            .child(
                v_flex()
                    .gap(px(16.0))
                    .w(px(300.0))
                    .child(heading("Tooltip"))
                    .child(block("tooltip: on", tooltip_on))
                    .child(block("tooltip: auto", tooltip_auto))
                    .child(block("tooltip + formatted marks", formatted))
                    .child(block("disabled", disabled))
                    .child(block("error", error)),
            )
            .child(
                v_flex()
                    .gap(px(16.0))
                    .w(px(300.0))
                    .child(heading("Marks & track"))
                    .child(block("marks: 11", marks_all))
                    .child(block("marks only", marks_selected))
                    .child(block("range marks only", range_marks))
                    .child(block("no marks", no_marks))
                    .child(block("Starts at 50", start_point))
                    .child(block("inverted", inverted))
                    .child(heading("Right to left"))
                    .child(block("Single", rtl))
                    .child(block("Range", rtl_range)),
            )
    }
}

/// Renders the section content (the gallery wraps it with the section header).
pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-slider", cx, |_, _cx| SliderDemo::new())
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn showcase_reflows_range_controls_on_narrow_previews(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    let options = crate::Options {
        section: Some("slider".into()),
        example: Some("showcase".into()),
        bare: true,
        ..Default::default()
    };
    let (_gallery, cx) = cx.add_window_view(|window, cx| crate::Gallery::new(options, window, cx));
    for width in [1024.0, 390.0, 1024.0] {
        cx.simulate_resize(gpui::size(px(width), px(900.0)));
        cx.run_until_parked();
        let single = cx.debug_bounds("slider-column-size").unwrap();
        let range = cx.debug_bounds("slider-column-Range size").unwrap();
        if width < 400.0 {
            assert_eq!(range.top() - single.bottom(), px(24.0));
            assert!(range.size.width >= px(240.0));
            assert!(range.right() <= px(width));
        } else {
            assert_eq!(single.top(), range.top());
            assert_eq!(range.left() - single.right(), px(60.0));
        }
    }
}
