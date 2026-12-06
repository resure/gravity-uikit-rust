//! Gravity [`ActionsPanel`] — the brand-coloured floating action bar.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/ActionsPanel/`: `ActionsPanel.tsx`,
//! `ActionsPanel.scss` (CSS block `.g-actions-panel`), `types.ts` and the
//! `components/CollapseActions` sub-component. The bar matches the SCSS: `base-brand` background,
//! 52px tall, `4px 20px` padding, 10px (`border-radius-xl`) radius; its flat buttons use the
//! white-on-brand overrides from the SCSS (`--g-button-text-color: text-light-primary`,
//! `--g-button-background-color-hover: base-contrast-light-simple-hover`,
//! `--g-button-focus-outline-color: line-contrast-light`). The optional note is a `subheader-2`
//! `light-primary` label with a 40px end margin, and the optional close button is pinned to the
//! end (`margin-inline-start: auto`).
//!
//! Enable responsive overflow with [`ActionsPanel::responsive`]. Inline candidates follow
//! Gravity's `useCollapseActions`: take the first four eligible actions (or the explicit cap),
//! fit complete buttons, and reserve space for More when needed. An action can override its
//! button contents or overflow row and share the same submenu in both presentations.

use std::collections::HashSet;
use std::fmt;
use std::rc::Rc;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, BoxShadow, ClickEvent, Div, Element, ElementId,
    GlobalElementId, Hsla, InspectorElementId, IntoElement, LayoutId, Pixels, RenderOnce,
    SharedString, Style, Styled, TextAlign, Window, div, point, prelude::*, px, relative, size,
};

use crate::components::menu::{DropdownMenu, Menu, MenuItem, MenuSize};
use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyed_focus_handle};
use crate::theme::{ActiveTheme, Theme, control_heights, direction, spacing};
use crate::typography::ellipsized_text;

const MORE_WIDTH: Pixels = px(32.0);
const BAR_HEIGHT: Pixels = px(52.0);

/// One action of an [`ActionsPanel`] (Gravity `ActionsPanelItem`).
///
/// The label, icon, and callback apply to both presentations by default. Use
/// [`Self::button_content`] and [`Self::menu_item`] for separate presentations.
#[derive(Clone)]
pub struct ActionsPanelAction {
    id: SharedString,
    label: Option<SharedString>,
    icon: Option<IconName>,
    button_content: Option<ButtonContent>,
    view: ActionView,
    menu_item: Option<MenuItemBuilder>,
    submenu: Option<SubmenuBuilder>,
    disabled: bool,
    collapsed: bool,
    menu_group: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActionView {
    Flat,
    Outlined,
    ContrastLight,
}

impl ActionsPanelAction {
    /// An action with `id`; give it a label and/or an icon.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icon: None,
            button_content: None,
            view: ActionView::Flat,
            menu_item: None,
            submenu: None,
            disabled: false,
            collapsed: false,
            menu_group: None,
            on_click: None,
        }
    }

    /// The visible label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The leading icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Replaces the inline label and icon (Gravity `button.props.children`).
    ///
    /// A responsive panel can call the builder during both measurement and rendering.
    pub fn button_content(
        mut self,
        build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.button_content = Some(Rc::new(build));
        self
    }

    /// Uses the outlined inline button with Gravity's brand-surface overrides.
    pub fn outlined(mut self, outlined: bool) -> Self {
        self.view = if outlined {
            ActionView::Outlined
        } else {
            ActionView::Flat
        };
        self
    }

    /// Uses Gravity’s filled white button for an inline action.
    pub fn contrast_light(mut self) -> Self {
        self.view = ActionView::ContrastLight;
        self
    }

    /// Builds the overflow row (Gravity `menu.item`), including its content and callback.
    ///
    /// The row should have a stable id unique within the overflow menu. A submenu shared with
    /// the inline presentation should be supplied through [`Self::submenu`].
    pub fn menu_item(mut self, build: impl Fn() -> MenuItem + 'static) -> Self {
        self.menu_item = Some(Rc::new(build));
        self
    }

    /// Builds the submenu used by the inline button and the overflow row.
    pub fn submenu(mut self, build: impl Fn() -> Menu + 'static) -> Self {
        self.submenu = Some(Rc::new(build));
        self
    }

    /// Disabled state (Gravity `button.props.disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Always render this action in the overflow menu (Gravity `collapsed`).
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Groups related rows in the overflow menu (Gravity `menu.group`).
    pub fn menu_group(mut self, group: impl Into<SharedString>) -> Self {
        self.menu_group = Some(group.into());
        self
    }

    /// The click handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    fn is_icon_only(&self) -> bool {
        self.button_content.is_none() && self.label.is_none() && self.icon.is_some()
    }
}

