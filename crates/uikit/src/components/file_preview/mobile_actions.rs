use gpui::{App, ElementId, IntoElement, SharedString, Window, div, prelude::*, px};

use crate::components::{
    button::{Button, ButtonIcon, ButtonSize, ButtonView},
    list::{List, ListItemView, ListSize},
    sheet::Sheet,
    tooltip::Tooltip,
};
use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyed_focus_handle, v_flex};
use crate::theme::{direction, spacing};
use crate::typography::{Text, TextColor, TextVariant};

use super::{CARD_PADDING_Y, CARD_WIDTH, FilePreviewAction, IMAGE_WIDTH};

pub(super) fn menu(
    id: &str,
    file_name: SharedString,
    actions: Vec<FilePreviewAction>,
    has_image: bool,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Div {
    let open = window.use_keyed_state(
        ElementId::Name(format!("{id}-mobile-menu").into()),
        cx,
        |_, _| false,
    );
    let opening = open.clone();
    let closing = open.clone();
    let visible = *open.read(cx);
    let trigger_id: SharedString = format!("{id}-mobile-trigger").into();
    let (trigger_focus, _) = keyed_focus_handle(ElementId::Name(trigger_id.clone()), window, cx);

    let rows = actions.into_iter().enumerate().map(|(index, action)| {
        let dismiss = open.clone();
        let icon = match action.icon {
            ButtonIcon::Name(name) => Icon::new(name).size(px(18.0)).into_any_element(),
            ButtonIcon::Element(element) => element,
        };
        let title = Text::new(action.title.clone())
            .variant(TextVariant::Body2)
            .ellipsis()
            .when(action.disabled, |text| text.color(TextColor::Hint));
        let content_height = ListSize::Xl.min_height() - ListSize::M.padding_block() * 2.0;
        ListItemView::new(format!("{id}-mobile-{index}-{}", action.id))
            .title(action.title)
            .content(h_flex().min_h(content_height).items_center().child(title))
            .start_content(icon)
            .disabled(action.disabled)
            .on_click(move |event, window, cx| {
                dismiss.update(cx, |open, _| *open = false);
                window.refresh();
                if let Some(handler) = &action.on_click {
                    handler(event, window, cx);
                }
            })
    });

    let end_inset = (CARD_WIDTH - IMAGE_WIDTH) / 2.0 + spacing::HALF;
    div()
        .absolute()
        .top(CARD_PADDING_Y + spacing::HALF)
        .when_else(
            direction(cx).is_rtl(),
            |trigger| trigger.left(end_inset),
            |trigger| trigger.right(end_inset),
        )
        .child(
            Button::icon(trigger_id, Icon::new(IconName::EllipsisVertical).size_16())
                .size(ButtonSize::S)
                .with_focus_handle(trigger_focus.clone())
                .view(if has_image {
                    ButtonView::Raised
                } else {
                    ButtonView::Flat
                })
                .without_shadow()
                .tooltip(|window, cx| Tooltip::new("Actions").build(window, cx))
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    opening.update(cx, |open, _| *open = true);
                    window.refresh();
                }),
        )
        .child(
            Sheet::new(format!("{id}-action-sheet"))
                .title(file_name)
                .return_focus(trigger_focus)
                .content_padding(spacing::X1)
                .open(visible)
                .on_close(move |window, cx| {
                    closing.update(cx, |open, _| *open = false);
                    window.refresh();
                })
                .child(
                    v_flex().py(spacing::X1).child(
                        List::new(format!("{id}-mobile-list"))
                            .size(ListSize::M)
                            .keyboard_navigation(true)
                            .items(rows),
                    ),
                ),
        )
}
