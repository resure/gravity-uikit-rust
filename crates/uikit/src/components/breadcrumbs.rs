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

use std::rc::Rc;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, ClickEvent, Element, ElementId, FocusHandle,
    GlobalElementId, Hsla, InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels,
    RenderOnce, SharedString, Style, Styled, Window, div, point, prelude::*, px, relative, size,
};

use crate::components::button::{Button, ButtonIcon, ButtonSize, ButtonView};
use crate::components::menu::{DropdownMenu, MenuItem, MenuSize};
use crate::components::popup::PopupPlacement;
use crate::icons::{Icon, IconName};
use crate::selectable_text::is_link_activation;
use crate::styling::{h_flex, keyboard_focus_ring, keyed_focus_handle};
use crate::theme::{ActiveTheme, TextMetrics, Theme, direction, spacing};
use crate::typography::{
    TextStyled as _, TextVariant, ellipsized_text, selectable_ellipsized_text,
};
use gpui_base::A11yDisabledExt;

const TRAIL_HEIGHT: Pixels = px(24.0);
const CURRENT_MIN_WIDTH: Pixels = px(25.0);
const CURRENT_MEASURE_LIMIT: Pixels = px(200.0);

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
    href: Option<SharedString>,
    icon: Option<IconName>,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl BreadcrumbItem {
    /// An item with plain text.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            href: None,
            icon: None,
            disabled: false,
            on_click: None,
        }
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        let href = href.into();
        self.href = (!href.is_empty()).then_some(href);
        self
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
    accessibility_label: Option<SharedString>,
    separator: BreadcrumbSeparator,
    show_root: bool,
    max_items: Option<usize>,
    popup_placement: PopupPlacement,
    staircase: bool,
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
            accessibility_label: None,
            separator: BreadcrumbSeparator::default(),
            show_root: false,
            max_items: None,
            popup_placement: PopupPlacement::Bottom,
            staircase: false,
            disabled: false,
            end_content: None,
            on_action: None,
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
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

    /// Maximum number of visible entries, including the ellipsis trigger (Gravity `maxItems`).
    pub fn max_items(mut self, max_items: usize) -> Self {
        self.max_items = Some(max_items);
        self
    }

    /// The preferred placement of the hidden-ancestor menu (Gravity `popupPlacement`).
    pub fn popup_placement(mut self, placement: PopupPlacement) -> Self {
        self.popup_placement = placement;
        self
    }

    /// Indents successive hidden ancestors (Gravity `popupStyle="staircase"`).
    pub fn staircase(mut self, staircase: bool) -> Self {
        self.staircase = staircase;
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
    pub fn on_action(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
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

fn visible_entries(count: usize, show_root: bool, max_items: Option<usize>) -> Vec<Option<usize>> {
    let Some(max_items) = max_items else {
        return (0..count).map(Some).collect();
    };
    if max_items == 0 || count <= max_items {
        return (0..count).map(Some).collect();
    }
    if max_items == 1 {
        return vec![Some(count - 1)];
    }
    collapsed_entries(count, show_root, max_items)
}

fn collapsed_entries(count: usize, show_root: bool, slots: usize) -> Vec<Option<usize>> {
    let root_visible = show_root && slots > 2 && count > 2;
    let reserved = if root_visible { 2 } else { 1 };
    let keep_last = slots.saturating_sub(reserved).min(count - reserved).max(1);
    let mut entries = Vec::with_capacity(keep_last + reserved);
    if root_visible {
        entries.push(Some(0));
    }
    entries.push(None);
    entries.extend((count - keep_last..count).map(Some));
    entries
}

struct BreadcrumbLayout {
    items: Vec<Pixels>,
    separator: Pixels,
    end: gpui::Size<Pixels>,
}

impl BreadcrumbLayout {
    fn measure_items(
        count: usize,
        entries: &[Option<usize>],
        mut measure: impl FnMut(usize) -> Pixels,
    ) -> Vec<Pixels> {
        let mut widths = vec![Pixels::ZERO; count];
        for &index in entries.iter().flatten() {
            widths[index] = measure(index);
        }
        widths
    }

    fn width(&self, entries: &[Option<usize>], current_limit: Pixels) -> Pixels {
        let current = self.items.len().saturating_sub(1);
        let mut width = self.separator * entries.len().saturating_sub(1) as f32;
        for (position, entry) in entries.iter().enumerate() {
            width += match *entry {
                Some(index) if index == current => self.items[index].min(current_limit),
                Some(index) => self.items[index],
                None => {
                    let margin = spacing::X2 * if position == 0 { 1.0 } else { 2.0 };
                    ButtonSize::S.height() - margin
                }
            };
        }
        width
    }

    fn fit(
        &self,
        available: Pixels,
        show_root: bool,
        max_items: Option<usize>,
    ) -> Vec<Option<usize>> {
        let count = self.items.len();
        let entries = visible_entries(count, show_root, max_items);
        if entries.len() <= 1 || self.width(&entries, CURRENT_MEASURE_LIMIT) <= available {
            return entries;
        }

        let minimum = if show_root && entries.first() == Some(&Some(0)) && entries.len() > 2 {
            let root_budget = self.items[0] + self.separator * 2.0 + ButtonSize::S.height()
                - spacing::X2 * 2.0
                + CURRENT_MIN_WIDTH;
            if root_budget <= available { 3 } else { 2 }
        } else {
            2
        };
        let initially_visible = self
            .items
            .iter()
            .rev()
            .take(entries.len())
            .enumerate()
            .scan(available, |remaining, (position, width)| {
                *remaining -= if position == 0 {
                    (*width).min(CURRENT_MEASURE_LIMIT)
                } else {
                    *width + self.separator
                };
                (*remaining >= Pixels::ZERO).then_some(())
            })
            .count()
            .max(1);
        let maximum = entries.len().min(initially_visible + 1);
        let minimum = minimum.min(maximum);
        for slots in (minimum..=maximum).rev() {
            let candidate = collapsed_entries(count, show_root, slots);
            if self.width(&candidate, CURRENT_MEASURE_LIMIT) <= available {
                return candidate;
            }
        }
        collapsed_entries(count, show_root, minimum)
    }
}

impl RenderOnce for Breadcrumbs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        BreadcrumbTrail(self)
    }
}

