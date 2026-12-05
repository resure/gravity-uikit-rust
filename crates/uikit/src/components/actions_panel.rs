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
//! ## Desktop simplifications (deviations)
//!
//! * The web bar measures its own width (`useCollapseActions`) and moves the buttons that do not
//!   fit into a dropdown `Menu`. GPUI cannot measure the raw children before layout, so this port
//!   collapses deterministically: `max_row_actions` caps the inline buttons, every action marked
//!   `collapsed` always goes to the overflow menu, and the rest overflow when the cap is reached.
//! * The overflow menu is an inline absolutely positioned panel inside the bar (same surface
//!   tokens as a Gravity popup: `base-float`, `shadows.popup`, 1px `line-generic`). `components/
//!   popup.rs`/`menu.rs` are owned by another agent; switching to the real `Menu` later only means
//!   rendering the overflow items with it. There is no submenu support and no group dividers yet.
//! * The action buttons are composed here instead of using [`crate::Button`], because Gravity's
//!   white-on-brand overrides rely on CSS custom properties that GPUI's builder API cannot
//!   override per instance; the metrics are the `m` button metrics from `ButtonSize`.
//! * No `aria-*`/`data-qa` attributes; `i18n` defaults are the English strings from `en.json`.

use std::fmt;
use std::rc::Rc;

use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, ElementId, Hsla, IntoElement, RenderOnce, SharedString,
    Styled, Window, div, point, prelude::*, px,
};

use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, control_heights, spacing};

/// One action of an [`ActionsPanel`] (Gravity `ActionsPanelItem`).
///
/// The web item carries both a `button` config and a `menu` config; the desktop port keeps one
/// label/icon per action and uses the same rendering in the bar and in the overflow menu.
#[derive(Clone)]
pub struct ActionsPanelAction {
    id: SharedString,
    label: Option<SharedString>,
    icon: Option<IconName>,
    disabled: bool,
    collapsed: bool,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
}

impl ActionsPanelAction {
    /// An action with `id`; give it a label and/or an icon.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icon: None,
            disabled: false,
            collapsed: false,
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

    /// The click handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    fn is_icon_only(&self) -> bool {
        self.label.is_none() && self.icon.is_some()
    }
}

impl fmt::Debug for ActionsPanelAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ActionsPanelAction")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("icon", &self.icon)
            .field("disabled", &self.disabled)
            .field("collapsed", &self.collapsed)
            .finish_non_exhaustive()
    }
}

