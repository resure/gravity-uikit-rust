//! Gravity [`List`] + [`ListItemView`] — desktop list rows in the Gravity visual language.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/List/` (`List.tsx`, `List.scss`, CSS
//! block `.g-list`) and `src/components/ListItemView/` (`ListItemView.tsx`,
//! `ListItemView.scss` + `constants.ts`, CSS block `.g-list-item-view`). This is a *desktop*
//! list with controlled selection and optional row keyboard navigation:
//!
//! * [`ListItemView`] is one row: `startContent`/icon, title/description or custom content,
//!   `endContent`, `s`/`m`/`l`/`xl` sizes, `selected`/`active`/`hovered`/`disabled` states and
//!   `nestedLevel` indentation, with the exact metrics from `ListItemView.scss`
//!   (`min-height` 24/28/36/44px, inline padding 8/12/16/16px, radius `s`…`xl`, line-height
//!   18px/20px, block padding = (min-height − line-height) / 2, `text-body-1` / `text-body-2`).
//!   A description adds one line-height to the row height, like `&_has-description`.
//! * [`List`] renders rows and [`ListSectionHeader`]s in order with optional 1px separators.
//!   [`List::selection_mode`] enables single or multiple selection with controlled or local state.
//!   [`List::keyboard_navigation`] enables roving focus, pointer activation and title typeahead.
//!   [`ListCell`] registers interactive content that the row's left and right arrows can reach.
//!   [`List::max_height`] keeps overflowing rows in a scrollable viewport.
//!   [`List::virtualization`] renders only the viewport, overscan and rows needed for focus.
//!   [`List::on_reorder`] adds pointer and keyboard drag handles to a flat list.
//!   [`List::transfer_group`] connects flat lists for drag transfers.
//!
//! Deviations from web:
//!
//! * Virtualization, reordering, and transfers use a single native drag adapter. Applications own
//!   cross-list changes, like the external DragDropContext of the HelloPangea integration.
//! * The web `background: base-fill` token does not exist in the ported theme; an unselected row
//!   is transparent (which is what the token falls back to in the web too — see the storybook).
//! * `aria-*`/`role` attributes and the CSS custom-property API (`--g-list-item-view-*`) are not
//!   ported; sizes and content are builder methods instead.

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    fmt,
    rc::Rc,
    time::{Duration, Instant},
};

use super::list_virtualizer::{
    VirtualRow, VirtualRowKind, VirtualizationScope, capture_virtualization_scope,
};

use gpui::{
    AnyElement, App, Axis, ClickEvent, Div, ElementId, FocusHandle, Hsla, IntoElement,
    KeyboardButton, KeyboardClickEvent, Keystroke, Pixels, RenderOnce, ScrollHandle, SharedString,
    Stateful, Styled, Window, canvas, div, point, prelude::*, px,
};

use crate::components::scroll_container::{ScrollAxes, container_scrollbar, track_scroll_input};
use crate::components::scrollbar::ScrollbarState;
use crate::components::virtualizer::{nearest_scroll_offset, reveal_measured_row};
use crate::components::{
    ArrowToggle, ArrowToggleDirection, Button, ButtonIcon, ButtonStyleOverrides,
};
use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyboard_focus_ring, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, direction, spacing};
use crate::typography::Text;

#[path = "list_cells.rs"]
mod list_cells;
#[path = "list_reorder.rs"]
mod list_reorder;
#[path = "list_transfer.rs"]
mod list_transfer;

pub use list_cells::ListCell;
use list_cells::cell_destination;
pub use list_reorder::{ListDropPosition, ListReorderEvent};
use list_reorder::{Reorder, ReorderHandler, ReorderRow, ReorderState};
pub use list_transfer::{ListTransferEvent, ListTransferGroup};

/// The size of a list row (Gravity `size`, `s`/`m`/`l`/`xl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListSize {
    /// 24px row (`s`).
    S,
    /// 28px row (`m`). The default.
    #[default]
    M,
    /// 36px row (`l`).
    L,
    /// 44px row, `body-2` text (`xl`).
    Xl,
}

impl ListSize {
    pub const ALL: [Self; 4] = [Self::S, Self::M, Self::L, Self::Xl];

    /// The Gravity CSS name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// `--g-list-item-view-min-height` / `$height-*` (24/28/36/44px).
    pub const fn min_height(self) -> Pixels {
        match self {
            Self::S => px(24.0),
            Self::M => px(28.0),
            Self::L => px(36.0),
            Self::Xl => px(44.0),
        }
    }

    /// `--g-list-item-view-padding-inline` (8/12/16/16px).
    pub const fn padding_inline(self) -> Pixels {
        match self {
            Self::S => spacing::X2,
            Self::M => spacing::X3,
            Self::L | Self::Xl => spacing::X4,
        }
    }

    /// The row's line height (18px, or 20px for `xl`).
    pub const fn line_height(self) -> Pixels {
        match self {
            Self::Xl => px(20.0),
            _ => px(18.0),
        }
    }

    /// The block padding: `(min-height − line-height) / 2`.
    pub fn padding_block(self) -> Pixels {
        (self.min_height() - self.line_height()) / 2.0
    }

    /// The corner radius (`--g-list-item-view-border-radius` per size).
    pub fn radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
    }

    /// The size of the control slots (`--_--controls-size`: 20/24/24/24px).
    pub const fn controls_size(self) -> Pixels {
        match self {
            Self::S => px(20.0),
            Self::M | Self::L | Self::Xl => px(24.0),
        }
    }

    /// The gap between slots (`--g-list-item-view-controls-gap`, 8px).
    pub const fn controls_gap(self) -> Pixels {
        spacing::X2
    }

    /// The size of the icons inside the slots (`--_--controls-icon-size`: 12px for `s`, 16px
    /// otherwise).
    pub const fn controls_icon_size(self) -> Pixels {
        match self {
            Self::S => px(12.0),
            Self::M | Self::L | Self::Xl => px(16.0),
        }
    }

    /// The typography variant of the row content.
    pub fn text_variant(self) -> crate::typography::TextVariant {
        match self {
            Self::Xl => crate::typography::TextVariant::Body2,
            _ => crate::typography::TextVariant::Body1,
        }
    }
}

/// How a selected row is indicated (Gravity `selectionStyle`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListSelectionStyle {
    /// Selection background (`base-selection`) — the default.
    #[default]
    Highlight,
    /// A brand-coloured check mark in front of the content.
    Check,
    /// No selection indication (the app is expected to draw its own).
    None,
}

impl ListSelectionStyle {
    /// The Gravity CSS/JS name, e.g. `"highlight"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Highlight => "highlight",
            Self::Check => "check",
            Self::None => "none",
        }
    }
}

/// Selection gestures and their default visual treatment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ListSelectionMode {
    /// Activating a row replaces the selection.
    Single,
    /// Activating a row toggles it. Shift extends a range and Ctrl/Cmd+A selects every enabled row.
    Multiple,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type SelectionApplyHandler = Rc<dyn Fn(&ClickEvent, bool, &mut Window, &mut App)>;

struct RowSelectionApply {
    apply: SelectionApplyHandler,
    cursor: Option<Rc<RefCell<ListCursor>>>,
}

/// The resolved visual state for a custom list row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListRowState {
    pub active: bool,
    pub selected: bool,
    pub hovered: bool,
    pub disabled: bool,
}

type RowRenderer = Box<dyn FnOnce(Stateful<Div>, ListRowState, &Theme) -> Stateful<Div>>;
type CollapseHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

struct CollapseControl {
    collapsed: bool,
    on_change: CollapseHandler,
}

/// One row of a [`List`] (Gravity `ListItemView`).
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{ListItemView, ListSize, IconName};
/// # fn build() -> impl gpui::IntoElement {
/// ListItemView::new("inbox")
///     .title("Inbox")
///     .description("Unread first")
///     .icon(IconName::Envelope)
///     .size(ListSize::M)
/// # }
/// ```
#[derive(IntoElement)]
pub struct ListItemView {
    id: SharedString,
    title: Option<SharedString>,
    wrap_title: bool,
    description: Option<SharedString>,
    content: Option<AnyElement>,
    row_renderer: Option<RowRenderer>,
    collapse: Option<CollapseControl>,
    drag_handle: Option<AnyElement>,
    slot_metrics: Option<(Pixels, Pixels)>,
    pointer_hover: Option<bool>,
    start_content: Option<AnyElement>,
    end_content: Option<AnyElement>,
    start_cells: Vec<ListCell>,
    content_cell: Option<ListCell>,
    end_cells: Vec<ListCell>,
    icon: Option<IconName>,
    size: Option<ListSize>,
    estimated_height: Option<Pixels>,
    fixed_height: Option<Pixels>,
    selected: bool,
    active: bool,
    hovered: bool,
    disabled: bool,
    indent: usize,
    selection_style: ListSelectionStyle,
    focusable: bool,
    tab_stop: bool,
    managed_focus: Option<FocusHandle>,
    option_position: Option<(usize, usize)>,
    managed_cells: bool,
    drag_disabled: bool,
    hide_disabled_grip: bool,
    reorder: Option<ReorderRow>,
    selection_apply: Option<RowSelectionApply>,
    on_pointer: Option<RowPointerHandler>,
    on_click: Option<ClickHandler>,
}