#[derive(Default)]
struct TrailFocus {
    visible: Vec<Option<usize>>,
    restore: Option<usize>,
}

struct BreadcrumbTrail(Breadcrumbs);

impl Element for BreadcrumbTrail {
    type RequestLayoutState = BreadcrumbLayout;
    type PrepaintState = (AnyElement, Option<AnyElement>);

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::Name(self.0.id.clone()))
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
    ) -> (LayoutId, Self::RequestLayoutState) {
        let breadcrumbs = &mut self.0;
        let theme = cx.theme().clone();
        let rtl = direction(cx).is_rtl();
        let metrics = theme.typography.body_1;
        let separator = measure(
            separator_element(
                &breadcrumbs.separator,
                theme.color.text_secondary.into(),
                metrics,
                &theme,
                rtl,
            ),
            window,
            cx,
        )
        .width;
        let entries = visible_entries(
            breadcrumbs.items.len(),
            breadcrumbs.show_root,
            breadcrumbs.max_items,
        );
        let items = BreadcrumbLayout::measure_items(breadcrumbs.items.len(), &entries, |index| {
            let item = &breadcrumbs.items[index];
            let current = index + 1 == breadcrumbs.items.len();
            let content = item_content(item, rtl, ellipsized_text(item.text.clone()))
                .text_metrics(metrics, &theme)
                .font_family(theme.body_font())
                .when(current, |content| {
                    content
                        .font_weight(theme.accent_weights.body)
                        .min_w(CURRENT_MIN_WIDTH)
                });
            measure(content, window, cx).width
        });
        let end = breadcrumbs
            .end_content
            .as_mut()
            .map(|content| {
                content.layout_as_root(
                    size(AvailableSpace::MaxContent, AvailableSpace::MaxContent),
                    window,
                    cx,
                )
            })
            .unwrap_or_default();
        let state = BreadcrumbLayout {
            items,
            separator,
            end,
        };
        let width = state.width(&entries, Pixels::MAX) + end.width;
        let style = Style {
            size: size(
                if rtl {
                    relative(1.0).into()
                } else {
                    width.into()
                },
                TRAIL_HEIGHT.max(end.height).into(),
            ),
            min_size: size(Pixels::ZERO.into(), TRAIL_HEIGHT.into()),
            max_size: size(relative(1.0).into(), gpui::auto()),
            flex_shrink: 1.0,
            ..Default::default()
        };
        (window.request_layout(style, [], cx), state)
    }

    fn prepaint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let breadcrumbs = &mut self.0;
        let rtl = direction(cx).is_rtl();
        let available = (bounds.size.width - state.end.width).max(Pixels::ZERO);
        let entries = state.fit(available, breadcrumbs.show_root, breadcrumbs.max_items);
        let (overflow_focus, _) =
            keyed_focus_handle("breadcrumb-overflow-focus".into(), window, cx);
        if let Some(id) = global_id {
            window.with_element_state(id, |previous: Option<TrailFocus>, window| {
                let mut focus = previous.unwrap_or_default();
                breadcrumbs.keep_trail_focus(&entries, &overflow_focus, &mut focus, window, cx);
                if focus.visible != entries {
                    focus.visible.clone_from(&entries);
                }
                ((), focus)
            });
        }
        let occupied = state.width(&entries, Pixels::ZERO);
        let last_width = (available - occupied).max(Pixels::ZERO);
        let width = state.width(&entries, last_width);
        let theme = cx.theme().clone();
        let metrics = theme.typography.body_1;
        let mut trail = h_flex()
            .id("breadcrumb-list")
            .role(gpui::Role::List)
            .when(rtl, Styled::flex_row_reverse)
            .items_center()
            .w(width)
            .h(TRAIL_HEIGHT);
        for (position, entry) in entries.iter().enumerate() {
            if let Some(index) = *entry {
                trail = trail.child(breadcrumbs.link(index, last_width, &theme, rtl, window, cx));
            } else {
                trail = trail.child(breadcrumbs.overflow(
                    &entries,
                    position,
                    &theme,
                    rtl,
                    overflow_focus.clone(),
                ));
            }
            if position + 1 < entries.len() {
                trail = trail.child(separator_element(
                    &breadcrumbs.separator,
                    theme.color.text_secondary.into(),
                    metrics,
                    &theme,
                    rtl,
                ));
            }
        }

        let trail_x = if rtl {
            bounds.size.width - width
        } else {
            Pixels::ZERO
        };
        let end_x = if rtl {
            trail_x - state.end.width
        } else {
            width
        };
        let mut trail = if let Some(label) = breadcrumbs.accessibility_label.clone() {
            div()
                .id("breadcrumb-navigation")
                .role(gpui::Role::Navigation)
                .aria_label(label)
                .child(trail)
                .into_any_element()
        } else {
            trail.into_any_element()
        };
        trail.prepaint_as_root(
            bounds.origin + point(trail_x, (bounds.size.height - TRAIL_HEIGHT) * 0.5),
            size(width, TRAIL_HEIGHT).into(),
            window,
            cx,
        );
        let mut end = breadcrumbs.end_content.take();
        if let Some(end) = end.as_mut() {
            end.prepaint_at(
                bounds.origin + point(end_x, (bounds.size.height - state.end.height) * 0.5),
                window,
                cx,
            );
        }
        (trail, end)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        (trail, end): &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        trail.paint(window, cx);
        if let Some(end) = end {
            end.paint(window, cx);
        }
    }
}

