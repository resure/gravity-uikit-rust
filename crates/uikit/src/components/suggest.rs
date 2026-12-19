//! Gravity's experimental autocomplete control from `src/components/lab/Suggest`.

use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, Entity, FocusHandle, Focusable as _, IntoElement,
    ParentElement, Pixels, RenderOnce, SharedString, Styled, Subscription, Window, canvas, div,
    prelude::*, px,
};

use super::{
    list::{List, ListItemView, ListSize, ListVirtualization},
    list_virtualizer::capture_virtualization_scope,
    loader::Loader,
    popup::{PlacementStrategy, Popup, PopupAutoAlignment, PopupDismissReason, PopupPlacement},
    text_input::{Down, PageDown, PageUp, Submit, TextInput, TextInputSize, TextInputState, Up},
};
use crate::{
    styling::{h_flex, v_flex},
    typography::collapse_html_whitespace,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SuggestWidth {
    Natural,
    Fit,
    Fixed(Pixels),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuggestOpenReason {
    InputChange,
    Click,
    ListNavigation,
    OptionAction,
    Escape,
    OutsidePress,
    FocusOut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuggestAction {
    Keyboard,
    Pointer,
}

pub struct SuggestOption {
    value: SharedString,
    label: SharedString,
    content: Option<AnyElement>,
    disabled: bool,
    height: Option<Pixels>,
}

impl SuggestOption {
    pub fn new(value: impl Into<SharedString>) -> Self {
        let value = value.into();
        Self {
            label: value.clone(),
            value,
            content: None,
            disabled: false,
            height: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = (height > Pixels::ZERO && f32::from(height).is_finite()).then_some(height);
        self
    }
}

type UpdateHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type OpenHandler = Rc<dyn Fn(bool, SuggestOpenReason, &mut Window, &mut App)>;
type ActiveHandler = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App)>;
type OptionHandler = Rc<dyn Fn(SharedString, SuggestAction, &mut Window, &mut App)>;
type LoadHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type ConfigureInput = Box<dyn FnOnce(TextInput) -> TextInput>;
type RenderControl = Box<dyn FnOnce(SuggestControl) -> AnyElement>;
type RenderEmpty = Box<dyn FnOnce(&str) -> Option<AnyElement>>;
type RenderPopup = Box<dyn FnOnce(Option<AnyElement>) -> Option<AnyElement>>;

pub struct SuggestControl {
    pub input: Entity<TextInputState>,
    pub disabled: bool,
    pub open: bool,
    update: UpdateHandler,
}

impl SuggestControl {
    /// Attach to the custom input's change handler to update the suggestion popup.
    pub fn update(&self, value: &str, window: &mut Window, cx: &mut App) {
        (self.update)(value, window, cx);
    }
}

#[derive(IntoElement)]
pub struct Suggest {
    id: SharedString,
    input: Entity<TextInputState>,
    options: Vec<SuggestOption>,
    size: TextInputSize,
    disabled: bool,
    open: Option<bool>,
    default_open: bool,
    active: Option<Option<SharedString>>,
    default_active: Option<SharedString>,
    width: SuggestWidth,
    placement: PlacementStrategy,
    inline: bool,
    alt_navigation: bool,
    loading: bool,
    virtualization: Option<ListVirtualization>,
    configure_input: Option<ConfigureInput>,
    render_control: Option<RenderControl>,
    render_empty: Option<RenderEmpty>,
    render_popup: Option<RenderPopup>,
    on_update: Option<UpdateHandler>,
    on_open_change: Option<OpenHandler>,
    on_active_change: Option<ActiveHandler>,
    on_option_action: Option<OptionHandler>,
    on_load_more: Option<LoadHandler>,
}

impl Suggest {
    /// The input entity owns the text. An option action can update it with
    /// `TextInputState::set_value` without reopening the suggestions.
    pub fn new(id: impl Into<SharedString>, input: Entity<TextInputState>) -> Self {
        Self {
            id: id.into(),
            input,
            options: Vec::new(),
            size: TextInputSize::M,
            disabled: false,
            open: None,
            default_open: false,
            active: None,
            default_active: None,
            width: SuggestWidth::Natural,
            placement: PlacementStrategy::Preferred(PopupPlacement::BottomStart),
            inline: false,
            alt_navigation: false,
            loading: false,
            virtualization: None,
            configure_input: None,
            render_control: None,
            render_empty: None,
            render_popup: None,
            on_update: None,
            on_open_change: None,
            on_active_change: None,
            on_option_action: None,
            on_load_more: None,
        }
    }

    pub fn options(mut self, options: impl IntoIterator<Item = SuggestOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    pub fn size(mut self, size: TextInputSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_active(mut self, active: impl Into<SharedString>) -> Self {
        self.default_active = Some(active.into());
        self
    }

    pub fn active(mut self, active: Option<SharedString>) -> Self {
        self.active = Some(active);
        self
    }

    pub fn popup_width(mut self, width: SuggestWidth) -> Self {
        self.width = width;
        self
    }

    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = PlacementStrategy::Preferred(placement);
        self
    }

    pub fn placements(mut self, placements: impl IntoIterator<Item = PopupPlacement>) -> Self {
        self.placement = PlacementStrategy::ordered(placements, PopupPlacement::BottomStart);
        self
    }

    pub fn auto_placement(mut self, alignment: PopupAutoAlignment) -> Self {
        self.placement = PlacementStrategy::Automatic(alignment);
        self
    }

    /// Keeps the suggestion popup inside the editor's ancestor clip.
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }

    /// Uses Alt+Up, Alt+Down and Alt+Enter so multiline controls retain their editing keys.
    pub fn alt_navigation(mut self, enabled: bool) -> Self {
        self.alt_navigation = enabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn virtualization(mut self, virtualization: ListVirtualization) -> Self {
        self.virtualization = Some(virtualization);
        self
    }

    /// Configures the standard TextInput with its usual properties and accessories.
    pub fn configure_input(
        mut self,
        configure: impl FnOnce(TextInput) -> TextInput + 'static,
    ) -> Self {
        self.configure_input = Some(Box::new(configure));
        self
    }

    /// Uses a custom control such as TextArea. Bind it to `control.input` and call
    /// `control.update` from its change handler.
    pub fn render_control(
        mut self,
        render: impl FnOnce(SuggestControl) -> AnyElement + 'static,
    ) -> Self {
        self.render_control = Some(Box::new(render));
        self
    }

    pub fn render_empty(
        mut self,
        render: impl FnOnce(&str) -> Option<AnyElement> + 'static,
    ) -> Self {
        self.render_empty = Some(Box::new(render));
        self
    }

    pub fn render_popup(
        mut self,
        render: impl FnOnce(Option<AnyElement>) -> Option<AnyElement> + 'static,
    ) -> Self {
        self.render_popup = Some(Box::new(render));
        self
    }

    pub fn on_update(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_update = Some(Rc::new(handler));
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, SuggestOpenReason, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    pub fn on_active_change(
        mut self,
        handler: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    pub fn on_option_action(
        mut self,
        handler: impl Fn(SharedString, SuggestAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_option_action = Some(Rc::new(handler));
        self
    }

    /// Requests another page when the trailing loading row enters the viewport.
    pub fn on_load_more(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_load_more = Some(Rc::new(handler));
        self
    }
}

struct SuggestState {
    hover_request: Option<SharedString>,
    controlled_active: Option<Option<SharedString>>,
    open: bool,
    active: Option<SharedString>,
    visible: bool,
    disabled: bool,
    anchor_width: Cell<Pixels>,
    frame: u64,
    loader_frame: Cell<Option<u64>>,
    blur: Option<Subscription>,
    blur_focus: Option<FocusHandle>,
    controlled_open: Option<bool>,
    on_open_change: Option<OpenHandler>,
}

struct SuggestEvents {
    state: Entity<SuggestState>,
    input: Entity<TextInputState>,
    disabled: bool,
    open: Option<bool>,
    active: Option<Option<SharedString>>,
    options: Vec<SharedString>,
    on_open_change: Option<OpenHandler>,
    on_active_change: Option<ActiveHandler>,
    on_option_action: Option<OptionHandler>,
}

#[derive(Clone, Copy)]
enum Move {
    Up,
    Down,
    PageUp,
    PageDown,
}

impl Move {
    fn target(self, index: Option<usize>, count: usize) -> Option<usize> {
        if count == 0 {
            return None;
        }
        Some(match (self, index) {
            (Self::Up | Self::PageUp, None) => count - 1,
            (_, None) => 0,
            (Self::Up, Some(index)) => index.checked_sub(1).unwrap_or(count - 1),
            (Self::Down, Some(index)) => (index + 1) % count,
            (Self::PageUp, Some(index)) => index.saturating_sub(10),
            (Self::PageDown, Some(index)) => (index + 10).min(count - 1),
        })
    }
}

impl SuggestEvents {
    fn editor_accepts_navigation(&self, window: &Window, cx: &App) -> bool {
        let input = self.input.read(cx);
        !self.disabled && input.is_focused(window) && !input.is_composing()
    }

    fn open(&self, cx: &App) -> bool {
        self.open.unwrap_or_else(|| self.state.read(cx).open)
    }

    fn active(&self, cx: &App) -> Option<SharedString> {
        self.active
            .clone()
            .unwrap_or_else(|| self.state.read(cx).active.clone())
    }

    fn request_open(
        &self,
        open: bool,
        reason: SuggestOpenReason,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.open(cx) == open || (open && self.disabled) {
            return;
        }
        if self.open.is_none() {
            self.state.update(cx, |state, cx| {
                state.open = open;
                cx.notify();
            });
        }
        if let Some(on_change) = &self.on_open_change {
            on_change(open, reason, window, cx);
        }
    }

    fn request_active(&self, active: Option<SharedString>, window: &mut Window, cx: &mut App) {
        if self.active(cx) == active {
            return;
        }
        if self.active.is_none() {
            self.state.update(cx, |state, cx| {
                state.active = active.clone();
                cx.notify();
            });
        }
        if let Some(on_change) = &self.on_active_change {
            on_change(active, window, cx);
        }
    }

    fn hover(&self, value: &SharedString, window: &mut Window, cx: &mut App) {
        let state = self.state.read(cx);
        if !state.visible
            || self.active(cx).as_ref() == Some(value)
            || state.hover_request.as_ref() == Some(value)
        {
            return;
        }
        if self.active.is_some() {
            self.state
                .update(cx, |state, _| state.hover_request = Some(value.clone()));
        }
        self.request_active(Some(value.clone()), window, cx);
    }

    fn navigate(&self, movement: Move, window: &mut Window, cx: &mut App) {
        if !self.editor_accepts_navigation(window, cx) {
            return;
        }
        if !self.open(cx) {
            if matches!(movement, Move::Up | Move::Down) {
                self.request_open(true, SuggestOpenReason::ListNavigation, window, cx);
                cx.stop_propagation();
                window.prevent_default();
            }
            return;
        }
        if !self.state.read(cx).visible {
            return;
        }
        let current = self.active(cx);
        let from =
            current.and_then(|value| self.options.iter().position(|option| option == &value));
        if let Some(index) = movement.target(from, self.options.len()) {
            self.request_active(Some(self.options[index].clone()), window, cx);
            cx.stop_propagation();
            window.prevent_default();
        }
    }

    fn activate(
        &self,
        value: SharedString,
        action: SuggestAction,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.disabled || !self.state.read(cx).visible || !self.options.contains(&value) {
            return;
        }
        if let Some(handler) = &self.on_option_action {
            handler(value, action, window, cx);
        }
        self.request_open(false, SuggestOpenReason::OptionAction, window, cx);
    }

    fn submit(&self, window: &mut Window, cx: &mut App) {
        if !self.editor_accepts_navigation(window, cx) || !self.state.read(cx).visible {
            return;
        }
        if let Some(value) = self.active(cx).filter(|value| self.options.contains(value)) {
            self.activate(value, SuggestAction::Keyboard, window, cx);
            cx.stop_propagation();
            window.prevent_default();
        }
    }
}

fn loading_row(
    id: SharedString,
    height: Pixels,
    state: &Entity<SuggestState>,
    frame: u64,
    load_more: Option<LoadHandler>,
) -> Div {
    h_flex()
        .relative()
        .h(height)
        .items_center()
        .justify_center()
        .child(Loader::new(id))
        .when_some(load_more, |row, handler| {
            let state = state.downgrade();
            row.child(
                canvas(
                    move |bounds, window, cx| {
                        let Some(state) = state.upgrade() else {
                            return;
                        };
                        let suggest = state.read(cx);
                        if !suggest.visible || !bounds.intersects(&window.content_mask().bounds) {
                            suggest.loader_frame.set(None);
                            return;
                        }
                        let previous = suggest.loader_frame.replace(Some(frame));
                        if !previous
                            .is_some_and(|previous| previous == frame || previous + 1 == frame)
                        {
                            let weak = state.downgrade();
                            let handler = handler.clone();
                            window.defer(cx, move |window, cx| {
                                if weak.upgrade().is_some_and(|state| state.read(cx).visible) {
                                    handler(window, cx);
                                }
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
        })
}

#[derive(IntoElement)]
struct SuggestList {
    list: List,
    options: Vec<SuggestOption>,
    events: Rc<SuggestEvents>,
    loader: Option<ListItemView>,
}

impl RenderOnce for SuggestList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let events = self.events;
        let rows = self.options.into_iter().map(|option| {
            let SuggestOption {
                value,
                label,
                content,
                disabled,
                height,
            } = option;
            let row = ListItemView::new(format!("option-{value}"))
                .title(collapse_html_whitespace(label))
                .wrap_title(true)
                .focusable(false)
                .disabled(disabled);
            let row = match content {
                Some(content) => row.content(content),
                None => row,
            };
            let row = match height {
                Some(height) => row.fixed_height(height),
                None => row,
            };
            if disabled {
                return row;
            }
            let move_events = events.clone();
            let move_value = value.clone();
            let action_events = events.clone();
            row.on_pointer_move(move |window, cx| {
                move_events.hover(&move_value, window, cx);
            })
            .on_click(move |event, window, cx| {
                if matches!(event, ClickEvent::Mouse(_)) {
                    action_events.activate(value.clone(), SuggestAction::Pointer, window, cx);
                }
            })
        });
        self.list.items(rows.chain(self.loader))
    }
}

impl RenderOnce for Suggest {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(
            ElementId::Name(format!("{}-suggest", self.id).into()),
            cx,
            |_, _| SuggestState {
                hover_request: None,
                controlled_active: None,
                open: self.default_open,
                active: self.default_active,
                visible: false,
                disabled: self.disabled,
                anchor_width: Cell::new(Pixels::ZERO),
                frame: 0,
                loader_frame: Cell::new(None),
                blur: None,
                blur_focus: None,
                controlled_open: None,
                on_open_change: None,
            },
        );
        let focus = self.input.read(cx).focus_handle(cx);
        let frame = state.update(cx, |state, cx| {
            if state.controlled_active != self.active {
                state.controlled_active = self.active.clone();
                state.hover_request = None;
            }
            state.frame += 1;
            state.controlled_open = self.open;
            state.disabled = self.disabled;
            state.on_open_change = self.on_open_change.clone();
            if !self.loading {
                state.loader_frame.set(None);
            }
            if state.blur_focus.as_ref() != Some(&focus) {
                state.blur_focus = Some(focus.clone());
                state.blur = Some(cx.on_blur(&focus, window, |state, window, cx| {
                    if state.visible
                        || state.disabled
                        || !state.controlled_open.unwrap_or(state.open)
                    {
                        return;
                    }
                    if state.controlled_open.is_none() {
                        state.open = false;
                        cx.notify();
                    }
                    if let Some(handler) = state.on_open_change.clone() {
                        window.defer(cx, move |window, cx| {
                            handler(false, SuggestOpenReason::FocusOut, window, cx);
                        });
                    }
                }));
            }
            state.frame
        });
        let events = Rc::new(SuggestEvents {
            state: state.clone(),
            input: self.input.clone(),
            disabled: self.disabled,
            open: self.open,
            active: self.active,
            options: self
                .options
                .iter()
                .filter(|option| !option.disabled)
                .map(|option| option.value.clone())
                .collect(),
            on_open_change: self.on_open_change,
            on_active_change: self.on_active_change,
            on_option_action: self.on_option_action,
        });
        let open = events.open(cx);
        let active = events.active(cx);
        let max_height = window.viewport_size().height * 0.4;
        let tabbable_popup = self.render_popup.is_some() || self.render_empty.is_some();
        let list_size = match self.size {
            TextInputSize::Xs | TextInputSize::S => ListSize::S,
            TextInputSize::M => ListSize::M,
            TextInputSize::L => ListSize::L,
            TextInputSize::Xl => ListSize::Xl,
        };
        let virtualized = self
            .virtualization
            .or_else(|| capture_virtualization_scope().map(|scope| scope.list()))
            .is_some_and(|settings| {
                self.options.len() + usize::from(self.loading) >= settings.min_items_count
            });
        let anchor = state.read(cx).anchor_width.get();
        let fitted = (anchor - px(2.0)).max(Pixels::ZERO);
        let maximum = (window.viewport_size().width * 0.9).max(fitted);
        let width = match self.width {
            SuggestWidth::Natural if virtualized => anchor.max(px(100.0)),
            SuggestWidth::Natural | SuggestWidth::Fit => fitted,
            SuggestWidth::Fixed(width) => width.max(Pixels::ZERO),
        }
        .min(maximum);
        let basic = if self.render_control.is_none() {
            let input = TextInput::new(self.id.clone(), self.input.clone());
            Some(match self.configure_input {
                Some(configure) => configure(input),
                None => input,
            })
        } else {
            None
        };
        let active_label = active.as_ref().and_then(|value| {
            self.options
                .iter()
                .find(|option| !option.disabled && &option.value == value)
                .map(|option| collapse_html_whitespace(option.label.clone()))
        });
        let panel = if self.options.is_empty() {
            if self.loading {
                let mut row = loading_row(
                    format!("{}-loader", self.id).into(),
                    list_size.min_height(),
                    &state,
                    frame,
                    None,
                );
                row.style().align_self = Some(gpui::AlignSelf::Stretch);
                Some(row.into_any_element())
            } else {
                self.render_empty
                    .and_then(|render| render(self.input.read(cx).value()))
            }
        } else {
            let display = active
                .filter(|value| events.options.contains(value))
                .map(|value| format!("option-{value}").into());
            let mut list = List::new(format!("{}-options", self.id))
                .accessibility_label(
                    basic
                        .as_ref()
                        .map(TextInput::accessible_name)
                        .filter(|name| !name.is_empty())
                        .unwrap_or_else(|| "Suggestions".into()),
                )
                .size(list_size)
                .max_height(max_height)
                .popup_options(px(4.0), width)
                .active(display);
            if let Some(settings) = self.virtualization {
                list = list.virtualization(settings);
            }
            let loader = self.loading.then(|| {
                ListItemView::new("loading")
                    .focusable(false)
                    .content(
                        loading_row(
                            format!("{}-loader", self.id).into(),
                            list_size.min_height() - list_size.padding_block() * 2.0,
                            &state,
                            frame,
                            self.on_load_more,
                        )
                        .w_full(),
                    )
                    .fixed_height(list_size.min_height())
            });
            Some(
                SuggestList {
                    list,
                    options: self.options,
                    events: events.clone(),
                    loader,
                }
                .into_any_element(),
            )
        };
        let panel = if let Some(render) = self.render_popup {
            render(panel)
        } else {
            panel
        };
        let visible = open && panel.is_some() && !self.disabled;
        let was_visible = state.read(cx).visible;
        if was_visible != visible {
            state.update(cx, |state, _| {
                state.visible = visible;
                if !visible {
                    state.hover_request = None;
                    state.loader_frame.set(None);
                    if self.disabled && events.active.is_none() {
                        state.active = None;
                    }
                }
            });
            if was_visible && !self.disabled {
                let events = events.clone();
                window.defer(cx, move |window, cx| {
                    if !events.state.read(cx).visible {
                        events.request_active(None, window, cx);
                    }
                });
            }
        }

        let on_update = self.on_update;
        let edit_events = events.clone();
        let update: UpdateHandler = Rc::new(move |value, window, cx| {
            edit_events.request_active(None, window, cx);
            if let Some(handler) = &on_update {
                handler(value, window, cx);
            }
            edit_events.request_open(
                !value.is_empty(),
                SuggestOpenReason::InputChange,
                window,
                cx,
            );
        });
        let anchor_bounds = Rc::new(Cell::new(None));
        let measure_anchor = {
            let anchor_bounds = anchor_bounds.clone();
            let measure = state.downgrade();
            move |bounds: gpui::Bounds<Pixels>, window: &mut Window, cx: &mut App| {
                anchor_bounds.set(Some(bounds));
                if let Some(state) = measure.upgrade() {
                    let state = state.read(cx);
                    if state.anchor_width.replace(bounds.size.width) != bounds.size.width
                        && state.visible
                    {
                        window.defer(cx, |window, _| window.refresh());
                    }
                }
            }
        };
        let control = if let Some(render) = self.render_control {
            let control = render(SuggestControl {
                input: self.input.clone(),
                disabled: self.disabled,
                open,
                update,
            });
            div()
                .relative()
                .w_full()
                .child(control)
                .child(canvas(measure_anchor, |_, _, _, _| {}).absolute().inset_0())
                .into_any_element()
        } else {
            basic
                .expect("default control")
                .combo_box(visible, if visible { active_label } else { None })
                .size(self.size)
                .disabled(self.disabled)
                .on_change(move |value, window, cx| update(value, window, cx))
                .on_field_bounds(measure_anchor)
                .into_any_element()
        };
        let click_events = events.clone();
        let up = events.clone();
        let down = events.clone();
        let page_up = events.clone();
        let page_down = events.clone();
        let trigger_keys = events.clone();
        let submit = events.clone();
        let alt_keys = events.clone();
        let alt_navigation = self.alt_navigation;
        let trigger = div()
            .id(ElementId::Name(format!("{}-trigger", self.id).into()))
            .relative()
            .w_full()
            .child(control)
            .on_click(move |event, window, cx| {
                let ClickEvent::Mouse(click) = event else {
                    return;
                };
                let input = click_events.input.read(cx);
                if !click_events.disabled
                    && input.contains_editor_point(click.down.position)
                    && input.contains_editor_point(click.up.position)
                {
                    click_events.request_active(None, window, cx);
                    click_events.request_open(true, SuggestOpenReason::Click, window, cx);
                }
            })
            .when(!alt_navigation, |trigger| {
                trigger
                    .capture_action(move |_: &Up, window, cx| up.navigate(Move::Up, window, cx))
                    .capture_action(move |_: &Down, window, cx| {
                        down.navigate(Move::Down, window, cx)
                    })
                    .capture_action(move |_: &PageUp, window, cx| {
                        page_up.navigate(Move::PageUp, window, cx)
                    })
                    .capture_action(move |_: &PageDown, window, cx| {
                        page_down.navigate(Move::PageDown, window, cx)
                    })
                    .capture_action(move |_: &Submit, window, cx| {
                        if !window.modifiers().modified() {
                            submit.submit(window, cx);
                        }
                    })
            })
            .when(alt_navigation, |trigger| {
                trigger.capture_key_down(move |event, window, cx| {
                    if !alt_keys.editor_accepts_navigation(window, cx) {
                        return;
                    }
                    let key = event.keystroke.key.as_str();
                    let modifiers = event.keystroke.modifiers;
                    if modifiers.alt && alt_keys.open(cx) {
                        match key {
                            "up" => {
                                alt_keys.navigate(Move::Up, window, cx);
                                return;
                            }
                            "down" => {
                                alt_keys.navigate(Move::Down, window, cx);
                                return;
                            }
                            "enter" => {
                                alt_keys.submit(window, cx);
                                window.prevent_default();
                                cx.stop_propagation();
                                return;
                            }
                            _ => {}
                        }
                    }
                    if matches!(
                        key,
                        "up" | "down" | "left" | "right" | "home" | "end" | "enter"
                    ) {
                        alt_keys.request_active(None, window, cx);
                    }
                })
            })
            .on_key_down(move |event, window, cx| {
                let movement = match event.keystroke.key.as_str() {
                    "pageup" => Move::PageUp,
                    "pagedown" => Move::PageDown,
                    "escape"
                        if trigger_keys.state.read(cx).visible
                            && trigger_keys.editor_accepts_navigation(window, cx) =>
                    {
                        trigger_keys.request_open(false, SuggestOpenReason::Escape, window, cx);
                        window.prevent_default();
                        cx.stop_propagation();
                        return;
                    }
                    _ => return,
                };
                if !alt_navigation && !event.keystroke.modifiers.modified() {
                    trigger_keys.navigate(movement, window, cx);
                }
            });

        let popup = Popup::new(format!("{}-panel", self.id))
            .trigger(trigger)
            .stretch_trigger()
            .open(visible)
            .placement_strategy(self.placement)
            .anchor_to_measured(anchor_bounds)
            .inline(self.inline)
            .shift_inside_viewport(px(10.0), px(1.0))
            .focus_on_open(false)
            .tab_after_trigger(tabbable_popup)
            .dismiss_on_focus_out(true)
            .max_width(maximum)
            .max_height(max_height)
            .on_dismiss_reason(move |reason, window, cx| {
                let reason = match reason {
                    PopupDismissReason::Escape => SuggestOpenReason::Escape,
                    PopupDismissReason::OutsidePress => SuggestOpenReason::OutsidePress,
                    PopupDismissReason::FocusOut => SuggestOpenReason::FocusOut,
                };
                events.request_open(false, reason, window, cx);
            })
            .children(panel.map(|content| {
                let focus_on_press = Rc::new(Cell::new(None));
                let captured_focus = focus_on_press.clone();
                v_flex()
                    .min_h(px(0.0))
                    .capture_any_mouse_down(move |_, window, cx| {
                        captured_focus.set(window.focused(cx));
                    })
                    .on_any_mouse_down(move |_, window, cx| {
                        if let Some(focus) = focus_on_press.take() {
                            window.focus(&focus, cx);
                        } else if window.focused(cx).is_some() {
                            window.blur(cx);
                        }
                        window.prevent_default();
                    })
                    .child(content)
            }));
        match self.width {
            SuggestWidth::Fit | SuggestWidth::Fixed(_) => popup.width(width),
            SuggestWidth::Natural => popup.min_width(width),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn suggest_pointer_deduplicates_declined_hover_requests(cx: &mut gpui::TestAppContext) {
        struct Page(Entity<TextInputState>, Vec<SharedString>);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let page = cx.weak_entity();
                div().w(px(280.)).child(
                    Suggest::new("controlled", self.0.clone())
                        .default_open(true)
                        .active(None)
                        .options(["Earth", "Mars"].map(SuggestOption::new))
                        .on_active_change(move |value, _, cx| {
                            if let Some(value) = value {
                                let _ = page.update(cx, |page, cx| {
                                    page.1.push(value);
                                    cx.notify();
                                });
                            }
                        }),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (page, cx) =
            cx.add_window_view(|_, cx| Page(cx.new(TextInputState::empty), Vec::new()));
        cx.run_until_parked();
        for y in [48., 49., 50., 76., 77., 48.] {
            cx.simulate_mouse_move(gpui::point(px(30.), px(y)), None, Default::default());
            cx.run_until_parked();
        }
        cx.update(|_, cx| {
            assert_eq!(
                page.read(cx).1,
                ["Earth", "Mars", "Earth"].map(SharedString::from)
            )
        });
    }

    #[gpui::test]
    fn suggest_pointer_at_rest_preserves_keyboard_paging(cx: &mut gpui::TestAppContext) {
        struct Page(Entity<TextInputState>, Option<SharedString>);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let page = cx.weak_entity();
                div().w(px(280.)).child(
                    Suggest::new("paging", self.0.clone())
                        .virtualization(ListVirtualization::default())
                        .options(
                            (0..100).map(|i| {
                                SuggestOption::new(format!("Option {i}")).disabled(i == 5)
                            }),
                        )
                        .on_option_action(move |value, _, _, cx| {
                            let _ = page.update(cx, |page, _| page.1 = Some(value));
                        }),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (page, cx) = cx.add_window_view(|_, cx| Page(cx.new(TextInputState::empty), None));
        cx.simulate_resize(gpui::size(px(500.), px(400.)));
        cx.simulate_click(gpui::point(px(30.), px(12.)), Default::default());
        cx.run_until_parked();
        cx.simulate_mouse_move(gpui::point(px(30.), px(48.)), None, Default::default());
        cx.run_until_parked();
        cx.simulate_keystrokes("pagedown pagedown pageup enter");
        cx.run_until_parked();
        cx.update(|_, cx| assert_eq!(page.read(cx).1.as_deref(), Some("Option 11")));
    }

    #[gpui::test]
    #[ignore]
    fn closed_suggest_redraw(cx: &mut gpui::TestAppContext) {
        struct Page(Entity<TextInputState>, Vec<SharedString>);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Suggest::new("many", self.0.clone())
                    .virtualization(ListVirtualization::default())
                    .options(self.1.iter().cloned().map(SuggestOption::new))
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        let (page, cx) = cx.add_window_view(|_, cx| {
            Page(
                cx.new(TextInputState::empty),
                (0..10_000).map(|i| format!("Option {i}").into()).collect(),
            )
        });
        let mut samples = Vec::new();
        for _ in 0..40 {
            let start = std::time::Instant::now();
            cx.update(|_, cx| page.update(cx, |_, cx| cx.notify()));
            cx.run_until_parked();
            samples.push(start.elapsed());
        }
        samples.sort();
        eprintln!(
            "closed Suggest median {:?}, p95 {:?}",
            samples[20], samples[37]
        );
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn suggest_announces_the_active_label_and_clears_it_on_escape(cx: &mut gpui::TestAppContext) {
        struct Page(Entity<TextInputState>);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(280.)).child(
                    Suggest::new("planet", self.0.clone())
                        .configure_input(|input| input.placeholder("Choose a planet"))
                        .options([
                            SuggestOption::new("e").label("Earth").disabled(true),
                            SuggestOption::new("m").label("Mars"),
                        ]),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (_, cx) = cx.add_window_view(|_, cx| Page(cx.new(TextInputState::empty)));
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        for (keys, visible) in [("", false), ("down down", true), ("escape", false)] {
            if !keys.is_empty() {
                cx.simulate_keystrokes(keys);
            }
            cx.run_until_parked();
            let tree = cx
                .update(|window, _| window.debug_a11y_tree_json())
                .unwrap();
            assert!(tree.contains(r#""role": "EditableComboBox""#), "{tree}");
            assert!(tree.contains(r#""label": "Choose a planet""#), "{tree}");
            assert_eq!(tree.contains(r#""description": "Mars""#), visible, "{tree}");
            assert_eq!(tree.contains(r#""role": "ListBox""#), visible, "{tree}");
        }
    }

    #[test]
    fn keyboard_cursor_enters_at_an_edge_wraps_and_pages_by_ten() {
        assert_eq!(Move::Down.target(None, 0), None);
        assert_eq!(Move::Down.target(None, 12), Some(0));
        assert_eq!(Move::Up.target(None, 12), Some(11));
        assert_eq!(Move::Down.target(Some(11), 12), Some(0));
        assert_eq!(Move::Up.target(Some(0), 12), Some(11));
        assert_eq!(Move::PageUp.target(Some(11), 12), Some(1));
        assert_eq!(Move::PageDown.target(Some(10), 12), Some(11));
    }
}
