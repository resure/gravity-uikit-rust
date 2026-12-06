//! Gallery section: PlaceholderContainer.
//!
//! Mirrors the Gravity UI Storybook "PlaceholderContainer" stories: the default empty state, row
//! and column directions, sizes (s/m/l/promo), left/center alignment inside a flex parent, action
//! buttons (stateful click demo), custom actions and a custom max width.

use gpui::{App, Context, Div, IntoElement, Render, StyleRefinement, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    ButtonSize, ButtonView, Dialog, DropdownMenu, MenuItem, PlaceholderAction, PlaceholderAlign,
    PlaceholderContainer, PlaceholderDirection, PlaceholderSize,
};

use super::ExampleInfo;
use gravity_uikit::theme::{direction, spacing};

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "direction",
        title: "Direction",
    },
    ExampleInfo {
        id: "align",
        title: "Align",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "actions",
        title: "Actions",
    },
    ExampleInfo {
        id: "custom-max-width",
        title: "Custom Max Width",
    },
];

const DESCRIPTION: &str = concat!(
    "Some long descriptionProps text that can contain of long long very long text etc. ",
    "It can be repeated like this. Some long descriptionProps text that can contain of ",
    "long long very long text etc."
);

fn showcase(frame: impl IntoElement, width: f32) -> Div {
    div().w(px(width)).max_w_full().child(frame)
}

fn size_border(cx: &App) -> Div {
    let mut frame = div()
        .border_dashed()
        .border_color(cx.theme().color.line_generic);
    let width = px(3.0).into();
    frame.style().border_widths = gpui::EdgesRefinement {
        top: Some(width),
        right: Some(width),
        bottom: Some(width),
        left: Some(width),
    };
    frame
}

const CUSTOM_WIDTH_DESCRIPTION: &str = "This example demonstrates how to override the default max-width of the content using the maxWidth prop.";

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let rtl = direction(cx).is_rtl();
    let frame = v_flex().w_full().gap(spacing::X9).when_else(
        rtl,
        |frame| frame.items_end(),
        |frame| frame.items_start(),
    );
    let standard = |title| {
        PlaceholderContainer::new(image(230.0, cx))
            .title(title)
            .description(DESCRIPTION)
    };

    match id {
        "default" => frame.child(standard("Some title")),
        "direction" => frame
            .child(showcase(standard("Direction: row"), 656.0))
            .child(showcase(
                standard("Direction: column").direction(PlaceholderDirection::Column),
                486.0,
            )),
        "align" => frame
            .child(standard("Align of component inside flex parent: center"))
            .child(
                standard("Align of component inside flex parent: left")
                    .align(PlaceholderAlign::Left),
            ),
        "size" => frame.children(
            [
                (PlaceholderSize::S, "Size S", 263.0),
                (PlaceholderSize::M, "Size M", 337.0),
                (PlaceholderSize::L, "Size L", 429.0),
                (PlaceholderSize::Promo, "Size promo", 441.0),
            ]
            .map(|(size, title, width)| {
                let body_style: StyleRefinement = size_border(cx).style().clone();
                size_border(cx)
                    .w_full()
                    .when(rtl, |frame| frame.flex().flex_row_reverse())
                    .child(showcase(
                        PlaceholderContainer::new(image(f32::from(size.image_size()), cx))
                            .title(title)
                            .description("Description text")
                            .size(size)
                            .body_style(body_style),
                        width,
                    ))
            }),
        ),
        "actions" => frame.child(story_actions(window, cx)),
        "custom-max-width" => frame
            .child(showcase(
                standard("Default max-width").description(CUSTOM_WIDTH_DESCRIPTION),
                656.0,
            ))
            .child(showcase(
                standard("Custom max-width: 800")
                    .description(CUSTOM_WIDTH_DESCRIPTION)
                    .max_width(px(800.0)),
                856.0,
            )),
        _ => unreachable!(),
    }
}

