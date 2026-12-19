//! Gravity [`Accordion`] — vertically stacked disclosure sections in one bordered container.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 (`Accordion/Accordion.tsx`,
//! `Accordion/AccordionItem/AccordionItem.tsx`,
//! `Accordion/AccordionSummary/AccordionSummary.tsx`, `Accordion/Accordion.scss`,
//! `AccordionItem.scss`, `AccordionSummary.scss` and `Accordion/types.ts`).
//!
//! Pass expanded keys and update them in [`Accordion::on_change`], or let [`Accordion::default_expanded`]
//! manage the keys internally. Single-open (default) and `multiple` modes are supported, as are the
//! `solid`/`top-bottom` views, `m`/`l`/`xl` sizes and start/end arrow positions. Every summary is a
//! focusable trigger; Arrow Up/Down and Home/End move focus between summaries exactly like
//! `AccordionSummaryContent`'s keyboard handler on the web.
//!
//! # Deviations from the web component
//!
//! * `Accordion.Item` is data ([`AccordionItem`]) rather than a child element, because the
//!   accordion has to know every item to implement single-open mode and keyboard navigation.
//! * A custom summary supplies the full visual content while the accordion owns focus and activation.
//! * Details appear and disappear immediately, matching the overrides in `Accordion.scss`.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FocusHandle, IntoElement, KeyDownEvent, ParentElement, Pixels,
    RenderOnce, SharedString, Styled, TextAlign, Window, canvas, div, prelude::*, px,
};