impl ListItemView {
    /// A row with `id` (also used as its element/focus id inside a list).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: None,
            wrap_title: false,
            description: None,
            content: None,
            row_renderer: None,
            collapse: None,
            drag_handle: None,
            slot_metrics: None,
            pointer_hover: None,
            start_content: None,
            end_content: None,
            start_cells: Vec::new(),
            content_cell: None,
            end_cells: Vec::new(),
            icon: None,
            size: None,
            estimated_height: None,
            fixed_height: None,
            selected: false,
            active: false,
            hovered: false,
            disabled: false,
            indent: 0,
            selection_style: ListSelectionStyle::Highlight,
            focusable: true,
            tab_stop: false,
            managed_focus: None,
            option_position: None,
            managed_cells: false,
            drag_disabled: false,
            hide_disabled_grip: false,
            reorder: None,
            selection_apply: None,
            on_pointer: None,
            on_click: None,
        }
    }

    /// Replaces the row's visual shell and slots while keeping List navigation and activation.
    pub fn render_row(
        mut self,
        renderer: impl FnOnce(Stateful<Div>, ListRowState, &Theme) -> Stateful<Div> + 'static,
    ) -> Self {
        self.row_renderer = Some(Box::new(renderer));
        self
    }

    /// The title line.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Allows the title to wrap and expand the row when it exceeds the available width.
    pub fn wrap_title(mut self, wrap: bool) -> Self {
        self.wrap_title = wrap;
        self
    }

    /// The secondary description line (adds a line to the row height).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Custom content instead of the title/description pair (`children` in Gravity).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Adds a controlled collapse toggle (`collapsible`, `collapsed`, and `onCollapseChange`).
    pub fn collapsible(
        mut self,
        collapsed: bool,
        on_change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.collapse = Some(CollapseControl {
            collapsed,
            on_change: Rc::new(on_change),
        });
        self
    }

    /// Supplies an outermost drag handle. A List-managed reorder handle takes precedence.
    pub fn drag_handle(mut self, handle: impl IntoElement) -> Self {
        self.drag_handle = Some(handle.into_any_element());
        self
    }

    /// Overrides the built-in control slot size and gap (`--g-list-item-view-controls-*`).
    pub fn slot_metrics(mut self, control_size: Pixels, gap: Pixels) -> Self {
        self.slot_metrics = Some((control_size, gap));
        self
    }

    /// Overrides whether the surface responds visually to pointer hover.
    pub fn pointer_hover(mut self, enabled: bool) -> Self {
        self.pointer_hover = Some(enabled);
        self
    }

    /// The leading content slot (`startContent`); usually an [`Icon`].
    pub fn start_content(mut self, content: impl IntoElement) -> Self {
        self.start_content = Some(content.into_any_element());
        self
    }

    /// A Gravity icon as the leading content.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The trailing content slot (`endContent`).
    pub fn end_content(mut self, content: impl IntoElement) -> Self {
        self.end_content = Some(content.into_any_element());
        self
    }

    /// Appends an interactive cell in the leading slot.
    pub fn start_cell(mut self, cell: ListCell) -> Self {
        self.start_cells.push(cell);
        self
    }

    /// Replaces the row's center content with an interactive cell.
    pub fn content_cell(mut self, cell: ListCell) -> Self {
        self.content_cell = Some(cell);
        self
    }

    /// Appends an interactive cell in the trailing slot.
    pub fn end_cell(mut self, cell: ListCell) -> Self {
        self.end_cells.push(cell);
        self
    }

    fn has_cells(&self) -> bool {
        !self.start_cells.is_empty() || self.content_cell.is_some() || !self.end_cells.is_empty()
    }

    /// The row size (Gravity `size`); defaults to the [`List`] size, then `m`.
    pub fn size(mut self, size: ListSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Initial height estimate for a custom row before a virtualized viewport measures it.
    pub fn estimated_height(mut self, height: Pixels) -> Self {
        self.estimated_height =
            (height > Pixels::ZERO && f32::from(height).is_finite()).then_some(height);
        self
    }

    pub(super) fn fixed_height(mut self, height: Pixels) -> Self {
        self.fixed_height = Some(height);
        self.estimated_height = Some(height);
        self
    }

    /// Selected state (`base-selection` background or check mark, see `selection_style`).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Active state (Gravity's keyboard cursor; `base-generic-medium` background).
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Forces the hover background without an actual pointer hover (Gravity `hovered` prop).
    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    /// Prevents lifting this row with the List's drag adapter.
    pub fn drag_disabled(mut self, disabled: bool) -> Self {
        self.drag_disabled = disabled;
        self
    }

    /// Omits the List-managed grip when this row cannot be reordered.
    pub fn hide_disabled_grip(mut self, hide: bool) -> Self {
        self.hide_disabled_grip = hide;
        self
    }

    /// Disabled state: hint-coloured text, no pointer interaction, no callbacks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Indentation level of nested rows (`nestedLevel`); one level is `controls-size` wide.
    pub fn indent(mut self, indent: usize) -> Self {
        self.indent = indent;
        self
    }

    /// How selection is shown (Gravity `selectionStyle`).
    pub fn selection_style(mut self, style: ListSelectionStyle) -> Self {
        self.selection_style = style;
        self
    }

    /// Whether the row takes keyboard focus (default `true`).
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Includes a standalone clickable row in the keyboard Tab order.
    pub fn tab_stop(mut self, enabled: bool) -> Self {
        self.tab_stop = enabled;
        self
    }

    pub(super) fn on_pointer_move(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pointer = Some(Rc::new(handler));
        self
    }

    /// The row activation handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl fmt::Debug for ListItemView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ListItemView")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("size", &self.size)
            .field("selected", &self.selected)
            .field("active", &self.active)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

/// The resolved colours of a row, following `ListItemView.scss`.
struct RowColors {
    text: Hsla,
    description: Hsla,
    background: Hsla,
    background_hover: Hsla,
}

fn row_colors(theme: &Theme, selected: bool, active: bool, disabled: bool) -> RowColors {
    let c = &theme.color;
    if disabled {
        return RowColors {
            text: c.text_hint.into(),
            description: c.text_hint.into(),
            background: Hsla::transparent_black(),
            background_hover: Hsla::transparent_black(),
        };
    }
    let background = if selected && active {
        c.base_selection_hover.into()
    } else if selected {
        c.base_selection.into()
    } else if active {
        c.base_generic_medium.into()
    } else {
        Hsla::transparent_black()
    };
    let background_hover = if selected {
        c.base_selection_hover.into()
    } else if active {
        c.base_generic_medium.into()
    } else {
        c.base_simple_hover.into()
    };
    RowColors {
        text: c.text_primary.into(),
        description: c.text_secondary.into(),
        background,
        background_hover,
    }
}

/// One Gravity list row. See [`List`] for the container.
impl RenderOnce for ListItemView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            wrap_title,
            description,
            content,
            row_renderer,
            collapse,
            drag_handle,
            slot_metrics,
            pointer_hover,
            start_content,
            end_content,
            start_cells,
            content_cell,
            end_cells,
            icon,
            size,
            estimated_height: _,
            fixed_height,
            selected,
            active,
            hovered,
            disabled,
            indent,
            selection_style,
            focusable: row_focusable,
            tab_stop,
            managed_focus,
            managed_cells,
            option_position,
            drag_disabled: _,
            hide_disabled_grip,
            reorder,
            selection_apply,
            on_pointer,
            on_click,
        } = self;

        let theme = cx.theme().clone();
        let rtl = direction(cx).is_rtl();
        let size = size.unwrap_or_default();
        let (control_size, control_gap) =
            slot_metrics.unwrap_or_else(|| (size.controls_size(), size.controls_gap()));
        let on_click = on_click.or_else(|| {
            collapse.as_ref().map(|control| {
                let on_change = control.on_change.clone();
                let collapsed = control.collapsed;
                Rc::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                    on_change(!collapsed, window, cx);
                }) as ClickHandler
            })
        });
        let highlighted = selected && selection_style == ListSelectionStyle::Highlight;
        let colors = row_colors(&theme, highlighted, active, disabled);
        let line_height = size.line_height();
        let metrics = size.text_variant().metrics(&theme);
        let clickable = !disabled && (on_click.is_some() || selection_apply.is_some());
        let focusable = !disabled && row_focusable && clickable;

        let preview_title = reorder
            .as_ref()
            .map(|_| title.clone().unwrap_or_else(|| id.clone()));
        let collapse = collapse.map(|control| (format!("{id}-collapse"), control));
        let element_id = ElementId::Name(id);
        let managed = managed_focus.is_some();
        let focus_handle = managed_focus.or_else(|| {
            focusable.then(|| {
                keyed_focus_handle(element_id.clone(), window, cx)
                    .0
                    .tab_stop(tab_stop)
            })
        });
        let hover_background = colors.background_hover;
        let mut cell_focuses = Vec::new();
        let mut render_cell = |cell: ListCell| {
            let (element, focus) = cell.render(&element_id, disabled, managed_cells, window, cx);
            cell_focuses.extend(focus);
            element
        };
        let leading_cells = start_cells
            .into_iter()
            .map(&mut render_cell)
            .collect::<Vec<_>>();
        let content = content_cell.map(&mut render_cell).or(content);
        let trailing_cells = end_cells
            .into_iter()
            .map(&mut render_cell)
            .collect::<Vec<_>>();
        let drag_state = reorder.clone();
        if let Some(grip) = reorder.as_ref().and_then(ReorderRow::focus) {
            cell_focuses.insert(0, grip.clone());
        }

        let custom = row_renderer.is_some();
        let mut row = h_flex()
            .when(rtl, Styled::flex_row_reverse)
            .id(element_id)
            .when_some(option_position, |row, (position, count)| {
                row.role(gpui::Role::ListBoxOption)
                    .aria_position_in_set(position)
                    .aria_size_of_set(count)
                    .aria_selected(selected)
                    .when_some(title.clone(), |row, title| row.aria_label(title))
                    .when_some(description.clone(), |row, text| row.aria_description(text))
                    .when(disabled, |row| {
                        row.a11y_synthetic_children(|tree| tree.parent_node().set_disabled())
                    })
            })
            .items_center()
            .w_full()
            .when(!custom, |row| {
                row.min_h(
                    size.min_height()
                        + if description.is_some() {
                            line_height
                        } else {
                            px(0.0)
                        },
                )
                .pl(size.padding_inline())
                .pr(size.padding_inline())
                .gap(control_gap)
                .rounded(size.radius(&theme))
                .bg(colors.background)
            })
            .when_some(fixed_height, |row, height| {
                row.h(height).min_h(height).overflow_hidden()
            })
            .text_color(colors.text)
            .font_family(theme.body_font())
            .text_size(metrics.font_size)
            .line_height(metrics.line_height);

        if let Some(focus_handle) = focus_handle.as_ref() {
            row = row.track_focus(focus_handle);
            if !managed && tab_stop {
                row = keyboard_focus_ring(
                    row,
                    focus_handle,
                    theme.color.line_focus,
                    px(0.0),
                    window,
                    cx,
                );
            } else if !managed {
                let focus_ring = theme.shadows.focus_ring.clone();
                row = row.focus(move |row| row.shadow(focus_ring.clone()));
            }
        }

        if disabled {
            row = row.cursor_default();
        } else if let Some(selection) = selection_apply {
            let apply = selection.apply.clone();
            row = row.cursor_pointer().on_click(move |event, window, cx| {
                if matches!(event, ClickEvent::Mouse(_)) {
                    apply(event, event.modifiers().shift, window, cx);
                }
            });
            if let (Some(cursor), Some(focus)) = (selection.cursor, focus_handle.clone()) {
                let bounds = Rc::new(Cell::new(gpui::Bounds::default()));
                let hitbox = bounds.clone();
                row = row
                    .relative()
                    .child(
                        gpui::canvas(move |bounds, _, _| hitbox.set(bounds), |_, _, _, _| {})
                            .absolute()
                            .size_full(),
                    )
                    .on_key_down(move |event, window, cx| {
                        let mods = event.keystroke.modifiers;
                        if !focus.is_focused(window)
                            || mods.control
                            || mods.platform
                            || mods.alt
                            || mods.function
                        {
                            return;
                        }
                        let (button, range) = match event.keystroke.key.as_str() {
                            "enter" => (KeyboardButton::Enter, false),
                            "space" if !cursor.borrow().typeahead.has_query(Instant::now()) => {
                                (KeyboardButton::Space, mods.shift)
                            }
                            _ => return,
                        };
                        window.prevent_default();
                        cx.stop_propagation();
                        (selection.apply)(
                            &ClickEvent::Keyboard(KeyboardClickEvent {
                                button,
                                bounds: bounds.get(),
                            }),
                            range,
                            window,
                            cx,
                        );
                    });
            }
        } else if let Some(handler) = on_click {
            row = row.cursor_pointer().on_click(move |event, window, cx| {
                handler(event, window, cx);
            });
        } else if hovered && !custom {
            row = row.bg(hover_background);
        }

        if !custom && !disabled && pointer_hover.unwrap_or(clickable || on_pointer.is_some()) {
            row = row.hover(move |row| row.bg(hover_background));
        }
        if let Some(on_pointer) = on_pointer {
            row = row.on_mouse_move(move |event, window, cx| {
                if !event.dragging() {
                    on_pointer(window, cx);
                }
            });
        }

        if let Some(reorder) = reorder {
            let (interactive_row, bounds) = reorder.attach(row, &theme);
            row = interactive_row.when(!hide_disabled_grip || reorder.focus().is_some(), |row| {
                row.child(reorder.grip(
                    size,
                    control_size,
                    preview_title.unwrap(),
                    bounds,
                    window,
                    cx,
                ))
            });
        } else if !custom && let Some(handle) = drag_handle {
            row = row.child(h_flex().flex_shrink_0().child(handle));
        }

        if managed
            && !cell_focuses.is_empty()
            && let Some(row_focus) = focus_handle
        {
            row = row.on_key_down(move |event, window, cx| {
                if event.keystroke.modifiers.modified()
                    || window.default_prevented()
                    || drag_state.as_ref().is_some_and(ReorderRow::keyboard_lifted)
                {
                    return;
                }
                let forward = match event.keystroke.key.as_str() {
                    "right" => !rtl,
                    "left" => rtl,
                    _ => return,
                };
                let current = cell_focuses
                    .iter()
                    .position(|focus| focus.is_focused(window));
                let from_row = row_focus.is_focused(window);
                if let Some(index) =
                    cell_destination(from_row, current, cell_focuses.len(), forward)
                {
                    let target = index.map_or(&row_focus, |index| &cell_focuses[index]);
                    window.focus(target, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                }
            });
        }

        if let Some(renderer) = row_renderer {
            return renderer(
                row,
                ListRowState {
                    active,
                    selected,
                    hovered,
                    disabled,
                },
                &theme,
            );
        }

        // Nested-level spacer (`--_--nested-level`).
        if indent > 0 {
            row = row.child(
                div()
                    .flex_shrink_0()
                    .w(control_size * indent as f32)
                    .h(control_size)
                    .when(slot_metrics.is_some(), |spacer| {
                        if rtl {
                            spacer.ml(-control_gap)
                        } else {
                            spacer.mr(-control_gap)
                        }
                    }),
            );
        }

        if let Some((id, control)) = collapse {
            let arrow = ArrowToggle::new()
                .id(format!("{id}-indicator"))
                .size(size.controls_icon_size())
                .direction(if control.collapsed {
                    ArrowToggleDirection::Bottom
                } else {
                    ArrowToggleDirection::Top
                });
            let toggle = Button::new(id)
                .flat()
                .focusable(false)
                .disabled(disabled)
                .start_icon(ButtonIcon::Element(arrow.into_any_element()))
                .style_overrides(ButtonStyleOverrides {
                    height: Some(control_size),
                    background_hover: Some(Hsla::transparent_black()),
                    ..Default::default()
                })
                .on_click(move |_, window, cx| {
                    (control.on_change)(!control.collapsed, window, cx);
                    cx.stop_propagation();
                });
            row = row.child(toggle);
        }

        // Selection check slot (`selectionStyle="check"`).
        if selection_style == ListSelectionStyle::Check {
            let check_color = theme.color.text_brand;
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .w(control_size)
                    .h(control_size)
                    .text_color(check_color)
                    .child(if selected {
                        Icon::new(IconName::Check)
                            .size(size.controls_icon_size())
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    }),
            );
        }

        // Start content slot: an explicit element wins over the icon shortcut.
        if let Some(start_content) = start_content {
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .child(start_content),
            );
        } else if let Some(icon) = icon {
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .child(Icon::new(icon).size(size.controls_icon_size())),
            );
        }
        row = row.children(leading_cells);

        // Content: custom element or the title + description stack.
        if let Some(content) = content {
            row = row.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.0))
                    .justify_center()
                    .py(size.padding_block())
                    .child(if rtl {
                        div()
                            .flex()
                            .flex_row_reverse()
                            .text_right()
                            .child(div().min_w_0().max_w_full().child(content))
                            .into_any_element()
                    } else {
                        content
                    }),
            );
        } else {
            let mut content_column = v_flex()
                .when(rtl, Styled::text_right)
                .flex_1()
                .min_w(px(0.0))
                .justify_center()
                .py(size.padding_block());
            if let Some(title) = title {
                content_column = content_column.child(
                    div()
                        .min_h(line_height)
                        .when(!wrap_title, |title| title.h(line_height))
                        .child(title),
                );
            }
            if let Some(description) = description {
                content_column = content_column.child(
                    div()
                        .h(line_height)
                        .text_color(colors.description)
                        .child(description),
                );
            }
            row = row.child(content_column);
        }

        // End content slot.
        if let Some(end_content) = end_content {
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .flex_shrink_0()
                    .child(end_content),
            );
        }
        row = row.children(trailing_cells);

        row
    }
}