impl Breadcrumbs {
    fn item_id(&self, index: usize) -> ElementId {
        ElementId::Name(format!("{}-item-{index}", self.id).into())
    }

    fn keep_trail_focus(
        &self,
        entries: &[Option<usize>],
        menu: &FocusHandle,
        focus: &mut TrailFocus,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.disabled {
            focus.restore = None;
            return;
        }
        let has_menu = entries.contains(&None);
        let enabled = |index: &usize| !self.items[*index].disabled;
        let first_enabled = || entries.iter().copied().flatten().find(enabled);
        let item_focus = |index, window: &mut Window, cx: &mut App| {
            keyed_focus_handle(self.item_id(index), window, cx)
        };
        if menu.is_focused(window) {
            let restored = focus
                .restore
                .filter(|index| entries.contains(&Some(*index)) && enabled(index));
            if restored.is_some() || !has_menu {
                if let Some(index) = restored.or_else(first_enabled) {
                    item_focus(index, window, cx).0.focus(window, cx);
                }
                focus.restore = None;
            }
            return;
        }

        focus.restore = None;
        if focus.visible == entries || window.focused(cx).is_none() {
            return;
        }
        let hidden_focus = focus
            .visible
            .iter()
            .copied()
            .flatten()
            .find(|&index| item_focus(index, window, cx).1)
            .filter(|&index| index < self.items.len() && !entries.contains(&Some(index)));
        if let Some(index) = hidden_focus {
            if has_menu {
                focus.restore = Some(index);
                menu.focus(window, cx);
            } else if let Some(index) = first_enabled() {
                item_focus(index, window, cx).0.focus(window, cx);
            }
        }
    }