use crate::components::arrow_toggle::animated_expand_chevron;
use crate::icons::{Icon, IconName};
use crate::styling::{
    h_flex, keyboard_focus_ring, keyboard_focus_visible, keyed_focus_handle, v_flex,
};
use crate::theme::{ActiveTheme, TextMetrics, Theme, control_heights, direction, spacing};
use crate::typography::TextStyled as _;
use gpui_base::A11yDisabledExt;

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
    keep_mounted: bool,
    custom_summary: Option<AnyElement>,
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
            keep_mounted: false,
            custom_summary: None,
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

    pub fn keep_mounted(mut self, keep_mounted: bool) -> Self {
        self.keep_mounted = keep_mounted;
        self
    }

    /// Replace the default summary with custom visuals. The accordion owns focus and activation.
    pub fn custom_summary(mut self, summary: impl IntoElement) -> Self {
        self.custom_summary = Some(summary.into_any_element());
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
            .field("keep_mounted", &self.keep_mounted)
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
    expanded: Option<Vec<SharedString>>,
    default_expanded: Vec<SharedString>,
    accessibility_label: SharedString,
    heading_level: usize,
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
            expanded: None,
            default_expanded: Vec::new(),
            accessibility_label: "Accordion".into(),
            heading_level: 3,
            multiple: false,
            size: AccordionSize::M,
            view: AccordionView::Solid,
            arrow_position: AccordionArrowPosition::End,
            disabled: false,
            on_change: None,
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = label.into();
        self
    }

    pub fn heading_level(mut self, level: usize) -> Self {
        self.heading_level = level.max(1);
        self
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
        self.expanded = Some(expanded.into_iter().map(Into::into).collect());
        self
    }

    pub fn default_expanded(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_expanded = keys.into_iter().map(Into::into).collect();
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
            default_expanded,
            accessibility_label,
            heading_level,
            multiple,
            size,
            view,
            arrow_position,
            disabled,
            on_change,
        } = self;

        let state = expanded.is_none().then(|| {
            window.use_keyed_state(
                ElementId::Name(format!("{id}-expanded").into()),
                cx,
                |_, _| default_expanded,
            )
        });
        let expanded = Rc::new(
            expanded
                .or_else(|| state.as_ref().map(|state| state.read(cx).clone()))
                .unwrap_or_default(),
        );

        // Cloned so the focus handles below can borrow `cx` mutably while the theme is still used.
        let theme = cx.theme().clone();
        let rtl = direction(cx).is_rtl();
        let summary_metrics = size.summary_metrics(&theme);
        let (pad_block, pad_inline) = size.summary_padding();
        let (details_top, details_inline, details_bottom) = size.details_padding();
        let radius = size.radius(&theme);
        let line_color = theme.color.line_generic;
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
                        .0
                        .tab_stop(true),
                    )
                }
            })
            .collect();

        let enabled = Rc::new(focus_handles.iter().flatten().cloned().collect::<Vec<_>>());
        let focused_item = focus_handles.iter().position(|focus| {
            focus
                .as_ref()
                .is_some_and(|focus| keyboard_focus_visible(focus, window, cx))
        });
        let latest_focus = window.use_keyed_state(
            ElementId::Name(format!("{id}-summary-focus").into()),
            cx,
            |_, _| None,
        );
        let reveal = latest_focus.update(cx, |previous, _| {
            let previous = std::mem::replace(previous, focused_item);
            focused_item.filter(|_| previous != focused_item)
        });
        let mut root = v_flex()
            .id(id.clone())
            .role(gpui::Role::Region)
            .aria_label(accessibility_label);
        let mut enabled_index = 0;
        let expanded_set =
            (expanded.len() > 1).then(|| expanded.iter().collect::<std::collections::HashSet<_>>());
        for (index, item) in items.into_iter().enumerate() {
            let AccordionItem {
                id: item_id,
                title,
                description,
                icon,
                disabled: item_disabled,
                keep_mounted,
                custom_summary,
                details,
            } = item;
            let item_disabled = disabled || item_disabled;
            let is_expanded = expanded_set.as_ref().map_or_else(
                || expanded.first() == Some(&item_id),
                |set| set.contains(&item_id),
            );
            let handle = focus_handles.get(index).cloned().flatten();
            let trigger_id = ElementId::Name(format!("{id}-item-{item_id}").into());
            let details_id = ElementId::NamedInteger(format!("{id}-item-{item_id}").into(), 1);
            let details_focus = keyed_focus_handle(details_id.clone(), window, cx).0;
            if !is_expanded && details_focus.contains_focused(window, cx) {
                if let Some(handle) = &handle {
                    handle.focus(window, cx);
                } else {
                    window.blur(cx);
                }
            }

            let compact_trigger =
                custom_summary.is_none() && arrow_position == AccordionArrowPosition::Start;
            let mut trigger = div()
                .id(trigger_id)
                .role(gpui::Role::Button)
                .aria_label(title.clone())
                .aria_expanded(is_expanded)
                .when_some(description.clone(), |trigger, text| {
                    trigger.aria_description(text)
                })
                .rounded(px(2.0));
            if let Some(custom_summary) = custom_summary {
                trigger = trigger.child(custom_summary);
            } else {
                let arrow = animated_expand_chevron(
                    ElementId::Name(format!("{id}-item-{item_id}-arrow").into()),
                    is_expanded,
                    arrow_size,
                    window,
                    cx,
                );
                let mut title_row = h_flex()
                    .min_w_0()
                    .when(rtl, |title| {
                        title.flex_row_reverse().text_align(TextAlign::Center)
                    })
                    .items_center()
                    .gap(spacing::X2);
                if let Some(icon) = icon {
                    title_row = title_row.child(Icon::new(icon).size_16());
                }
                let content = v_flex()
                    .min_w_0()
                    .child(title_row.child(div().min_w_0().child(title)))
                    .when_some(description, |content, description| {
                        content.child(
                            div()
                                .text_metrics(body_metrics, &theme)
                                .when(rtl, |description| description.text_align(TextAlign::Right))
                                .text_color(if item_disabled {
                                    text_hint
                                } else {
                                    text_secondary
                                })
                                .child(description),
                        )
                    });
                trigger = trigger
                    .flex()
                    .flex_row()
                    .when(rtl, |trigger| trigger.flex_row_reverse())
                    .items_center()
                    .gap(spacing::X2)
                    .min_h(summary_height)
                    .py(pad_block)
                    .px(pad_inline)
                    .text_metrics(summary_metrics, &theme)
                    .text_color(if item_disabled {
                        text_hint
                    } else {
                        text_primary
                    });
                trigger = match arrow_position {
                    AccordionArrowPosition::Start => trigger.child(arrow).child(content),
                    AccordionArrowPosition::End => trigger
                        .justify_between()
                        .w_full()
                        .child(content)
                        .child(arrow),
                };
            }

            if !item_disabled {
                let handler = on_change.clone();
                let state = state.clone();
                let expanded_snapshot = expanded.clone();
                let toggle_id = item_id.clone();
                if let Some(handle) = handle.as_ref() {
                    trigger = trigger.track_focus(handle);
                }
                trigger = crate::styling::on_activation(
                    trigger.cursor_pointer(),
                    handle.as_ref(),
                    Default::default(),
                    window,
                    Rc::new(move |_, window, cx| {
                        let current = state
                            .as_ref()
                            .map(|state| state.read(cx).as_slice())
                            .unwrap_or(expanded_snapshot.as_slice());
                        let next = Accordion::toggle_key(current, &toggle_id, multiple);
                        if let Some(state) = state.as_ref() {
                            state.update(cx, |value, cx| {
                                value.clone_from(&next);
                                cx.notify();
                            });
                            window.refresh();
                        }
                        if let Some(handler) = handler.as_ref() {
                            handler(&next, window, cx);
                        }
                    }),
                );
                if let Some(focus_handle) = handle {
                    trigger = keyboard_focus_ring(
                        trigger,
                        &focus_handle,
                        theme.color.line_focus,
                        px(0.0),
                        window,
                        cx,
                    );
                    let enabled = enabled.clone();
                    let current_index = enabled_index;
                    enabled_index += 1;
                    trigger = trigger.on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let target = match event.keystroke.key.as_str() {
                            "down" => Some((current_index + 1) % enabled.len()),
                            "up" => Some((current_index + enabled.len() - 1) % enabled.len()),
                            "home" => Some(0),
                            "end" => Some(enabled.len() - 1),
                            _ => None,
                        };
                        if let Some(target) = target {
                            window.prevent_default();
                            cx.stop_propagation();
                            window.focus(&enabled[target], cx);
                        }
                    });
                }
            }

            if reveal == Some(index) {
                trigger = trigger.relative().child(
                    canvas(
                        |bounds, window, _| window.request_autoscroll(bounds),
                        |_, (), _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                );
            }

            let mut item_root = v_flex();
            if index > 0 {
                item_root = item_root.border_t_1().border_color(line_color);
            }
            if item_disabled {
                item_root = item_root.bg(disabled_bg);
            }
            let heading = div()
                .id(ElementId::NamedInteger(item_id, 2))
                .role(gpui::Role::Heading)
                .aria_level(heading_level)
                .when(compact_trigger, |row| {
                    row.flex().when(rtl, |row| row.flex_row_reverse())
                })
                .child(trigger.a11y_disabled(item_disabled));
            item_root = item_root.child(heading);
            if is_expanded || keep_mounted {
                item_root = item_root.child(
                    v_flex()
                        .id(details_id)
                        .track_focus(&details_focus)
                        .when(!is_expanded, |details| details.hidden())
                        .when(rtl, |details| {
                            details.flex_wrap_reverse().text_align(TextAlign::Right)
                        })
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

    #[gpui::test]
    fn accordion_without_initial_keys_toggles_and_skips_disabled_headings(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Page;
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Accordion::new("settings")
                    .accessibility_label("Preferences")
                    .heading_level(2)
                    .item(AccordionItem::new("first", "General").child("General settings"))
                    .item(AccordionItem::new("second", "Locked").disabled(true))
                    .item(AccordionItem::new("third", "Advanced").child("Advanced settings"))
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Page);
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        let tree = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, _| window.debug_a11y_tree_json())
                .unwrap()
        };
        let initial = tree(cx);
        assert!(initial.contains("Preferences"), "{initial}");
        assert_eq!(initial.matches(r#""level": 2"#).count(), 3);
        assert_eq!(
            initial.matches(r#""role": "Heading""#).count(),
            3,
            "{initial}"
        );
        assert_eq!(
            initial.matches(r#""expanded": false"#).count(),
            3,
            "{initial}"
        );
        for (keys, open) in [
            ("enter", 1),
            ("down enter", 1),
            ("end enter", 0),
            ("up space", 1),
            ("home enter", 0),
        ] {
            cx.simulate_keystrokes(keys);
            let key = keys.split_whitespace().last().unwrap();
            if key == "enter" {
                assert_eq!(tree(cx).matches(r#""expanded": true"#).count(), open);
            } else {
                assert_eq!(tree(cx).matches(r#""expanded": true"#).count(), 0);
            }
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse(key).unwrap(),
            });
            let snapshot = tree(cx);
            assert_eq!(
                snapshot.matches(r#""expanded": true"#).count(),
                open,
                "{keys}: {snapshot}"
            );
        }
    }

    #[gpui::test]
    fn controlled_accordion_waits_for_parent(cx: &mut gpui::TestAppContext) {
        struct Page(Rc<std::cell::Cell<usize>>);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let calls = self.0.clone();
                Accordion::new("controlled")
                    .item(AccordionItem::new("one", "General").child("Settings"))
                    .expanded(["one"])
                    .on_change(move |next, _, _| {
                        assert!(next.is_empty());
                        calls.set(calls.get() + 1);
                    })
            }
        }
        cx.update(crate::init);
        let calls = Rc::new(std::cell::Cell::new(0));
        let (_, cx) = cx.add_window_view(|_, _| Page(calls.clone()));
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("enter enter");
        assert_eq!(calls.get(), 2);
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn narrow_summary_grows_to_fit_wrapped_title(cx: &mut gpui::TestAppContext) {
        struct Page;
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .debug_selector(|| "narrow-summary".into())
                    .w(px(145.))
                    .child(
                        Accordion::new("narrow")
                            .size(AccordionSize::L)
                            .item(AccordionItem::new("config", "Settings Configuration")),
                    )
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Page);
        cx.run_until_parked();
        let summary = cx.debug_bounds("narrow-summary").unwrap();
        assert!(
            summary.size.height > AccordionSize::L.summary_height() + px(2.),
            "{summary:?}"
        );
    }
}
