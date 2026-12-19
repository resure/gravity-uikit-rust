//! Legacy Gravity UIKit 8.3.0 column visibility and order editor. The GPUI List
//! reorder adapter shows insertion markers and supports keyboard drag handles.

use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, Entity, IntoElement, Pixels, RenderOnce, SharedString, TextRun,
    Window, canvas, div, font, prelude::*, px,
};

use crate::components::{
    button::{Button, ButtonView, ButtonWidth},
    list::{List, ListItemView, ListReorderEvent, ListSelectionMode},
    overlay::OverlayTransition,
    popup::{POPUP_OVERFLOW_PADDING, Popup, PopupPlacement},
    sheet::Sheet,
    text_input::{TextInput, TextInputState, TextInputView},
};
use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, direction, is_mobile, spacing};
use crate::typography::{Text, TextColor};

/// Logical edge where a column stays during reordering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableColumnSticky {
    Start,
    End,
}

type TitleRenderer = Rc<dyn Fn(&App) -> AnyElement>;

/// A configurable column in the legacy table settings popup.
#[derive(Clone)]
pub struct TableColumnSetupItem {
    pub id: SharedString,
    pub title: SharedString,
    pub selected: bool,
    pub required: bool,
    pub sticky: Option<TableColumnSticky>,
    render_title: Option<TitleRenderer>,
}

impl TableColumnSetupItem {
    /// A column with a stable id and text title.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            selected: false,
            required: false,
            sticky: None,
            render_title: None,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn sticky(mut self, edge: TableColumnSticky) -> Self {
        self.sticky = Some(edge);
        self
    }

    /// Replaces the painted title. The plain title still names and filters the row.
    pub fn render_title(mut self, render: impl Fn(&App) -> AnyElement + 'static) -> Self {
        self.render_title = Some(Rc::new(render));
        self
    }
}

/// Width of the table settings popup.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TableColumnSetupWidth {
    #[default]
    Default,
    Fixed(Pixels),
    Fit,
}

type Update = Rc<dyn Fn(Vec<TableColumnSetupItem>, &mut Window, &mut App)>;
type Action = Rc<dyn Fn(&mut Window, &mut App)>;
type ControlsRenderer = Rc<dyn Fn(TableColumnSetupControls, &mut App) -> AnyElement>;
type ResetVisibility = Box<dyn Fn(&[TableColumnSetupItem]) -> bool>;
type Filter = Rc<dyn Fn(&str, &TableColumnSetupItem) -> bool>;

/// Buttons for the settings popup's custom controls.
#[derive(Clone)]
pub struct TableColumnSetupControls {
    id: SharedString,
    apply: Action,
    select_all: Action,
    reset: Action,
}

impl TableColumnSetupControls {
    pub fn apply_button(&self) -> Button {
        action_button(
            &self.id,
            "apply",
            "Apply",
            ButtonView::Action,
            self.apply.clone(),
        )
    }

    pub fn select_all_button(&self) -> Button {
        action_button(
            &self.id,
            "select-all",
            "Select All",
            ButtonView::Normal,
            self.select_all.clone(),
        )
    }

    pub fn reset_button(&self) -> Button {
        action_button(
            &self.id,
            "reset",
            "Reset",
            ButtonView::OutlinedWarning,
            self.reset.clone(),
        )
        .start_icon(IconName::ArrowRotateLeft)
    }
}

fn action_button(id: &str, action: &str, label: &str, view: ButtonView, handler: Action) -> Button {
    Button::new(format!("{id}-{action}"))
        .label(label.to_owned())
        .width(ButtonWidth::Max)
        .view(view)
        .on_click(move |_, window, cx| handler(window, cx))
}

#[derive(Clone)]
struct ColumnState {
    open: bool,
    sheet_visible: bool,
    draft: Vec<TableColumnSetupItem>,
    source: Vec<TableColumnSetupItem>,
}

impl ColumnState {
    fn new(items: Vec<TableColumnSetupItem>) -> Self {
        Self {
            open: false,
            sheet_visible: false,
            draft: items.clone(),
            source: items,
        }
    }

