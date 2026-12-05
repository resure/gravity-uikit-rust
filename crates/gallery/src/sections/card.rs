//! Gallery section: Card.
//!
//! Mirrors the Gravity UI Storybook "Card" stories: container views (clear/outlined/filled/
//! raised), container themes (normal/info/success/warning/danger/utility), sizes, action cards and
//! selection cards (with a small stateful selection demo).

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Card, CardSize, CardTheme, CardType, CardView};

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
    h_flex().flex_wrap().items_start().gap(px(12.0))
}

/// A 120×120 content box, like the `style` the Storybook stories put on their cards.
fn content(text: &str) -> gpui::Div {
    div()
        .w(px(120.0))
        .h(px(120.0))
        .flex()
        .items_center()
        .justify_center()
        .child(Text::new(text.to_owned()).variant(TextVariant::Body1))
}

struct SelectionDemo {
    selected: usize,
}

impl SelectionDemo {
    fn card(&self, index: usize, label: &str, cx: &mut Context<Self>) -> Card {
        Card::new(format!("card-selection-{index}"))
            .card_type(CardType::Selection)
            .selected(self.selected == index)
            .child(content(label))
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
        let disabled = Card::new("card-selection-2")
            .card_type(CardType::Selection)
            .disabled(true)
            .child(content("Disabled"));
        row().child(default).child(selected).child(disabled)
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let selection_demo = window.use_keyed_state("section-card-selection", cx, |_, _cx| {
        SelectionDemo { selected: 1 }
    });

    let views = [
        (CardView::Clear, "Clear"),
        (CardView::Outlined, "Outlined"),
        (CardView::Filled, "Filled"),
        (CardView::Raised, "Raised"),
    ];
    let mut views_row = row();
    for (view, name) in views {
        views_row = views_row.child(
            Card::new(format!("card-view-{}", view.name()))
                .view(view)
                .child(content(name)),
        );
    }

    let themes = [
        CardTheme::Normal,
        CardTheme::Info,
        CardTheme::Success,
        CardTheme::Warning,
        CardTheme::Danger,
        CardTheme::Utility,
    ];
    let mut outlined = row();
    let mut filled = row();
    for card_theme in themes {
        outlined = outlined.child(
            Card::new(format!("card-outlined-{}", card_theme.name()))
                .view(CardView::Outlined)
                .theme(card_theme)
                .child(content(card_theme.name())),
        );
        filled = filled.child(
            Card::new(format!("card-filled-{}", card_theme.name()))
                .view(CardView::Filled)
                .theme(card_theme)
                .child(content(card_theme.name())),
        );
    }

    let sizes = row()
        .child(
            Card::new("card-size-m")
                .view(CardView::Raised)
                .size(CardSize::M)
                .child(content("Size m")),
        )
        .child(
            Card::new("card-size-l")
                .view(CardView::Raised)
                .size(CardSize::L)
                .child(content("Size l")),
        );

    let actions = row()
        .child(
            Card::new("card-action")
                .card_type(CardType::Action)
                .child(content("Action"))
                .on_click(|_, _, _| {}),
        )
        .child(
            Card::new("card-action-disabled")
                .card_type(CardType::Action)
                .disabled(true)
                .child(content("Disabled")),
        );

    v_flex()
        .gap(px(24.0))
        .child(block("Views", views_row))
        .child(block("Theme — outlined", outlined))
        .child(block("Theme — filled", filled))
        .child(block("Sizes (raised)", sizes))
        .child(block("Action type", actions))
        .child(block("Selection type — click to select", selection_demo))
}
