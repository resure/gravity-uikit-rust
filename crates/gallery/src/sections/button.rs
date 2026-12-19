//! Gravity UIKit 8.3.0 Button stories from `Button.stories.tsx` and `ButtonViewShowcase.tsx`.

use gpui::{App, Context, ElementId, FontWeight, IntoElement, Render, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::styling::CornerRadii;
use gravity_uikit::theme::{Direction, direction};
use gravity_uikit::{
    Button, ButtonPin, ButtonSize, ButtonStyleOverrides, ButtonView, ButtonWidth, Tooltip,
};

use super::ExampleInfo;
use crate::{
    imported_theme::ImportedTheme,
    viewport::{focusable_button, horizontal_preview},
};

const CUSTOM_PALETTE: &str = include_str!("../../../../assets/gravity/button-custom.css");

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "view",
        title: "View",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "icon",
        title: "Icon",
    },
    ExampleInfo {
        id: "disabled",
        title: "Disabled",
    },
    ExampleInfo {
        id: "selected",
        title: "Selected",
    },
    ExampleInfo {
        id: "loading",
        title: "Loading",
    },
    ExampleInfo {
        id: "width",
        title: "Width",
    },
    ExampleInfo {
        id: "pin",
        title: "Pin",
    },
    ExampleInfo {
        id: "link",
        title: "As Link",
    },
    ExampleInfo {
        id: "inside-text",
        title: "Inside Text",
    },
    ExampleInfo {
        id: "custom",
        title: "Custom",
    },
];

const BASIC_PINS: [(ButtonPin, &str); 3] = [
    (ButtonPin::RoundRound, "Round"),
    (ButtonPin::CircleCircle, "Circle"),
    (ButtonPin::BrickBrick, "Brick"),
];

fn row(rtl: bool) -> gpui::Div {
    h_flex().when(rtl, Styled::flex_row_reverse)
}

fn showcase_row(rtl: bool) -> gpui::Div {
    row(rtl).flex_wrap().items_start().gap(px(24.0))
}

fn story(rtl: bool, title: &'static str, example: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(row(rtl).child(Text::new(title).variant(TextVariant::Subheader2)))
        .child(example)
}

fn sizes(rtl: bool) -> impl IntoElement {
    showcase_row(rtl).children(
        [
            (ButtonSize::Xs, "xs"),
            (ButtonSize::S, "s"),
            (ButtonSize::M, "m"),
            (ButtonSize::L, "l"),
            (ButtonSize::Xl, "xl"),
        ]
        .map(|(size, name)| {
            Button::new(format!("size-{name}"))
                .label(format!("Size {name}"))
                .size(size)
        }),
    )
}

fn icons(rtl: bool) -> impl IntoElement {
    showcase_row(rtl)
        .child(Button::new("icon-none").label("No icon"))
        .child(
            Button::new("icon-start")
                .label("Start")
                .start_icon(IconName::Heart),
        )
        .child(
            Button::new("icon-end")
                .label("End")
                .end_icon(IconName::CircleChevronRight),
        )
        .child(
            Button::new("icon-both")
                .label("Both")
                .start_icon(IconName::Globe)
                .end_icon(IconName::ChevronDown),
        )
        .child(
            Button::icon("icon-copy", IconName::Copy)
                .tooltip(|window, cx| Tooltip::new("Copy").build(window, cx)),
        )
}

fn basic_pins(rtl: bool) -> impl IntoElement {
    showcase_row(rtl).children(BASIC_PINS.map(|(pin, title)| {
        Button::new(format!("pin-{}", pin.name()))
            .label(title)
            .pin(pin)
    }))
}

fn pins(rtl: bool) -> impl IntoElement {
    v_flex().gap(px(12.0)).child(basic_pins(rtl)).child(
        row(rtl).flex_wrap().gap(px(8.0)).children(
            ButtonPin::ALL
                .into_iter()
                .filter(|pin| !BASIC_PINS.iter().any(|(basic_pin, _)| basic_pin == pin))
                .map(|pin| {
                    Button::new(format!("pin-{}", pin.name()))
                        .label(pin.name())
                        .pin(pin)
                        .view(ButtonView::Outlined)
                }),
        ),
    )
}

fn widths(theme: &Theme, rtl: bool) -> impl IntoElement {
    row(rtl).child(
        v_flex()
            .flex_none()
            .w(px(108.0))
            .overflow_hidden()
            .gap(px(13.0))
            .px(px(2.0))
            .py(px(15.0))
            .border_2()
            .border_dashed()
            .border_color(theme.color.text_secondary)
            .child(row(rtl).child(Button::new("width-none").label("none none none")))
            .child(
                row(rtl).child(
                    Button::new("width-auto")
                        .label("auto auto auto")
                        .max_width(px(100.0)),
                ),
            )
            .child(
                Button::new("width-max")
                    .label("max")
                    .width(ButtonWidth::Max),
            ),
    )
}

