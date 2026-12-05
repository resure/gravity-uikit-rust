//! Gravity [`Accordion`] — vertically stacked disclosure sections in one bordered container.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 (`Accordion/Accordion.tsx`,
//! `Accordion/AccordionItem/AccordionItem.tsx`,
//! `Accordion/AccordionSummary/AccordionSummary.tsx`, `Accordion/Accordion.scss`,
//! `AccordionItem.scss`, `AccordionSummary.scss` and `Accordion/types.ts`).
//!
//! The accordion is a controlled component: pass the list of expanded item keys and update it in
//! [`Accordion::on_change`]. Single-open (default) and `multiple` modes are supported, as are the
//! `solid`/`top-bottom` views, `m`/`l`/`xl` sizes and start/end arrow positions. Every summary is a
//! focusable trigger; Arrow Up/Down and Home/End move focus between summaries exactly like
//! `AccordionSummaryContent`'s keyboard handler on the web.
//!
//! # Deviations from the web component
//!
//! * Controlled only: `defaultValue` is not implemented (the web component falls back to internal
//!   state); the caller owns the expanded-key list.
//! * `Accordion.Item` is data ([`AccordionItem`]) rather than a child element, because the
//!   accordion has to know every item to implement single-open mode and keyboard navigation.
//! * The `Accordion.Summary` render-prop (fully custom summary) is not ported; the built-in
//!   summary supports a title, an optional description and an optional icon, which covers the
//!   common Gravity usage. Use [`Disclosure`](crate::Disclosure) for a fully custom trigger.
//! * The disclosure expand/collapse opacity animation is omitted (no GPUI transitions).
//! * `aria-*` semantics (region/heading roles/levels) are not exposed; the trigger row is a
//!   focusable button-like element with Enter/Space activation.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FocusHandle, IntoElement, KeyDownEvent, ParentElement, Pixels,
    RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, TextMetrics, Theme, control_heights, spacing};
use crate::typography::TextStyled as _;

/// Size of an [`Accordion`], mirroring Gravity's `size` prop.
///
/// The summary uses `subheader-1` (13px/18px semibold) for `m` and `subheader-2`
/// (15px/20px semibold) for `l`/`xl` (`AccordionSummary.scss`); the paddings and container radius
/// also come from that file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AccordionSize {
    /// `g-accordion_size_m` — 28px summary. The default.
    #[default]
    M,
    /// `g-accordion_size_l` — 36px summary.
    L,
    /// `g-accordion_size_xl` — 44px summary.
    Xl,
}

impl AccordionSize {
    /// All sizes, in Gravity's order.
    pub const ALL: [AccordionSize; 3] = [Self::M, Self::L, Self::Xl];

    /// The Gravity CSS name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// Typography of the summary trigger (`text-subheader-1` / `text-subheader-2`).
    pub fn summary_metrics(self, theme: &Theme) -> TextMetrics {
        match self {
            Self::M => theme.typography.subheader_1,
            Self::L | Self::Xl => theme.typography.subheader_2,
        }
    }

    /// Padding of the summary trigger (`AccordionSummary.scss`).
    pub fn summary_padding(self) -> (Pixels, Pixels) {
        match self {
            Self::M => (px(5.0), spacing::X2),
            Self::L => (spacing::X2, spacing::X3),
            Self::Xl => (spacing::X3, spacing::X3),
        }
    }

    /// Padding of the details block: `(top, inline, bottom)` (`AccordionItem.scss`).
    pub fn details_padding(self) -> (Pixels, Pixels, Pixels) {
        match self {
            Self::M => (spacing::HALF, spacing::X2, spacing::X2),
            Self::L => (spacing::HALF, spacing::X3, spacing::X3),
            Self::Xl => (px(0.0), spacing::X3, spacing::X3),
        }
    }

    /// Container corner radius (`Accordion.scss`).
    pub fn radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
    }

    /// Size of the arrow toggle glyph (`ComponentSizeToIconSizeMap` in `DisclosureSummary.tsx`).
    pub fn arrow_size(self) -> Pixels {
        match self {
            Self::M => px(14.0),
            Self::L => px(16.0),
            Self::Xl => px(20.0),
        }
    }

    /// The minimum height of a summary row, used so the arrow aligns like the web version.
    pub fn summary_height(self) -> Pixels {
        match self {
            Self::M => control_heights::M,
            Self::L => control_heights::L,
            Self::Xl => control_heights::XL,
        }
    }
}

