use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

use gpui::{App, FocusHandle, Global, KeyDownEvent, Modifiers, Window};

use super::{LayerArea, next_tab_group, step_modal_focus, traverse_focus};

pub(crate) struct AnchoredTabOrder {
    pub trigger: FocusHandle,
    pub after_trigger: FocusHandle,
    pub before_panel: FocusHandle,
    pub after_panel: FocusHandle,
    pub group: isize,
    area: RefCell<LayerArea>,
}

impl AnchoredTabOrder {
    pub(crate) fn new(trigger: FocusHandle, cx: &mut App) -> Rc<Self> {
        let order = Rc::new(Self {
            // The inline stop preserves DOM-style order when the panel paints in a later pass.
            after_trigger: cx
                .focus_handle()
                .tab_stop(true)
                .tab_index(trigger.tab_index),
            before_panel: cx.focus_handle().tab_index(isize::MIN),
            after_panel: cx.focus_handle().tab_index(isize::MAX),
            trigger,
            group: next_tab_group(),
            area: RefCell::new(LayerArea::default()),
        });
        let orders = &mut cx.default_global::<AnchoredTabOrders>().0;
        orders.retain(|order| order.strong_count() > 0);
        orders.push(Rc::downgrade(&order));
        order
    }

    pub(crate) fn set_area(&self, area: LayerArea) {
        *self.area.borrow_mut() = area;
    }

    fn contains(&self, focus: &FocusHandle, window: &Window) -> bool {
        self.area.borrow().contains_handle(focus, window)
    }

    fn panel_edge(&self, end: bool) -> &FocusHandle {
        if end {
            &self.after_panel
        } else {
            &self.before_panel
        }
    }
}

#[derive(Default)]
struct AnchoredTabOrders(Vec<Weak<AnchoredTabOrder>>);

impl Global for AnchoredTabOrders {}

pub(crate) fn on_anchored_tab(event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    let key = &event.keystroke;
    if key.key == "tab"
        && !(Modifiers {
            shift: false,
            ..key.modifiers
        })
        .modified()
        && !window.default_prevented()
    {
        traverse_focus(window, cx, key.modifiers.shift);
        cx.stop_propagation();
    }
}

pub(super) fn traverse(window: &mut Window, cx: &mut App, backwards: bool) -> bool {
    let Some(orders) = cx.try_global::<AnchoredTabOrders>() else {
        return false;
    };
    let active: Vec<_> = orders
        .0
        .iter()
        .filter_map(Weak::upgrade)
        .filter(|order| order.trigger.contains(&order.after_trigger, window))
        .collect();
    if active.is_empty() {
        return false;
    }

    let domain = |focus: &FocusHandle, window: &Window| {
        active
            .iter()
            .enumerate()
            .filter(|(_, order)| order.contains(focus, window))
            .max_by_key(|(_, order)| {
                active
                    .iter()
                    .filter(|parent| parent.contains(&order.trigger, window))
                    .count()
            })
            .map(|(index, _)| index)
    };
    let original = window.focused(cx);
    let mut current = original.as_ref().and_then(|focus| domain(focus, window));
    for _ in 0..=active.len() * 4 {
        step_modal_focus(window, cx, backwards);
        let Some(focus) = window.focused(cx) else {
            return true;
        };
        let reached = domain(&focus, window);
        if reached != current {
            if let Some(reached) = reached
                && current
                    .is_none_or(|index| active[index].contains(&active[reached].trigger, window))
            {
                window.focus(active[reached].panel_edge(!backwards), cx);
            } else if let Some(index) = current {
                let anchor_end = &active[index].after_trigger;
                window.focus(anchor_end, cx);
                current = domain(anchor_end, window);
            }
        } else if let Some((index, order)) = active
            .iter()
            .enumerate()
            .find(|(_, order)| order.after_trigger == focus)
        {
            window.focus(order.panel_edge(backwards), cx);
            current = Some(index);
        } else {
            return true;
        }
    }
    if let Some(original) = original {
        window.focus(&original, cx);
    } else {
        window.blur(cx);
    }
    true
}
