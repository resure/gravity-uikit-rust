//! Gravity [`Breadcrumbs`] — a horizontal trail of links to the current page.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 (`Breadcrumbs/Breadcrumbs.tsx`,
//! `Breadcrumbs/BreadcrumbsItem.tsx`, `Breadcrumbs/BreadcrumbsSeparator.tsx`,
//! `Breadcrumbs/Breadcrumbs.scss` and `Breadcrumbs/utils.ts`).
//!
//! The trail is 24px tall; items are `body-1` text in `--g-color-text-primary`, the current (last)
//! item is semibold (Gravity's body accent weight, 600) and the separator is
//! `--g-color-text-secondary` with 8px inline padding. Every item except the current one is
//! followed by a separator.
//!
//! # Deviations from the web component
//!
//! * No `href`/`<a>` semantics: an item calls [`BreadcrumbItem::on_click`] instead of navigating,
//!   and [`Breadcrumbs::on_action`] reports the index of the activated item (the web `onAction`
//!   reports the React key).
//! * `maxItems` overflow: the web version collapses the hidden middle items into a dropdown menu
//!   trigger (a flat `<Button>...</Button>` with a `Popup` menu). The GPUI port has no menu/popup
//!   for this component yet, so the hidden items are represented by an inert `…` text item: it is
//!   **not** clickable and does not reveal the hidden items. `showRoot` keeps the root item
//!   visible; otherwise the trail shows the `…` and the last `maxItems - 1` items.
//! * The web auto-collapsing (`useCollapseChildren`, driven by a `ResizeObserver`) is not
//!   implemented: the trail is only collapsed when [`Breadcrumbs::max_items`] is set, because GPUI
//!   does not expose measured text widths to a `RenderOnce` component. Wrap the trail in a
//!   width-limited container and set `max_items` for a predictable result.
//! * `itemComponent`, `popupStyle`, `popupPlacement` and link-only props (`target`, `rel`, …) are
//!   not applicable on the desktop and are omitted.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, Hsla, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyed_focus_handle};
use crate::theme::{ActiveTheme, TextMetrics, Theme, spacing};
use crate::typography::TextStyled as _;

/// The separator rendered between breadcrumb items, mirroring Gravity's `separator` prop
/// (default `"/"`).
#[derive(Clone, Debug, PartialEq)]
pub enum BreadcrumbSeparator {
    /// A text separator.
    Text(SharedString),
    /// A Gravity icon separator (e.g. `ChevronRight`).
    Icon(IconName),
}

impl Default for BreadcrumbSeparator {
    fn default() -> Self {
        Self::Text("/".into())
    }
}

impl From<&'static str> for BreadcrumbSeparator {
    fn from(value: &'static str) -> Self {
        Self::Text(value.into())
    }
}