    fn source_changed(&self, items: &[TableColumnSetupItem]) -> bool {
        self.source.len() != items.len()
            || self.source.iter().zip(items).any(|(a, b)| {
                a.id != b.id
                    || a.title != b.title
                    || a.selected != b.selected
                    || a.required != b.required
                    || a.sticky != b.sticky
                    || a.render_title.is_some() != b.render_title.is_some()
            })
    }
}

#[derive(Clone, Copy)]
enum ColumnEdit {
    SelectAll,
    Reset,
}

#[derive(Clone)]
struct SetupActions {
    state: Entity<ColumnState>,
    filter: Entity<TextInputState>,
    on_update: Option<Update>,
    default_items: Vec<TableColumnSetupItem>,
    immediate: bool,
}

impl SetupActions {
    fn dismiss(&self, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.open = false;
            state.draft.clone_from(&state.source);
            cx.notify();
        });
        self.filter
            .update(cx, |filter, cx| filter.set_value("", cx));
    }

    fn update_items(
        &self,
        edit: impl FnOnce(&mut Vec<TableColumnSetupItem>) -> bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let changed = self.state.update(cx, |state, cx| {
            if edit(&mut state.draft) {
                cx.notify();
                Some(state.draft.clone())
            } else {
                None
            }
        });
        if self.immediate
            && let (Some(update), Some(items)) = (&self.on_update, changed)
        {
            update(items, window, cx);
        }
    }

    fn apply(&self, command: Option<ColumnEdit>, window: &mut Window, cx: &mut App) {
        let mut items = self.state.read(cx).draft.clone();
        match command {
            Some(ColumnEdit::SelectAll) => items.iter_mut().for_each(|item| item.selected = true),
            Some(ColumnEdit::Reset) => items.clone_from(&self.default_items),
            None => {}
        }
        self.dismiss(cx);
        if let Some(update) = &self.on_update {
            update(items, window, cx);
        }
    }

    fn deferred_action(&self, command: Option<ColumnEdit>) -> Action {
        let setup = self.clone();
        Rc::new(move |window, cx| setup.apply(command, window, cx))
    }
}

/// Popup for changing visible columns and their order.
#[derive(IntoElement)]
pub struct TableColumnSetup {
    id: SharedString,
    items: Vec<TableColumnSetupItem>,
    default_items: Option<Vec<TableColumnSetupItem>>,
    disabled: bool,
    immediate: bool,
    sortable: bool,
    show_status: bool,
    show_reset_button: ResetVisibility,
    width: TableColumnSetupWidth,
    placement: PopupPlacement,
    filterable: bool,
    filter_placeholder: SharedString,
    filter_empty_message: SharedString,
    filter_settings: Option<Filter>,
    switcher: Option<Button>,
    on_update: Option<Update>,
    render_controls: Option<ControlsRenderer>,
}