/// Visual style of an [`Accordion`], mirroring Gravity's `view` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AccordionView {
    /// Bordered, rounded box around all items (`g-accordion_view_solid`). The default.
    #[default]
    Solid,
    /// Only the top and bottom borders are kept (`g-accordion_view_top-bottom`).
    TopBottom,
}

impl AccordionView {
    /// The Gravity CSS name, e.g. `"top-bottom"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::TopBottom => "top-bottom",
        }
    }
}

/// Position of the arrow toggle inside an accordion summary, mirroring Gravity's
/// `arrowPosition` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AccordionArrowPosition {
    /// Arrow before the summary content (`g-disclosure__trigger_arrow_start`).
    Start,
    /// Arrow after the summary content; it is pushed to the far end of the row
    /// (`g-accordion-summary_arrow_position_end`). The default, like the web accordion.
    #[default]
    End,
}

impl AccordionArrowPosition {
    /// The Gravity CSS suffix, e.g. `"end"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// One item of an [`Accordion`]: a summary (`title`, optional `description` and `icon`) and the
/// details children revealed while the item is expanded.
///
/// This mirrors `AccordionItem` from `AccordionItem/AccordionItem.tsx`, with the summary expanded
/// into the fields the built-in [`Accordion`] summary renders.
pub struct AccordionItem {
    id: SharedString,
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    disabled: bool,
    details: Vec<AnyElement>,
}

impl AccordionItem {
    /// An item keyed by `id` with a plain text summary.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            icon: None,
            disabled: false,
            details: Vec::new(),
        }
    }

    /// A secondary description rendered under the title in the summary.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A Gravity icon rendered before the title in the summary.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Disabled item: grey background, hint-coloured summary and no interaction
    /// (`g-accordion-item_disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// One details child, rendered while the item is expanded.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.details.push(child.into_any_element());
        self
    }

    /// Several details children, rendered while the item is expanded.
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.details
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// The item key (Gravity's `value`).
    pub fn id(&self) -> &SharedString {
        &self.id
    }
}

impl std::fmt::Debug for AccordionItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AccordionItem")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("icon", &self.icon)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

type ChangeHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App) + 'static>;

/// A Gravity accordion.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::prelude::*;
/// # use gravity_uikit::{Accordion, AccordionItem};
/// # fn build(expanded: Vec<gpui::SharedString>) -> impl gpui::IntoElement {
/// Accordion::new("settings")
///     .expanded(expanded)
///     .item(AccordionItem::new("general", "General").child("General settings"))
///     .item(AccordionItem::new("advanced", "Advanced").child("Advanced settings"))
///     .on_change(|_, _, _| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct Accordion {
    id: SharedString,
    items: Vec<AccordionItem>,
    expanded: Vec<SharedString>,
    multiple: bool,
    size: AccordionSize,
    view: AccordionView,
    arrow_position: AccordionArrowPosition,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl Accordion {
    /// An accordion with `id` (used to build unique element/focus ids).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            expanded: Vec::new(),
            multiple: false,
            size: AccordionSize::M,
            view: AccordionView::Solid,
            arrow_position: AccordionArrowPosition::End,
            disabled: false,
            on_change: None,
        }
    }

    /// Add one item.
    pub fn item(mut self, item: AccordionItem) -> Self {
        self.items.push(item);
        self
    }

    /// Add several items.
    pub fn items(mut self, items: impl IntoIterator<Item = AccordionItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// The keys of the expanded items (controlled; Gravity's `value`).
    pub fn expanded(mut self, expanded: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.expanded = expanded.into_iter().map(Into::into).collect();
        self
    }

    /// Allow several items to be expanded at once (Gravity's `multiple`). When `false` (the
    /// default) expanding an item collapses the previously expanded one.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// The size of the accordion (default [`AccordionSize::M`]).
    pub fn size(mut self, size: AccordionSize) -> Self {
        self.size = size;
        self
    }

    /// The visual style (default [`AccordionView::Solid`]).
    pub fn view(mut self, view: AccordionView) -> Self {
        self.view = view;
        self
    }

    /// Where the arrow toggle sits in the summary (default [`AccordionArrowPosition::End`]).
    pub fn arrow_position(mut self, arrow_position: AccordionArrowPosition) -> Self {
        self.arrow_position = arrow_position;
        self
    }

    /// Disable the whole accordion.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the next list of expanded keys whenever an item is toggled.
    pub fn on_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    fn toggle_key(
        expanded: &[SharedString],
        key: &SharedString,
        multiple: bool,
    ) -> Vec<SharedString> {
        if multiple {
            let mut next: Vec<SharedString> = expanded.to_vec();
            if next.iter().any(|value| value == key) {
                next.retain(|value| value != key);
            } else {
                next.push(key.clone());
            }
            next
        } else if expanded.iter().any(|value| value == key) {
            // Single mode is scalar on the web (`items: string | null`): clicking the expanded
            // item collapses it back to `null`, i.e. an empty list.
            Vec::new()
        } else {
            vec![key.clone()]
        }
    }
}

