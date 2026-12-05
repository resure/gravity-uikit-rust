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
//! tab through the ordinary click handler.
//!
//! # Deviations from the web component
//!
//! * This is the tab **bar** only. The web composition is `TabProvider` + `TabList` +
//!   `TabPanel`; GPUI has no context provider, so `Tabs` owns the `value`/`onUpdate` pair and the
//!   application renders the active panel itself (a simple `match` on the active id).
//! * `contentOverflow="collapse"` — the web "More" dropdown — is not implemented;
//!   [`TabsOverflow::Wrap`] (the web default) and [`TabsOverflow::Scroll`] are (the latter scrolls
//!   the bar horizontally with GPUI's scroll container). A desktop window is normally wide enough
//!   for wrap mode, and a menu overlay is out of this component's scope.
//! * `label` (`<Label>` badges), `href` links and arbitrary custom tab children of the web `Tab`
//!   are not ported: a tab is `title` + optional `counter` + optional `icon`. Use plain text
//!   children when porting stories that embed other elements.
//! * The web active indicator is an animated (`transition`) underline; GPUI has no CSS
//!   transitions, so the brand underline simply snaps to the active tab. No timers are used to
//!   fake the animation (see the repository interaction-parity notes).
//! * No roving `tabIndex`: every enabled tab is a tab stop. Once one is focused Left/Right cycles
//!   between tabs without leaving the bar, matching the web focus behaviour.

use std::rc::Rc;

use gpui::{
    App, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent, ParentElement, Pixels,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, Window, div, prelude::*, px,
};

use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, invisible_border, keyed_focus_handle};
use crate::theme::{ActiveTheme, TextMetrics, Theme, spacing};
use crate::typography::TextStyled as _;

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
        match self {
            Self::M => theme.typography.body_1,
            Self::L => theme.typography.body_2,
            Self::Xl => theme.typography.subheader_3,
        }
    }
}

/// How [`Tabs`] handles items that do not fit horizontally, mirroring Gravity's
/// `contentOverflow` prop (minus the "More" dropdown, see the module docs).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabsOverflow {
    /// Wrap items onto multiple rows (`g-tab-list_overflow_wrap`, the default).
    #[default]
    Wrap,
    /// Keep one row and scroll it horizontally (`g-tab-list_overflow_scroll`).
    Scroll,
}

/// One tab of a [`Tabs`] bar, mirroring the props of Gravity's `Tab`.
#[derive(Clone, Debug, PartialEq)]
pub struct TabItem {
    id: SharedString,
    title: SharedString,
    counter: Option<SharedString>,
    icon: Option<IconName>,
    disabled: bool,
}

impl TabItem {
    /// A tab with `id` (the value reported by `on_change`) and a text title.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            counter: None,
            icon: None,
            disabled: false,
        }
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

    /// A 16px Gravity icon shown before the title (Gravity's `icon` prop).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Disabled tab: rendered in the hint colour and skipped by mouse/keyboard navigation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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
#[derive(IntoElement)]
pub struct Tabs {
    id: SharedString,
    items: Vec<TabItem>,
    active: SharedString,
    size: TabsSize,
    overflow: TabsOverflow,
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
        let Self {
            id,
            items,
            active,
            size,
            overflow,
            activate_on_focus,
            on_change,
        } = self;

        // Cloned so the focus handles below can borrow `cx` mutably while the theme is still used.
        let theme = cx.theme().clone();
        let metrics = size.metrics(&theme);
        let item_height = size.item_height();
        let item_gap = size.item_gap();
        let indicator_width = size.indicator_width();
        let line_color: Hsla = theme.color.line_generic.into();
        let text_secondary: Hsla = theme.color.text_secondary.into();
        let text_primary: Hsla = theme.color.text_primary.into();
        let text_hint: Hsla = theme.color.text_hint.into();
        let brand: Hsla = theme.color.line_brand.into();
        let focus_ring = theme.shadows.focus_ring.clone();

        // Focus handles for every tab, so Left/Right can move focus without a view round-trip.
        let focus_handles: Vec<Option<FocusHandle>> = items
            .iter()
            .map(|item| {
                if item.disabled {
                    None
                } else {
                    Some(
                        keyed_focus_handle(
                            ElementId::Name(format!("{id}-tab-{}", item.id).into()),
                            window,
                            cx,
                        )
                        .0,
                    )
                }
            })
            .collect();
        // Enabled tabs in visual order: used by the Left/Right/Home/End keyboard handler.
        let nav: Vec<(SharedString, FocusHandle)> = items
            .iter()
            .zip(focus_handles.iter())
            .filter_map(|(item, handle)| {
                handle
                    .as_ref()
                    .map(|handle| (item.id.clone(), handle.clone()))
            })
            .collect();