fn story_actions(window: &mut Window, cx: &mut App) -> Div {
    let alert = window.use_keyed_state("placeholder-story-alert", cx, |_, _| None::<&'static str>);
    let message = *alert.read(cx);
    let notify = |text| {
        let alert = alert.clone();
        move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
            alert.update(cx, |message, cx| {
                *message = Some(text);
                cx.notify();
            });
        }
    };
    let main_action = notify("Click by main button");
    let additional_action = notify("Click by additional button");
    let close = move |_: &mut Window, cx: &mut App| {
        alert.update(cx, |message, cx| {
            *message = None;
            cx.notify();
        });
    };
    let rtl = direction(cx).is_rtl();
    v_flex()
        .w_full()
        .gap(spacing::X9)
        .when_else(rtl, |frame| frame.items_end(), |frame| frame.items_start())
        .child(showcase(
            PlaceholderContainer::new(image(230.0, cx))
                .id("placeholder-story-actions")
                .title("Array of actions")
                .description(DESCRIPTION)
                .actions([
                    PlaceholderAction::new("Main button").on_click(main_action),
                    PlaceholderAction::new("Additional button")
                        .view(ButtonView::FlatSecondary)
                        .on_click(additional_action),
                    PlaceholderAction::new("Link button")
                        .view(ButtonView::FlatInfo)
                        .on_click(|_, _, cx| cx.open_url("https://gravity-ui.com/")),
                ]),
            656.0,
        ))
        .child(showcase(
            PlaceholderContainer::new(image(230.0, cx))
                .title("Custom actions component")
                .description(DESCRIPTION)
                .custom_actions(
                    div().mt(spacing::X5).child(
                        DropdownMenu::new("placeholder-story-menu")
                            .trigger(
                                Button::new("placeholder-story-menu-trigger")
                                    .label("Text")
                                    .focusable(false)
                                    .end_icon(IconName::ChevronDown),
                            )
                            .items([
                                MenuItem::new("text 1", "text 1"),
                                MenuItem::new("text 2", "text 2"),
                            ]),
                    ),
                ),
            656.0,
        ))
        .child(
            Dialog::new("placeholder-story-acknowledgement")
                .open(message.is_some())
                .close_button(false)
                .width(px(320.0))
                .body(Text::new(message.unwrap_or_default()))
                .on_close(close.clone())
                .apply_button("OK", close),
        )
}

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

fn image(size: f32, cx: &App) -> gpui::Div {
    image_slot(size, 230.0, cx)
}

fn image_slot(width: f32, height: f32, cx: &App) -> gpui::Div {
    let theme = cx.theme();
    let size = width.min(height);
    div()
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .justify_center()
        .child(
            h_flex()
                .size(px(size))
                .items_center()
                .justify_center()
                .bg(gpui::rgb(0xdddddd))
                .font_family(theme.font_family(theme.typography.body_1.font_family))
                .text_size(px(49.0 * size / 230.0))
                .text_color(gpui::rgb(0x999999))
                .child("1:1"),
        )
}

struct ActionsDemo {
    clicks: usize,
    choice: Option<gpui::SharedString>,
}

