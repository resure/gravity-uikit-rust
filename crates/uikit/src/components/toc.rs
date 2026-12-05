//! Gravity [`Toc`] — table of contents navigation.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/Toc/`: `Toc.tsx`, `types.ts`,
//! `TocSections/TocSections.tsx` (+ SCSS) and `TocItem/TocItem.tsx` (+ SCSS, CSS block
//! `.g-toc-item`). Structure and metrics follow the SCSS: every link is a flex row with
//! `6px 6px` block/inline-end padding, `12px * depth` inline-start padding, a 2px inline-start
//! border (`line-generic`, `line-brand` when active), `body-1` text, `text-secondary` colour
//! (`text-primary` active, `text-complementary` on hover) and a minimum height of 18px. Nesting
//! is rendered from `TocItem::children` up to the web depth limit of 6 levels.
//!
//! Deviations from web:
//!
//! * Items take any GPUI element as content ([`TocItem::new`] accepts `impl IntoElement`); the
//!   web accepts a React node. `href` navigation is not implemented — the active value changes via
//!   [`Toc::on_update`] / [`Toc::on_item_click`], matching the port-wide "links call on_click"
//!   rule.
//! * The web scrolls the `<ul>` (`overflow: hidden auto`); scrolling is left to the parent
//!   container in GPUI.
//! * The `:focus-visible` outline (`outline-offset: -2px`, `calc(focus-border-radius + 2px)`) is
//!   approximated with the theme's 2px focus-ring shadow.
//! * No `aria-current`/`data-qa` attributes.

use std::fmt;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, IntoElement, RenderOnce, SharedString, Styled,
    Window, div, prelude::*, px,
};

use crate::styling::{keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, spacing};

/// The maximum depth rendered by the web component (`TocSections` stops at `depth > 6`).
pub const TOC_MAX_DEPTH: usize = 6;

/// One entry of a [`Toc`] (Gravity `TocItem`).
pub struct TocItem {
    value: Option<SharedString>,
    content: AnyElement,
    children: Vec<TocItem>,
}

impl TocItem {
    /// A TOC entry whose content is any element (usually [`crate::Text`]).
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            value: None,
            content: content.into_any_element(),
            children: Vec::new(),
        }
    }

    /// The value reported by [`Toc::on_update`] when the item is activated.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Appends a nested entry (rendered at depth + 1).
    pub fn item(mut self, child: TocItem) -> Self {
        self.children.push(child);
        self
    }

    /// Appends several nested entries.
    pub fn items(mut self, children: impl IntoIterator<Item = TocItem>) -> Self {
        self.children.extend(children);
        self
    }
}

impl fmt::Debug for TocItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TocItem")
            .field("value", &self.value)
            .field("children", &self.children.len())
            .finish_non_exhaustive()
    }
}

type TocUpdateHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>;
type TocClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A table of contents.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Toc, TocItem, Text};
/// # fn build() -> impl gpui::IntoElement {
/// Toc::new("toc")
///     .item(TocItem::new(Text::new("Overview")).value("overview"))
///     .value("overview")
///     .on_update(|_value, _window, _cx| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct Toc {
    id: SharedString,
    items: Vec<TocItem>,
    value: Option<SharedString>,
    on_update: Option<TocUpdateHandler>,
    on_item_click: Option<TocClickHandler>,
}

impl Toc {
    /// An empty table of contents.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            value: None,
            on_update: None,
            on_item_click: None,
        }
    }

    /// Replaces the list of top-level items.
    pub fn items(mut self, items: impl IntoIterator<Item = TocItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// Appends a top-level item.
    pub fn item(mut self, item: TocItem) -> Self {
        self.items.push(item);
        self
    }

    /// The currently active item value (Gravity `value`).
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Called with the item value when an item with one is activated (Gravity `onUpdate`).
    pub fn on_update(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_update = Some(Rc::new(handler));
        self
    }

    /// Called on every item click, including items without a value (Gravity `onItemClick`).
    pub fn on_item_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_click = Some(Rc::new(handler));
        self
    }
}