impl TableColumnSetup {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            default_items: None,
            disabled: false,
            immediate: false,
            sortable: true,
            show_status: false,
            show_reset_button: Box::new(|_| false),
            width: TableColumnSetupWidth::Default,
            placement: PopupPlacement::BottomStart,
            filterable: false,
            filter_placeholder: "".into(),
            filter_empty_message: "".into(),
            filter_settings: None,
            switcher: None,
            on_update: None,
            render_controls: None,
        }
    }

    /// The ordered settings currently applied to the table.
    pub fn items(mut self, items: impl IntoIterator<Item = TableColumnSetupItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// The items restored by Reset. Defaults to the supplied items.
    pub fn default_items(mut self, items: impl IntoIterator<Item = TableColumnSetupItem>) -> Self {
        self.default_items = Some(items.into_iter().collect());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn hide_apply_button(mut self, immediate: bool) -> Self {
        self.immediate = immediate;
        self
    }

    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    pub fn show_status(mut self, show: bool) -> Self {
        self.show_status = show;
        self
    }

    pub fn show_reset_button(self, show: bool) -> Self {
        self.show_reset_button_when(move |_| show)
    }

    pub fn show_reset_button_when(
        mut self,
        show: impl Fn(&[TableColumnSetupItem]) -> bool + 'static,
    ) -> Self {
        self.show_reset_button = Box::new(show);
        self
    }

    pub fn width(mut self, width: TableColumnSetupWidth) -> Self {
        self.width = width;
        self
    }

    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn filterable(mut self, enabled: bool) -> Self {
        self.filterable = enabled;
        self
    }

    pub fn filter_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.filter_placeholder = placeholder.into();
        self
    }

    pub fn filter_empty_message(mut self, message: impl Into<SharedString>) -> Self {
        self.filter_empty_message = message.into();
        self
    }

    pub fn filter_settings(
        mut self,
        filter: impl Fn(&str, &TableColumnSetupItem) -> bool + 'static,
    ) -> Self {
        self.filter_settings = Some(Rc::new(filter));
        self
    }

    /// Replaces the normal Columns control. Its click handler is owned by the popup.
    pub fn switcher(mut self, trigger: Button) -> Self {
        self.switcher = Some(trigger);
        self
    }

    pub fn on_update(
        mut self,
        handler: impl Fn(Vec<TableColumnSetupItem>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_update = Some(Rc::new(handler));
        self
    }

    pub fn render_controls(
        mut self,
        render: impl Fn(TableColumnSetupControls, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.render_controls = Some(Rc::new(render));
        self
    }
}

fn sticky_bounds(items: &[TableColumnSetupItem]) -> (usize, usize) {
    let start = items
        .iter()
        .take_while(|item| item.sticky == Some(TableColumnSticky::Start))
        .count();
    let end = items
        .iter()
        .rev()
        .take_while(|item| item.sticky == Some(TableColumnSticky::End))
        .count();
    (start, items.len() - end)
}

fn reorder_items(items: &mut [TableColumnSetupItem], event: &ListReorderEvent) -> bool {
    let (start, end) = sticky_bounds(items);
    event.apply(&mut items[start..end], |item| item.id.as_ref())
}

fn matches_column_filter(query: &str, item: &TableColumnSetupItem) -> bool {
    item.render_title.is_some()
        || item
            .title
            .to_lowercase()
            .contains(&query.trim().to_lowercase())
}

fn settings_row(
    item: TableColumnSetupItem,
    drag_disabled: bool,
    rtl: bool,
    cx: &App,
) -> ListItemView {
    let title = item.render_title.as_ref().map_or_else(
        || Text::new(item.title.clone()).ellipsis().into_any_element(),
        |render| render(cx),
    );
    ListItemView::new(item.id)
        .title(item.title)
        .slot_metrics(px(16.0), spacing::X2)
        .drag_disabled(drag_disabled)
        .hide_disabled_grip(true)
        .render_row(move |row, state, theme| {
            let indicator = h_flex()
                .w(if item.required { px(13.0) } else { px(16.0) })
                .flex_shrink_0()
                .justify_center()
                .items_center()
                .when(item.required, |slot| {
                    slot.child(Icon::new(IconName::Lock).size(px(13.0)))
                })
                .when(!item.required && item.selected, |slot| {
                    slot.child(
                        Icon::new(IconName::Check)
                            .size_16()
                            .color(theme.color.text_info),
                    )
                });
            row.when_else(rtl, |row| row.flex_row(), |row| row.flex_row_reverse())
                .h(px(34.0))
                .px(spacing::X2)
                .gap(spacing::X2)
                .rounded(theme.radius.m)
                .when(state.active && !state.disabled, |row| {
                    row.bg(theme.color.base_simple_hover)
                })
                .when(!state.disabled, |row| {
                    row.hover(|style| style.bg(theme.color.base_simple_hover))
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .when(rtl, |title| title.text_right())
                        .child(title),
                )
                .child(indicator)
        })
}

fn text_width(text: &str, window: &Window, theme: &Theme) -> Pixels {
    let metrics = theme.typography.body_1;
    let mut font = font(theme.font_family(metrics.font_family));
    font.weight = metrics.font_weight;
    window
        .text_system()
        .shape_line(
            text.to_owned().into(),
            metrics.font_size,
            &[TextRun {
                len: text.len(),
                font,
                color: theme.color.text_primary.into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            }],
            None,
        )
        .width
}

impl RenderOnce for TableColumnSetup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let mobile = is_mobile(cx);
        let state =
            window.use_keyed_state(ElementId::Name(format!("{id}-state").into()), cx, |_, _| {
                ColumnState::new(self.items.clone())
            });
        let (open, sheet_visible) = state.update(cx, |state, _| {
            if state.source_changed(&self.items) {
                state.source.clone_from(&self.items);
                state.draft.clone_from(&self.items);
            }
            let open = state.open && !self.disabled;
            state.sheet_visible = mobile && (open || state.sheet_visible);
            (open, state.sheet_visible)
        });
        let filter = window.use_keyed_state(
            ElementId::Name(format!("{id}-filter").into()),
            cx,
            |_, cx| TextInputState::new(cx, ""),
        );
        let actions = SetupActions {
            state,
            filter,
            default_items: self.default_items.unwrap_or_else(|| self.items.clone()),
            on_update: self.on_update,
            immediate: self.immediate,
        };
        let focus = keyed_focus_handle(
            ElementId::Name(format!("{id}-trigger-focus").into()),
            window,
            cx,
        )
        .0;
        let trigger = self.switcher.unwrap_or_else(|| {
            Button::new(format!("{id}-trigger"))
                .start_icon(IconName::Gear)
                .label("Columns")
                .when(self.show_status, |button| {
                    let selected = self.items.iter().filter(|item| item.selected).count();
                    button.end_icon(crate::components::button::ButtonIcon::Element(
                        Text::new(format!("{selected}/{}", self.items.len()))
                            .color(TextColor::Secondary)
                            .nowrap()
                            .into_any_element(),
                    ))
                })
        });
        let toggle = actions.clone();
        let trigger = trigger
            .with_focus_handle(focus.clone())
            .disabled(self.disabled)
            .on_click(move |_, _, cx| {
                if toggle.state.read(cx).open {
                    toggle.dismiss(cx);
                } else {
                    toggle.state.update(cx, |state, cx| {
                        state.open = true;
                        cx.notify();
                    });
                }
            });
        let list_focus = (open || sheet_visible).then(|| {
            keyed_focus_handle(
                ElementId::Name(format!("{id}-list-focus").into()),
                window,
                cx,
            )
            .0
        });
        let body = if let Some(list_focus) = &list_focus {
            let query = if self.filterable {
                actions.filter.read(cx).value().to_owned()
            } else {
                String::new()
            };
            let can_sort = self.sortable && query.is_empty();
            let filter = self
                .filter_settings
                .as_deref()
                .unwrap_or(&matches_column_filter);
            let items = &actions.state.read(cx).draft;
            let show_reset = (self.show_reset_button)(items);
            let (start, end) = sticky_bounds(items);
            let rtl = direction(cx).is_rtl();
            let visible = items
                .iter()
                .enumerate()
                .filter(|(_, item)| query.is_empty() || filter(&query, item))
                .map(|(index, _)| index)
                .collect::<Vec<_>>();
            let empty = visible.is_empty() && !query.is_empty();
            let toggler = actions.clone();
            let sorter = actions.clone();
            let list = List::new(format!("{id}-columns"))
                .selection_mode(ListSelectionMode::Multiple)
                .selected_ids(visible.iter().filter_map(|&index| {
                    let item = &items[index];
                    item.selected.then(|| item.id.clone())
                }))
                .keyboard_navigation(true)
                .container_focus(list_focus.clone())
                .items(visible.iter().map(|&index| {
                    settings_row(items[index].clone(), index < start || index >= end, rtl, cx)
                }))
                .on_selected_update(move |selected, window, cx| {
                    let selected = selected
                        .into_iter()
                        .collect::<std::collections::HashSet<_>>();
                    toggler.update_items(
                        |items| {
                            let mut changed = false;
                            for &index in &visible {
                                let item = &mut items[index];
                                let checked = item.required || selected.contains(&item.id);
                                changed |= item.selected != checked;
                                item.selected = checked;
                            }
                            changed
                        },
                        window,
                        cx,
                    )
                })
                .when(can_sort, |list| {
                    list.on_reorder(move |event, window, cx| {
                        sorter.update_items(|items| reorder_items(items, &event), window, cx);
                    })
                });
            let controls = TableColumnSetupControls {
                id: id.clone(),
                apply: actions.deferred_action(None),
                select_all: actions.deferred_action(Some(ColumnEdit::SelectAll)),
                reset: actions.deferred_action(Some(ColumnEdit::Reset)),
            };
            let reset_focus = keyed_focus_handle(
                ElementId::Name(format!("{id}-reset-focus").into()),
                window,
                cx,
            )
            .0;
            let apply_focus = keyed_focus_handle(
                ElementId::Name(format!("{id}-apply-focus").into()),
                window,
                cx,
            )
            .0;
            if !show_reset && reset_focus.is_focused(window) {
                window.focus(
                    if self.immediate || empty {
                        list_focus
                    } else {
                        &apply_focus
                    },
                    cx,
                );
            }
            let footer = if empty {
                None
            } else if let Some(render) = self.render_controls {
                Some(render(controls, cx))
            } else if !self.immediate || show_reset {
                let reset = actions.clone();
                Some(
                    v_flex()
                        .gap(spacing::X1)
                        .when(show_reset, |footer| {
                            footer.child(
                                Button::new(format!("{id}-reset"))
                                    .with_focus_handle(reset_focus)
                                    .label("Reset")
                                    .width(ButtonWidth::Max)
                                    .on_click(move |_, window, cx| {
                                        reset.update_items(
                                            |items| {
                                                items.clone_from(&reset.default_items);
                                                true
                                            },
                                            window,
                                            cx,
                                        );
                                    }),
                            )
                        })
                        .when(!self.immediate, |footer| {
                            footer.child(controls.apply_button().with_focus_handle(apply_focus))
                        })
                        .into_any_element(),
                )
            } else {
                None
            };
            let max_height = (window.viewport_size().height * 0.9
                - px(if self.filterable { 40.0 } else { 0.0 })
                - px(if footer.is_some() { 68.0 } else { 0.0 })
                - spacing::X2)
                .max(px(34.0));
            let list = list.max_height(max_height);
            let mut body = v_flex().w_full().py(spacing::X1);
            if self.filterable {
                let border = cx.theme().color.line_generic;
                body = body.child(
                    div()
                        .w_full()
                        .px(spacing::X2)
                        .pb(spacing::X1)
                        .debug_selector(|| format!("{id}-filter-field"))
                        .border_b_1()
                        .border_color(border)
                        .child(
                            TextInput::new(format!("{id}-search"), actions.filter.clone())
                                .placeholder(self.filter_placeholder)
                                .view(TextInputView::Clear)
                                .clearable(true),
                        ),
                );
            }
            if empty {
                body = body.child(
                    div()
                        .track_focus(list_focus)
                        .p(spacing::X2)
                        .child(Text::new(self.filter_empty_message)),
                );
            } else {
                body = body.child(div().px(spacing::X1).child(list));
            }
            Some(body.when_some(footer, |body, footer| {
                body.child(div().px(spacing::X2).mt(spacing::X1).child(footer))
            }))
        } else {
            None
        };

        if mobile {
            let state = actions.state.clone();
            return div()
                .relative()
                .child(trigger)
                .child(
                    Sheet::new(format!("{id}-sheet"))
                        .open(open)
                        .when_some(list_focus, Sheet::initial_focus)
                        .return_focus(focus)
                        .on_close(move |_, cx| actions.dismiss(cx))
                        .on_transition(move |transition, _, cx| {
                            if transition == OverlayTransition::Closed {
                                state.update(cx, |state, cx| {
                                    state.sheet_visible = false;
                                    cx.notify();
                                });
                            }
                        })
                        .children(body),
                )
                .into_any_element();
        }

        let anchor_width = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-anchor-width").into()),
                cx,
                |_, _| Rc::new(Cell::new(px(101.0))),
            )
            .read(cx)
            .clone();
        let width = open.then(|| {
            match self.width {
                TableColumnSetupWidth::Default => {
                    self.items
                        .iter()
                        .map(|item| text_width(&item.title, window, cx.theme()))
                        .fold(px(0.0), Pixels::max)
                        + px(if self.sortable { 80.0 } else { 48.0 })
                }
                TableColumnSetupWidth::Fixed(width) => width,
                TableColumnSetupWidth::Fit => anchor_width.get(),
            }
            .max(px(64.0))
            .min((window.viewport_size().width - POPUP_OVERFLOW_PADDING * 2.).max(Pixels::ZERO))
        });
        let trigger = div().relative().child(trigger).when(
            self.width == TableColumnSetupWidth::Fit,
            |trigger| {
                trigger.child(
                    canvas(
                        move |bounds, window, cx| {
                            if anchor_width.replace(bounds.size.width) != bounds.size.width {
                                window.defer(cx, |window, _| window.refresh());
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
            },
        );
        Popup::new(format!("{id}-popup"))
            .open(open)
            .when_some(list_focus, Popup::initial_focus)
            .placement(self.placement)
            .when_some(width, Popup::width)
            .trigger(trigger)
            .return_focus(focus)
            .dismiss_on_focus_out(true)
            .on_dismiss(move |_, cx| actions.dismiss(cx))
            .children(body)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::list::ListDropPosition;

    #[cfg(debug_assertions)]
    fn key(cx: &mut gpui::VisualTestContext, key: &'static str) {
        cx.simulate_keystrokes(key);
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse(key).unwrap(),
        });
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn column_popup_resizes_without_losing_the_requested_width(cx: &mut gpui::TestAppContext) {
        struct Page;
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    TableColumnSetup::new("settings")
                        .width(TableColumnSetupWidth::Fixed(px(300.)))
                        .filterable(true)
                        .items([TableColumnSetupItem::new("name", "Name")]),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (_, cx) = cx.add_window_view(|_, _| Page);
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        key(cx, "enter");
        for (width, expected) in [(480., 300.), (240., 232.), (400., 300.)] {
            cx.simulate_resize(gpui::size(px(width), px(400.)));
            cx.run_until_parked();
            let field = cx.debug_bounds("settings-filter-field").unwrap();
            assert_eq!(field.size.width, px(expected));
            assert!(field.left() >= POPUP_OVERFLOW_PADDING);
            assert!(field.right() <= px(width) - POPUP_OVERFLOW_PADDING);
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn column_popup_reset_obeys_update_mode(cx: &mut gpui::TestAppContext) {
        struct Page {
            immediate: bool,
            items: Vec<TableColumnSetupItem>,
            updates: Vec<Vec<SharedString>>,
        }
        fn defaults() -> Vec<TableColumnSetupItem> {
            vec![
                TableColumnSetupItem::new("name", "Name").selected(true),
                TableColumnSetupItem::new("city", "City"),
            ]
        }
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let view = cx.entity();
                div().size_full().child(
                    TableColumnSetup::new("columns")
                        .items(self.items.clone())
                        .default_items(defaults())
                        .sortable(false)
                        .hide_apply_button(self.immediate)
                        .show_reset_button_when(|draft| draft[1].selected)
                        .on_update(move |items, _, cx| {
                            view.update(cx, |page, cx| {
                                page.updates.push(
                                    items
                                        .iter()
                                        .filter(|item| item.selected)
                                        .map(|item| item.id.clone())
                                        .collect(),
                                );
                                page.items = items;
                                cx.notify();
                            });
                        }),
                )
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        for immediate in [false, true] {
            let (page, cx) = cx.add_window_view(|_, _| Page {
                immediate,
                items: defaults(),
                updates: vec![],
            });
            cx.simulate_accessibility_activation();
            let tab = |cx: &mut gpui::VisualTestContext| {
                cx.update(|window, cx| window.focus_next(cx));
                cx.run_until_parked();
            };
            let has_reset = |cx: &mut gpui::VisualTestContext| {
                cx.update(|window, _| window.debug_a11y_tree_json())
                    .unwrap()
                    .contains(r#""label": "Reset""#)
            };
            tab(cx);
            key(cx, "enter");
            assert!(!has_reset(cx));
            key(cx, "end");
            key(cx, "space");
            assert!(has_reset(cx));
            tab(cx);
            key(cx, "enter");
            assert!(!has_reset(cx));
            if immediate {
                key(cx, "end");
                key(cx, "space");
                assert!(has_reset(cx));
                cx.update(|_, cx| {
                    assert_eq!(
                        page.read(cx).updates,
                        vec![vec!["name", "city"], vec!["name"], vec!["name", "city"]]
                    )
                });
            } else {
                cx.update(|_, cx| assert!(page.read(cx).updates.is_empty()));
                key(cx, "enter");
                cx.update(|_, cx| assert_eq!(page.read(cx).updates, vec![vec!["name"]]));
            }
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn column_popup_tracks_draft_and_discards_on_escape(cx: &mut gpui::TestAppContext) {
        struct Page(Vec<Vec<SharedString>>);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let view = cx.entity();
                div().size_full().child(
                    TableColumnSetup::new("columns")
                        .filterable(true)
                        .sortable(false)
                        .items(vec![
                            TableColumnSetupItem::new("name", "Name")
                                .required(true)
                                .selected(true),
                            TableColumnSetupItem::new("email", "Email").selected(true),
                            TableColumnSetupItem::new("city", "City"),
                        ])
                        .on_update(move |items, _, cx| {
                            view.update(cx, |page, _| {
                                page.0.push(
                                    items
                                        .into_iter()
                                        .filter(|item| item.selected)
                                        .map(|item| item.id)
                                        .collect(),
                                );
                            })
                        }),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (page, cx) = cx.add_window_view(|_, _| Page(Vec::new()));
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        let selected = |cx: &mut gpui::VisualTestContext| {
            let tree = cx
                .update(|window, _| window.debug_a11y_tree_json())
                .unwrap();
            tree.matches(r#""selected": true"#).count()
        };
        key(cx, "enter");
        assert_eq!(selected(cx), 2);
        key(cx, "home");
        key(cx, "space");
        assert_eq!(selected(cx), 2);
        key(cx, "end");
        key(cx, "space");
        assert_eq!(selected(cx), 3);
        key(cx, "escape");
        assert!(cx.update(|_, cx| page.read(cx).0.is_empty()));
        key(cx, "enter");
        assert_eq!(selected(cx), 2);
        let field = cx.debug_bounds("columns-filter-field").unwrap();
        cx.simulate_click(field.center(), Default::default());
        cx.simulate_keystrokes("c i");
        cx.run_until_parked();
        assert_eq!(selected(cx), 0);
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        key(cx, "space");
        assert_eq!(selected(cx), 1);
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        key(cx, "enter");
        cx.update(|_, cx| assert_eq!(page.read(cx).0, vec![vec!["name", "email", "city"]]));
    }

    #[test]
    fn default_filter_retains_custom_titles() {
        let plain = TableColumnSetupItem::new("name", "Name");
        let custom = TableColumnSetupItem::new("date", "Date")
            .render_title(|_| Text::new("Published").into_any_element());

        assert!(matches_column_filter(" nAM ", &plain));
        assert!(!matches_column_filter("missing", &plain));
        assert!(matches_column_filter("missing", &custom));
    }

    #[test]
    fn reorder_stays_between_sticky_edges() {
        let mut rows = [
            TableColumnSetupItem::new("start", "Start").sticky(TableColumnSticky::Start),
            TableColumnSetupItem::new("a", "A"),
            TableColumnSetupItem::new("b", "B"),
            TableColumnSetupItem::new("end", "End").sticky(TableColumnSticky::End),
        ];
        let event = ListReorderEvent {
            source: "b".into(),
            target: "start".into(),
            position: ListDropPosition::Before,
        };
        assert!(!reorder_items(&mut rows, &event));
        let event = ListReorderEvent {
            target: "a".into(),
            ..event
        };
        assert!(reorder_items(&mut rows, &event));
        assert_eq!(
            rows.map(|row| row.id),
            ["start", "b", "a", "end"].map(SharedString::from)
        );
    }
}