impl std::fmt::Debug for Accordion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Accordion")
            .field("id", &self.id)
            .field(
                "items",
                &self.items.iter().map(AccordionItem::id).collect::<Vec<_>>(),
            )
            .field("expanded", &self.expanded)
            .field("multiple", &self.multiple)
            .field("size", &self.size)
            .field("view", &self.view)
            .field("arrow_position", &self.arrow_position)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            items,
            expanded,
            multiple,
            size,
            view,
            arrow_position,
            disabled,
            on_change,
        } = self;

        // Cloned so the focus handles below can borrow `cx` mutably while the theme is still used.
        let theme = cx.theme().clone();
        let summary_metrics = size.summary_metrics(&theme);
        let (pad_block, pad_inline) = size.summary_padding();
        let (details_top, details_inline, details_bottom) = size.details_padding();
        let radius = size.radius(&theme);
        let line_color = theme.color.line_generic;
        let focus_ring = theme.shadows.focus_ring.clone();
        let text_primary = theme.color.text_primary;
        let text_secondary = theme.color.text_secondary;
        let text_hint = theme.color.text_hint;
        let disabled_bg = theme.color.base_generic_accent_disabled;
        let body_metrics = theme.typography.body_1;
        let arrow_size = size.arrow_size();
        let summary_height = size.summary_height();

        // Focus handles for the keyboard navigation between summaries (`AccordionSummaryContent`
        // ArrowUp/ArrowDown/Home/End behaviour on the web).
        let focus_handles: Vec<Option<FocusHandle>> = items
            .iter()
            .map(|item| {
                if disabled || item.disabled {
                    None
                } else {
                    Some(
                        keyed_focus_handle(
                            ElementId::Name(format!("{id}-item-{}", item.id).into()),
                            window,
                            cx,
                        )
                        .0,
                    )
                }
            })
            .collect();

        let mut root = v_flex();
        for (index, item) in items.into_iter().enumerate() {
            let AccordionItem {
                id: item_id,
                title,
                description,
                icon,
                disabled: item_disabled,
                details,
            } = item;
            let item_disabled = disabled || item_disabled;
            let is_expanded = expanded.iter().any(|value| value == &item_id);
            let handle = focus_handles.get(index).cloned().flatten();
            let trigger_id = ElementId::Name(format!("{id}-item-{item_id}").into());
            let focus_ring = focus_ring.clone();

            let arrow = move || {
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .child(
                        Icon::new(if is_expanded {
                            IconName::ChevronUp
                        } else {
                            IconName::ChevronDown
                        })
                        .size(arrow_size),
                    )
            };

            // `AccordionSummary.tsx` renders the summary content inside a heading wrapper; the
            // built-in summary is a title row, optionally preceded by an icon, with an optional
            // secondary description below it.
            let mut content = v_flex();
            let mut title_row = h_flex().items_center().gap(spacing::X2);
            if let Some(icon) = icon {
                title_row = title_row.child(Icon::new(icon).size_16());
            }
            title_row = title_row.child(div().child(title));
            content = content.child(title_row);
            if let Some(description) = description {
                content = content.child(
                    div()
                        .text_metrics(body_metrics, &theme)
                        .text_color(if item_disabled {
                            text_hint
                        } else {
                            text_secondary
                        })
                        .child(description),
                );
            }

            let mut trigger = div()
                .id(trigger_id)
                .flex()
                .flex_row()
                .items_center()
                .gap(spacing::X2)
                .min_h(summary_height)
                .py(pad_block)
                .px(pad_inline)
                .rounded(px(2.0))
                .text_metrics(summary_metrics, &theme)
                .text_color(if item_disabled {
                    text_hint
                } else {
                    text_primary
                });
            if arrow_position == AccordionArrowPosition::Start {
                trigger = trigger.child(arrow()).child(content);
            } else {
                // `g-accordion-summary_arrow_position_end` spreads the row: content left, arrow
                // right, the full width of the accordion.
                trigger = trigger
                    .justify_between()
                    .w_full()
                    .child(content)
                    .child(arrow());
            }

            if !item_disabled {
                let handler = on_change.clone();
                let expanded_snapshot = expanded.clone();
                let toggle_id = item_id.clone();
                if let Some(handle) = handle.as_ref() {
                    trigger = trigger.track_focus(handle);
                }
                trigger = trigger
                    .cursor_pointer()
                    .on_click(move |_, window, cx| {
                        if let Some(handler) = handler.as_ref() {
                            let next =
                                Accordion::toggle_key(&expanded_snapshot, &toggle_id, multiple);
                            handler(&next, window, cx);
                        }
                    })
                    .focus(move |style| style.shadow(focus_ring.clone()));
                if let Some(focus_handle) = handle {
                    let handles = focus_handles.clone();
                    trigger = trigger.on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let enabled: Vec<FocusHandle> = handles.iter().flatten().cloned().collect();
                        let current_index = enabled
                            .iter()
                            .position(|handle| handle == &focus_handle)
                            .unwrap_or(0);
                        let target = match event.keystroke.key.as_str() {
                            "down" => Some((current_index + 1) % enabled.len()),
                            "up" => Some((current_index + enabled.len() - 1) % enabled.len()),
                            "home" => Some(0),
                            "end" => Some(enabled.len() - 1),
                            _ => None,
                        };
                        if let Some(target) = target {
                            cx.stop_propagation();
                            window.focus(&enabled[target]);
                        }
                    });
                }
            }

            let mut item_root = v_flex();
            if index > 0 {
                item_root = item_root.border_t_1().border_color(line_color);
            }
            if item_disabled {
                item_root = item_root.bg(disabled_bg);
            }
            item_root = item_root.child(trigger);
            if is_expanded {
                item_root = item_root.child(
                    v_flex()
                        .pt(details_top)
                        .pb(details_bottom)
                        .px(details_inline)
                        .text_metrics(body_metrics, &theme)
                        .text_color(text_primary)
                        .children(details),
                );
            }
            root = root.child(item_root);
        }

        // `.g-accordion`: 1px generic border and a size-dependent radius; the `top-bottom` view
        // drops the radius and the inline borders.
        let mut container = root
            .border_1()
            .border_color(line_color)
            .bg(theme.color.base_background);
        if view == AccordionView::Solid {
            container = container.rounded(radius);
        } else {
            container = container.border_l_0().border_r_0();
        }
        container
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_have_css_names_and_metrics() {
        assert_eq!(
            AccordionSize::ALL.map(AccordionSize::name),
            ["m", "l", "xl"]
        );
        assert_eq!(AccordionView::Solid.name(), "solid");
        assert_eq!(AccordionView::TopBottom.name(), "top-bottom");
        assert_eq!(AccordionArrowPosition::End.name(), "end");
        let theme = Theme::light();
        assert_eq!(AccordionSize::M.summary_metrics(&theme).font_size, px(13.0));
        assert_eq!(AccordionSize::L.summary_metrics(&theme).font_size, px(15.0));
        assert_eq!(AccordionSize::M.summary_padding(), (px(5.0), px(8.0)));
    }

    #[test]
    fn single_open_mode_replaces_the_expanded_key() {
        let first: SharedString = "first".into();
        let second: SharedString = "second".into();
        let next = Accordion::toggle_key(&[first.clone()], &second, false);
        assert_eq!(next, vec![second]);
        let next = Accordion::toggle_key(&[first.clone(), "x".into()], &first, false);
        assert!(next.is_empty());
    }

    #[test]
    fn multiple_mode_adds_and_removes_keys() {
        let first: SharedString = "first".into();
        let second: SharedString = "second".into();
        let next = Accordion::toggle_key(&[first.clone()], &second, true);
        assert_eq!(next, vec![first.clone(), second.clone()]);
        let next = Accordion::toggle_key(&next, &first, true);
        assert_eq!(next, vec![second]);
    }
}