impl From<IconName> for BreadcrumbSeparator {
    fn from(value: IconName) -> Self {
        Self::Icon(value)
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// One item of a [`Breadcrumbs`] trail, mirroring Gravity's `Breadcrumbs.Item`.
///
/// The text version is the default; an optional [`BreadcrumbItem::icon`] is rendered before the
/// text with a 4px gap (the `<Flex gap="spacing-1"><Icon/>…` pattern of the web stories).
pub struct BreadcrumbItem {
    text: SharedString,
    icon: Option<IconName>,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl BreadcrumbItem {
    /// An item with plain text.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            icon: None,
            disabled: false,
            on_click: None,
        }
    }

    /// Show a 16px Gravity icon before the text (4px gap, like `Flex gap="spacing-1"`).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Disabled item: hint-coloured and not clickable (`g-breadcrumbs__link_is-disabled`). The
    /// current (last) item always keeps the primary colour, like the web version.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Click handler for the item (no navigation semantics — the app decides what to do).
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl std::fmt::Debug for BreadcrumbItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BreadcrumbItem")
            .field("text", &self.text)
            .field("icon", &self.icon)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

type ActionHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// A Gravity breadcrumbs trail.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::prelude::*;
/// # use gravity_uikit::{BreadcrumbItem, Breadcrumbs};
/// # fn build() -> impl gpui::IntoElement {
/// Breadcrumbs::new("breadcrumbs")
///     .item(BreadcrumbItem::new("Region"))
///     .item(BreadcrumbItem::new("Country"))
///     .item(BreadcrumbItem::new("City"))
///     .on_action(|index, _, _| println!("clicked item {index}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct Breadcrumbs {
    id: SharedString,
    items: Vec<BreadcrumbItem>,
    separator: BreadcrumbSeparator,
    show_root: bool,
    max_items: Option<usize>,
    disabled: bool,
    end_content: Option<AnyElement>,
    on_action: Option<ActionHandler>,
}

impl Breadcrumbs {
    /// A breadcrumbs trail with `id` (used for element and focus-handle ids).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            separator: BreadcrumbSeparator::default(),
            show_root: false,
            max_items: None,
            disabled: false,
            end_content: None,
            on_action: None,
        }
    }

    /// Add one item.
    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }

    /// Add several items.
    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// The separator between items (Gravity's `separator`, default `/`).
    pub fn separator(mut self, separator: impl Into<BreadcrumbSeparator>) -> Self {
        self.separator = separator.into();
        self
    }

    /// Always keep the root item visible when the trail collapses (Gravity's `showRoot`).
    pub fn show_root(mut self, show_root: bool) -> Self {
        self.show_root = show_root;
        self
    }

    /// Maximum number of visible items, **including** the collapse indicator (Gravity's
    /// `maxItems`; the hidden middle items become an inert `…` item).
    pub fn max_items(mut self, max_items: usize) -> Self {
        self.max_items = Some(max_items);
        self
    }

    /// Disable the whole trail (all items but the current one are painted with the hint colour).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Extra content rendered as the last entry (Gravity's `endContent`).
    pub fn end_content(mut self, end_content: impl IntoElement) -> Self {
        self.end_content = Some(end_content.into_any_element());
        self
    }

    /// Called with the item index when a non-disabled item is activated (Gravity's `onAction`,
    /// which reports the React key instead of an index).
    pub fn on_action(
        mut self,
        handler: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_action = Some(Rc::new(handler));
        self
    }
}

impl std::fmt::Debug for Breadcrumbs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Breadcrumbs")
            .field("id", &self.id)
            .field("items", &self.items)
            .field("separator", &self.separator)
            .field("show_root", &self.show_root)
            .field("max_items", &self.max_items)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

/// Indices of the items that stay visible; `None` stands for the collapse indicator.
///
/// Mirrors the web's `maxItems` handling: the visible slot count includes the collapse control,
/// `showRoot` keeps the root out of the collapsed range, and the trail always ends with the last
/// items. When only a single slot is allowed it holds the last item, because a lone collapse
/// control would leave no page to navigate to.
fn visible_entries(count: usize, show_root: bool, max_items: Option<usize>) -> Vec<Option<usize>> {
    let Some(max_items) = max_items else {
        return (0..count).map(Some).collect();
    };
    if max_items == 0 || count <= max_items {
        return (0..count).map(Some).collect();
    }
    // A single slot cannot hold the collapse control plus an item, so it shows the last item
    // alone (the collapse control would be the only visible entry otherwise).
    if max_items == 1 {
        return vec![Some(count - 1)];
    }
    let root_visible = show_root && max_items > 2;
    let keep_last = if root_visible {
        max_items.saturating_sub(2)
    } else {
        max_items.saturating_sub(1)
    }
    .max(1)
    .min(count.saturating_sub(1));

    let mut entries = Vec::with_capacity(max_items);
    if root_visible {
        entries.push(Some(0));
    }
    entries.push(None);
    entries.extend((count - keep_last..count).map(Some));
    entries
}