    fn link(
        &self,
        index: usize,
        last_width: Pixels,
        theme: &Theme,
        rtl: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let item = &self.items[index];
        let current = index + 1 == self.items.len();
        let disabled = self.disabled || item.disabled;
        let color = if disabled && !current {
            theme.color.text_hint
        } else {
            theme.color.text_primary
        };
        let element_id = self.item_id(index);
        let mut link = div()
            .id(element_id.clone())
            .role(gpui::Role::Link)
            .aria_label(item.text.clone())
            .when(current, |link| {
                link.a11y_synthetic_children(|tree| {
                    tree.parent_node()
                        .set_aria_current(gpui::accesskit::AriaCurrent::Page);
                })
            })
            .flex()
            .when(rtl, Styled::flex_row_reverse)
            .items_center()
            .flex_shrink_0()
            .h(TRAIL_HEIGHT)
            .rounded(px(2.0))
            .text_variant(TextVariant::Body1, theme)
            .text_color(color)
            .when(current, |link| {
                link.font_weight(theme.accent_weights.body)
                    .max_w(last_width)
            })
            .child(item_content(
                item,
                rtl,
                selectable_ellipsized_text("breadcrumb-text", item.text.clone()),
            ));

        if !disabled {
            let (handle, _) = keyed_focus_handle(element_id, window, cx);
            let handle = handle.tab_stop(true);
            let reveal = window.use_keyed_state(("breadcrumb-reveal", index), cx, |_, _| {
                crate::styling::FocusReveal::default()
            });
            link = reveal.read(cx).reveal(link, Some(&handle), window, cx);
            let activate = self.activation(index);
            let hover = theme.color.text_link_hover;
            link = keyboard_focus_ring(
                crate::styling::on_activation(
                    link.cursor_pointer()
                        .key_context(super::link::LINK_CONTEXT)
                        .track_focus(&handle)
                        .hover(move |style| style.text_color(hover)),
                    Some(&handle),
                    Default::default(),
                    window,
                    Rc::new(move |event, window, cx| {
                        if is_link_activation(event, window, cx) {
                            activate(event, window, cx);
                        }
                    }),
                ),
                &handle,
                theme.color.line_focus,
                px(0.0),
                window,
                cx,
            );
        }
        link.a11y_disabled(disabled).into_any_element()
    }

    fn activation(&self, index: usize) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let item = self.items[index].on_click.clone();
        let href = self.items[index].href.clone();
        let trail = self.on_action.clone();
        move |event, window, cx| {
            if let Some(handler) = &item {
                handler(event, window, cx);
            }
            if let Some(handler) = &trail {
                handler(&index, window, cx);
            }
            if !window.default_prevented()
                && let Some(href) = &href
            {
                cx.open_url(href.as_ref());
            }
        }
    }

    fn overflow(
        &self,
        entries: &[Option<usize>],
        position: usize,
        theme: &Theme,
        rtl: bool,
        focus: FocusHandle,
    ) -> AnyElement {
        let trigger = Button::new(format!("{}-ellipsis", self.id))
            .accessibility_label("Show more")
            .view(ButtonView::Flat)
            .size(ButtonSize::S)
            .start_icon(ButtonIcon::Element(div().child("...").into_any_element()))
            .focusable(false)
            .disabled(self.disabled);
        let trigger = if self.disabled {
            trigger.into_any_element()
        } else {
            let start = position.min(1);
            let end = entries[position + 1].unwrap_or(self.items.len());
            DropdownMenu::new(format!("{}-overflow", self.id))
                .trigger_label("Show more")
                .trigger(trigger)
                .trigger_focus(focus)
                .size(MenuSize::M)
                .placement(self.popup_placement)
                .max_width(px(320.0))
                .wrap_navigation()
                .trigger_outline(ButtonSize::S.radius(theme))
                .items((start..end).enumerate().map(|(depth, index)| {
                    let item = &self.items[index];
                    let inset = if self.staircase {
                        spacing::X2 * depth as f32
                    } else {
                        Pixels::ZERO
                    };
                    MenuItem::new(format!("{}-hidden-{index}", self.id), item.text.clone())
                        .content(item_content(item, rtl, item.text.clone()).when_else(
                            rtl,
                            |content| content.w_full().pr(inset),
                            |content| content.pl(inset),
                        ))
                        .disabled(item.disabled)
                        .on_click(self.activation(index))
                }))
                .into_any_element()
        };
        let margin = -spacing::X2;
        h_flex()
            .flex_shrink_0()
            .ml(if rtl || position > 0 {
                margin
            } else {
                Pixels::ZERO
            })
            .mr(if !rtl || position > 0 {
                margin
            } else {
                Pixels::ZERO
            })
            .child(trigger)
            .into_any_element()
    }
}

