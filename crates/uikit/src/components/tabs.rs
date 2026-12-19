//! Gravity [`Tabs`] — the controlled tab bar (`TabProvider` + `TabList` + `Tab` combined).
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 (`tabs/TabList.tsx`, `tabs/Tab.tsx`,
//! `tabs/TabContent.tsx`, `tabs/TabList.scss` and `tabs/Tab.scss`). The bar mirrors the SCSS
//! metrics: item heights 36/40/44px for sizes `m`/`l`/`xl`, item gaps 24/28/32px, a 2px (3px for
//! `xl`) active underline in `--g-color-line-brand` and the 1px generic line under the whole list.
//! Labels are `body-1`, `body-2` and `subheader-3`; icons and counters use the hint colour
//! (`--g-color-text-hint`) and the title/counter/icon colours shift on hover and focus exactly like
//! the web stylesheet.
//!
//! Keyboard: Arrow Left/Right move focus between enabled tabs, Home/End jump to the first/last
//! one (as `useTabList` does with `useFocusWithin`); with [`Tabs::activate_on_focus`] moving focus
//! also activates the tab, mirroring the `activateOnFocus` prop. Enter/Space activate a focused
//! tab on key down. Tab enters at the selected enabled tab. The More button is a separate tab
//! stop. In scroll mode, moving focus reveals the focused tab.
//!
//! # Deviations from the web component
//!
//! * This is the tab **bar** only. The web composition is `TabProvider` + `TabList` +
//!   `TabPanel`; GPUI has no context provider, so `Tabs` owns the `value`/`onUpdate` pair and the
//!   application renders the active panel itself (a simple `match` on the active id).
//! * [`TabsOverflow::Collapse`] mirrors `tabs/TabMore.tsx` and `tabs/TabMore.scss`. The trigger
//!   accepts a text [`Tabs::more_label`] and uses the first tab as a fallback for an unset value.
//! * The web `Tab` can render a link. Native activation is handled through `Tabs::on_change`.

use std::rc::Rc;

use gpui::{
    AnyElement, AnyView, App, AvailableSpace, Bounds, ClickEvent, Div, Element, ElementId,
    FocusHandle, GlobalElementId, Hsla, InspectorElementId, IntoElement, KeyDownEvent, LayoutId,
    ParentElement, Pixels, RenderOnce, ScrollHandle, SharedString, StatefulInteractiveElement as _,
    Style, Styled, Window, div, prelude::*, px, relative, size,
};

use crate::components::label::{Label, LabelTheme};
use crate::components::menu::{DropdownMenu, MenuItem};
use crate::components::popup::PopupPlacement;
use crate::components::scroll_container::{ScrollAxes, ScrollContainerState};
use crate::components::tooltip::Tooltip;
use crate::icons::{Icon, IconName};
use crate::styling::{
    h_flex, invisible_border, keyboard_focus_ring, keyboard_focus_visible, keyed_focus_handle,
};
use crate::theme::{ActiveTheme, TextMetrics, Theme, direction, spacing};
use crate::typography::{TextStyled as _, TextVariant, ellipsized_text};
use gpui_base::A11yDisabledExt;

/// Size of a [`Tabs`] bar, mirroring Gravity's `size` prop.
///
/// | size | item height | item gap | active underline | title/counter/counter font |
/// | ---- | ----------- | -------- | ---------------- | -------------------------- |
/// | `m`  | 36px        | 24px     | 2px              | `text-body-1`              |
/// | `l`  | 40px        | 28px     | 2px              | `text-body-2`              |
/// | `xl` | 44px        | 32px     | 3px              | `text-subheader-3`         |
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabsSize {
    /// `g-tab-list_size_m` — 36px items. The default.
    #[default]
    M,
    /// `g-tab-list_size_l` — 40px items.
    L,
    /// `g-tab-list_size_xl` — 44px items.
    Xl,
}

impl TabsSize {
    /// All sizes, in Gravity's order.
    pub const ALL: [TabsSize; 3] = [Self::M, Self::L, Self::Xl];

    /// The Gravity CSS name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// Height of a tab item (`--_--item-height`).
    pub fn item_height(self) -> Pixels {
        match self {
            Self::M => px(36.0),
            Self::L => px(40.0),
            Self::Xl => px(44.0),
        }
    }

    /// Gap between tab items (`--_--item-gap`).
    pub fn item_gap(self) -> Pixels {
        match self {
            Self::M => px(24.0),
            Self::L => px(28.0),
            Self::Xl => px(32.0),
        }
    }

    /// Thickness of the active indicator (`--_--item-border-width`).
    pub fn indicator_width(self) -> Pixels {
        match self {
            Self::M | Self::L => px(2.0),
            Self::Xl => px(3.0),
        }
    }

    /// Typography of the title and counter (`text-body-1`/`text-body-2`/`text-subheader-3`).
    pub fn metrics(self, theme: &Theme) -> TextMetrics {
        self.text_variant().metrics(theme)
    }

    fn text_variant(self) -> TextVariant {
        match self {
            Self::M => TextVariant::Body1,
            Self::L => TextVariant::Body2,
            Self::Xl => TextVariant::Subheader3,
        }
    }
}

/// How [`Tabs`] handles items that do not fit horizontally, mirroring Gravity's
/// `contentOverflow` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabsOverflow {
    /// Wrap items onto multiple rows (`g-tab-list_overflow_wrap`, the default).
    #[default]
    Wrap,
    /// Keep one row and scroll it horizontally (`g-tab-list_overflow_scroll`).
    Scroll,
    /// Put overflowing tabs in a More menu (`g-tab-list_overflow_collapse`).
    Collapse,
}

