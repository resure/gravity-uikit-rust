use gpui::{
    App, ClickEvent, Context, CursorStyle, Div, Entity, IntoElement, KeyboardButton, Render,
    SharedString, Window, prelude::*, px,
};
use gravity_uikit::prelude::*;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{Label, ListItemView, ListSelectionStyle, ListSize};

use super::ExampleInfo;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "sizes",
        title: "Sizes",
    },
    ExampleInfo {
        id: "slots",
        title: "Slots",
    },
    ExampleInfo {
        id: "states",
        title: "States",
    },
    ExampleInfo {
        id: "selection",
        title: "Selection",
    },
    ExampleInfo {
        id: "nesting",
        title: "Nesting",
    },
    ExampleInfo {
        id: "drag-handle",
        title: "Drag Handle",
    },
    ExampleInfo {
        id: "custom-element",
        title: "Custom Element",
    },
    ExampleInfo {
        id: "showcase",
        title: "Showcase",
    },
];

fn rows() -> Div {
    v_flex().w(px(280.0)).flex_shrink_0()
}

fn row(key: impl Into<SharedString>, title: impl Into<SharedString>) -> ListItemView {
    ListItemView::new(key).title(title).pointer_hover(true)
}

fn unsized_row(key: &'static str, title: &'static str) -> ListItemView {
    row(key, title).slot_metrics(px(20.0), spacing::X1)
}

fn icon(name: IconName) -> Icon {
    Icon::new(name).size(px(16.0))
}

fn default_row() -> Div {
    rows().child(
        row("row-default-inbox", "Inbox")
            .size(ListSize::M)
            .start_content(icon(IconName::Envelope))
            .focusable(false)
            .on_click(|_, _, _| {}),
    )
}

fn sizes() -> Div {
    rows().children(ListSize::ALL.map(|size| {
        row(
            format!("row-size-{}", size.name()),
            format!("Size {}", size.name()),
        )
        .size(size)
        .start_content(icon(IconName::Envelope))
    }))
}

fn slots() -> Div {
    rows()
        .child(unsized_row("row-slots-inbox", "Inbox").start_content(icon(IconName::Envelope)))
        .child(
            unsized_row("row-slots-starred", "Starred")
                .start_content(icon(IconName::Star))
                .description("Flagged by you"),
        )
        .child(
            unsized_row("row-slots-snoozed", "Snoozed")
                .start_content(icon(IconName::Clock))
                .end_content(
                    Label::new("row-slots-count")
                        .max_width(px(22.0))
                        .content("1"),
                ),
        )
}

fn states() -> Div {
    rows()
        .child(unsized_row("row-state-plain", "Plain"))
        .child(unsized_row("row-state-active", "Active: the keyboard cursor").active(true))
        .child(unsized_row("row-state-hovered", "Hovered").hovered(true))
        .child(unsized_row("row-state-disabled", "Disabled").disabled(true))
}

fn selection() -> Div {
    rows()
        .child(unsized_row("row-selected-highlight", "Selected: highlight").selected(true))
        .child(
            unsized_row("row-selected-check", "Selected: check")
                .selection_style(ListSelectionStyle::Check)
                .selected(true),
        )
        .child(
            unsized_row("row-unselected-check", "Not selected: the check is kept")
                .selection_style(ListSelectionStyle::Check),
        )
        .child(
            unsized_row("row-selected-none", "Selected: shown by nothing")
                .selection_style(ListSelectionStyle::None)
                .selected(true),
        )
}

struct Nesting {
    collapsed: bool,
}

impl Render for Nesting {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.weak_entity();
        rows()
            .child(
                unsized_row("row-nesting-mailboxes", "Mailboxes")
                    .focusable(false)
                    .collapsible(self.collapsed, move |collapsed, _, cx| {
                        let _ = entity.update(cx, |story, cx| {
                            story.collapsed = collapsed;
                            cx.notify();
                        });
                    }),
            )
            .when(!self.collapsed, |rows| {
                rows.child(unsized_row("row-nesting-inbox", "Inbox").indent(1))
                    .child(unsized_row("row-nesting-starred", "Starred").indent(1))
            })
    }
}

fn nesting(key: &'static str, window: &mut Window, cx: &mut App) -> Entity<Nesting> {
    window.use_keyed_state(key, cx, |_, _| Nesting { collapsed: false })
}

fn drag_handle() -> Div {
    rows().children(
        [
            ("row-drag-intro", "Intro"),
            ("row-drag-verse", "Verse"),
            ("row-drag-chorus", "Chorus"),
        ]
        .map(|(id, part)| {
            unsized_row(id, part)
                .selection_style(ListSelectionStyle::Check)
                .drag_handle(
                    h_flex()
                        .cursor(CursorStyle::OpenHand)
                        .child(Icon::new(IconName::Grip).size(px(12.0))),
                )
        }),
    )
}

fn custom_element() -> Div {
    rows()
        .child(
            unsized_row("row-custom-link", "A row that is a link")
                .start_content(icon(IconName::Envelope))
                .tab_stop(true)
                .on_click(|event, _, cx| {
                    if !matches!(event, ClickEvent::Keyboard(event) if matches!(event.button, KeyboardButton::Space))
                    {
                        cx.open_url("https://gravity-ui.com");
                    }
                }),
        )
        .child(
            unsized_row("row-custom-button", "A row that is a button")
                .start_content(icon(IconName::TrashBin))
                .tab_stop(true)
                .on_click(|_, _, _| {})
                .end_content(
                    Button::new("row-custom-undo")
                        .label("Undo")
                        .view(ButtonView::Flat)
                        .size(ButtonSize::S)
                        .on_click(|_, _, cx| cx.stop_propagation()),
                ),
        )
}

fn showcase(key: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let rtl = direction(cx).is_rtl();
    let block = |title, content| {
        v_flex()
            .flex_shrink_0()
            .gap(spacing::X2)
            .when(rtl, Styled::items_end)
            .child(Text::new(title).variant(TextVariant::Subheader1))
            .child(content)
    };
    h_flex()
        .w_full()
        .flex_wrap()
        .items_start()
        .gap(spacing::X8)
        .when(rtl, Styled::flex_row_reverse)
        .child(block("Sizes", sizes().into_any_element()))
        .child(block("Slots", slots().into_any_element()))
        .child(block("States", states().into_any_element()))
        .child(block("Selection", selection().into_any_element()))
        .child(block(
            "Nesting",
            nesting(key, window, cx).into_any_element(),
        ))
        .child(block("Drag handle", drag_handle().into_any_element()))
        .child(block("Custom element", custom_element().into_any_element()))
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    match id {
        "default" => default_row(),
        "sizes" => sizes(),
        "slots" => slots(),
        "states" => states(),
        "selection" => selection(),
        "nesting" => v_flex().child(nesting("item-view-nesting", window, cx)),
        "drag-handle" => drag_handle(),
        "custom-element" => custom_element(),
        "showcase" => showcase("item-view-showcase-nesting", window, cx),
        _ => unreachable!(),
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> Div {
    showcase("item-view-section-nesting", window, cx)
}