/// A presentational header matching Gravity's `List.SectionHeader`.
#[derive(IntoElement)]
pub struct ListSectionHeader {
    title: SharedString,
    size: Option<ListSize>,
    first: bool,
}

impl ListSectionHeader {
    /// A header with the label shown above a group of rows.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            size: None,
            first: true,
        }
    }

    /// Overrides the typography and height inherited from the parent list.
    pub fn size(mut self, size: ListSize) -> Self {
        self.size = Some(size);
        self
    }

    fn height(size: ListSize, first: bool) -> Pixels {
        size.min_height() + if first { Pixels::ZERO } else { spacing::X2 }
    }
}

impl RenderOnce for ListSectionHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = self.size.unwrap_or_default();
        let rtl = direction(cx).is_rtl();
        v_flex()
            .when(rtl, Styled::text_right)
            .relative()
            .w_full()
            .h(Self::height(size, self.first))
            .flex_shrink_0()
            .justify_center()
            .px(size.padding_inline())
            .when(!self.first, |header| {
                header.pt(spacing::X2).child(
                    div()
                        .absolute()
                        .top(spacing::HALF)
                        .left_0()
                        .right_0()
                        .h(px(1.0))
                        .bg(cx.theme().color.line_generic),
                )
            })
            .child(
                Text::new(self.title)
                    .variant(size.text_variant())
                    .weight(gpui::FontWeight::SEMIBOLD)
                    .ellipsis(),
            )
    }
}

/// Viewport settings corresponding to Gravity's `ListVirtualizer`.
#[derive(Clone, Copy, Debug)]
pub struct ListVirtualization {
    /// Additional rows rendered at each viewport edge.
    pub overscan: usize,
    /// Minimum visual row count, including section headers.
    pub min_items_count: usize,
}

impl Default for ListVirtualization {
    fn default() -> Self {
        Self {
            overscan: 5,
            min_items_count: 0,
        }
    }
}

enum ListEntry {
    Item { row: ListItemView, index: usize },
    Header(ListSectionHeader),
}

impl ListEntry {
    fn row(&self) -> Option<&ListItemView> {
        match self {
            Self::Item { row, .. } => Some(row),
            Self::Header(_) => None,
        }
    }

    fn has_variable_height(&self) -> bool {
        self.row().is_some_and(|row| {
            row.row_renderer.is_some()
                || row.wrap_title
                || row.estimated_height.is_some()
                || row.content.is_some()
                || row.start_content.is_some()
                || row.end_content.is_some()
                || row.has_cells()
        })
    }

    fn key(&self) -> &SharedString {
        match self {
            Self::Item { row, .. } => &row.id,
            Self::Header(header) => &header.title,
        }
    }

    fn estimated_height(
        &self,
        size: ListSize,
        first: bool,
        scope: Option<&VirtualizationScope>,
    ) -> Pixels {
        let estimate = |row| scope.and_then(|scope| scope.estimate(row));
        match self {
            Self::Header(header) => {
                let height = ListSectionHeader::height(header.size.unwrap_or(size), first);
                estimate(VirtualRow {
                    kind: VirtualRowKind::Section,
                    key: None,
                    title: Some(&header.title),
                    description: None,
                })
                .unwrap_or(height)
            }
            Self::Item { row, .. } => {
                let size = row.size.unwrap_or(size);
                let line = if row.description.is_some() {
                    size.line_height()
                } else {
                    Pixels::ZERO
                };
                row.estimated_height
                    .or_else(|| {
                        estimate(VirtualRow {
                            kind: VirtualRowKind::Item,
                            key: Some(&row.id),
                            title: row.title.as_ref().map(|title| title.as_ref()),
                            description: row
                                .description
                                .as_ref()
                                .map(|description| description.as_ref()),
                        })
                    })
                    .unwrap_or(size.min_height() + line)
            }
        }
    }
}

/// A desktop list of [`ListItemView`] rows with optional selection.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{List, ListItemView, ListSelectionMode};
/// # fn build() -> impl gpui::IntoElement {
/// List::new("languages")
///     .selection_mode(ListSelectionMode::Multiple)
///     .default_selected_ids(["rust".into()])
///     .item(ListItemView::new("rust").title("Rust"))
///     .on_selected_update(|_ids, _window, _cx| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct List {
    id: SharedString,
    entries: Vec<ListEntry>,
    accessibility_label: Option<SharedString>,
    item_count: usize,
    size: Option<ListSize>,
    selectable: bool,
    selection_style: Option<ListSelectionStyle>,
    selected: Option<SharedString>,
    selection_mode: Option<ListSelectionMode>,
    selected_ids: Option<Vec<SharedString>>,
    default_selected_ids: Vec<SharedString>,
    on_selected_update: Option<SelectionChange>,
    active: Option<SharedString>,
    active_controlled: bool,
    keyboard_navigation: Option<bool>,
    container_focus: Option<FocusHandle>,
    max_height: Option<Pixels>,
    legacy_style: bool,
    popup_layout: Option<PopupListLayout>,
    virtualization: Option<ListVirtualization>,
    separators: bool,
    on_select: Option<ListAction>,
    on_active_change: Option<ListAction>,
    on_reorder: Option<ReorderHandler>,
    transfer_group: Option<ListTransferGroup>,
}

#[derive(Clone, Copy)]
struct PopupListLayout {
    padding: Pixels,
    min_width: Pixels,
}