/// One tab of a [`Tabs`] bar, mirroring the props of Gravity's `Tab`.
#[derive(Clone, Debug, PartialEq)]
pub struct TabItem {
    id: SharedString,
    title: SharedString,
    content: Option<AnyView>,
    counter: Option<SharedString>,
    icon: Option<IconName>,
    icon_size: Pixels,
    label: Option<(SharedString, LabelTheme)>,
    width: Option<Pixels>,
    disabled: bool,
    hover_title: Option<SharedString>,
    tooltip: Option<SharedString>,
}

impl TabItem {
    /// A tab with `id` (the value reported by `on_change`) and a text title.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            content: None,
            counter: None,
            icon: None,
            icon_size: px(16.0),
            label: None,
            width: None,
            disabled: false,
            hover_title: None,
            tooltip: None,
        }
    }

    pub fn content_view(mut self, content: impl Into<AnyView>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// A counter shown after the title in the hint colour (Gravity's `counter` prop).
    pub fn counter(mut self, counter: impl Into<SharedString>) -> Self {
        self.counter = Some(counter.into());
        self
    }

    /// A convenience alias of [`TabItem::counter`] for numeric counters.
    pub fn counter_value(self, counter: usize) -> Self {
        self.counter(counter.to_string())
    }

    /// A Gravity icon shown before the title (Gravity's `icon` prop).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the icon width and height. The default is 16 px.
    pub fn icon_size(mut self, size: impl Into<Pixels>) -> Self {
        self.icon_size = size.into();
        self
    }

    /// Shows a Gravity Label badge after the title and counter.
    pub fn label(mut self, content: impl Into<SharedString>, theme: LabelTheme) -> Self {
        self.label = Some((content.into(), theme));
        self
    }

    /// Sets a tab's width. Long titles truncate to fit the remaining space.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Disabled tab: rendered in the hint colour and skipped by mouse/keyboard navigation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn hover_title(mut self, text: impl Into<SharedString>) -> Self {
        self.hover_title = Some(text.into());
        self
    }

    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// The tab value (Gravity's `value`).
    pub fn id(&self) -> &SharedString {
        &self.id
    }

    /// Whether the tab is disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }
}

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

/// A controlled Gravity tab bar.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::prelude::*;
/// # use gravity_uikit::{TabItem, Tabs};
/// # fn build() -> impl gpui::IntoElement {
/// Tabs::new("main")
///     .active("first")
///     .item(TabItem::new("first", "First Tab"))
///     .item(TabItem::new("second", "Active Tab").counter("3"))
///     .on_change(|_, _, _| {})
/// # }
/// ```
#[derive(Clone, IntoElement)]
pub struct Tabs {
    id: SharedString,
    items: Vec<TabItem>,
    active: SharedString,
    size: TabsSize,
    overflow: TabsOverflow,
    more_label: SharedString,
    activate_on_focus: bool,
    on_change: Option<ChangeHandler>,
}

impl Tabs {
    /// A tab bar with `id` (used for element and focus-handle ids).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            active: SharedString::default(),
            size: TabsSize::M,
            overflow: TabsOverflow::Wrap,
            more_label: "More".into(),
            activate_on_focus: false,
            on_change: None,
        }
    }

    /// Add one tab.
    pub fn item(mut self, item: TabItem) -> Self {
        self.items.push(item);
        self
    }

    /// Add several tabs.
    pub fn items(mut self, items: impl IntoIterator<Item = TabItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// The id of the active tab (Gravity's `value`).
    pub fn active(mut self, active: impl Into<SharedString>) -> Self {
        self.active = active.into();
        self
    }

    /// The size of the bar (default [`TabsSize::M`]).
    pub fn size(mut self, size: TabsSize) -> Self {
        self.size = size;
        self
    }

    /// How items that do not fit are handled (default [`TabsOverflow::Wrap`]).
    pub fn overflow(mut self, overflow: TabsOverflow) -> Self {
        self.overflow = overflow;
        self
    }

    /// Sets the overflow trigger label, corresponding to Gravity's `moreLabel`.
    pub fn more_label(mut self, label: impl Into<SharedString>) -> Self {
        self.more_label = label.into();
        self
    }

    /// Activate tabs as they receive keyboard focus (Gravity's `activateOnFocus`, default
    /// `false`).
    pub fn activate_on_focus(mut self, activate_on_focus: bool) -> Self {
        self.activate_on_focus = activate_on_focus;
        self
    }

    /// Called with the id of the clicked (or keyboard-activated) tab.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl std::fmt::Debug for Tabs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tabs")
            .field("id", &self.id)
            .field("items", &self.items)
            .field("active", &self.active)
            .field("size", &self.size)
            .field("overflow", &self.overflow)
            .field("activate_on_focus", &self.activate_on_focus)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.overflow == TabsOverflow::Collapse {
            let id = ElementId::Name(format!("{}-collapse", self.id).into());
            CollapseTabs {
                id,
                tabs: Some(self),
            }
            .into_any_element()
        } else {
            self.render_strip(None, window, cx).into_any_element()
        }
    }
}