/// The open state of the overflow menu (window-keyed, so the panel stays a `RenderOnce`).
#[derive(Debug, Default)]
struct OverflowState {
    open: bool,
}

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

    /// Caps the number of inline actions; the rest go to the overflow menu (Gravity
    /// `maxRowActions`, which the web component otherwise measures automatically).
    pub fn max_row_actions(mut self, max: usize) -> Self {
        self.max_row_actions = Some(max);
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

    /// One white-on-brand action button (the SCSS `#{$button}:is(flat, outlined)` overrides).
    fn render_action(
        id: ElementId,
        action: &ActionsPanelAction,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (focus_handle, _) = keyed_focus_handle(id.clone(), window, cx);
        let text_color: Hsla = if action.disabled {
            theme.color.text_light_hint.into()
        } else {
            theme.color.text_light_primary.into()
        };
        let hover_background = theme.color.base_contrast_light_simple_hover;
        let focus_shadow = Self::contrast_focus_shadow(theme);
        let icon_size = px(16.0);

        let mut button = div()
            .id(id)
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .h(control_heights::M)
            .gap(spacing::X2)
            .rounded(theme.radius.m)
            .text_color(text_color)
            .font_family(theme.font_sans)
            .text_size(theme.typography.body_1.font_size)
            .line_height(control_heights::M)
            .font_weight(theme.typography.body_1.font_weight)
            .track_focus(&focus_handle)
            .focus(move |button| button.shadow(focus_shadow.clone()));

        if action.is_icon_only() {
            button = button.w(control_heights::M);
        } else {
            button = button.px(spacing::X3 - px(1.0));
        }

        if action.disabled {
            button = button.cursor_default();
        } else {
            let handler = action.on_click.clone();
            button = button
                .cursor_pointer()
                .hover(move |button| button.bg(hover_background))
                .on_click(move |event: &ClickEvent, window, cx| {
                    if let Some(handler) = &handler {
                        handler(event, window, cx);
                    }
                });
        }

        if let Some(icon) = action.icon {
            button = button.child(Icon::new(icon).size(icon_size).color(text_color));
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
        button.into_any_element()
    }

    /// One row of the overflow menu.
    fn render_overflow_item(
        panel_id: &SharedString,
        action: &ActionsPanelAction,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
        state: &gpui::Entity<OverflowState>,
    ) -> AnyElement {
        let element_id = ElementId::Name(format!("{panel_id}-overflow-{}", action.id).into());
        let (focus_handle, _) = keyed_focus_handle(element_id.clone(), window, cx);
        let focus_ring = theme.shadows.focus_ring.clone();
        let hover_background = theme.color.base_simple_hover;
        let text_color: Hsla = if action.disabled {
            theme.color.text_hint.into()
        } else {
            theme.color.text_primary.into()
        };

        let mut item = h_flex()
            .id(element_id)
            .items_center()
            .gap(spacing::X2)
            .h(control_heights::M)
            .px(spacing::X2)
            .mx(spacing::X1)
            .rounded(theme.radius.s)
            .text_color(text_color)
            .font_family(theme.font_sans)
            .text_size(theme.typography.body_1.font_size)
            .line_height(theme.typography.body_1.line_height)
            .track_focus(&focus_handle)
            .focus(move |item| item.shadow(focus_ring.clone()));

        if action.disabled {
            item = item.cursor_default();
        } else {
            let handler = action.on_click.clone();
            let state_click = state.clone();
            item = item
                .cursor_pointer()
                .hover(move |item| item.bg(hover_background))
                .on_click(move |event: &ClickEvent, window, cx| {
                    if let Some(handler) = &handler {
                        handler(event, window, cx);
                    }
                    state_click.update(cx, |state, cx| {
                        state.open = false;
                        cx.notify();
                    });
                });
        }

        if let Some(icon) = action.icon {
            item = item.child(Icon::new(icon).size(px(16.0)));
        }
        if let Some(label) = action.label.as_ref() {
            item = item.child(div().flex_1().text_ellipsis().child(label.clone()));
        } else {
            item = item.child(div().flex_1().child(action.id.clone()));
        }
        item.into_any_element()
    }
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
        let theme = cx.theme().clone();
        let state_id = ElementId::Name(format!("{}-overflow", self.id).into());
        let state = window.use_keyed_state(state_id, cx, |_, _| OverflowState::default());
        let overflow_open = state.read(cx).open;

        // Split the actions into the inline row and the overflow menu. `collapsed` actions are
        // always in the menu; `max_row_actions` moves the remaining tail there as well.
        let mut inline: Vec<&ActionsPanelAction> = Vec::new();
        let mut overflow: Vec<&ActionsPanelAction> = Vec::new();
        let limit = self.max_row_actions.unwrap_or(usize::MAX);
        for action in &self.actions {
            if action.collapsed {
                overflow.push(action);
            } else if inline.len() < limit {
                inline.push(action);
            } else {
                overflow.push(action);
            }
        }

        let mut bar = h_flex()
            .id(ElementId::Name(self.id.clone()))
            .items_center()
            .w_full()
            .h(px(52.0))
            .px(spacing::X5)
            .py(spacing::X1)
            .rounded(theme.radius.xl)
            .bg(theme.color.base_brand)
            .font_family(theme.font_sans);

        if let Some(note) = self.note.as_ref() {
            bar = bar.child(
                div()
                    .flex_shrink_0()
                    .min_w(px(100.0))
                    .mr(spacing::X10)
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(theme.typography.subheader_2.font_size)
                    .line_height(theme.typography.subheader_2.line_height)
                    .font_weight(theme.typography.subheader_2.font_weight)
                    .text_color(theme.color.text_light_primary)
                    .child(note.clone()),
            );
        }

        // The action row: a relative container so the overflow menu can be positioned under the
        // "…" button.
        let mut actions_row = h_flex().flex_1().items_center().gap(spacing::X2).relative();
        for action in inline {
            let element_id = ElementId::Name(format!("{}-action-{}", self.id, action.id).into());
            actions_row = actions_row.child(Self::render_action(
                element_id,
                action,
                &theme,
                window,
                cx,
            ));
        }
        if !overflow.is_empty() {
            let more_id = ElementId::Name(format!("{}-more", self.id).into());
            let (more_focus_handle, _) = keyed_focus_handle(more_id.clone(), window, cx);
            let focus_shadow = Self::contrast_focus_shadow(&theme);
            let hover_background = theme.color.base_contrast_light_simple_hover;
            let state_toggle = state.clone();
            let toggled_open = !overflow_open;

            let more_button = div()
                .id(more_id)
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .w(control_heights::M)
                .h(control_heights::M)
                .rounded(theme.radius.m)
                .cursor_pointer()
                .text_color(theme.color.text_light_primary)
                .track_focus(&more_focus_handle)
                .focus(move |button| button.shadow(focus_shadow.clone()))
                .hover(move |button| button.bg(hover_background))
                .on_click(move |_event: &ClickEvent, _window, cx| {
                    state_toggle.update(cx, |state, cx| {
                        state.open = toggled_open;
                        cx.notify();
                    });
                })
                .child(Icon::new(IconName::Ellipsis).size(px(16.0)));

            actions_row = actions_row.child(more_button);

            if overflow_open {
                let mut menu = v_flex()
                    .absolute()
                    .top(control_heights::M + px(4.0))
                    .left(px(0.0))
                    .w(px(220.0))
                    .p(spacing::X1)
                    .rounded(theme.radius.m)
                    .border_1()
                    .border_color(theme.color.line_generic)
                    .bg(theme.color.base_float)
                    .shadow(theme.shadows.popup.clone());
                for action in overflow {
                    menu = menu.child(Self::render_overflow_item(
                        &self.id,
                        action,
                        &theme,
                        window,
                        cx,
                        &state,
                    ));
                }
                actions_row = actions_row.child(menu);
            }
        }

        bar = bar.child(actions_row);

        if let Some(on_close) = self.on_close.clone() {
            let close_id = ElementId::Name(format!("{}-close", self.id).into());
            let (close_focus_handle, _) = keyed_focus_handle(close_id.clone(), window, cx);
            let focus_shadow = Self::contrast_focus_shadow(&theme);
            let hover_background = theme.color.base_contrast_light_simple_hover;
            bar = bar.child(
                div()
                    .id(close_id)
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .ml_auto()
                    .w(control_heights::M)
                    .h(control_heights::M)
                    .rounded(theme.radius.m)
                    .cursor_pointer()
                    .text_color(theme.color.text_light_primary)
                    .track_focus(&close_focus_handle)
                    .focus(move |button| button.shadow(focus_shadow.clone()))
                    .hover(move |button| button.bg(hover_background))
                    .on_click(move |event: &ClickEvent, window, cx| on_close(event, window, cx))
                    .child(Icon::new(IconName::Xmark).size(px(16.0))),
            );
        }

        bar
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
        // Re-run the split logic the renderer uses.
        let mut inline = Vec::new();
        let mut overflow = Vec::new();
        let limit = panel.max_row_actions.unwrap();
        for action in &panel.actions {
            if action.collapsed {
                overflow.push(action.id.clone());
            } else if inline.len() < limit {
                inline.push(action.id.clone());
            } else {
                overflow.push(action.id.clone());
            }
        }
        assert_eq!(inline, vec![SharedString::from("a")]);
        assert_eq!(
            overflow,
            vec![SharedString::from("b"), SharedString::from("c")]
        );
    }

    #[test]
    fn icon_only_detection() {
        assert!(ActionsPanelAction::new("a").icon(IconName::Copy).is_icon_only());
        assert!(!ActionsPanelAction::new("a")
            .icon(IconName::Copy)
            .label("Copy")
            .is_icon_only());
    }
}
