//! Gallery section: PlaceholderContainer.
//!
//! Mirrors the Gravity UI Storybook "PlaceholderContainer" stories: the default empty state, row
//! and column directions, sizes (s/m/l/promo), left/center alignment inside a flex parent, action
//! buttons (stateful click demo), custom actions and a custom max width.

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    ButtonSize, ButtonView, PlaceholderAction, PlaceholderAlign, PlaceholderContainer,
    PlaceholderDirection, PlaceholderSize,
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

/// The 1:1 placeholder image from Gravity's story (`ImageComponentTest`): a `#dddddd` square with
/// a centred `#999999` "1:1" caption in the SVG's 26px font, scaled with the image width. The
/// colours are literal because they belong to the story's SVG fixture, not to a theme token.
fn image(size: f32, cx: &App) -> gpui::Div {
    let theme = cx.theme();
    div()
        .w(px(size))
        .h(px(size))
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui::rgb(0xdddddd))
        .font_family(theme.font_sans)
        .text_size(px(26.0 * size / 230.0))
        .text_color(gpui::rgb(0x999999))
        .child("1:1")
}

struct ActionsDemo {
    clicks: usize,
}

impl Render for ActionsDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        PlaceholderContainer::new(image(230.0, cx))
            .id("placeholder-actions-demo")
            .title("Actions")
            .description(format!("Click count: {}", self.clicks))
            .actions(vec![
                PlaceholderAction::new("Main button")
                    .view(ButtonView::Normal)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
                PlaceholderAction::new("Additional button").view(ButtonView::FlatSecondary),
                PlaceholderAction::new("Link button").view(ButtonView::FlatInfo),
            ])
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let actions_demo = window.use_keyed_state("section-placeholder-actions", cx, |_, _cx| {
        ActionsDemo { clicks: 0 }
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
            PlaceholderContainer::new(image(230.0, cx))
                .id("placeholder-column")
                .direction(PlaceholderDirection::Column)
                .title("Direction: column")
                .description("Image above the content, centred.")
                .max_width(px(600.0)),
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
                .title("Align: left")
                .description("Description"),
            cx,
        ));

    let custom_actions = PlaceholderContainer::new(image(230.0, cx))
        .id("placeholder-custom-actions")
        .title("Custom actions node")
        .description("The actions slot also accepts an arbitrary element.")
        .custom_actions(
            Button::new("placeholder-custom-action")
                .label("Select")
                .size(ButtonSize::M)
                .view(ButtonView::Outlined)
                .end_icon(IconName::ChevronDown),
        );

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
        .child(block("Custom actions", custom_actions))
        .child(block("Custom max width", max_width))
}