fn item_content(item: &BreadcrumbItem, rtl: bool, label: impl IntoElement) -> gpui::Div {
    h_flex()
        .when(rtl, Styled::flex_row_reverse)
        .items_center()
        .gap(spacing::X1)
        .min_w_0()
        .when_some(item.icon, |row, icon| {
            row.child(div().flex_shrink_0().child(Icon::new(icon).size_16()))
        })
        .child(
            div()
                .min_w_0()
                .when(rtl, |label| label.text_align(gpui::TextAlign::Right))
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
                .child(label),
        )
}

fn measure(element: impl IntoElement, window: &mut Window, cx: &mut App) -> gpui::Size<Pixels> {
    element.into_any_element().layout_as_root(
        size(AvailableSpace::MaxContent, AvailableSpace::MaxContent),
        window,
        cx,
    )
}

fn separator_element(
    separator: &BreadcrumbSeparator,
    color: Hsla,
    metrics: TextMetrics,
    theme: &Theme,
    rtl: bool,
) -> impl IntoElement {
    let content: AnyElement = match separator {
        BreadcrumbSeparator::Text(text) => div()
            .whitespace_nowrap()
            .child(if rtl {
                format!("\u{202b}{text}\u{202c}").into()
            } else {
                text.clone()
            })
            .into_any_element(),
        BreadcrumbSeparator::Icon(icon) => Icon::new(*icon).size_16().into_any_element(),
    };
    div()
        .flex()
        .items_center()
        .flex_shrink_0()
        .px(spacing::X2)
        .text_metrics(metrics, &theme)
        .font_family(theme.body_font())
        .text_color(color)
        .child(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn keyboard_opens_visible_and_collapsed_destinations(cx: &mut gpui::TestAppContext) {
        struct Page;
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Breadcrumbs::new("trail")
                    .accessibility_label("Project path")
                    .show_root(true)
                    .max_items(3)
                    .items([
                        BreadcrumbItem::new("Home")
                            .href("https://example.org")
                            .on_click(|_, window, _| window.prevent_default()),
                        BreadcrumbItem::new("Hidden").href("https://example.org/hidden"),
                        BreadcrumbItem::new("Disabled")
                            .href("https://example.org/disabled")
                            .disabled(true),
                        BreadcrumbItem::new("Page").href("https://example.org/page"),
                    ])
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (_, cx) = cx.add_window_view(|_, _| Page);
        cx.simulate_accessibility_activation();
        let tab = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
        };
        tab(cx);
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        for text in ["Project path", "Show more", "Home", "Page"] {
            assert!(tree.contains(text), "{tree}");
        }
        cx.simulate_keystrokes("enter");
        assert_eq!(cx.opened_url(), None);
        tab(cx);
        cx.simulate_keystrokes("down enter");
        cx.run_until_parked();
        assert_eq!(
            cx.opened_url().as_deref(),
            Some("https://example.org/hidden")
        );
        tab(cx);
        cx.simulate_keystrokes("enter");
        assert_eq!(cx.opened_url().as_deref(), Some("https://example.org/page"));
    }

    #[gpui::test]
    fn trail_focus_returns_as_soon_as_ancestor_is_visible(cx: &mut gpui::TestAppContext) {
        struct Panel(usize, Rc<std::cell::Cell<Option<usize>>>);

        impl Render for Panel {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let activated = self.1.clone();
                Breadcrumbs::new("trail")
                    .items(["Home", "Project", "Folder", "Page"].map(BreadcrumbItem::new))
                    .max_items(self.0)
                    .on_action(move |index, _, _| activated.set(Some(*index)))
            }
        }

        cx.update(crate::init);
        let activated = Rc::new(std::cell::Cell::new(None));
        let (panel, cx) = cx.add_window_view(|_, _| Panel(4, activated.clone()));
        for _ in 0..3 {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
        }
        for slots in [2, 3] {
            cx.update(|_, cx| {
                panel.update(cx, |panel, cx| {
                    panel.0 = slots;
                    cx.notify();
                })
            });
            cx.run_until_parked();
        }
        cx.simulate_keystrokes("enter");
        assert_eq!(activated.get(), Some(2));
    }

    #[gpui::test]
    fn trail_focus_reveals_links_and_overflow_once(cx: &mut gpui::TestAppContext) {
        struct Panel(gpui::ScrollHandle);

        impl Render for Panel {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                crate::ScrollContainer::new("panel")
                    .height(px(100.0))
                    .with_scroll_handle(self.0.clone())
                    .child(div().flex_none().h(px(200.0)))
                    .child(
                        Breadcrumbs::new("trail")
                            .items(["Root", "Folder", "Child", "Page"].map(BreadcrumbItem::new))
                            .show_root(true)
                            .max_items(3),
                    )
                    .child(div().flex_none().h(px(200.0)))
            }
        }

        cx.update(crate::init);
        let scroll = gpui::ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| Panel(scroll.clone()));
        let tab = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
        };
        tab(cx);
        for target in ["root", "overflow", "page"] {
            tab(cx);
            assert!(
                scroll.offset().y <= px(-124.0),
                "{target} {:?}",
                scroll.offset()
            );
            cx.update(|window, _| {
                scroll.set_offset(point(px(0.0), px(0.0)));
                window.refresh();
            });
            cx.run_until_parked();
            assert_eq!(scroll.offset().y, px(0.0));
        }
    }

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

    #[test]
    fn capped_trails_skip_hidden_labels_without_changing_layout() {
        let full = BreadcrumbLayout {
            items: (0..100).map(|i| px((17 + i * 31 % 170) as f32)).collect(),
            separator: px(23.0),
            end: Default::default(),
        };
        for root in [false, true] {
            for cap in 1..=10 {
                let entries = visible_entries(full.items.len(), root, Some(cap));
                let mut measurements = 0;
                let items = BreadcrumbLayout::measure_items(full.items.len(), &entries, |i| {
                    measurements += 1;
                    full.items[i]
                });
                assert_eq!(measurements, (cap - 1).max(1));
                let capped = BreadcrumbLayout { items, ..full };
                for width in (0..1600).step_by(7) {
                    let available = px(width as f32);
                    assert_eq!(
                        capped.fit(available, root, Some(cap)),
                        full.fit(available, root, Some(cap))
                    );
                }
            }
        }
    }

    #[test]
    fn measured_overflow_uses_the_visible_width_and_expands_back() {
        let layout = BreadcrumbLayout {
            items: [32.0, 40.0, 102.0, 38.0, 53.0].map(px).to_vec(),
            separator: px(23.0),
            end: size(px(40.0), px(24.0)),
        };
        assert_eq!(
            layout.fit(px(235.0) - layout.end.width, true, None),
            vec![Some(0), None, Some(4)],
        );
        assert_eq!(
            layout.fit(px(250.0) - layout.end.width, true, None),
            vec![Some(0), None, Some(4)],
        );
        assert_eq!(
            layout.fit(px(280.0) - layout.end.width, true, None),
            vec![Some(0), None, Some(3), Some(4)],
        );
        assert_eq!(
            layout.fit(px(430.0) - layout.end.width, true, None),
            vec![Some(0), Some(1), Some(2), Some(3), Some(4)],
        );
    }

    #[test]
    fn a_long_first_item_collapses_even_if_it_is_the_only_ancestor() {
        let layout = BreadcrumbLayout {
            items: vec![px(250.0), px(75.0)],
            separator: px(23.0),
            end: gpui::Size::default(),
        };
        assert_eq!(layout.fit(px(110.0), true, None), vec![None, Some(1)]);
        assert_eq!(layout.fit(px(110.0), true, Some(1)), vec![Some(1)]);
    }
}