fn truncation(theme: &Theme, rtl: bool) -> impl IntoElement {
    let samples = [
        "Start abcdefghijklmnop Finish",
        "البداية حروف عربية طويلة النهاية",
        "Start مرحبا بالعالم Finishing",
        "رسالة 👩‍🚀 طويلة للغاية",
    ];
    showcase_row(rtl).children(
        [
            (Direction::Ltr, "Left to right"),
            (Direction::Rtl, "Right to left"),
        ]
        .map(|(direction, title)| {
            story(
                rtl,
                title,
                ThemeProvider::new(theme.clone())
                    .id(format!("button-overflow-{title}"))
                    .direction(direction)
                    .child(v_flex().w(px(130.0)).gap(px(8.0)).children(
                        samples.into_iter().enumerate().map(|(index, sample)| {
                            Button::new(format!("button-overflow-{index}"))
                                .label(sample)
                                .view(ButtonView::Outlined)
                                .width(ButtonWidth::Max)
                        }),
                    )),
            )
        }),
    )
}

fn inline_buttons(rtl: bool) -> impl IntoElement {
    v_flex()
        .child(row(rtl).child(Text::new("Lorem ipsum")))
        .child(
            row(rtl)
                .gap(px(4.0))
                .items_baseline()
                .child(Button::new("inside-text-label").label("Button"))
                .child(Text::new("dolor")),
        )
        .child(
            row(rtl)
                .gap(px(4.0))
                .items_baseline()
                .child(Text::new("sit"))
                .child(Button::icon("inside-text-icon", IconName::Globe))
                .child(Text::new("amet")),
        )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ViewState {
    Default,
    Disabled,
    Loading,
    Selected,
}

impl ViewState {
    fn label(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Disabled => "disabled",
            Self::Loading => "loading",
            Self::Selected => "selected",
        }
    }
}

fn view_matrix(
    theme: &Theme,
    direction: Direction,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let rtl = direction.is_rtl();
    let contrasting_views = [
        ButtonView::Contrast,
        ButtonView::ContrastInverted,
        ButtonView::ContrastLight,
        ButtonView::ContrastDark,
    ];
    let (light, dark) = match theme.mode {
        ThemeMode::Light | ThemeMode::Dark => (ThemeMode::Light, ThemeMode::Dark),
        _ => (ThemeMode::LightHighContrast, ThemeMode::DarkHighContrast),
    };
    let light = Theme::mode(light).color.base_background;
    let dark = Theme::mode(dark).color.base_background;
    let opposite = if theme.mode.is_dark() { light } else { dark };
    let states = [
        ViewState::Default,
        ViewState::Disabled,
        ViewState::Loading,
        ViewState::Selected,
    ];
    let label_cell = || {
        h_flex()
            .items_center()
            .w(px(126.0))
            .when(rtl, |cell| cell.justify_start().pl(px(8.0)))
            .when(!rtl, |cell| cell.justify_end().pr(px(8.0)))
    };
    let state_cell = || h_flex().items_center().justify_center().w(px(104.0));
    let heading = |value| Text::new(value).weight(FontWeight::SEMIBOLD).nowrap();
    let headings = h_flex()
        .when(rtl, Styled::flex_row_reverse)
        .h(px(42.0))
        .child(label_cell().child(heading("view\\state")))
        .children(states.map(|state| state_cell().child(heading(state.label()))));
    let rows = ButtonView::ALL
        .into_iter()
        .filter(|view| !contrasting_views.contains(view))
        .chain(contrasting_views)
        .map(|view| {
            let surface = match view {
                ButtonView::ContrastInverted => Some(opposite),
                ButtonView::ContrastLight => Some(dark),
                ButtonView::ContrastDark => Some(light),
                _ => None,
            };
            h_flex()
                .when(rtl, Styled::flex_row_reverse)
                .h(px(52.0))
                .child(label_cell().child(heading(view.name())))
                .children(states.map(|state| {
                    let id = format!("view-{}-{}", view.name(), state.label());
                    let button = Button::new(id.clone())
                        .label("Button")
                        .start_icon(IconName::Gear)
                        .view(view)
                        .disabled(state == ViewState::Disabled)
                        .loading(state == ViewState::Loading)
                        .selected(state == ViewState::Selected);
                    state_cell()
                        .when_some(surface, |cell, surface| cell.bg(surface))
                        .map(|cell| match state {
                            ViewState::Default | ViewState::Selected => cell
                                .child(focusable_button(format!("{id}-focus"), button, window, cx)),
                            ViewState::Disabled | ViewState::Loading => cell.child(button),
                        })
                }))
        });
    horizontal_preview(
        "button-view-matrix",
        v_flex()
            .w(px(542.0))
            .flex_shrink_0()
            .child(headings)
            .children(rows),
    )
}