impl fmt::Debug for Toc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Toc")
            .field("id", &self.id)
            .field("items", &self.items.len())
            .field("value", &self.value)
            .finish_non_exhaustive()
    }
}

/// The inline-start padding of a link at `depth` (`12px * depth`, capped at 6 in the SCSS).
fn depth_padding(depth: usize) -> gpui::Pixels {
    let depth = depth.clamp(1, TOC_MAX_DEPTH);
    spacing::X3 * (depth as f32)
}

#[allow(clippy::too_many_arguments)]
fn render_level(
    items: Vec<TocItem>,
    depth: usize,
    parent_id: &SharedString,
    path: &str,
    theme: &Theme,
    active: &Option<SharedString>,
    on_update: Option<&TocUpdateHandler>,
    on_item_click: Option<&TocClickHandler>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let mut level = v_flex().w_full();
    if depth > TOC_MAX_DEPTH {
        return level;
    }

    for (index, item) in items.into_iter().enumerate() {
        let item_path = if path.is_empty() {
            format!("{index}")
        } else {
            format!("{path}-{index}")
        };
        let element_id = ElementId::Name(format!("{parent_id}-item-{item_path}").into());
        let (focus_handle, _) = keyed_focus_handle(element_id.clone(), window, cx);
        let focus_ring = theme.shadows.focus_ring.clone();
        let is_active = match (&item.value, active) {
            (Some(value), Some(active)) => value == active,
            _ => false,
        };
        let base_color = if is_active {
            theme.color.text_primary
        } else {
            theme.color.text_secondary
        };
        let hover_color = theme.color.text_complementary;
        let border_color = if is_active {
            theme.color.line_brand
        } else {
            theme.color.line_generic
        };

        let mut link = div()
            .id(element_id)
            .flex()
            .items_center()
            .min_h(px(18.0))
            .pt(px(6.0))
            .pb(px(6.0))
            .pr(px(6.0))
            .pl(depth_padding(depth))
            .border_l_2()
            .border_color(border_color)
            .text_color(base_color)
            .font_family(theme.font_sans)
            .text_size(theme.typography.body_1.font_size)
            .line_height(theme.typography.body_1.line_height)
            .cursor_pointer()
            .track_focus(&focus_handle)
            .focus(move |link| link.shadow(focus_ring.clone()))
            .child(item.content);

        if !is_active {
            link = link.hover(move |link| link.text_color(hover_color));
        }

        let update = on_update.cloned();
        let click = on_item_click.cloned();
        let value = item.value.clone();
        if value.is_some() || click.is_some() {
            link = link.on_click(move |event: &ClickEvent, window, cx| {
                if let Some(handler) = &click {
                    handler(event, window, cx);
                }
                if let (Some(value), Some(handler)) = (value.clone(), &update) {
                    handler(value, window, cx);
                }
            });
        }

        level = level.child(link);

        if !item.children.is_empty() && depth < TOC_MAX_DEPTH {
            level = level.child(render_level(
                item.children,
                depth + 1,
                parent_id,
                &item_path,
                theme,
                active,
                on_update,
                on_item_click,
                window,
                cx,
            ));
        }
    }

    level
}

impl RenderOnce for Toc {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let level = render_level(
            self.items,
            1,
            &self.id,
            "",
            &theme,
            &self.value,
            self.on_update.as_ref(),
            self.on_item_click.as_ref(),
            window,
            cx,
        );
        div().id(ElementId::Name(self.id)).child(level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_padding_follows_scss() {
        assert_eq!(depth_padding(1), spacing::X3);
        assert_eq!(depth_padding(2), px(24.0));
        assert_eq!(depth_padding(6), px(72.0));
        // The SCSS caps the `@for` loop at 6; the helper clamps accidental deeper levels.
        assert_eq!(depth_padding(7), px(72.0));
    }

    #[test]
    fn max_depth_matches_web() {
        assert_eq!(TOC_MAX_DEPTH, 6);
    }
}