impl fmt::Debug for ActionsPanelAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ActionsPanelAction")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("icon", &self.icon)
            .field("view", &self.view)
            .field("disabled", &self.disabled)
            .field("collapsed", &self.collapsed)
            .finish_non_exhaustive()
    }
}

type ButtonContent = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type MenuItemBuilder = Rc<dyn Fn() -> MenuItem>;
type SubmenuBuilder = Rc<dyn Fn() -> Menu>;
type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A brand-coloured action bar with optional note, overflow menu and close button.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{ActionsPanel, ActionsPanelAction, IconName};
/// # fn build() -> impl gpui::IntoElement {
/// ActionsPanel::new("panel")
///     .note("3 items selected")
///     .action(ActionsPanelAction::new("delete").label("Delete").icon(IconName::TrashBin))
///     .on_close(|_event, _window, _cx| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct ActionsPanel {
    id: SharedString,
    actions: Vec<ActionsPanelAction>,
    note: Option<SharedString>,
    max_row_actions: Option<usize>,
    responsive: bool,
    on_close: Option<ClickHandler>,
}

impl ActionsPanel {
    /// An empty actions panel.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            actions: Vec::new(),
            note: None,
            max_row_actions: None,
            responsive: false,
            on_close: None,
        }
    }

    /// Replaces the list of actions.
    pub fn actions(mut self, actions: impl IntoIterator<Item = ActionsPanelAction>) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }

    /// Appends one action.
    pub fn action(mut self, action: ActionsPanelAction) -> Self {
        self.actions.push(action);
        self
    }

    /// The note rendered before the actions (Gravity `renderNote`), `subheader-2`/`light-primary`.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Caps the number of inline candidates (Gravity `maxRowActions`).
    pub fn max_row_actions(mut self, max: usize) -> Self {
        self.max_row_actions = Some(max);
        self
    }

    /// Fits complete buttons to the bar width and puts the rest in More. Uses Gravity's
    /// default cap of four unless [`Self::max_row_actions`] supplies a different cap.
    pub fn responsive(mut self, responsive: bool) -> Self {
        self.responsive = responsive;
        self
    }

    /// Adds the close button at the end of the bar (Gravity `onClose`).
    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// The Gravity white-on-brand focus ring (`--g-focus-outline-color: line-contrast-light`).
    fn contrast_focus_shadow(theme: &Theme) -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: theme.color.line_contrast_light.into(),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(2.0),
        }]
    }

    fn action_button(
        action: &ActionsPanelAction,
        theme: &Theme,
        gap: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let outlined = action.view == ActionView::Outlined;
        let contrast = action.view == ActionView::ContrastLight;
        let text_color: Hsla = match (action.view, action.disabled) {
            (ActionView::Outlined, true) => theme.color.text_light_secondary.into(),
            (_, true) => theme.color.text_light_hint.into(),
            (ActionView::ContrastLight, false) => theme.color.text_dark_primary.into(),
            (_, false) => theme.color.text_light_primary.into(),
        };
        let mut button = h_flex()
            .when(direction(cx).is_rtl(), |button| button.flex_row_reverse())
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .h(control_heights::M)
            .gap(gap)
            .rounded(theme.radius.m)
            .text_color(text_color)
            .font_family(theme.body_font())
            .text_size(theme.typography.body_1.font_size)
            .line_height(control_heights::M)
            .font_weight(theme.typography.body_1.font_weight)
            .when(outlined, |button| {
                button
                    .border_1()
                    .border_color(theme.color.line_contrast_light)
            })
            .when(action.disabled && outlined, |button| {
                button.bg(theme.color.base_contrast_light_simple_hover)
            })
            .when(contrast, |button| {
                button.bg(if action.disabled {
                    theme.color.base_contrast_light_accent_disabled
                } else {
                    theme.color.base_contrast_light
                })
            });

        if action.is_icon_only() {
            button = button.w(control_heights::M);
        } else {
            let border = if outlined { px(1.0) } else { Pixels::ZERO };
            button = button.px(spacing::X3 - px(1.0) - border);
        }
        if let Some(build) = action.button_content.as_ref() {
            return button.child(build(window, cx));
        }
        if let Some(icon) = action.icon {
            button = button.child(Icon::new(icon).size(px(16.0)).color(text_color));
        }
        if let Some(label) = action.label.as_ref() {
            button = button.child(
                div()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(label.clone()),
            );
        }
        button
    }

    fn note_label(note: SharedString, theme: &Theme) -> Div {
        div()
            .flex_shrink_0()
            .min_w(px(100.0))
            .overflow_hidden()
            .font_family(theme.body_font())
            .text_size(theme.typography.subheader_2.font_size)
            .line_height(theme.typography.subheader_2.line_height)
            .font_weight(theme.typography.subheader_2.font_weight)
            .text_color(theme.color.text_light_primary)
            .child(ellipsized_text(note))
    }

    fn render_action(
        &self,
        id: ElementId,
        action: &ActionsPanelAction,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
        gap: Pixels,
    ) -> AnyElement {
        let button = Self::action_button(action, theme, gap, window, cx).id(id.clone());
        if action.disabled {
            return button.cursor_default().into_any_element();
        }

        let (focus_handle, focused) = keyed_focus_handle(id, window, cx);
        let focus_shadow = Self::contrast_focus_shadow(theme);
        let hover_background = if action.view == ActionView::ContrastLight {
            theme.color.base_contrast_light_hover
        } else {
            theme.color.base_contrast_light_simple_hover
        };
        let mut button = button
            .hover(move |button| button.bg(hover_background))
            .cursor_pointer();
        if let Some(handler) = action.on_click.clone() {
            button = button.on_click(move |event, window, cx| handler(event, window, cx));
        }

        if let Some(build) = action.submenu.as_ref() {
            DropdownMenu::new(format!("{}-inline-{}", self.id, action.id))
                .menu(build().size(MenuSize::S))
                .trigger(button.when(focused, |button| button.shadow(focus_shadow)))
                .trigger_focus(focus_handle)
                .into_any_element()
        } else {
            button
                .track_focus(&focus_handle.tab_stop(true))
                .focus(move |button| button.shadow(focus_shadow.clone()))
                .into_any_element()
        }
    }

    fn split_actions(&self) -> (Vec<&ActionsPanelAction>, Vec<&ActionsPanelAction>) {
        let limit = self
            .max_row_actions
            .unwrap_or(if self.responsive { 4 } else { usize::MAX });
        let (mut inline, mut overflow) = (Vec::new(), Vec::new());
        for action in &self.actions {
            if action.collapsed || inline.len() >= limit {
                overflow.push(action);
            } else {
                inline.push(action);
            }
        }
        (inline, overflow)
    }

    fn action_id(&self, action: &ActionsPanelAction) -> ElementId {
        ElementId::Name(format!("{}-action-{}", self.id, action.id).into())
    }

    fn more_id(&self) -> ElementId {
        ElementId::Name(format!("{}-more", self.id).into())
    }

    fn overflow_menu(&self, overflow: &[&ActionsPanelAction]) -> Menu {
        let mut used_groups = HashSet::new();
        let mut menu = Menu::new(format!("{}-overflow-items", self.id)).size(MenuSize::S);
        let mut previous_grouped = false;
        for (index, action) in overflow.iter().enumerate() {
            let group = action.menu_group.as_ref();
            if group.is_some_and(|group| !used_groups.insert(group)) {
                continue;
            }
            if index > 0 && (previous_grouped || group.is_some()) {
                menu = menu.divider();
            }
            if let Some(group) = group {
                menu = menu.items(
                    overflow[index..]
                        .iter()
                        .filter(|action| action.menu_group.as_ref() == Some(group))
                        .map(|action| overflow_item(action)),
                );
            } else {
                menu = menu.item(overflow_item(action));
            }
            previous_grouped = group.is_some();
        }
        menu
    }

    fn render_bar(self, width: Option<Pixels>, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = cx.theme().clone();
        let rtl = direction(cx).is_rtl();
        let (mut inline, mut overflow) = self.split_actions();
        let note_width = width.and_then(|width| {
            self.note.as_ref().map(|note| {
                let trailing = if self.on_close.is_some() {
                    control_heights::M
                } else {
                    Pixels::ZERO
                };
                let room =
                    width - spacing::X5 * 2.0 - trailing - spacing::X10 - MORE_WIDTH - spacing::X2;
                measure(Self::note_label(note.clone(), &theme), window, cx).min(room.max(px(100.0)))
            })
        });
        // CollapseActions.scss uses two 4px margins per action and 8px end padding.
        let gap = if width.is_some() {
            spacing::X1
        } else {
            spacing::X2
        };
        let mut row_start = Pixels::ZERO;
        if let Some(width) = width {
            let close_width = if self.on_close.is_some() {
                control_heights::M
            } else {
                Pixels::ZERO
            };
            let note_space = note_width.map_or(Pixels::ZERO, |width| width + spacing::X10);
            let available = (width - spacing::X5 * 2.0 - close_width - note_space - spacing::X2)
                .max(MORE_WIDTH);
            let widths: Vec<_> = inline
                .iter()
                .map(|action| {
                    let button = Self::action_button(action, &theme, gap, window, cx);
                    measure(button, window, cx) + spacing::X2
                })
                .collect();
            let visible = visible_actions(&widths, available, !overflow.is_empty());
            let hidden = inline.split_off(visible);
            overflow.splice(0..0, hidden);
            if !overflow.is_empty() {
                row_start = row_start_with_more(&widths, visible, available);
            }
            self.keep_focus(&inline, &overflow, window, cx);
        }

        let mut bar = h_flex()
            .id(ElementId::Name(self.id.clone()))
            .when(rtl, |bar| bar.flex_row_reverse())
            .items_center()
            .w_full()
            .h(BAR_HEIGHT)
            .px(spacing::X5)
            .py(spacing::X1)
            .rounded(theme.radius.xl)
            .bg(theme.color.base_brand)
            .font_family(theme.body_font());

        if let Some(note) = self.note.as_ref() {
            let mut note = Self::note_label(note.clone(), &theme).when_else(
                rtl,
                |note| note.ml(spacing::X10).text_align(TextAlign::Right),
                |note| note.mr(spacing::X10),
            );
            if let Some(width) = note_width {
                note = note.w(width);
            }
            bar = bar.child(note);
        }

        let mut row = h_flex()
            .when(rtl, |row| row.flex_row_reverse())
            .flex_1()
            .min_w(px(0.0))
            .items_center();
        if width.is_some() {
            let (left, right) = if rtl {
                (spacing::X2, row_start)
            } else {
                (row_start, spacing::X2)
            };
            row = row.min_w(MORE_WIDTH + spacing::X2).pl(left).pr(right);
        } else {
            row = row.gap(spacing::X2);
        }
        for action in inline {
            let button =
                self.render_action(self.action_id(action), action, &theme, window, cx, gap);
            row = if width.is_some() {
                row.child(h_flex().flex_shrink_0().px(spacing::X1).child(button))
            } else {
                row.child(button)
            };
        }

        if !overflow.is_empty() {
            let action = ActionsPanelAction::new("more").icon(IconName::Ellipsis);
            let (focus, focused) = keyed_focus_handle(self.more_id(), window, cx);
            let hover = theme.color.base_contrast_light_simple_hover;
            let trigger = Self::action_button(&action, &theme, gap, window, cx)
                .when(focused, |button| {
                    button.shadow(Self::contrast_focus_shadow(&theme))
                })
                .hover(move |button| button.bg(hover))
                .cursor_pointer();
            let trigger = h_flex()
                .items_center()
                .justify_center()
                .w(MORE_WIDTH)
                .child(trigger);
            row = row.child(
                DropdownMenu::new(format!("{}-overflow", self.id))
                    .menu(self.overflow_menu(&overflow))
                    .trigger(trigger)
                    .trigger_focus(focus),
            );
        }
        bar = bar.child(row);

        if let Some(handler) = self.on_close.as_ref() {
            let handler = handler.clone();
            let close = ActionsPanelAction::new("close")
                .icon(IconName::Xmark)
                .on_click(move |event, window, cx| handler(event, window, cx));
            bar = bar.child(self.render_action(
                ElementId::Name(format!("{}-close", self.id).into()),
                &close,
                &theme,
                window,
                cx,
                gap,
            ));
        }

        bar.into_any_element()
    }

    fn keep_focus(
        &self,
        inline: &[&ActionsPanelAction],
        overflow: &[&ActionsPanelAction],
        window: &mut Window,
        cx: &mut App,
    ) {
        let (more, more_focused) = keyed_focus_handle(self.more_id(), window, cx);
        if overflow.is_empty() {
            if more_focused {
                if let Some(action) = inline.iter().rev().find(|action| !action.disabled) {
                    keyed_focus_handle(self.action_id(action), window, cx)
                        .0
                        .focus(window);
                }
            }
        } else if overflow.iter().any(|action| {
            !action.disabled && keyed_focus_handle(self.action_id(action), window, cx).1
        }) {
            more.focus(window);
        }
    }
}

