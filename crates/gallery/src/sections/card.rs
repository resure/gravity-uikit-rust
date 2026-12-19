//! Gallery section: Card.
//!
//! Mirrors the Gravity UI Storybook "Card" stories: container views (clear/outlined/filled/
//! raised), container themes (normal/info/success/warning/danger/utility), sizes, action cards and
//! selection cards (with a small stateful selection demo).

use gpui::{
    App, BoxShadow, Context, IntoElement, Render, Window, black, point, prelude::*, px, rgb,
};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::direction;
use gravity_uikit::{Card, CardSize, CardTheme, CardType, CardView};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "theme",
        title: "Theme",
    },
    ExampleInfo {
        id: "view",
        title: "View",
    },
    ExampleInfo {
        id: "action-type",
        title: "Action Type",
    },
    ExampleInfo {
        id: "selection-type",
        title: "Selection Type",
    },
    ExampleInfo {
        id: "custom",
        title: "Custom",
    },
];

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
    h_flex().flex_wrap().items_start().gap(px(24.0))
}

fn demo_card(id: impl Into<gpui::SharedString>, text: &str) -> Card {
    Card::new(id)
        .w(px(120.0))
        .h(px(120.0))
        .items_center()
        .justify_center()
        .child(Text::new(text.to_owned()).variant(TextVariant::Body1))
}

#[derive(Default)]
struct ActionDemo {
    activations: usize,
}

impl Render for ActionDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let label = if self.activations == 0 {
            "Default".to_owned()
        } else {
            format!("Activated {}", self.activations)
        };
        row()
            .child(
                demo_card("card-action", &label)
                    .card_type(CardType::Action)
                    .accessibility_label(label)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.activations += 1;
                        cx.notify();
                    })),
            )
            .child(
                demo_card("card-action-disabled", "Disabled")
                    .card_type(CardType::Action)
                    .accessibility_label("Disabled")
                    .disabled(true),
            )
    }
}

struct SelectionDemo {
    selected: usize,
}

impl SelectionDemo {
    fn card(&self, index: usize, label: &str, cx: &mut Context<Self>) -> Card {
        demo_card(format!("card-selection-{index}"), label)
            .card_type(CardType::Selection)
            .accessibility_label(label.to_owned())
            .selected(self.selected == index)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected = index;
                cx.notify();
            }))
    }
}

impl Render for SelectionDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let default = self.card(0, "Default", cx);
        let selected = self.card(1, "Selected", cx);
        let disabled = demo_card("card-selection-2", "Disabled")
            .card_type(CardType::Selection)
            .accessibility_label("Disabled")
            .disabled(true);
        row().child(default).child(selected).child(disabled)
    }
}

fn view_cards() -> [Card; 4] {
    [
        (CardView::Clear, "Clear"),
        (CardView::Outlined, "Outlined"),
        (CardView::Filled, "Filled"),
        (CardView::Raised, "Raised"),
    ]
    .map(|(view, name)| demo_card(format!("card-view-{}", view.name()), name).view(view))
}

fn theme_cards(view: CardView) -> [Card; 6] {
    [
        (CardTheme::Normal, "Normal"),
        (CardTheme::Info, "Info"),
        (CardTheme::Success, "Success"),
        (CardTheme::Warning, "Warning"),
        (CardTheme::Danger, "Danger"),
        (CardTheme::Utility, "Utility"),
    ]
    .map(|(theme, label)| {
        demo_card(format!("card-{}-{}", view.name(), theme.name()), label)
            .view(view)
            .theme(theme)
    })
}

fn size_cards() -> [Card; 2] {
    [
        demo_card("card-size-m", "Size m").size(CardSize::M),
        demo_card("card-size-l", "Size l").size(CardSize::L),
    ]
}

fn custom_card(cx: &App) -> Card {
    demo_card("card-custom", "Custom styles")
        .bg(rgb(0xf08080))
        .border(px(5.0))
        .border_color(cx.theme().color.private_white_1000_solid)
        .rounded_tl(px(40.0))
        .rounded_tr(px(20.0))
        .rounded_br(px(40.0))
        .rounded_bl(px(20.0))
        .shadow(vec![BoxShadow {
            inset: false,
            color: black().opacity(0.15),
            offset: point(px(0.0), px(1.0)),
            blur_radius: px(5.0),
            spread_radius: px(0.0),
        }])
}

fn default_card() -> Card {
    demo_card("card-default", "Content")
}

fn action_cards() -> [Card; 2] {
    [
        demo_card("card-action", "Default")
            .card_type(CardType::Action)
            .accessibility_label("Default")
            .on_click(|_, _, _| println!("onClick")),
        demo_card("card-action-disabled", "Disabled")
            .card_type(CardType::Action)
            .accessibility_label("Disabled")
            .disabled(true),
    ]
}

fn selection_cards() -> [Card; 3] {
    [
        ("default", "Default"),
        ("selected", "Selected"),
        ("disabled", "Disabled"),
    ]
    .map(|(id, label)| {
        demo_card(format!("card-selection-{id}"), label)
            .card_type(CardType::Selection)
            .accessibility_label(label)
            .selected(id == "selected")
            .disabled(id == "disabled")
            .on_click(move |_, _, _| println!("onClick {label}"))
    })
}

pub fn example(id: &'static str, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let row = row()
        .w_full()
        .when(direction(cx).is_rtl(), |row| row.flex_row_reverse());
    match id {
        "default" => row.child(default_card()),
        "size" => row.children(size_cards()),
        "theme" => row
            .children(theme_cards(CardView::Outlined))
            .children(theme_cards(CardView::Filled)),
        "view" => row.children(view_cards()),
        "action-type" => row.children(action_cards()),
        "selection-type" => row.children(selection_cards()),
        "custom" => row.child(custom_card(cx)),
        _ => unreachable!(),
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let action_demo =
        window.use_keyed_state("section-card-action", cx, |_, _| ActionDemo::default());
    let selection_demo = window.use_keyed_state("section-card-selection", cx, |_, _cx| {
        SelectionDemo { selected: 1 }
    });

    v_flex()
        .gap(px(24.0))
        .child(block("Views", row().children(view_cards())))
        .child(block(
            "Theme — outlined",
            row().children(theme_cards(CardView::Outlined)),
        ))
        .child(block(
            "Theme — filled",
            row().children(theme_cards(CardView::Filled)),
        ))
        .child(block("Sizes", row().children(size_cards())))
        .child(block("Action type", action_demo))
        .child(block("Selection type", selection_demo))
        .child(block("Custom styles", row().child(custom_card(cx))))
}