impl RenderOnce for Breadcrumbs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            items,
            separator,
            show_root,
            max_items,
            disabled,
            end_content,
            on_action,
        } = self;

        // Cloned so the focus handles below can borrow `cx` mutably while the theme is still used.
        let theme = cx.theme().clone();
        let text_primary: Hsla = theme.color.text_primary.into();
        let text_secondary: Hsla = theme.color.text_secondary.into();
        let text_hint: Hsla = theme.color.text_hint.into();
        let text_link_hover: Hsla = theme.color.text_link_hover.into();
        let focus_ring = theme.shadows.focus_ring.clone();
        let metrics = theme.typography.body_1;

        let entries = visible_entries(items.len(), show_root, max_items);
        let mut trail = h_flex().items_center().h(px(24.0));

        for (position, entry) in entries.iter().enumerate() {
            match *entry {
                Some(index) => {
                    let item = &items[index];
                    let is_current = index + 1 == items.len();
                    let item_disabled = disabled || item.disabled;
                    let color = if is_current || !item_disabled {
                        text_primary
                    } else {
                        text_hint
                    };

                    let mut content = h_flex().items_center().gap(spacing::X1);
                    if let Some(icon) = item.icon {
                        content = content.child(Icon::new(icon).size_16());
                    }
                    content = content.child(div().child(item.text.clone()));

                    let element_id = ElementId::Name(format!("{id}-item-{index}").into());
                    let mut link = div()
                        .id(element_id.clone())
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_shrink_0()
                        .h(px(24.0))
                        .rounded(px(2.0))
                        .text_metrics(metrics, &theme)
                        .text_color(color);
                    if is_current {
                        // `.g-breadcrumbs__item_current` uses the body accent (600) weight.
                        link = link
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .min_w(px(25.0));
                    }
                    link = link.child(content);

                    if !item_disabled {
                        let focus_ring = focus_ring.clone();
                        let on_click = item.on_click.clone();
                        let on_action = on_action.clone();
                        let click_index = index;
                        let (focus_handle, _): (FocusHandle, bool) =
                            keyed_focus_handle(element_id, window, cx);
                        link = link
                            .cursor_pointer()
                            .track_focus(&focus_handle)
                            .on_click(move |event, window, cx| {
                                if let Some(handler) = on_click.as_ref() {
                                    handler(event, window, cx);
                                }
                                if let Some(handler) = on_action.as_ref() {
                                    handler(&click_index, window, cx);
                                }
                            })
                            .focus(move |style| style.shadow(focus_ring.clone()));
                        if !is_current {
                            link = link.hover(move |style| style.text_color(text_link_hover));
                        }
                    } else {
                        link = link.cursor_default();
                    }

                    let mut entry_element = h_flex().items_center().child(link);
                    if position + 1 < entries.len() {
                        entry_element = entry_element.child(separator_element(
                            &separator,
                            text_secondary,
                            metrics,
                            &theme,
                        ));
                    }
                    trail = trail.child(entry_element);
                }
                None => {
                    if position + 1 < entries.len() {
                        trail = trail.child(
                            h_flex()
                                .items_center()
                                .text_metrics(metrics, &theme)
                                .text_color(text_secondary)
                                .child("…")
                                .child(separator_element(
                                    &separator,
                                    text_secondary,
                                    metrics,
                                    &theme,
                                )),
                        );
                    }
                }
            }
        }

        if let Some(end_content) = end_content {
            trail = trail.child(h_flex().items_center().child(end_content));
        }

        trail
    }
}

fn separator_element(
    separator: &BreadcrumbSeparator,
    color: Hsla,
    metrics: TextMetrics,
    theme: &Theme,
) -> impl IntoElement {
    let content: AnyElement = match separator {
        BreadcrumbSeparator::Text(text) => div()
            .whitespace_nowrap()
            .child(text.clone())
            .into_any_element(),
        BreadcrumbSeparator::Icon(icon) => Icon::new(*icon).size_16().into_any_element(),
    };
    div()
        .flex()
        .items_center()
        .flex_shrink_0()
        .px(spacing::X2)
        .text_metrics(metrics, &theme)
        .text_color(color)
        .child(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_separator_is_a_slash() {
        assert_eq!(
            BreadcrumbSeparator::default(),
            BreadcrumbSeparator::Text("/".into())
        );
        assert_eq!(
            BreadcrumbSeparator::from("›"),
            BreadcrumbSeparator::Text("›".into())
        );
        assert_eq!(
            BreadcrumbSeparator::from(IconName::ChevronRight),
            BreadcrumbSeparator::Icon(IconName::ChevronRight)
        );
    }

    #[test]
    fn overflow_keeps_the_requested_number_of_slots() {
        // No overflow: every item is visible.
        assert_eq!(
            visible_entries(3, false, None),
            vec![Some(0), Some(1), Some(2)]
        );
        // maxItems = 4 without root: ellipsis + the last 3 items.
        assert_eq!(
            visible_entries(8, false, Some(4)),
            vec![None, Some(5), Some(6), Some(7)]
        );
        // maxItems = 4 with root: root + ellipsis + the last 2 items.
        assert_eq!(
            visible_entries(8, true, Some(4)),
            vec![Some(0), None, Some(6), Some(7)]
        );
        // A single visible slot still keeps the last item.
        assert_eq!(visible_entries(8, true, Some(1)), vec![Some(7)]);
    }
}