        let mut tabs_row = h_flex().items_end().gap(item_gap);
        for (index, item) in items.into_iter().enumerate() {
            let TabItem {
                id: tab_id,
                title,
                counter,
                icon,
                disabled,
            } = item;
            let is_active = tab_id == active;
            let handle = focus_handles.get(index).cloned().flatten();
            let group = SharedString::from(format!("{id}-tab-{tab_id}"));
            let color = if disabled {
                text_hint
            } else if is_active {
                text_primary
            } else {
                text_secondary
            };
            // `.g-tab__icon, .g-tab__counter { color: text-hint }` and on hover/active/focus
            // `text-secondary`. GPUI has no descendant selectors, so the hint-coloured children
            // use `group_hover` on their own group (hover) plus the active state; the focus case
            // keeps the hint colour (a deliberate simplification).
            let child_color = if is_active { text_secondary } else { text_hint };
            let hovered_child_color = text_secondary;

            let mut content = h_flex().items_center().gap(spacing::X2).min_w(px(0.0));
            if let Some(icon) = icon {
                let mut icon_box = div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .text_color(child_color);
                if !disabled && !is_active {
                    icon_box =
                        icon_box.group_hover(group.clone(), move |style| {
                            style.text_color(hovered_child_color)
                        });
                }
                content = content.child(icon_box.child(Icon::new(icon).size_16()));
            }
            content = content.child(
                div()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(title),
            );
            if let Some(counter) = counter {
                let mut counter_box = div()
                    .flex_shrink_0()
                    .text_color(child_color)
                    .child(counter);
                if !disabled && !is_active {
                    counter_box = counter_box.group_hover(group.clone(), move |style| {
                        style.text_color(hovered_child_color)
                    });
                }
                content = content.child(counter_box);
            }

            let focus_ring = focus_ring.clone();
            let mut tab = div()
                .id(ElementId::Name(format!("{id}-tab-{tab_id}").into()))
                .group(group)
                .flex()
                .flex_row()
                .items_center()
                .flex_shrink_0()
                .min_w(px(0.0))
                .h(item_height)
                .pt(indicator_width)
                .border_b(indicator_width)
                .border_color(if is_active { brand } else { invisible_border() })
                .rounded(px(2.0))
                .text_metrics(metrics, &theme)
                .text_color(color)
                .child(content);

            if disabled {
                tab = tab.cursor_default();
            } else {
                let click_handler = on_change.clone();
                let click_id = tab_id.clone();
                if let Some(handle) = handle.as_ref() {
                    tab = tab.track_focus(handle);
                }
                tab = tab
                    .cursor_pointer()
                    .on_click(move |_, window, cx| {
                        if let Some(handler) = click_handler.as_ref() {
                            handler(&click_id, window, cx);
                        }
                    })
                    .focus(move |style| style.shadow(focus_ring.clone()));
                // Texts wrapped in `.hover(...)` inherit the primary colour change; the title text
                // inherits the root style, so only the root hover style is needed for it.
                if !is_active {
                    tab = tab.hover(move |style| style.text_color(text_primary));
                }
                if let Some(focus_handle) = handle {
                    let nav = nav.clone();
                    let activate = activate_on_focus;
                    let change_handler = on_change.clone();
                    tab = tab.on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let current_index = nav
                            .iter()
                            .position(|(_, handle)| handle == &focus_handle)
                            .unwrap_or(0);
                        let target = match event.keystroke.key.as_str() {
                            "left" => Some((current_index + nav.len() - 1) % nav.len()),
                            "right" => Some((current_index + 1) % nav.len()),
                            "home" => Some(0),
                            "end" => Some(nav.len() - 1),
                            _ => None,
                        };
                        if let Some(target) = target {
                            cx.stop_propagation();
                            let (value, handle) = &nav[target];
                            window.focus(handle);
                            if activate {
                                if let Some(handler) = change_handler.as_ref() {
                                    handler(value, window, cx);
                                }
                            }
                        }
                    });
                }
            }
            tabs_row = tabs_row.child(tab);
        }

        let list_id = ElementId::Name(format!("{id}-list").into());
        let mut list = div().id(list_id).flex().flex_row().items_end();
        match overflow {
            TabsOverflow::Wrap => {
                // `.g-tab-list` uses an inset box-shadow rather than a border, so the 1px line
                // does not add to the 36/40/44px height. Paint it as an absolutely positioned
                // hairline under the flex rows to keep the metrics identical.
                list = list
                    .flex_wrap()
                    .relative()
                    .child(tabs_row.flex_wrap())
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .h(px(1.0))
                            .bg(line_color),
                    );
            }
            TabsOverflow::Scroll => {
                list = list.overflow_x_scroll().border_b_1().border_color(line_color);
                list = list.child(tabs_row.flex_nowrap());
            }
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