impl Render for ActionsDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let choice = cx.entity();
        let action_array = PlaceholderContainer::new(image(230.0, cx))
            .id("placeholder-actions-demo")
            .title("Array of actions")
            .description(format!("Click count: {}", self.clicks))
            .actions(vec![
                PlaceholderAction::new("Main button")
                    .view(ButtonView::Normal)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
                PlaceholderAction::new("Additional button")
                    .view(ButtonView::FlatSecondary)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks = 0;
                        cx.notify();
                    })),
                PlaceholderAction::new("Link button")
                    .view(ButtonView::FlatInfo)
                    .on_click(|_, _, cx| cx.open_url("https://gravity-ui.com/")),
            ]);
        let custom_actions = PlaceholderContainer::new(image(230.0, cx))
            .id("placeholder-custom-actions")
            .title("Custom actions component")
            .when_some(self.choice.clone(), |placeholder, choice| {
                placeholder.description(choice)
            })
            .custom_actions(
                div().mt(px(20.0)).child(
                    DropdownMenu::new("placeholder-custom-action")
                        .trigger(
                            Button::new("placeholder-custom-action-trigger")
                                .label("Text")
                                .size(ButtonSize::M)
                                .focusable(false)
                                .end_icon(IconName::ChevronDown),
                        )
                        .items([
                            MenuItem::new("text 1", "text 1"),
                            MenuItem::new("text 2", "text 2"),
                        ])
                        .on_select(move |value, _, cx| {
                            choice.update(cx, |this, cx| {
                                this.choice = Some(value);
                                cx.notify();
                            });
                        }),
                ),
            );
        v_flex().child(action_array).child(custom_actions)
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let actions_demo =
        window.use_keyed_state("section-placeholder-actions", cx, |_, _cx| ActionsDemo {
            clicks: 0,
            choice: None,
        });

    let description = "Some long description text that can contain of long long very long \
                       text etc. It can be repeated like this to show how the placeholder \
                       container wraps its description.";

    let default = PlaceholderContainer::new(image(230.0, cx))
        .id("placeholder-default")
        .title("Some title")
        .description(description);

    let direction = v_flex()
        .gap(px(20.0))
        .child(
            PlaceholderContainer::new(image(230.0, cx))
                .id("placeholder-row")
                .title("Direction: row")
                .description("Image on the start, content on the end.")
                .max_width(px(900.0)),
        )
        .child(
            PlaceholderContainer::new(image_slot(230.0, 100.0, cx))
                .id("placeholder-column")
                .direction(PlaceholderDirection::Column)
                .size(PlaceholderSize::S)
                .align(PlaceholderAlign::Left)
                .title("Column aligned left")
                .description(description),
        );

    let sizes = v_flex()
        .gap(px(20.0))
        .child(
            PlaceholderContainer::new(image(100.0, cx))
                .id("placeholder-size-s")
                .size(PlaceholderSize::S)
                .title("Size S")
                .description("Description text"),
        )
        .child(
            PlaceholderContainer::new(image(150.0, cx))
                .id("placeholder-size-m")
                .size(PlaceholderSize::M)
                .title("Size M")
                .description("Description text"),
        )
        .child(
            PlaceholderContainer::new(image(230.0, cx))
                .id("placeholder-size-l")
                .size(PlaceholderSize::L)
                .title("Size L")
                .description("Description text"),
        )
        .child(
            PlaceholderContainer::new(image(230.0, cx))
                .id("placeholder-size-promo")
                .size(PlaceholderSize::Promo)
                .title("Size promo")
                .description("Description text"),
        );

    fn dashed(content: impl IntoElement, cx: &App) -> gpui::Div {
        let theme = cx.theme();
        div()
            .w_full()
            .rounded(theme.radius.m)
            .border_1()
            .border_dashed()
            .border_color(theme.color.line_generic)
            .child(content)
    }
    let align = v_flex()
        .gap(px(12.0))
        .child(dashed(
            PlaceholderContainer::new(image(100.0, cx))
                .id("placeholder-align-center")
                .size(PlaceholderSize::S)
                .align(PlaceholderAlign::Center)
                .title("Align: center")
                .description("Description"),
            cx,
        ))
        .child(dashed(
            PlaceholderContainer::new(image(100.0, cx))
                .id("placeholder-align-left")
                .size(PlaceholderSize::S)
                .align(PlaceholderAlign::Left)
                .title("Align: start")
                .description("Description"),
            cx,
        ));

    let max_width = PlaceholderContainer::new(image(230.0, cx))
        .id("placeholder-max-width")
        .title("Custom max width: 800")
        .description("This example demonstrates how to override the default max-width of the content using the maxWidth prop.")
        .max_width(px(800.0));

    v_flex()
        .gap(px(24.0))
        .child(block("Default", default))
        .child(block("Direction", direction))
        .child(block("Sizes", sizes))
        .child(block("Align", align))
        .child(block("Actions", actions_demo))
        .child(block("Custom max width", max_width))
}