#[derive(Default)]
struct ButtonDemo {
    clicks: u32,
    example: Option<&'static str>,
    custom_palette: Option<ImportedTheme>,
}

impl ButtonDemo {
    fn default_button(&self, rtl: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        row(rtl)
            .items_center()
            .gap(px(12.0))
            .child(Button::new("default").label("Button").on_click(cx.listener(
                |this, _, _, cx| {
                    this.clicks += 1;
                    cx.notify();
                },
            )))
            .when(self.clicks > 0, |row| {
                row.child(Text::new(format!("Clicks: {}", self.clicks)).color(TextColor::Secondary))
            })
    }
}

fn link_button() -> Button {
    Button::new("button-link")
        .label("Link Button")
        .end_icon(IconName::ArrowUpRightFromSquare)
        .href("https://gravity-ui.com")
}

fn state_button(example: &'static str) -> Button {
    Button::new(example)
        .label("Button")
        .disabled(example == "disabled")
        .selected(example == "selected")
        .loading(example == "loading")
}

impl Render for ButtonDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let rtl = direction(cx).is_rtl();
        if let Some(example) = self.example {
            return match example {
                "default" => self.default_button(rtl, cx).into_any_element(),
                "view" => view_matrix(&theme, direction(cx), window, cx).into_any_element(),
                "size" => sizes(rtl).into_any_element(),
                "icon" => icons(rtl).into_any_element(),
                "disabled" | "selected" | "loading" => {
                    row(rtl).child(state_button(example)).into_any_element()
                }
                "width" => widths(&theme, rtl).into_any_element(),
                "pin" => basic_pins(rtl).into_any_element(),
                "link" => row(rtl).child(link_button()).into_any_element(),
                "inside-text" => inline_buttons(rtl).into_any_element(),
                "custom" => {
                    let palette = self.custom_palette.as_ref().unwrap().theme(theme.mode);
                    let background = palette.color.base_brand.into();
                    let text = palette.color.private_white_1000_solid.into();
                    row(rtl)
                        .child(Button::new("fancy").label("Fancy Button").style_overrides(
                            ButtonStyleOverrides {
                                background: Some(background),
                                background_hover: Some(palette.color.base_brand_hover.into()),
                                text: Some(text),
                                text_hover: Some(text),
                                height: Some(px(60.0)),
                                padding: Some(px(36.0)),
                                font_size: Some(px(20.0)),
                                icon_offset: None,
                                corners: Some(CornerRadii {
                                    top_left: px(40.0),
                                    top_right: px(20.0),
                                    bottom_right: px(40.0),
                                    bottom_left: px(20.0),
                                }),
                                border_color: None,
                                border_width: None,
                                border_style: None,
                                dotted_border_width: Some(px(5.0)),
                                focus_color: Some(background),
                                focus_offset: Some(px(4.0)),
                                focus_width: None,
                                focus_style: None,
                            },
                        ))
                        .into_any_element()
                }
                _ => unreachable!(),
            };
        }
        v_flex()
            .gap(px(24.0))
            .child(story(rtl, "Default", self.default_button(rtl, cx)))
            .child(story(rtl, "Size", sizes(rtl)))
            .child(story(rtl, "Icon", icons(rtl)))
            .child(story(rtl, "Pin", pins(rtl)))
            .child(story(
                rtl,
                "Direction",
                showcase_row(rtl).children(
                    [
                        (Direction::Ltr, "Left to right"),
                        (Direction::Rtl, "Right to left"),
                    ]
                    .map(|(direction, label)| {
                        story(
                            rtl,
                            label,
                            ThemeProvider::new(theme.clone())
                                .id(label)
                                .direction(direction)
                                .child(
                                    Button::new("favorite")
                                        .label("Favorite")
                                        .start_icon(IconName::Heart)
                                        .end_icon(IconName::ChevronDown)
                                        .view(ButtonView::Outlined)
                                        .pin(ButtonPin::CircleClear),
                                ),
                        )
                    }),
                ),
            ))
            .child(story(rtl, "Width", widths(&theme, rtl)))
            .child(story(rtl, "Truncation", truncation(&theme, rtl)))
            .child(story(rtl, "As Link", row(rtl).child(link_button())))
            .child(story(rtl, "Inside Text", inline_buttons(rtl)))
            .child(story(
                rtl,
                "View",
                view_matrix(&theme, direction(cx), window, cx),
            ))
            .into_any_element()
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-button", cx, |_, _| ButtonDemo::default())
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state(
        ElementId::Name(format!("section-button-{id}").into()),
        cx,
        |_, _| ButtonDemo {
            example: Some(id),
            custom_palette: (id == "custom").then(|| {
                ImportedTheme::parse(CUSTOM_PALETTE, &[]).expect("bundled Button palette")
            }),
            ..ButtonDemo::default()
        },
    )
}