#[derive(Default)]
struct TabsScroll {
    handle: ScrollHandle,
    scrollbar: ScrollContainerState,
    focused: Option<SharedString>,
    rtl: Option<bool>,
}

#[derive(Clone, Copy, PartialEq)]
struct TabLayout {
    left: Pixels,
    width: Pixels,
    viewport: Pixels,
    overflow: Pixels,
}

impl TabLayout {
    fn needs_reveal(self, previous: Option<Self>, changed: bool, offset: Pixels) -> bool {
        if !changed && previous == Some(self) {
            return false;
        }
        let left = self.left + offset;
        left < Pixels::ZERO || left + self.width > self.viewport
    }
}

fn tab_layout(scroll: &ScrollHandle, index: usize) -> Option<TabLayout> {
    let tab = scroll.bounds_for_item(index)?;
    let viewport = scroll.bounds();
    Some(TabLayout {
        left: tab.left() - viewport.left(),
        width: tab.size.width,
        viewport: viewport.size.width,
        overflow: scroll.max_offset().x,
    })
}

impl Tabs {
    fn render_strip(self, more: Option<TabsMore>, window: &mut Window, cx: &mut App) -> Div {
        let theme = cx.theme().clone();
        let direction = direction(cx);
        let rtl = direction.is_rtl();
        let more_focused =
            more.is_some() && keyed_focus_handle(more_focus_id(&self.id), window, cx).1;
        let more = more.map(|more| more.render(&self, &theme, window, cx));
        let Self {
            id,
            items,
            active,
            size,
            overflow,
            activate_on_focus,
            on_change,
            ..
        } = self;
        let rtl_scroll = rtl && overflow == TabsOverflow::Scroll;
        let variant = size.text_variant();
        let item_height = size.item_height();
        let item_gap = size.item_gap();
        let indicator_width = size.indicator_width();
        let line_color: Hsla = theme.color.line_generic.into();
        let text_secondary: Hsla = theme.color.text_secondary.into();
        let text_primary: Hsla = theme.color.text_primary.into();
        let text_hint: Hsla = theme.color.text_hint.into();
        let brand: Hsla = theme.color.line_brand.into();
        let focus_color = theme.color.line_focus;

        let focus_handles: Vec<Option<FocusHandle>> = items
            .iter()
            .map(|item| {
                if item.disabled {
                    None
                } else {
                    Some(keyed_focus_handle(tab_focus_id(&id, &item.id), window, cx).0)
                }
            })
            .collect();
        let focused_index = focus_handles.iter().position(|handle| {
            handle
                .as_ref()
                .is_some_and(|handle| handle.is_focused(window))
        });
        let scroll = if overflow == TabsOverflow::Scroll {
            let scroll_id = ElementId::Name(format!("{id}-scroll").into());
            let state = window.use_keyed_state(scroll_id, cx, |_, _| TabsScroll::default());
            let focused_id = focused_index.map(|index| items[index].id.clone());
            let scroll = state.update(cx, |state, _| {
                let changed = state.rtl != Some(rtl) || state.focused != focused_id;
                let reveal = focused_index.map(|index| {
                    let physical = if rtl_scroll {
                        items.len() - index
                    } else {
                        index
                    };
                    if changed && state.rtl == Some(rtl) {
                        state.handle.scroll_to_item(physical);
                    }
                    (physical, changed, tab_layout(&state.handle, physical))
                });
                state.rtl = Some(rtl);
                state.focused = focused_id;
                (state.handle.clone(), state.scrollbar.clone(), reveal)
            });
            Some(scroll)
        } else {
            None
        };
        let nav: Vec<_> = items
            .iter()
            .zip(focus_handles.iter())
            .filter_map(|(item, handle)| {
                handle
                    .as_ref()
                    .map(|handle| (item.id.clone(), handle.clone()))
            })
            .collect();

        let nav = Rc::new(nav);
        let list_id = ElementId::Name(format!("{id}-list").into());
        let mut list = h_flex()
            .id(list_id)
            .role(gpui::Role::TabList)
            .aria_orientation(gpui::accesskit::Orientation::Horizontal)
            .when(rtl && !rtl_scroll, Styled::flex_row_reverse)
            .items_end()
            .gap_x(item_gap);
        list = match &scroll {
            Some(_) => list.w_full().flex_nowrap(),
            None if overflow == TabsOverflow::Collapse => list.flex_nowrap(),
            None => list.flex_wrap(),
        };
        let mut items = items;
        let item_count = items.len();
        if rtl_scroll && item_count > 0 {
            // ScrollHandle needs physical child positions that start at the left edge.
            list = list.child(div().flex_1().mr(-item_gap));
            items.reverse();
        }
        for (position, item) in items.into_iter().enumerate() {
            let index = if rtl_scroll {
                item_count - 1 - position
            } else {
                position
            };
            let tab_id = item.id.clone();
            let is_active = tab_id == active;
            let disabled = item.disabled;
            let handle = focus_handles[index].clone();
            let focus_visible = handle
                .as_ref()
                .is_some_and(|handle| keyboard_focus_visible(handle, window, cx));
            let emphasized = is_active || focus_visible;
            let group = SharedString::from(format!("{id}-tab-{tab_id}"));
            let color = if disabled {
                text_hint
            } else if emphasized {
                text_primary
            } else {
                text_secondary
            };
            let child_color = if emphasized {
                text_secondary
            } else {
                text_hint
            };
            let hover = (!disabled && !emphasized).then(|| (group.clone(), text_secondary));
            let content = tab_content(&item, child_color, hover.as_ref(), rtl);

            let mut tab = div()
                .id(tab_focus_id(&id, &tab_id))
                .debug_selector(|| format!("tab-{tab_id}"))
                .role(gpui::Role::Tab)
                .aria_label(item.title.clone())
                .aria_selected(is_active)
                .aria_position_in_set(index + 1)
                .aria_size_of_set(item_count)
                .group(group)
                .flex()
                .flex_row()
                .when(rtl, Styled::justify_end)
                .items_center()
                .flex_shrink_0()
                .min_w(px(0.0))
                .max_w_full()
                .when_some(item.width, |tab, width| tab.w(width))
                .h(item_height)
                .pt(indicator_width)
                .border_b(indicator_width)
                .border_color(if is_active { brand } else { invisible_border() })
                .text_variant(variant, &theme)
                .text_color(color)
                .relative()
                .child(content);

            if let Some(handle) = handle {
                let click_handler = on_change.clone();
                let click_id = tab_id.clone();
                let handle = handle.tab_stop(is_active && focused_index.is_none() && !more_focused);
                let nav = nav.clone();
                let change_handler = on_change.clone();
                tab = keyboard_focus_ring(
                    tab.track_focus(&handle),
                    &handle,
                    focus_color,
                    px(-2.0),
                    window,
                    cx,
                )
                .cursor_pointer()
                .on_click(move |event, window, cx| {
                    if matches!(event, ClickEvent::Mouse(_))
                        && let Some(handler) = click_handler.as_ref()
                    {
                        handler(&click_id, window, cx);
                    }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let stroke = &event.keystroke;
                    if matches!(stroke.key.as_str(), "enter" | "space")
                        && !stroke.modifiers.modified()
                    {
                        window.prevent_default();
                        cx.stop_propagation();
                        if let Some(handler) = change_handler.as_ref() {
                            handler(&tab_id, window, cx);
                        }
                        return;
                    }
                    let Some(current_index) = nav.iter().position(|(_, item)| item == &handle)
                    else {
                        return;
                    };
                    let target = match (rtl, stroke.key.as_str()) {
                        (false, "left") | (true, "right") => {
                            Some((current_index + nav.len() - 1) % nav.len())
                        }
                        (false, "right") | (true, "left") => Some((current_index + 1) % nav.len()),
                        (_, "home") => Some(0),
                        (_, "end") => Some(nav.len() - 1),
                        _ => None,
                    };
                    if let Some(target) = target {
                        window.prevent_default();
                        cx.stop_propagation();
                        let (value, handle) = &nav[target];
                        window.focus(handle, cx);
                        if activate_on_focus && let Some(handler) = change_handler.as_ref() {
                            handler(value, window, cx);
                        }
                    }
                });
                if !emphasized {
                    tab = tab.hover(move |style| style.text_color(text_primary));
                }
            } else {
                tab = tab.cursor_default();
            }
            list = if let Some(tooltip) = item.tooltip {
                list.child(Tooltip::new(tooltip).trigger(
                    format!("{id}-tooltip-{}", item.id),
                    tab.a11y_disabled(disabled),
                ))
            } else {
                list.child(
                    tab.when_some(item.hover_title, |tab, title| {
                        tab.tooltip(move |window, cx| Tooltip::new(title.clone()).build(window, cx))
                    })
                    .a11y_disabled(disabled),
                )
            };
        }

        list = list.when_some(more, |list, more| list.child(more));
        let list = if let Some((handle, scrollbar, reveal)) = scroll {
            scrollbar
                .wrap(list, &handle, ScrollAxes::Horizontal, cx)
                .when_some(reveal, |strip, (index, changed, previous)| {
                    strip.child(
                        gpui::canvas(
                            move |_, window, cx| {
                                let Some(layout) = tab_layout(&handle, index) else {
                                    return;
                                };
                                if layout.needs_reveal(previous, changed, handle.offset().x) {
                                    handle.scroll_to_item(index);
                                    window.defer(cx, |window, _| window.refresh());
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_0(),
                    )
                })
                .into_any_element()
        } else {
            list.into_any_element()
        };

        div()
            .relative()
            .min_w(px(0.0))
            .when(overflow != TabsOverflow::Wrap, |strip| strip.w_full())
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .when_else(
                        overflow == TabsOverflow::Scroll,
                        |line| line.top(item_height - px(1.0)),
                        Styled::bottom_0,
                    )
                    .h(px(1.0))
                    .bg(line_color),
            )
            .child(list)
    }
}

fn tab_focus_id(id: &str, item: &str) -> ElementId {
    ElementId::Name(format!("{id}-tab-{item}").into())
}

fn more_focus_id(id: &str) -> ElementId {
    ElementId::Name(format!("{id}-more-button").into())
}

fn tab_content(
    item: &TabItem,
    child_color: Hsla,
    hover: Option<&(SharedString, Hsla)>,
    rtl: bool,
) -> Div {
    let title = match &item.content {
        Some(content) => content.clone().into_any_element(),
        None => ellipsized_text(item.title.clone()).into_any_element(),
    };
    let tint = |element: Div| {
        let element = element.flex_shrink_0().text_color(child_color);
        if let Some((group, color)) = hover {
            let color = *color;
            element.group_hover(group.clone(), move |style| style.text_color(color))
        } else {
            element
        }
    };
    h_flex()
        .when(rtl, Styled::flex_row_reverse)
        .items_center()
        .gap(spacing::X2)
        .min_w(px(0.0))
        .when_some(item.icon, |content, icon| {
            content.child(tint(h_flex().items_center()).child(Icon::new(icon).size(item.icon_size)))
        })
        .child(div().min_w_0().overflow_hidden().child(title))
        .when_some(item.counter.clone(), |content, counter| {
            content.child(tint(div()).child(counter))
        })
        .when_some(item.label.as_ref(), |content, (text, theme)| {
            content.child(
                div().flex_shrink_0().child(
                    Label::new(format!("{}-label", item.id))
                        .content(text.clone())
                        .theme(*theme),
                ),
            )
        })
}

fn more_chevron(size: TabsSize) -> Pixels {
    if size == TabsSize::Xl {
        px(20.0)
    } else {
        px(16.0)
    }
}

fn more_content(
    item: &TabItem,
    count: usize,
    size: TabsSize,
    cx: &App,
    emphasized: bool,
    hover_group: Option<SharedString>,
    lone: bool,
) -> Div {
    let theme = cx.theme();
    let rtl = direction(cx).is_rtl();
    let secondary: Hsla = theme.color.text_secondary.into();
    let primary: Hsla = theme.color.text_primary.into();
    let hint: Hsla = theme.color.text_hint.into();
    let tab_tint = if lone || emphasized { secondary } else { hint };
    let count_tint = if emphasized { secondary } else { hint };
    let chevron_tint = if emphasized { primary } else { secondary };
    let hover_tint = hover_group.clone().map(|group| (group, secondary));

    let indicators = h_flex()
        .when(rtl, Styled::flex_row_reverse)
        .items_center()
        .gap(spacing::X2)
        .flex_shrink_0()
        .child(
            div()
                .text_color(count_tint)
                .when_some(hover_group.clone(), |count, group| {
                    count.group_hover(group, move |style| style.text_color(secondary))
                })
                .child(count.to_string()),
        )
        .child(
            h_flex()
                .text_color(chevron_tint)
                .when_some(hover_group, |chevron, group| {
                    chevron.group_hover(group, move |style| style.text_color(primary))
                })
                .child(Icon::new(IconName::ChevronDown).size(more_chevron(size))),
        );
    h_flex()
        .when(rtl, Styled::flex_row_reverse)
        .items_center()
        .gap(spacing::X2)
        .min_w(px(0.0))
        .when(lone, |content| content.w_full().justify_between())
        .child(tab_content(item, tab_tint, hover_tint.as_ref(), rtl))
        .child(indicators)
}

fn collapse(
    widths: &[Pixels],
    active: Option<usize>,
    gap: Pixels,
    available: Pixels,
    mut more_width: impl FnMut(usize) -> Pixels,
) -> Option<Collapse> {
    let count = widths.len();
    let total = widths.iter().fold(px(0.0), |total, width| total + *width)
        + gap * count.saturating_sub(1) as f32;
    if count < 2 || total <= available {
        return None;
    }

    let mut shown = vec![false; count];
    let mut visible_width = px(0.0);
    let mut shown_count = 0;
    if let Some(index) = active {
        shown[index] = true;
        visible_width = widths[index] + gap;
        shown_count = 1;
        if visible_width + more_width(count - 1) > available {
            return Some(Collapse::Lone(index));
        }
    }
    for (index, &width) in widths.iter().enumerate() {
        if shown[index] {
            continue;
        }
        let hidden_count = count - shown_count - 1;
        if hidden_count == 0 || visible_width + width + gap + more_width(hidden_count) > available {
            break;
        }
        shown[index] = true;
        shown_count += 1;
        visible_width += width + gap;
    }

    if shown_count == 0 {
        Some(Collapse::Lone(0))
    } else {
        Some(Collapse::Overflow(shown))
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Collapse {
    Overflow(Vec<bool>),
    Lone(usize),
}

struct CollapseTabs {
    id: ElementId,
    tabs: Option<Tabs>,
}

impl Element for CollapseTabs {
    type RequestLayoutState = ();
    type PrepaintState = AnyElement;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        let height = self.tabs.as_ref().unwrap().size.item_height();
        let mut style = Style {
            size: size(relative(1.).into(), height.into()),
            ..Style::default()
        };
        style.min_size.width = px(0.).into();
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
        let mut tabs = self.tabs.take().unwrap();
        let more = tabs.split_overflow(bounds.size.width, window, cx);
        tabs.keep_overflow_focus(more.as_ref(), window, cx);
        let mut strip = tabs.render_strip(more, window, cx).into_any_element();
        strip.prepaint_as_root(bounds.origin, bounds.size.into(), window, cx);
        strip
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        strip: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        strip.paint(window, cx);
    }
}

impl Tabs {
    fn split_overflow(
        &mut self,
        width: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<TabsMore> {
        if self.items.len() < 2 {
            return None;
        }
        let theme = cx.theme().clone();
        let rtl = direction(cx).is_rtl();
        let tint = theme.color.text_hint.into();
        let variant = self.size.text_variant();
        let measure = |content: Div, window: &mut Window, cx: &mut App| {
            content
                .text_variant(variant, &theme)
                .into_any_element()
                .layout_as_root(
                    size(AvailableSpace::MaxContent, AvailableSpace::MaxContent),
                    window,
                    cx,
                )
                .width
        };
        let widths: Vec<_> = self
            .items
            .iter()
            .map(|item| {
                item.width
                    .unwrap_or_else(|| measure(tab_content(item, tint, None, rtl), window, cx))
            })
            .collect();
        let selected = self.items.iter().position(|item| item.id == self.active);
        let more_label = TabItem::new("", self.more_label.clone());
        let collapse = collapse(
            &widths,
            selected,
            self.size.item_gap(),
            width,
            |hidden_count| {
                let content =
                    more_content(&more_label, hidden_count, self.size, cx, false, None, false);
                measure(content, window, cx)
            },
        )?;
        let mut menu_items = Vec::new();
        let mut trigger = None;
        for (index, item) in std::mem::take(&mut self.items).into_iter().enumerate() {
            match &collapse {
                Collapse::Overflow(shown) if shown[index] => self.items.push(item),
                Collapse::Lone(selected) if *selected == index => trigger = Some(item),
                _ => menu_items.push(item),
            }
        }

        Some(TabsMore {
            menu_items,
            trigger,
            width,
        })
    }

    fn keep_overflow_focus(&self, more: Option<&TabsMore>, window: &mut Window, cx: &mut App) {
        let (more_focus, more_focused) = keyed_focus_handle(more_focus_id(&self.id), window, cx);
        if let Some(more) = more {
            for item in more.menu_items.iter().chain(more.trigger.iter()) {
                if !item.disabled
                    && keyed_focus_handle(tab_focus_id(&self.id, &item.id), window, cx).1
                {
                    more_focus.focus(window, cx);
                    break;
                }
            }
        } else if more_focused {
            if let Some(item) = self
                .items
                .iter()
                .filter(|item| !item.disabled)
                .find(|item| item.id == self.active)
                .or_else(|| self.items.iter().find(|item| !item.disabled))
            {
                keyed_focus_handle(tab_focus_id(&self.id, &item.id), window, cx)
                    .0
                    .focus(window, cx);
            }
        }
    }
}

struct TabsMore {
    menu_items: Vec<TabItem>,
    trigger: Option<TabItem>,
    width: Pixels,
}

impl TabsMore {
    fn render(self, tabs: &Tabs, theme: &Theme, window: &mut Window, cx: &mut App) -> DropdownMenu {
        let rtl = direction(cx).is_rtl();
        let id = &tabs.id;
        let size = tabs.size;
        let on_change = tabs.on_change.clone();
        let trigger_id = more_focus_id(id);
        let (focus, _) = keyed_focus_handle(trigger_id.clone(), window, cx);
        let open = window.use_keyed_state(
            ElementId::Name(format!("{id}-more-open").into()),
            cx,
            |_, _| false,
        );
        let is_open = *open.read(cx);
        let lone = self.trigger.is_some();
        let emphasized = keyboard_focus_visible(&focus, window, cx) || is_open;
        let trigger_item = self
            .trigger
            .unwrap_or_else(|| TabItem::new("", tabs.more_label.clone()));
        let trigger_color = if lone || emphasized {
            theme.color.text_primary
        } else {
            theme.color.text_secondary
        };
        let group = SharedString::from(format!("{id}-more"));
        let trigger = h_flex()
            .id(trigger_id)
            .group(group.clone())
            .items_center()
            .h(size.item_height())
            .pt(size.indicator_width())
            .border_b(size.indicator_width())
            .border_color(if lone {
                theme.color.line_brand.into()
            } else {
                invisible_border()
            })
            .when(lone, |trigger| trigger.w(self.width))
            .cursor_pointer()
            .text_variant(size.text_variant(), theme)
            .text_color(trigger_color)
            .hover(|style| style.text_color(theme.color.text_primary))
            .relative()
            .child(more_content(
                &trigger_item,
                self.menu_items.len(),
                size,
                cx,
                emphasized,
                Some(group),
                lone,
            ));
        let trigger = keyboard_focus_ring(
            trigger,
            &focus,
            theme.color.line_focus,
            px(-2.0),
            window,
            cx,
        );
        let primary: Hsla = theme.color.text_primary.into();
        let secondary: Hsla = theme.color.text_secondary.into();
        let hint: Hsla = theme.color.text_hint.into();

        DropdownMenu::new(format!("{id}-more"))
            .trigger(trigger)
            .trigger_focus(focus)
            .trigger_label(format!("{} {}", trigger_item.title, self.menu_items.len()))
            .placements([PopupPlacement::BottomStart, PopupPlacement::BottomEnd])
            .items(self.menu_items.into_iter().map(|item| {
                MenuItem::new(item.id.clone(), item.title.clone())
                    .disabled(item.disabled)
                    .content_with_highlight(move |highlighted| {
                        let title = if item.disabled {
                            hint
                        } else if highlighted {
                            primary
                        } else {
                            secondary
                        };
                        let detail = if highlighted { secondary } else { hint };
                        tab_content(&item, detail, None, rtl)
                            .text_color(title)
                            .when(rtl, Styled::w_full)
                    })
            }))
            .on_open_change(move |value, _, cx| {
                open.update(cx, |open, cx| {
                    *open = value;
                    cx.notify();
                });
            })
            .on_select(move |item, window, cx| {
                if let Some(handler) = &on_change {
                    handler(&item, window, cx);
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn scrolling_tabs_keep_their_height_and_pass_vertical_swipes_to_the_page(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Page(ScrollHandle);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(160.)).child(
                    crate::ScrollContainer::new("page")
                        .height(px(120.))
                        .with_scroll_handle(self.0.clone())
                        .child(
                            div().flex_none().child(
                                Tabs::new("strip")
                                    .active("A")
                                    .overflow(TabsOverflow::Scroll)
                                    .items(
                                        ["A", "B", "C"]
                                            .map(|name| TabItem::new(name, name).width(px(100.))),
                                    ),
                            ),
                        )
                        .child(
                            div()
                                .debug_selector(|| "after-strip".into())
                                .flex_none()
                                .h(px(500.)),
                        ),
                )
            }
        }
        cx.update(crate::init);
        let outer = ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| Page(outer.clone()));
        cx.run_until_parked();
        let swipe = |cx: &mut gpui::VisualTestContext, x: f32, y: f32| {
            cx.simulate_event(gpui::ScrollEvent {
                position: gpui::point(px(40.), px(12.)),
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(x), px(y))),
                touch_phase: gpui::TouchPhase::Started,
                ..Default::default()
            });
            cx.run_until_parked();
        };
        assert_eq!(
            cx.debug_bounds("after-strip").unwrap().top(),
            TabsSize::M.item_height()
        );
        swipe(cx, -42., -1.);
        assert_eq!(cx.debug_bounds("tab-A").unwrap().left(), px(-42.));
        assert_eq!(outer.offset().y, px(0.));
        assert_eq!(
            cx.debug_bounds("after-strip").unwrap().top(),
            TabsSize::M.item_height()
        );
        swipe(cx, -1., -24.);
        assert_eq!(outer.offset().y, px(-24.));
        assert_eq!(cx.debug_bounds("tab-A").unwrap().left(), px(-42.));
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn collapsed_tabs_expose_the_selected_trigger_and_hidden_items(cx: &mut gpui::TestAppContext) {
        struct Example(SharedString);
        impl gpui::Render for Example {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(120.)).child(
                    Tabs::new("compact")
                        .active(self.0.clone())
                        .overflow(TabsOverflow::Collapse)
                        .items(["First", "Disabled", "Last"].map(|name| {
                            TabItem::new(name, name)
                                .width(px(100.))
                                .disabled(name == "Disabled")
                        }))
                        .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                            this.0 = value.clone();
                            cx.notify();
                        })),
                )
            }
        }
        cx.update(crate::init);
        let (view, cx) = cx.add_window_view(|_, _| Example("Last".into()));
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        let tree = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, _| window.debug_a11y_tree_json())
                .unwrap()
        };
        let closed = tree(cx);
        assert!(closed.contains(r#""expanded": false"#));
        assert!(closed.contains("Last 2"), "{closed}");
        cx.simulate_keystrokes("down");
        let open = tree(cx);
        assert!(open.contains(r#""expanded": true"#));
        assert!(open.contains(r#""role": "Menu""#));
        assert_eq!(open.matches(r#""role": "MenuItem""#).count(), 2, "{open}");
        assert!(open.contains("First") && open.contains("Disabled"));
        cx.simulate_keystrokes("enter");
        assert!(tree(cx).contains("First 2"));
        cx.update(|_, cx| assert_eq!(view.read(cx).0.as_ref(), "First"));
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn tab_focus_reveals_enabled_items_before_selection(cx: &mut gpui::TestAppContext) {
        struct Example(SharedString);
        impl gpui::Render for Example {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(160.)).child(
                    Tabs::new("demo")
                        .active(self.0.clone())
                        .overflow(TabsOverflow::Scroll)
                        .items(["First", "Disabled", "Last"].map(|name| {
                            TabItem::new(name, name)
                                .width(px(100.))
                                .disabled(name == "Disabled")
                        }))
                        .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                            this.0 = value.clone();
                            cx.notify();
                        })),
                )
            }
        }
        cx.update(crate::init);
        let (view, cx) = cx.add_window_view(|_, _| Example("First".into()));
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        let visible = |cx: &mut gpui::VisualTestContext, name: &'static str| {
            cx.run_until_parked();
            let bounds = cx.debug_bounds(name).unwrap();
            assert!(
                bounds.left() >= px(0.) && bounds.right() <= px(160.),
                "{bounds:?}"
            );
        };
        visible(cx, "tab-First");
        cx.simulate_keystrokes("right");
        visible(cx, "tab-Last");
        cx.update(|_, cx| assert_eq!(view.read(cx).0.as_ref(), "First"));
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        cx.update(|_, cx| assert_eq!(view.read(cx).0.as_ref(), "Last"));
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert!(tree.contains(r#""role": "TabList""#));
        assert_eq!(tree.matches(r#""role": "Tab""#).count(), 3);
        assert_eq!(tree.matches(r#""selected": true"#).count(), 1);
        cx.simulate_keystrokes("right");
        visible(cx, "tab-First");
        cx.simulate_keystrokes("end");
        visible(cx, "tab-Last");
        cx.simulate_keystrokes("home");
        visible(cx, "tab-First");
    }

    #[test]
    fn focused_tab_follows_layout_changes_but_allows_manual_scrolling() {
        let wide = TabLayout {
            left: px(409.),
            width: px(58.),
            viewport: px(580.),
            overflow: px(0.),
        };
        let narrow = TabLayout {
            viewport: px(190.),
            overflow: px(277.),
            ..wide
        };
        assert!(narrow.needs_reveal(Some(wide), false, px(0.)));
        assert!(!narrow.needs_reveal(Some(wide), false, px(-277.)));
        assert!(!narrow.needs_reveal(Some(narrow), false, px(0.)));
        assert!(narrow.needs_reveal(Some(narrow), true, px(0.)));
        let mirrored = TabLayout {
            left: px(0.),
            ..narrow
        };
        assert!(mirrored.needs_reveal(Some(wide), false, px(-277.)));
        assert!(!mirrored.needs_reveal(Some(wide), false, px(0.)));
    }

    #[test]
    fn collapse_keeps_selected_tab_with_its_real_width() {
        let widths = [px(70.), px(90.), px(130.), px(100.)];
        let plan = |available| collapse(&widths, Some(2), px(24.), px(available), |_| px(60.));
        assert_eq!(plan(462.), None);
        assert_eq!(
            plan(308.),
            Some(Collapse::Overflow(vec![true, false, true, false]))
        );
        assert_eq!(plan(213.), Some(Collapse::Lone(2)));
        assert_eq!(
            plan(214.),
            Some(Collapse::Overflow(vec![false, false, true, false]))
        );
        assert_eq!(
            collapse(&[px(130.)], Some(0), px(24.), px(60.), |_| px(60.)),
            None,
        );
    }

    #[test]
    fn collapse_reserves_space_for_the_rendered_hidden_count() {
        let widths = vec![px(30.); 11];
        let more_width = |count| if count >= 10 { px(65.) } else { px(55.) };
        assert_eq!(
            collapse(&widths, Some(0), px(24.), px(108.), more_width),
            Some(Collapse::Lone(0)),
        );
        assert_eq!(
            collapse(&widths, Some(0), px(24.), px(119.), more_width),
            Some(Collapse::Overflow(vec![
                true, false, false, false, false, false, false, false, false, false, false
            ])),
        );
    }

    #[test]
    fn sizes_match_gravity_metrics() {
        assert_eq!(TabsSize::ALL.map(TabsSize::name), ["m", "l", "xl"]);
        assert_eq!(TabsSize::M.item_height(), px(36.0));
        assert_eq!(TabsSize::L.item_height(), px(40.0));
        assert_eq!(TabsSize::Xl.item_height(), px(44.0));
        assert_eq!(TabsSize::M.item_gap(), px(24.0));
        assert_eq!(TabsSize::L.item_gap(), px(28.0));
        assert_eq!(TabsSize::Xl.item_gap(), px(32.0));
        assert_eq!(TabsSize::M.indicator_width(), px(2.0));
        assert_eq!(TabsSize::Xl.indicator_width(), px(3.0));
    }

    #[test]
    fn tabs_size_typography_uses_gravity_scale() {
        let theme = Theme::light();
        assert_eq!(TabsSize::M.metrics(&theme).font_size, px(13.0));
        assert_eq!(TabsSize::L.metrics(&theme).font_size, px(15.0));
        assert_eq!(TabsSize::Xl.metrics(&theme).font_size, px(17.0));
    }

    #[test]
    fn tab_items_are_builder_values() {
        let item = TabItem::new("first", "First Tab")
            .counter_value(3)
            .icon(IconName::Gear)
            .disabled(true);
        assert_eq!(item.id(), "first");
        assert_eq!(item.counter.as_ref().map(|value| value.as_str()), Some("3"));
        assert!(item.disabled);
    }
}