fn overflow_item(action: &ActionsPanelAction) -> MenuItem {
    let mut item = action.menu_item.as_ref().map_or_else(
        || {
            let label = action.label.clone().unwrap_or_else(|| action.id.clone());
            let mut item = MenuItem::new(action.id.clone(), label).disabled(action.disabled);
            if let Some(icon) = action.icon {
                item = item.icon(icon);
            }
            if let Some(handler) = action.on_click.clone() {
                item = item.on_click(move |event, window, cx| handler(event, window, cx));
            }
            item
        },
        |build| build(),
    );
    if let Some(build) = action.submenu.as_ref() {
        item = item.submenu(build());
    }
    item
}

fn measure(element: Div, window: &mut Window, cx: &mut App) -> Pixels {
    element
        .into_any_element()
        .layout_as_root(
            size(AvailableSpace::MaxContent, AvailableSpace::MaxContent),
            window,
            cx,
        )
        .width
}

fn visible_actions(widths: &[Pixels], available: Pixels, already_overflowing: bool) -> usize {
    if !already_overflowing && row_width(widths) <= available {
        return widths.len();
    }
    let mut remaining = available - MORE_WIDTH;
    widths
        .iter()
        .take_while(|width| {
            remaining -= **width;
            remaining >= Pixels::ZERO
        })
        .count()
}

