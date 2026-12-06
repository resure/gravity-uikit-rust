use gpui::{
    AnyElement, App, ElementId, FocusHandle, IntoElement, SharedString, Window, div, prelude::*,
};

use crate::components::button::Button;

/// A focusable control in a Gravity List grid row (List's `getCellProps`).
pub struct ListCell {
    id: SharedString,
    disabled: bool,
    focusable: bool,
    build: Box<dyn FnOnce(Option<FocusHandle>, bool) -> AnyElement>,
}

impl ListCell {
    /// Builds a control with a stable cell ID and its managed focus handle.
    ///
    /// The control should track the supplied handle and use its Tab stop. A disabled cell
    /// or row passes no handle, so the control can disable its own interaction.
    pub fn new<E: IntoElement>(
        id: impl Into<SharedString>,
        build: impl FnOnce(Option<FocusHandle>) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            disabled: false,
            focusable: true,
            build: Box::new(move |focus, _| build(focus).into_any_element()),
        }
    }

    /// Adapts a Gravity Button to a cell and skips it when it cannot take focus.
    pub fn button(id: impl Into<SharedString>, button: Button) -> Self {
        Self {
            id: id.into(),
            disabled: false,
            focusable: button.can_take_focus(),
            build: Box::new(move |focus, disabled| {
                let button = button.when(disabled, |button| button.disabled(true));
                button
                    .when_some(focus, |button, focus| {
                        button.tab_stop(focus.tab_stop).with_focus_handle(focus)
                    })
                    .into_any_element()
            }),
        }
    }

    /// Skips the cell in horizontal navigation and disables its Button.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(super) fn render(
        self,
        row: &ElementId,
        row_disabled: bool,
        managed: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> (AnyElement, Option<FocusHandle>) {
        let id = ElementId::Name(self.id);
        let disabled = self.disabled || row_disabled;
        let focus = (self.focusable && !disabled).then(|| {
            window.with_element_namespace(row.clone(), |window| {
                let focus = window
                    .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone();
                let tab_stop = !managed || focus.is_focused(window);
                focus.tab_stop(tab_stop)
            })
        });
        (
            div()
                .id(id)
                .on_click(|_, _, cx| cx.stop_propagation())
                .child((self.build)(focus.clone(), disabled))
                .into_any_element(),
            focus,
        )
    }
}

pub(super) fn cell_destination(
    from_row: bool,
    cell_index: Option<usize>,
    count: usize,
    forward: bool,
) -> Option<Option<usize>> {
    if forward {
        let index = if from_row { 0 } else { cell_index? + 1 };
        (index < count).then_some(Some(index))
    } else {
        Some(cell_index?.checked_sub(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horizontal_navigation_follows_cell_order_without_wrapping() {
        assert_eq!(cell_destination(true, None, 2, true), Some(Some(0)));
        assert_eq!(cell_destination(true, None, 2, false), None);
        assert_eq!(cell_destination(false, Some(0), 2, true), Some(Some(1)));
        assert_eq!(cell_destination(false, Some(1), 2, true), None);
        assert_eq!(cell_destination(false, Some(1), 2, false), Some(Some(0)));
        assert_eq!(cell_destination(false, Some(0), 2, false), Some(None));
        assert_eq!(cell_destination(true, None, 0, true), None);
    }
}