impl List {
    /// An empty list.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            accessibility_label: None,
            item_count: 0,
            size: None,
            selectable: false,
            selection_style: None,
            selected: None,
            selection_mode: None,
            selected_ids: None,
            default_selected_ids: Vec::new(),
            on_selected_update: None,
            active: None,
            active_controlled: false,
            keyboard_navigation: None,
            container_focus: None,
            max_height: None,
            legacy_style: false,
            popup_layout: None,
            virtualization: None,
            separators: false,
            on_select: None,
            on_active_change: None,
            on_reorder: None,
            transfer_group: None,
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// The default size of the rows (`m` when unset).
    pub fn size(mut self, size: ListSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Appends a row.
    pub fn item(mut self, row: ListItemView) -> Self {
        self.entries.push(ListEntry::Item {
            row,
            index: self.item_count,
        });
        self.item_count += 1;
        self
    }

    /// Appends several rows.
    pub fn items(mut self, rows: impl IntoIterator<Item = ListItemView>) -> Self {
        let rows = rows.into_iter();
        self.entries.reserve(rows.size_hint().0);
        rows.fold(self, Self::item)
    }

    /// Appends a labeled section. Its header is skipped by activation and selection.
    pub fn section(
        self,
        title: impl Into<SharedString>,
        rows: impl IntoIterator<Item = ListItemView>,
    ) -> Self {
        self.section_with_header(ListSectionHeader::new(title), rows)
    }

    /// Appends a section with a configured header.
    pub fn section_with_header(
        mut self,
        header: ListSectionHeader,
        rows: impl IntoIterator<Item = ListItemView>,
    ) -> Self {
        self.entries.push(ListEntry::Header(header));
        self.items(rows)
    }

    /// Enables row selection (`selected`/`on_select`/`selection_style`).
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// How selection is shown (highlight by default, check marks in multiple-selection mode).
    pub fn selection_style(mut self, style: ListSelectionStyle) -> Self {
        self.selection_style = Some(style);
        self
    }

    /// The selected row id (Gravity controlled selection).
    pub fn selected(mut self, selected: Option<SharedString>) -> Self {
        self.selected = selected;
        self
    }

    /// Enables the Gravity selection layer and turns on keyboard navigation by default.
    pub fn selection_mode(mut self, mode: ListSelectionMode) -> Self {
        self.selection_mode = Some(mode);
        self
    }

    /// Supplies controlled selection. The selection changes when the parent supplies new ids.
    pub fn selected_ids(mut self, ids: impl IntoIterator<Item = SharedString>) -> Self {
        self.selected_ids = Some(ids.into_iter().collect());
        self
    }

    /// Sets the initial ids when the selection layer owns its state.
    pub fn default_selected_ids(mut self, ids: impl IntoIterator<Item = SharedString>) -> Self {
        self.default_selected_ids = ids.into_iter().collect();
        self
    }

    /// Reports changed selection before the activated row's action runs.
    pub fn on_selected_update(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selected_update = Some(Rc::new(handler));
        self
    }

    /// Sets the controlled active row. Pass `None` to clear the cursor.
    pub fn active(mut self, active: Option<SharedString>) -> Self {
        self.active = active;
        self.active_controlled = true;
        self
    }

    /// Uses Gravity's single Tab stop, roving row focus, and title typeahead.
    pub fn keyboard_navigation(mut self, enabled: bool) -> Self {
        self.keyboard_navigation = Some(enabled);
        self
    }

    pub(super) fn container_focus(mut self, focus: FocusHandle) -> Self {
        self.container_focus = Some(focus);
        self
    }

    /// Scrolls rows within the list when they exceed this height.
    pub fn max_height(mut self, height: Pixels) -> Self {
        self.max_height = Some(height);
        self
    }

    /// Uses the Legacy List's scroll viewport and muted sort grips.
    pub fn legacy_style(mut self) -> Self {
        self.legacy_style = true;
        self
    }

    pub(super) fn popup_options(mut self, padding: Pixels, min_width: Pixels) -> Self {
        self.popup_layout = Some(PopupListLayout { padding, min_width });
        self.keyboard_navigation = Some(false);
        self
    }

    /// Reports active row changes when keyboard navigation is enabled.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    /// Connects this flat List to other Lists for pointer and keyboard transfers. Use
    /// `on_reorder` as well to accept moves inside this List.
    pub fn transfer_group(mut self, group: ListTransferGroup) -> Self {
        self.transfer_group = Some(group);
        self
    }

    /// Enables pointer and keyboard reordering for a flat list. Apply the requested ID and
    /// insertion edge in the caller's data, then render the updated rows. When keyboard navigation
    /// is enabled, the arrow toward inline-end enters the handle and Space lifts or drops the row.
    pub fn on_reorder(
        mut self,
        handler: impl Fn(ListReorderEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_reorder = Some(Rc::new(handler));
        self
    }

    /// Virtualizes rows when the list has a bounded [`Self::max_height`].
    pub fn virtualization(mut self, settings: ListVirtualization) -> Self {
        self.virtualization = Some(settings);
        self
    }

    /// Draws a 1px `line-generic` separator between rows.
    pub fn separators(mut self, separators: bool) -> Self {
        self.separators = separators;
        self
    }

    /// Called with the row id when a row is activated.
    pub fn on_select(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl fmt::Debug for List {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("List")
            .field("id", &self.id)
            .field("rows", &self.item_count)
            .field("size", &self.size)
            .field("selectable", &self.selectable)
            .field("selected", &self.selected)
            .field("selection_mode", &self.selection_mode)
            .finish_non_exhaustive()
    }
}

type ListAction = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type SelectionChange = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App)>;
type RowPointerHandler = Rc<dyn Fn(&mut Window, &mut App)>;

struct ListSelection {
    mode: ListSelectionMode,
    state: Rc<RefCell<ListSelectionState>>,
    controlled: Option<Vec<SharedString>>,
    rows: Vec<SelectionRow>,
    on_change: Option<SelectionChange>,
}

pub(super) struct SelectionRow {
    pub(super) id: SharedString,
    pub(super) disabled: bool,
}

#[derive(Default)]
struct ListSelectionState {
    selected: Vec<SharedString>,
    range: Option<SelectionRange>,
}

pub(super) struct SelectionRange {
    anchor: SharedString,
    end: SharedString,
}

pub(super) enum SelectionGesture {
    Toggle(usize),
    Extend(usize),
    All,
}

impl ListSelection {
    fn selected(&self) -> Vec<SharedString> {
        self.controlled
            .clone()
            .unwrap_or_else(|| self.state.borrow().selected.clone())
    }

    fn apply(&self, gesture: SelectionGesture, window: &mut Window, cx: &mut App) {
        let mut state = self.state.borrow_mut();
        let ListSelectionState { selected, range } = &mut *state;
        let current = self.controlled.as_deref().unwrap_or(selected.as_slice());
        let Some(next) = update_selection(self.mode, &self.rows, range, current, gesture) else {
            return;
        };
        if self.controlled.is_none() {
            *selected = next.clone();
        }
        drop(state);
        window.refresh();
        if let Some(handler) = &self.on_change {
            handler(next, window, cx);
        }
    }
}

pub(super) fn update_selection(
    mode: ListSelectionMode,
    rows: &[SelectionRow],
    range: &mut Option<SelectionRange>,
    current: &[SharedString],
    gesture: SelectionGesture,
) -> Option<Vec<SharedString>> {
    let next = match gesture {
        SelectionGesture::All if mode == ListSelectionMode::Multiple => rows
            .iter()
            .filter(|row| !row.disabled)
            .map(|row| row.id.clone())
            .collect(),
        SelectionGesture::All => return None,
        SelectionGesture::Toggle(index) | SelectionGesture::Extend(index) => {
            let row = &rows[index];
            if row.disabled {
                return None;
            }
            if mode == ListSelectionMode::Single || matches!(gesture, SelectionGesture::Toggle(_)) {
                *range = Some(SelectionRange {
                    anchor: row.id.clone(),
                    end: row.id.clone(),
                });
                if mode == ListSelectionMode::Single {
                    vec![row.id.clone()]
                } else {
                    let mut next: Vec<_> = current
                        .iter()
                        .filter(|id| *id != &row.id)
                        .cloned()
                        .collect();
                    if next.len() == current.len() {
                        next.push(row.id.clone());
                    }
                    next
                }
            } else {
                let index_of = |id: &SharedString| rows.iter().position(|row| &row.id == id);
                let anchor = range.as_ref().and_then(|range| index_of(&range.anchor));
                let old_range = anchor.zip(range.as_ref().and_then(|range| index_of(&range.end)));
                let removed: HashSet<_> = old_range
                    .into_iter()
                    .flat_map(|(start, end)| &rows[start.min(end)..=start.max(end)])
                    .map(|row| &row.id)
                    .collect();
                let mut next: Vec<_> = current
                    .iter()
                    .filter(|id| !removed.contains(id))
                    .cloned()
                    .collect();
                let start = anchor.unwrap_or(index);
                let kept: HashSet<_> = next.iter().collect();
                let added: Vec<_> = rows[start.min(index)..=start.max(index)]
                    .iter()
                    .filter(|row| !row.disabled && !kept.contains(&row.id))
                    .map(|row| row.id.clone())
                    .collect();
                next.extend(added);
                *range = Some(SelectionRange {
                    anchor: rows[start].id.clone(),
                    end: row.id.clone(),
                });
                next
            }
        }
    };
    (next != current).then_some(next)
}

#[derive(Default)]
struct ListCursor {
    active: Option<SharedString>,
    requested: Option<(SharedString, CursorSource)>,
    displayed: Option<(SharedString, usize)>,
    focused: Option<SharedString>,
    show_cursor: bool,
    typeahead: Typeahead,
    scroll: ScrollHandle,
    scrollbar: Rc<ScrollbarState>,
    focus_handles: HashMap<SharedString, FocusHandle>,
    measured_heights: HashMap<SharedString, RowMeasurement>,
    measurements_pending: bool,
    popup_height: Option<Pixels>,
    viewport: Option<ListViewportHistory>,
}

impl ListCursor {
    fn measure_row(&mut self, id: SharedString, estimate: Pixels, height: Pixels) -> bool {
        let measurement = RowMeasurement { estimate, height };
        if self.measured_heights.get(&id).is_some_and(|previous| {
            *previous == measurement || height == Pixels::ZERO && previous.estimate == estimate
        }) {
            return false;
        }
        self.measured_heights.insert(id, measurement);
        !std::mem::replace(&mut self.measurements_pending, true)
    }
}

#[derive(Clone, Copy, PartialEq)]
struct RowMeasurement {
    estimate: Pixels,
    height: Pixels,
}

fn corrected_row_heights(
    rows: impl IntoIterator<Item = (Pixels, Option<Pixels>, bool)>,
) -> impl Iterator<Item = Pixels> {
    let rows: Vec<_> = rows.into_iter().collect();
    let (estimated, measured) = rows
        .iter()
        .filter_map(|&(estimate, actual, variable)| {
            actual.filter(|_| variable).map(|height| (estimate, height))
        })
        .fold((0.0, 0.0), |(estimated, measured), (estimate, height)| {
            (
                estimated + f32::from(estimate),
                measured + f32::from(height),
            )
        });
    let ratio = if estimated > 0.0 && measured > 0.0 {
        measured / estimated
    } else {
        1.0
    };
    rows.into_iter().map(move |(estimate, measured, variable)| {
        measured.unwrap_or_else(|| {
            if variable && ratio != 1.0 {
                px((f32::from(estimate) * ratio).round())
            } else {
                estimate
            }
        })
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CursorSource {
    Keyboard,
    Pointer,
}

struct NavigableRow {
    index: usize,
    visual_index: usize,
    id: SharedString,
    title: Option<SharedString>,
}

struct ListNavigation {
    cursor: Rc<RefCell<ListCursor>>,
    rows: Vec<NavigableRow>,
    controlled_active: Option<Option<SharedString>>,
    on_change: Option<ListAction>,
    selection: Option<Rc<ListSelection>>,
}

impl ListNavigation {
    fn focused(&self, window: &Window) -> Option<usize> {
        self.matching_focus(|handle| handle.is_focused(window))
    }

    fn focus_within(&self, window: &Window, cx: &App) -> Option<usize> {
        let focused = window.focused(cx)?;
        self.matching_focus(|handle| handle.contains(&focused, window))
    }

    fn matching_focus(&self, matches: impl Fn(&FocusHandle) -> bool) -> Option<usize> {
        self.cursor
            .borrow()
            .focus_handles
            .iter()
            .filter(|(_, handle)| matches(handle))
            .filter_map(|(id, _)| self.rows.iter().position(|row| &row.id == id))
            .min()
    }

    fn focus_handle(&self, index: usize, cx: &mut App) -> FocusHandle {
        self.cursor
            .borrow_mut()
            .focus_handles
            .entry(self.rows[index].id.clone())
            .or_insert_with(|| cx.focus_handle())
            .clone()
    }

    fn request(&self, index: usize, source: CursorSource, window: &mut Window, cx: &mut App) {
        let target = &self.rows[index];
        let currently_focused = self.focused(window);
        let mut cursor = self.cursor.borrow_mut();
        let controlled = self.controlled_active.is_some();
        let active = self.controlled_active.as_ref().unwrap_or(&cursor.active);
        let changed = active.as_ref() != Some(&target.id);
        let show_cursor = source == CursorSource::Keyboard;
        let redraw = cursor.show_cursor != show_cursor || (!controlled && changed);
        cursor.show_cursor = show_cursor;
        let request = changed
            && (show_cursor
                || cursor
                    .requested
                    .as_ref()
                    .is_none_or(|(id, _)| id != &target.id));
        if request {
            cursor.requested = Some((target.id.clone(), source));
        }
        if !controlled {
            cursor.active = Some(target.id.clone());
        }
        drop(cursor);

        if (!controlled || !changed)
            && currently_focused != Some(index)
            && (show_cursor || currently_focused.is_some())
        {
            window.focus(&self.focus_handle(index, cx), cx);
        }
        if request && let Some(handler) = &self.on_change {
            handler(target.id.clone(), window, cx);
        }
        if redraw {
            window.refresh();
        }
    }

    fn on_key(
        &self,
        event: &gpui::KeyDownEvent,
        container_focused: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let stroke = &event.keystroke;
        let mods = stroke.modifiers;
        let Some(current) = self.focused(window) else {
            if container_focused && !mods.modified() && !self.rows.is_empty() {
                let target = match stroke.key.as_str() {
                    "down" | "pagedown" | "home" => 0,
                    "up" | "pageup" | "end" => self.rows.len() - 1,
                    _ => return,
                };
                window.prevent_default();
                cx.stop_propagation();
                self.request(target, CursorSource::Keyboard, window, cx);
            }
            return;
        };
        let multiple = self
            .selection
            .as_ref()
            .filter(|selection| selection.mode == ListSelectionMode::Multiple);
        if let Some(selection) = multiple
            && (mods.control || mods.platform)
            && !mods.alt
            && !mods.shift
            && !mods.function
            && stroke.key.eq_ignore_ascii_case("a")
        {
            window.prevent_default();
            cx.stop_propagation();
            selection.apply(SelectionGesture::All, window, cx);
            return;
        }
        if mods.control || mods.alt || mods.platform || mods.function {
            return;
        }
        let navigation_key = !mods.shift || self.selection.is_some();
        let range_selection =
            multiple.filter(|_| mods.shift && matches!(stroke.key.as_str(), "up" | "down"));
        let command = match stroke.key.as_str() {
            "up" if range_selection.is_some() => Some(ListDirection::PreviousInRange),
            "down" if range_selection.is_some() => Some(ListDirection::NextInRange),
            "up" if navigation_key => Some(ListDirection::Previous),
            "down" if navigation_key => Some(ListDirection::Next),
            "pageup" if navigation_key => Some(ListDirection::PagePrevious),
            "pagedown" if navigation_key => Some(ListDirection::PageNext),
            "home" if navigation_key => Some(ListDirection::First),
            "end" if navigation_key => Some(ListDirection::Last),
            _ => None,
        };
        let target = if let Some(command) = command {
            self.cursor.borrow_mut().typeahead = Typeahead::default();
            command.target(current, self.rows.len())
        } else {
            let mut cursor = self.cursor.borrow_mut();
            let now = Instant::now();
            let Some(ch) = cursor.typeahead.character(stroke, now) else {
                return;
            };
            let matched =
                cursor
                    .typeahead
                    .search(ch, now, Some(current), self.rows.len(), |index, query| {
                        self.rows[index]
                            .title
                            .as_ref()
                            .is_some_and(|title| matches_typeahead(title, query))
                    });
            drop(cursor);
            if let Some(index) = matched {
                index
            } else {
                window.prevent_default();
                cx.stop_propagation();
                return;
            }
        };

        window.prevent_default();
        cx.stop_propagation();
        self.request(target, CursorSource::Keyboard, window, cx);
        if let Some(selection) = range_selection
            && current != target
        {
            selection.apply(
                SelectionGesture::Extend(self.rows[target].index),
                window,
                cx,
            );
        }
    }
}

pub(super) fn matches_typeahead(label: &str, query: &str) -> bool {
    if let Some(prefix) = label.as_bytes().get(..query.len())
        && prefix.is_ascii()
    {
        prefix.eq_ignore_ascii_case(query.as_bytes())
    } else {
        label.to_lowercase().starts_with(query)
    }
}

#[derive(Default)]
pub(super) struct Typeahead {
    query: String,
    typed_at: Option<Instant>,
}

impl Typeahead {
    fn has_query(&self, now: Instant) -> bool {
        self.typed_at
            .is_some_and(|at| now.duration_since(at) < Duration::from_secs(1))
    }

    pub(super) fn character(&self, stroke: &Keystroke, now: Instant) -> Option<char> {
        let mods = stroke.modifiers;
        if mods.control || mods.alt || mods.platform || mods.function {
            return None;
        }
        if stroke.key == "space" {
            return self.has_query(now).then_some(' ');
        }
        let mut chars = stroke.key_char.as_deref().unwrap_or(&stroke.key).chars();
        let ch = chars.next()?;
        (!ch.is_control() && chars.next().is_none()).then_some(ch)
    }

    pub(super) fn search(
        &mut self,
        ch: char,
        now: Instant,
        current: Option<usize>,
        len: usize,
        matches: impl Fn(usize, &str) -> bool,
    ) -> Option<usize> {
        if !self.has_query(now) {
            self.query.clear();
        }
        self.query.push(ch);
        self.typed_at = Some(now);

        let normalized = self.query.to_lowercase();
        let first = normalized.chars().next()?;
        let cycle = normalized.chars().all(|ch| ch == first);
        let prefix = if cycle {
            &normalized[..first.len_utf8()]
        } else {
            &normalized
        };
        let start = current.map_or(0, |index| index + usize::from(cycle));
        (0..len)
            .map(|step| (start + step) % len)
            .find(|index| matches(*index, prefix))
    }
}

enum ListDirection {
    Previous,
    Next,
    PreviousInRange,
    NextInRange,
    PagePrevious,
    PageNext,
    First,
    Last,
}

impl ListDirection {
    fn target(&self, current: usize, count: usize) -> usize {
        match self {
            Self::Previous => (current + count - 1) % count,
            Self::Next => (current + 1) % count,
            Self::PreviousInRange => current.saturating_sub(1),
            Self::NextInRange => (current + 1).min(count - 1),
            Self::PagePrevious => current.saturating_sub(10),
            Self::PageNext => (current + 10).min(count - 1),
            Self::First => 0,
            Self::Last => count - 1,
        }
    }
}

struct ListViewport {
    offsets: Rc<Vec<Pixels>>,
    indices: Vec<usize>,
    height: Pixels,
    scroll_top: Pixels,
}

struct ListViewportHistory {
    offsets: Rc<Vec<Pixels>>,
    scroll_top: Pixels,
    height: Pixels,
    anchor: Option<(usize, SharedString)>,
    reveal: Option<(usize, SharedString)>,
}

impl ListViewportHistory {
    fn anchor_offset(&self, index: usize, offsets: &[Pixels]) -> Pixels {
        if self.scroll_top == Pixels::ZERO {
            return Pixels::ZERO;
        }
        let height = offsets[index + 1] - offsets[index];
        let within = (self.scroll_top - self.offsets[index]).min(height);
        offsets[index] + within
    }
}

impl ListViewport {
    fn offsets(heights: impl IntoIterator<Item = Pixels>) -> Rc<Vec<Pixels>> {
        let mut offsets = vec![Pixels::ZERO];
        for height in heights {
            offsets.push(offsets[offsets.len() - 1] + height);
        }
        Rc::new(offsets)
    }

    fn new(
        offsets: Rc<Vec<Pixels>>,
        limit: Pixels,
        scroll_top: Pixels,
        reveal: Option<usize>,
        pinned: impl IntoIterator<Item = usize>,
        overscan: usize,
    ) -> Self {
        let count = offsets.len() - 1;
        let total = offsets[count];
        let height = total.min(limit.max(Pixels::ZERO));
        let scroll_top = reveal.map_or(scroll_top, |index| {
            nearest_scroll_offset(offsets[index], offsets[index + 1], scroll_top, height)
        });
        let scroll_top = scroll_top.clamp(Pixels::ZERO, total - height);
        let start = offsets[1..]
            .partition_point(|end| *end <= scroll_top)
            .saturating_sub(overscan);
        let end = offsets[..count]
            .partition_point(|start| *start < scroll_top + height)
            .saturating_add(overscan)
            .min(count);
        let mut indices: Vec<_> = (start..end).chain(pinned).collect();
        indices.sort_unstable();
        indices.dedup();
        Self {
            offsets,
            indices,
            height,
            scroll_top,
        }
    }

    fn row_at_top(&self) -> usize {
        self.offsets[1..].partition_point(|end| *end <= self.scroll_top)
    }
}

impl RenderOnce for List {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let direction = direction(cx);
        let rtl = direction.is_rtl();
        let Self {
            id,
            entries,
            accessibility_label,
            item_count,
            size,
            selectable,
            selection_style,
            selected,
            selection_mode,
            selected_ids,
            default_selected_ids,
            on_selected_update,
            active,
            active_controlled,
            keyboard_navigation,
            container_focus,
            max_height,
            legacy_style,
            popup_layout,
            virtualization,
            separators,
            on_select,
            on_active_change,
            on_reorder,
            transfer_group,
        } = self;

        let selection_style = selection_style.unwrap_or(match selection_mode {
            Some(ListSelectionMode::Multiple) => ListSelectionStyle::Check,
            _ => ListSelectionStyle::Highlight,
        });
        let selection = selection_mode.map(|mode| {
            let state = window
                .use_keyed_state(ElementId::named_usize(id.clone(), 1), cx, |_, _| {
                    Rc::new(RefCell::new(ListSelectionState {
                        selected: default_selected_ids,
                        ..Default::default()
                    }))
                })
                .read(cx)
                .clone();
            Rc::new(ListSelection {
                mode,
                state,
                controlled: selected_ids,
                rows: entries
                    .iter()
                    .filter_map(ListEntry::row)
                    .map(|row| SelectionRow {
                        id: row.id.clone(),
                        disabled: row.disabled,
                    })
                    .collect(),
                on_change: on_selected_update,
            })
        });
        let selected_set: HashSet<_> = selection.as_ref().map_or_else(
            || selected.into_iter().collect(),
            |selection| selection.selected().into_iter().collect(),
        );
        let flat = entries.iter().all(|entry| entry.row().is_some());
        let on_reorder = on_reorder.filter(|_| flat);
        let transfer_group = transfer_group.filter(|_| flat);
        let draggable = on_reorder.is_some() || transfer_group.is_some();
        let cell_navigation = entries
            .iter()
            .filter_map(ListEntry::row)
            .any(ListItemView::has_cells);
        let keyboard_navigation =
            keyboard_navigation.unwrap_or(selection.is_some() || draggable || cell_navigation);
        let cursor = (keyboard_navigation || max_height.is_some()).then(|| {
            window
                .use_keyed_state(ElementId::named_usize(id.clone(), 0), cx, |_, _| {
                    Rc::new(RefCell::new(ListCursor::default()))
                })
                .read(cx)
                .clone()
        });
        let reorder = draggable.then(|| {
            let state = window
                .use_keyed_state(ElementId::named_usize(id.clone(), 2), cx, |_, _| {
                    Rc::new(RefCell::new(ReorderState::default()))
                })
                .read(cx)
                .clone();
            Rc::new(Reorder::new(
                state,
                id.clone(),
                entries
                    .iter()
                    .enumerate()
                    .filter_map(|(index, entry)| entry.row().map(|row| (row.id.clone(), index)))
                    .collect(),
                on_reorder,
                transfer_group,
                max_height
                    .and_then(|_| cursor.as_ref().map(|cursor| cursor.borrow().scroll.clone())),
                window,
                cx,
            ))
        });
        let nav = keyboard_navigation.then(|| {
            Rc::new(ListNavigation {
                cursor: cursor.as_ref().unwrap().clone(),
                rows: entries
                    .iter()
                    .enumerate()
                    .filter_map(|(visual_index, entry)| match entry {
                        ListEntry::Item { row, index } if !row.disabled && row.focusable => {
                            Some(NavigableRow {
                                index: *index,
                                visual_index,
                                id: row.id.clone(),
                                title: row.title.clone(),
                            })
                        }
                        _ => None,
                    })
                    .collect(),
                controlled_active: active_controlled.then(|| active.clone()),
                on_change: on_active_change,
                selection: selection.clone(),
            })
        });
        let scope = virtualization
            .is_none()
            .then(capture_virtualization_scope)
            .flatten();
        let scoped_virtualization = scope.as_deref();
        let measure_rows = scoped_virtualization.is_none_or(|scope| scope.measure);
        let estimates_rows = scoped_virtualization.is_some_and(|scope| scope.estimates_rows());
        let virtualized = virtualization
            .or_else(|| scoped_virtualization.map(|scope| scope.list()))
            .zip(max_height)
            .filter(|(settings, _)| entries.len() >= settings.min_items_count);
        let separators = entries
            .iter()
            .zip(entries.iter().skip(1))
            .map(|(entry, next)| separators && entry.row().is_some() && next.row().is_some())
            .chain([false])
            .collect::<Vec<_>>();
        if let Some(cursor) = &cursor {
            let current_ids: HashSet<_> = entries
                .iter()
                .filter_map(ListEntry::row)
                .map(|row| &row.id)
                .collect();
            let mut cursor = cursor.borrow_mut();
            cursor
                .focus_handles
                .retain(|id, _| current_ids.contains(id));
            cursor
                .measured_heights
                .retain(|id, _| current_ids.contains(id));
            if virtualized.is_none() {
                cursor.viewport = None;
                cursor.measurements_pending = false;
            }
        }

        let mut effective_active = active.clone();
        let mut entry = None;
        let mut reveal = None;
        let mut visible_cursor = true;
        let mut focused_cell = false;
        if let Some(nav) = &nav {
            let focused = nav.focused(window);
            let focus_within = if cell_navigation {
                nav.focus_within(window, cx).or(focused)
            } else {
                focused
            };
            focused_cell = focused.is_none() && focus_within.is_some();
            let mut focus_change = None;
            let focused_id = focus_within.map(|index| nav.rows[index].id.clone());
            let mut state = nav.cursor.borrow_mut();
            let focus_changed = state.focused != focused_id;
            if focus_changed {
                state.show_cursor = focus_within.is_some()
                    && !matches!(state.requested, Some((_, CursorSource::Pointer)));
                if let Some(index) = focused {
                    let row = &nav.rows[index];
                    let active_id = if active_controlled {
                        &active
                    } else {
                        &state.active
                    };
                    if active_id.as_ref() != Some(&row.id)
                        && state.requested.is_none()
                        && let Some(handler) = &nav.on_change
                    {
                        let focus = state.focus_handles[&row.id].clone();
                        let row_id = row.id.clone();
                        let handler = handler.clone();
                        window.defer(cx, move |window, cx| {
                            if focus.is_focused(window) {
                                handler(row_id, window, cx);
                            }
                        });
                    }
                    if !active_controlled {
                        state.active = Some(row.id.clone());
                    }
                }
                state.focused = focused_id;
            }
            let requested_id = if active_controlled {
                active.as_ref()
            } else {
                state.active.as_ref()
            };
            let active_index =
                requested_id.and_then(|id| nav.rows.iter().position(|row| &row.id == id));
            effective_active = active_index.map(|index| nav.rows[index].id.clone());
            entry = active_index
                .or(focus_within)
                .or_else(|| {
                    nav.rows
                        .iter()
                        .position(|row| selected_set.contains(&row.id))
                })
                .or_else(|| (!nav.rows.is_empty()).then_some(0));
            let display = active_index.or(focus_within).map(|index| {
                let row = &nav.rows[index];
                (row.id.clone(), row.visual_index)
            });
            let changed = state.displayed != display;
            let pointer = state.requested.as_ref().is_some_and(|(id, source)| {
                *source == CursorSource::Pointer
                    && display.as_ref().is_some_and(|(shown, _)| shown == id)
            });
            if changed && !pointer && effective_active.is_some() {
                state.show_cursor = true;
            }
            if max_height.is_some()
                && (changed || focus_changed)
                && !pointer
                && let Some((_, index)) = &display
            {
                reveal = Some(*index);
            }
            if let (Some(current), Some(target)) = (focused, active_index)
                && current != target
            {
                focus_change = Some((current, target));
            }
            state.displayed = display;
            if changed || focus_changed {
                state.requested = None;
            }
            visible_cursor = state.show_cursor;
            drop(state);
            if let Some((current, target)) = focus_change {
                let origin = nav.focus_handle(current, cx);
                let destination = nav.focus_handle(target, cx);
                window.defer(cx, move |window, cx| {
                    if origin.is_focused(window) {
                        window.focus(&destination, cx);
                    }
                });
            }
        } else if popup_layout.is_some()
            && let Some(cursor) = &cursor
        {
            let display = entries.iter().enumerate().find_map(|(index, entry)| {
                let row = entry.row()?;
                (!row.disabled && active.as_ref() == Some(&row.id)).then(|| (row.id.clone(), index))
            });
            let mut cursor = cursor.borrow_mut();
            if cursor.displayed != display {
                reveal = display.as_ref().map(|(_, index)| *index);
                cursor.displayed = display;
            }
        }

        let padding = popup_layout.map_or(Pixels::ZERO, |layout| layout.padding);
        let listbox = accessibility_label.is_some()
            || keyboard_navigation
            || selection.is_some()
            || selectable;
        let mut container = v_flex()
            .id(ElementId::Name(id.clone()))
            .when(listbox, |list| {
                list.role(gpui::Role::ListBox)
                    .aria_size_of_set(item_count)
                    .when_some(accessibility_label, |list, name| list.aria_label(name))
                    .when(
                        selection_mode == Some(ListSelectionMode::Multiple),
                        |list| {
                            list.a11y_synthetic_children(|tree| {
                                tree.parent_node().set_multiselectable()
                            })
                        },
                    )
            })
            .w_full()
            .p(padding)
            .when_some(popup_layout, |list, layout| list.min_w(layout.min_width));
        if let Some(nav) = &nav {
            let nav = nav.clone();
            container = container
                .when_some(container_focus.clone(), |container, focus| {
                    container.track_focus(&focus)
                })
                .on_key_down(move |event, window, cx| {
                    let container_focused = container_focus
                        .as_ref()
                        .is_some_and(|focus| focus.is_focused(window));
                    nav.on_key(event, container_focused, window, cx);
                });
        }

        if let Some(reorder) = &reorder {
            reveal = reorder.reveal().or(reveal);
            container = reorder.attach_container(container, size.unwrap_or_default().min_height());
        }

        let row_estimates = virtualized.map(|_| {
            entries
                .iter()
                .enumerate()
                .map(|(visual, entry)| {
                    let scope =
                        scoped_virtualization.filter(|_| !measure_rows || entry.row().is_some());
                    entry.estimated_height(size.unwrap_or_default(), visual == 0, scope)
                })
                .collect::<Vec<_>>()
        });
        let mut viewport = virtualized.map(|(settings, height)| {
            let pinned = nav.as_ref().map(|nav| {
                [entry, nav.focus_within(window, cx)]
                    .map(|index| index.map(|index| nav.rows[index].visual_index))
            });
            let mut cursor = cursor.as_ref().unwrap().borrow_mut();
            let heights =
                corrected_row_heights(entries.iter().enumerate().map(|(index, entry)| {
                    let estimate = row_estimates.as_ref().unwrap()[index];
                    let variable = measure_rows && entry.has_variable_height();
                    let measured = entry
                        .row()
                        .filter(|_| measure_rows && (variable || estimates_rows))
                        .and_then(|row| cursor.measured_heights.get(&row.id))
                        .filter(|prior| prior.estimate == estimate)
                        .map(|measurement| measurement.height);
                    (estimate, measured, variable)
                }));
            let offsets =
                ListViewport::offsets(heights.zip(&separators).map(|(height, separator)| {
                    height + if *separator { px(1.0) } else { Pixels::ZERO }
                }));
            let height = cursor.popup_height.unwrap_or(height).min(height) - padding * 2.0;
            let height = height.max(Pixels::ZERO).min(*offsets.last().unwrap());
            let scroll_top = -cursor.scroll.offset().y;
            let pending = std::mem::take(&mut cursor.measurements_pending);
            let previous = cursor.viewport.as_ref().filter(|previous| {
                previous.scroll_top == scroll_top
                    && previous.offsets.len() == offsets.len()
                    && (previous.height != height || pending && previous.offsets != offsets)
            });
            let same_row = |row: &(usize, SharedString)| {
                entries
                    .get(row.0)
                    .is_some_and(|entry| entry.key() == &row.1)
            };
            let reveal = reveal.or_else(|| {
                previous
                    .and_then(|previous| previous.reveal.as_ref())
                    .filter(|row| same_row(row))
                    .map(|row| row.0)
            });
            let scroll_top = previous
                .and_then(|previous| {
                    previous
                        .anchor
                        .as_ref()
                        .filter(|row| same_row(row))
                        .map(|row| previous.anchor_offset(row.0, &offsets))
                })
                .unwrap_or(scroll_top);
            let viewport = ListViewport::new(
                offsets,
                height,
                scroll_top,
                reveal,
                pinned.into_iter().flatten().flatten(),
                settings.overscan,
            );
            let identify = |index| {
                entries
                    .get(index)
                    .map(|entry: &ListEntry| (index, entry.key().clone()))
            };
            cursor.viewport = Some(ListViewportHistory {
                offsets: viewport.offsets.clone(),
                scroll_top: viewport.scroll_top,
                height: viewport.height,
                anchor: identify(viewport.row_at_top()),
                reveal: reveal.and_then(identify),
            });
            viewport
        });
        if let Some(viewport) = &viewport {
            let preferred =
                (*viewport.offsets.last().unwrap() + padding * 2.0).min(max_height.unwrap());
            container = container.h(preferred);
            cursor
                .as_ref()
                .unwrap()
                .borrow()
                .scroll
                .set_offset(point(Pixels::ZERO, -viewport.scroll_top));
        } else if let (Some(index), Some(cursor)) = (reveal, &cursor) {
            reveal_measured_row(cursor.borrow().scroll.clone(), index, window, cx);
        }

        let grip_focused = reorder
            .as_ref()
            .is_some_and(|reorder| reorder.grip_focused(window));
        let controls_selection =
            selection.is_some() || selectable || !selected_set.is_empty() || active.is_some();
        let mut end = Pixels::ZERO;
        let indices = viewport
            .as_mut()
            .map(|viewport| std::mem::take(&mut viewport.indices));
        let mut visible_indices = indices.into_iter().flatten().peekable();
        for (visual_index, entry_data) in entries.into_iter().enumerate() {
            if let Some(viewport) = &viewport {
                if visible_indices.peek() != Some(&visual_index) {
                    continue;
                }
                visible_indices.next();
                let start = viewport.offsets[visual_index];
                if start > end {
                    container = container.child(div().h(start - end).flex_shrink_0());
                }
                end = viewport.offsets[visual_index + 1];
            }

            let measure = measure_rows
                && viewport.is_some()
                && (entry_data.has_variable_height() || estimates_rows);
            let estimate = row_estimates
                .as_ref()
                .map(|estimates| estimates[visual_index]);
            let (mut row, index) = match entry_data {
                ListEntry::Item { row, index } => (row, index),
                ListEntry::Header(mut header) => {
                    header.size = header.size.or(size);
                    header.first = visual_index == 0;
                    container = if let Some(height) = estimate.filter(|_| !measure_rows) {
                        container.child(v_flex().h(height).flex_shrink_0().child(header))
                    } else {
                        container.child(header)
                    };
                    continue;
                }
            };
            if row.size.is_none() {
                row.size = size;
            }
            row.option_position = listbox.then_some((index + 1, item_count));
            row.managed_cells = cell_navigation && keyboard_navigation;
            row.selection_style = selection_style;
            if controls_selection {
                row.selected = selected_set.contains(&row.id);
            }
            if controls_selection || nav.is_some() {
                row.active =
                    (legacy_style || visible_cursor) && effective_active.as_ref() == Some(&row.id);
            }
            if row.on_click.is_none() && (selectable || selection.is_some()) && !row.disabled {
                if let Some(handler) = on_select.clone() {
                    let row_id = row.id.clone();
                    row.on_click = Some(Rc::new(move |_event: &ClickEvent, window, cx| {
                        handler(row_id.clone(), window, cx);
                    }));
                }
            }
            let navigation_row = nav.as_ref().and_then(|nav| {
                nav.rows
                    .binary_search_by_key(&visual_index, |row| row.visual_index)
                    .ok()
                    .map(|position| (nav.clone(), position))
            });
            if let Some((nav, position)) = &navigation_row {
                let position = *position;
                row.managed_focus = Some(
                    nav.focus_handle(position, cx)
                        .tab_stop(entry == Some(position) && !grip_focused && !focused_cell),
                );
                let pointer_nav = nav.clone();
                row.on_pointer = Some(Rc::new(move |window, cx| {
                    pointer_nav.request(position, CursorSource::Pointer, window, cx);
                }));
                if selection.is_none()
                    && let Some(click) = row.on_click.take()
                {
                    let click_nav = nav.clone();
                    row.on_click = Some(Rc::new(move |event, window, cx| {
                        match event {
                            ClickEvent::Mouse(_) => {
                                click_nav.request(position, CursorSource::Pointer, window, cx);
                            }
                            ClickEvent::Keyboard(event)
                                if event.button == KeyboardButton::Space
                                    && (!selectable
                                        || click_nav
                                            .cursor
                                            .borrow()
                                            .typeahead
                                            .has_query(Instant::now())) =>
                            {
                                return;
                            }
                            _ => {}
                        }
                        click(event, window, cx);
                    }));
                }
            }
            if let Some(selection) = &selection
                && !row.disabled
            {
                let selection = selection.clone();
                let click = row.on_click.take();
                let cursor = navigation_row.as_ref().map(|(nav, _)| nav.cursor.clone());
                row.selection_apply = Some(RowSelectionApply {
                    cursor,
                    apply: Rc::new(move |event, range, window, cx| {
                        if matches!(event, ClickEvent::Mouse(_))
                            && let Some((nav, position)) = &navigation_row
                        {
                            nav.request(*position, CursorSource::Pointer, window, cx);
                        }
                        let gesture = if range {
                            SelectionGesture::Extend(index)
                        } else {
                            SelectionGesture::Toggle(index)
                        };
                        selection.apply(gesture, window, cx);
                        if let Some(handler) = &click {
                            handler(event, window, cx);
                        }
                    }),
                });
            }
            let lifted = reorder
                .as_ref()
                .is_some_and(|reorder| reorder.lifted(&row.id));
            if let Some(reorder) = &reorder {
                row.reorder = Some(reorder.row(
                    row.id.clone(),
                    !row.disabled && !row.drag_disabled,
                    legacy_style,
                    window,
                    cx,
                ));
                if lifted {
                    row.active = false;
                    row.hovered = false;
                    row.on_pointer = None;
                }
            }
            let id = row.id.clone();
            let mut wrapper = v_flex().flex_shrink_0();
            if let Some(height) = estimate.filter(|_| !measure_rows) {
                wrapper = wrapper.h(height
                    + if separators[visual_index] {
                        px(1.0)
                    } else {
                        Pixels::ZERO
                    });
            }
            if let Some(estimate) = estimate.filter(|_| measure) {
                let cursor = cursor.as_ref().unwrap().clone();
                let separator_height = if separators[visual_index] {
                    px(1.0)
                } else {
                    Pixels::ZERO
                };
                wrapper = wrapper.relative().child(
                    canvas(
                        move |bounds, window, cx| {
                            let height = (bounds.size.height - separator_height).max(Pixels::ZERO);
                            if cursor
                                .borrow_mut()
                                .measure_row(id.clone(), estimate, height)
                            {
                                window.defer(cx, |window, _| window.refresh());
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .size_full(),
                );
            }
            if max_height.is_some() || separators[visual_index] || lifted {
                if lifted {
                    wrapper = wrapper
                        .opacity(0.5)
                        .rounded(row.size.unwrap_or_default().radius(&theme))
                        .bg(theme.color.base_generic_medium);
                }
                let mut item = wrapper.child(row);
                if separators[visual_index] {
                    item = item.child(
                        div()
                            .w_full()
                            .h(px(1.0))
                            .flex_shrink_0()
                            .bg(theme.color.line_generic),
                    );
                }
                container = container.child(item);
            } else {
                container = container.child(row);
            }
        }
        if let Some(viewport) = &viewport {
            let trailing = viewport.offsets.last().copied().unwrap_or_default() - end;
            if trailing > Pixels::ZERO {
                container = container.child(div().h(trailing).flex_shrink_0());
            }
        }
        if let (Some(height), Some(cursor)) = (max_height, cursor) {
            let (scroll, scrollbar) = {
                let cursor = cursor.borrow();
                (cursor.scroll.clone(), cursor.scrollbar.clone())
            };
            let list = container
                .max_h(height)
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .when(!legacy_style && rtl, |list| list.pl(scrollbar.gutter()))
                .when(!legacy_style && !rtl, |list| {
                    list.scrollbar_width(scrollbar.gutter())
                })
                .when(popup_layout.is_some(), |list| list.min_h(Pixels::ZERO));
            let (list, capture) = if legacy_style {
                (list, None)
            } else {
                let (list, capture) = track_scroll_input(list, &scroll, ScrollAxes::Vertical);
                (list, Some(capture))
            };
            div()
                .relative()
                .w_full()
                .when_some(popup_layout, |list, layout| {
                    list.flex()
                        .flex_col()
                        .min_w(layout.min_width)
                        .min_h(Pixels::ZERO)
                        .when(virtualized.is_some(), |list| {
                            list.on_children_prepainted(move |children, window, cx| {
                                let height = children[0].size.height;
                                let mut cursor = cursor.borrow_mut();
                                if cursor.popup_height.replace(height) != Some(height) {
                                    window.defer(cx, |window, _| window.refresh());
                                }
                            })
                        })
                })
                .child(list)
                .children(capture)
                .when(!legacy_style, |list| {
                    list.child(container_scrollbar(
                        scroll,
                        scrollbar,
                        &theme,
                        direction,
                        Axis::Vertical,
                    ))
                })
                .into_any_element()
        } else {
            container.into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typeahead_matches_folded_prefixes_with_unicode_casing() {
        assert!(matches_typeahead("BLUE HOUR — Live", "blue hour"));
        assert!(matches_typeahead("Kelvin", "k"));
        assert!(matches_typeahead("İstanbul", "i\u{307}s"));
        assert!(matches_typeahead("ΣΟΣ", "σος"));
        assert!(!matches_typeahead("ΣΟΣ", "σοσ"));
        assert!(!matches_typeahead("Aba", "abac"));
    }

    #[test]
    fn typeahead_wraps_and_extends_the_literal_prefix_until_timeout() {
        let mut input = Typeahead::default();
        let at = Instant::now();
        let labels = ["ada", "ruby", "rust", "sun rise", "sun set"];
        let mut search = |ch, time, current| {
            input.search(ch, time, Some(current), labels.len(), |i, prefix| {
                labels[i].starts_with(prefix)
            })
        };

        assert_eq!(search('R', at, 0), Some(1));
        assert_eq!(search('r', at, 1), Some(2));
        assert_eq!(search('r', at, 2), Some(1));
        assert_eq!(search('u', at, 1), None);
        let after_timeout = at + Duration::from_secs(1);
        assert_eq!(search('s', after_timeout, 1), Some(3));
        assert_eq!(search('u', after_timeout, 3), Some(3));
        assert_eq!(search('n', after_timeout, 3), Some(3));
        assert_eq!(search(' ', after_timeout, 3), Some(3));
        assert_eq!(search('s', after_timeout, 3), Some(4));
    }

    #[test]
    fn sections_keep_visual_and_selectable_positions_separate() {
        let list = List::new("documents")
            .section("Recent", [ListItemView::new("report")])
            .section("All", [ListItemView::new("backlog").description("Unread")]);
        let heights: Vec<_> = list
            .entries
            .iter()
            .enumerate()
            .map(|(index, entry)| entry.estimated_height(ListSize::M, index == 0, None))
            .collect();
        assert_eq!(heights, [px(28.0), px(28.0), px(36.0), px(46.0)]);
        assert!(matches!(list.entries[1], ListEntry::Item { index: 0, .. }));
        assert!(matches!(list.entries[3], ListEntry::Item { index: 1, .. }));
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn listbox_entry_and_selection_across_sections(cx: &mut gpui::TestAppContext) {
        struct Languages(FocusHandle);
        impl gpui::Render for Languages {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    List::new("languages")
                        .accessibility_label("Languages")
                        .container_focus(self.0.clone())
                        .selection_mode(ListSelectionMode::Multiple)
                        .item(ListItemView::new("rust").title("Rust"))
                        .section(
                            "Other",
                            [
                                ListItemView::new("python").title("Python").disabled(true),
                                ListItemView::new("ruby")
                                    .title("Ruby")
                                    .description("Dynamic"),
                            ],
                        ),
                )
            }
        }
        cx.update(crate::init);
        let (view, cx) = cx.add_window_view(|_, cx| Languages(cx.focus_handle()));
        cx.simulate_accessibility_activation();
        for (keys, label, position) in [
            ("pageup space", "Ruby", 3),
            ("pagedown space", "Rust", 1),
            ("end space", "Ruby", 3),
            ("home space", "Rust", 1),
        ] {
            cx.update(|window, cx| window.focus(&view.read(cx).0.clone(), cx));
            cx.run_until_parked();
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
            let tree = cx
                .update(|window, _| window.debug_a11y_tree_json())
                .unwrap();
            for property in [
                r#""role": "ListBox""#,
                "Languages",
                "Dynamic",
                "Python",
                r#""size_of_set": 3"#,
            ] {
                assert!(tree.contains(property), "{property}: {tree}");
            }
            assert_eq!(tree.matches("ListBoxOption").count(), 3);
            let option = tree
                .split("ListBoxOption")
                .find(|option| option.contains(label))
                .unwrap();
            assert!(
                option.contains(&format!(r#""position_in_set": {position}"#)),
                "{tree}"
            );
            assert!(option.contains(r#""selected": true"#), "{keys}: {tree}");
            cx.simulate_keystrokes("space");
            cx.run_until_parked();
            assert!(
                !cx.update(|window, _| window.debug_a11y_tree_json())
                    .unwrap()
                    .contains(r#""selected": true"#)
            );
        }
    }

    #[test]
    fn batch_indices_follow_rows_around_sections_and_appends() {
        let list = List::new("documents")
            .item(ListItemView::new("first"))
            .items(["draft", "approved"].map(ListItemView::new))
            .section(
                "Open",
                ["skipped", "review"]
                    .into_iter()
                    .filter(|id| *id != "skipped")
                    .map(ListItemView::new),
            )
            .items([])
            .item(ListItemView::new("last"));
        let positions = list
            .entries
            .iter()
            .map(|entry| match entry {
                ListEntry::Item { index, .. } => Some(*index),
                ListEntry::Header(_) => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            positions,
            [Some(0), Some(1), Some(2), None, Some(3), Some(4)]
        );
        assert_eq!(list.item_count, 5);
    }

    #[test]
    fn viewport_reveals_last_row_and_retains_offscreen_focus() {
        let viewport = ListViewport::new(
            ListViewport::offsets(
                (0..1_000).map(|index| if index == 999 { px(46.0) } else { px(28.0) }),
            ),
            px(140.0),
            Pixels::ZERO,
            Some(999),
            [0, 999],
            5,
        );
        assert_eq!(viewport.scroll_top, px(27_878.0));
        assert_eq!(
            viewport.indices,
            [0, 990, 991, 992, 993, 994, 995, 996, 997, 998, 999]
        );
        assert_eq!(
            viewport.offsets[1000],
            viewport.scroll_top + viewport.height
        );
    }

    #[test]
    fn viewport_reveals_an_oversized_row_at_its_nearest_edge() {
        let offsets = ListViewport::offsets([px(200.0), px(640.0), px(100.0)]);
        let reveal =
            |top| ListViewport::new(offsets.clone(), px(480.0), px(top), Some(1), [], 0).scroll_top;
        assert_eq!(reveal(0.0), px(200.0));
        assert_eq!(reveal(450.0), px(360.0));
        assert_eq!(reveal(260.0), px(260.0));
        assert_eq!(reveal(360.5), px(360.5));
    }

    #[test]
    fn measured_rows_correct_only_variable_height_estimates() {
        let heights = corrected_row_heights([
            (px(28.0), Some(px(42.0)), true),
            (px(28.0), Some(px(70.0)), true),
            (px(20.0), None, true),
            (px(28.0), None, false),
            (px(28.0), Some(px(30.0)), false),
        ])
        .collect::<Vec<_>>();
        assert_eq!(heights, [px(42.0), px(70.0), px(40.0), px(28.0), px(30.0)]);
    }

    #[test]
    fn transient_zero_preserves_the_previous_height() {
        let mut cursor = ListCursor::default();
        assert!(cursor.measure_row("row".into(), px(28.0), px(52.0)));
        cursor.measurements_pending = false;
        assert!(!cursor.measure_row("row".into(), px(28.0), Pixels::ZERO));
        assert_eq!(cursor.measured_heights["row"].height, px(52.0));
        assert!(cursor.measure_row("empty".into(), px(28.0), Pixels::ZERO));
        assert_eq!(cursor.measured_heights["empty"].height, Pixels::ZERO);
    }

    #[test]
    fn corrections_keep_the_same_offset_within_the_top_row() {
        let history = ListViewportHistory {
            offsets: ListViewport::offsets([px(28.0), px(28.0), px(28.0)]),
            scroll_top: px(36.0),
            height: px(28.0),
            anchor: Some((1, "row".into())),
            reveal: None,
        };
        let corrected = ListViewport::offsets([px(56.0), px(56.0), px(56.0)]);
        assert_eq!(history.anchor_offset(1, &corrected), px(64.0));
    }

    #[test]
    fn arrows_wrap_and_page_navigation_clamps() {
        assert_eq!(ListDirection::Previous.target(0, 24), 23);
        assert_eq!(ListDirection::Next.target(23, 24), 0);
        assert_eq!(ListDirection::PagePrevious.target(6, 24), 0);
        assert_eq!(ListDirection::PagePrevious.target(15, 24), 5);
        assert_eq!(ListDirection::PageNext.target(1, 24), 11);
        assert_eq!(ListDirection::PageNext.target(20, 24), 23);
    }

    #[test]
    fn range_replaces_old_segment_and_preserves_unrelated_selection() {
        let rows = ["a", "b", "c", "d", "e", "f"].map(|id| SelectionRow {
            id: id.into(),
            disabled: id == "c",
        });
        let mut range = None;
        let mut selected = vec!["f".into()];
        for (gesture, expected) in [
            (SelectionGesture::Toggle(1), &["f", "b"][..]),
            (SelectionGesture::Extend(4), &["f", "b", "d", "e"]),
            (SelectionGesture::Extend(0), &["f", "a", "b"]),
            (SelectionGesture::All, &["a", "b", "d", "e", "f"]),
        ] {
            selected = update_selection(
                ListSelectionMode::Multiple,
                &rows,
                &mut range,
                &selected,
                gesture,
            )
            .unwrap();
            assert_eq!(
                selected.iter().map(AsRef::as_ref).collect::<Vec<_>>(),
                expected
            );
        }
        assert_eq!(
            update_selection(
                ListSelectionMode::Multiple,
                &rows,
                &mut range,
                &selected,
                SelectionGesture::All,
            ),
            None,
        );
    }

    #[test]
    fn size_metrics_match_list_item_view_scss() {
        assert_eq!(ListSize::S.min_height(), px(24.0));
        assert_eq!(ListSize::M.min_height(), px(28.0));
        assert_eq!(ListSize::L.min_height(), px(36.0));
        assert_eq!(ListSize::Xl.min_height(), px(44.0));
        assert_eq!(ListSize::S.padding_inline(), px(8.0));
        assert_eq!(ListSize::M.padding_inline(), px(12.0));
        assert_eq!(ListSize::L.padding_inline(), px(16.0));
        assert_eq!(ListSize::M.padding_block(), px(5.0));
        assert_eq!(ListSize::Xl.padding_block(), px(12.0));
        assert_eq!(ListSize::S.controls_size(), px(20.0));
        assert_eq!(ListSize::M.controls_size(), px(24.0));
        assert_eq!(ListSize::S.controls_icon_size(), px(12.0));
        assert_eq!(ListSize::M.controls_icon_size(), px(16.0));
        assert_eq!(ListSize::Xl.controls_icon_size(), px(16.0));
    }

    #[test]
    fn selection_style_names_match_gravity() {
        assert_eq!(ListSelectionStyle::Highlight.name(), "highlight");
        assert_eq!(ListSelectionStyle::Check.name(), "check");
        assert_eq!(ListSelectionStyle::None.name(), "none");
    }

    #[test]
    fn row_colours_follow_scss() {
        let theme = Theme::light();
        let selected = row_colors(&theme, true, false, false);
        assert_eq!(selected.background, theme.color.base_selection.into());
        let active = row_colors(&theme, false, true, false);
        assert_eq!(active.background, theme.color.base_generic_medium.into());
        let disabled = row_colors(&theme, false, false, true);
        assert_eq!(disabled.text, theme.color.text_hint.into());
    }
}