fn row_width(widths: &[Pixels]) -> Pixels {
    widths
        .iter()
        .copied()
        .fold(Pixels::ZERO, |left, right| left + right)
}

fn row_start_with_more(widths: &[Pixels], visible: usize, available: Pixels) -> Pixels {
    let container_width = row_width(widths).min(available - MORE_WIDTH);
    (container_width - row_width(&widths[..visible])).max(Pixels::ZERO)
}

impl fmt::Debug for ActionsPanel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ActionsPanel")
            .field("id", &self.id)
            .field("actions", &self.actions)
            .field("note", &self.note)
            .field("max_row_actions", &self.max_row_actions)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for ActionsPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.responsive {
            ResponsiveActionsPanel {
                id: self.id.clone(),
                panel: Some(self),
            }
            .into_any_element()
        } else {
            self.render_bar(None, window, cx)
        }
    }
}

struct ResponsiveActionsPanel {
    id: SharedString,
    panel: Option<ActionsPanel>,
}

impl IntoElement for ResponsiveActionsPanel {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for ResponsiveActionsPanel {
    type RequestLayoutState = ();
    type PrepaintState = AnyElement;

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::Name(self.id.clone()))
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style {
            size: size(relative(1.0).into(), BAR_HEIGHT.into()),
            ..Default::default()
        };
        style.min_size.width = px(200.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let panel = self.panel.take().unwrap();
        let mut bar = panel.render_bar(Some(bounds.size.width), window, cx);
        bar.prepaint_as_root(bounds.origin, bounds.size.into(), window, cx);
        bar
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        bar: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        bar.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapsed_actions_always_overflow() {
        let panel = ActionsPanel::new("panel")
            .max_row_actions(1)
            .action(ActionsPanelAction::new("a").label("A"))
            .action(ActionsPanelAction::new("b").label("B"))
            .action(ActionsPanelAction::new("c").label("C").collapsed(true));
        let (inline, overflow) = panel.split_actions();
        assert_eq!(
            inline
                .iter()
                .map(|action| action.id.as_ref())
                .collect::<Vec<_>>(),
            ["a"]
        );
        assert_eq!(
            overflow
                .iter()
                .map(|action| action.id.as_ref())
                .collect::<Vec<_>>(),
            ["b", "c"]
        );
    }

    #[test]
    fn fitting_reserves_more_only_when_it_is_needed() {
        let widths = [px(60.0), px(80.0), px(60.0)];
        assert_eq!(visible_actions(&widths, px(200.0), false), 3);
        assert_eq!(visible_actions(&widths, px(199.0), false), 2);
        assert_eq!(visible_actions(&widths, px(200.0), true), 2);
        assert_eq!(visible_actions(&widths, px(91.0), true), 0);
        assert_eq!(row_start_with_more(&widths, 2, px(199.0)), px(27.0));
        assert_eq!(row_start_with_more(&[], 0, px(100.0)), Pixels::ZERO);
    }

    #[test]
    fn responsive_default_keeps_four_candidates() {
        let actions = (0..6).map(|index| ActionsPanelAction::new(index.to_string()));
        let panel = ActionsPanel::new("panel").actions(actions).responsive(true);
        assert_eq!(panel.split_actions().0.len(), 4);
    }

    #[test]
    fn icon_only_detection() {
        assert!(
            ActionsPanelAction::new("a")
                .icon(IconName::Copy)
                .is_icon_only()
        );
        assert!(
            !ActionsPanelAction::new("a")
                .icon(IconName::Copy)
                .label("Copy")
                .is_icon_only()
        );
    }
}
