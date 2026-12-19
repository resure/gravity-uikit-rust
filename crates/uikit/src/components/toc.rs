//! Gravity [`Toc`] — table of contents navigation.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/Toc/`: `Toc.tsx`, `types.ts`,
//! `TocSections/TocSections.tsx` (+ SCSS) and `TocItem/TocItem.tsx` (+ SCSS, CSS block
//! `.g-toc-item`). Structure and metrics follow the SCSS: every link is a flex row with
//! 6px block padding, `12px * depth` inline-start padding, a 2px inline-start
//! border (`line-generic`, `line-brand` when active), `body-1` text, `text-secondary` colour
//! (`text-primary` active, `text-complementary` on hover) and a minimum row height of 30px. Nesting
//! is rendered from `TocItem::children` up to the web depth limit of 6 levels.
//!
//! Deviations from web:
//!
//! * Applications handle item destinations through [`Toc::on_navigate`].
//! * Give the contents a maximum height to scroll independently. Tab navigation reveals
//!   the focused row and draws the inset keyboard outline.
//! * No `aria-current`/`data-qa` attributes.

use std::{cell::Cell, fmt, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, ClickEvent, ElementId, IntoElement, KeyboardButton,
    KeyboardClickEvent, Pixels, RenderOnce, ScrollHandle, SharedString, Styled, Window, canvas,
    div, prelude::*, px,
};

use crate::components::scroll_container::{ScrollAxes, ScrollContainerState};
use crate::styling::{keyboard_focus_ring, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, direction, spacing};

/// The maximum depth rendered by the web component (`TocSections` stops at `depth > 6`).
pub const TOC_MAX_DEPTH: usize = 6;

/// One entry of a [`Toc`] (Gravity `TocItem`).
pub struct TocItem {
    value: Option<SharedString>,
    href: Option<SharedString>,
    content: AnyElement,
    children: Vec<TocItem>,
}

impl TocItem {
    /// A TOC entry whose content is any element (usually [`crate::Text`]).
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            value: None,
            href: None,
            content: content.into_any_element(),
            children: Vec::new(),
        }
    }

    /// The value reported by [`Toc::on_update`] when the item is activated.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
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
            .field("href", &self.href)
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
    max_height: Option<Pixels>,
    on_update: Option<TocUpdateHandler>,
    on_item_click: Option<TocClickHandler>,
    on_navigate: Option<TocUpdateHandler>,
}

impl Toc {
    /// An empty table of contents.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            value: None,
            max_height: None,
            on_update: None,
            on_item_click: None,
            on_navigate: None,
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

    /// Give the contents a height limit so rows scroll within the navigation list.
    pub fn max_height(mut self, height: impl Into<Pixels>) -> Self {
        self.max_height = Some(height.into());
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

    pub fn on_navigate(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_navigate = Some(Rc::new(handler));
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

struct TocRows<'a> {
    id: &'a SharedString,
    active: Option<&'a SharedString>,
    on_update: Option<&'a TocUpdateHandler>,
    on_item_click: Option<&'a TocClickHandler>,
    on_navigate: Option<&'a TocUpdateHandler>,
    theme: &'a Theme,
    rtl: bool,
    rows: Vec<AnyElement>,
    focused_row: Option<usize>,
}

impl TocRows<'_> {
    fn append(
        &mut self,
        items: Vec<TocItem>,
        depth: usize,
        path: &str,
        window: &mut Window,
        cx: &mut App,
    ) {
        for (index, item) in items.into_iter().enumerate() {
            let item_path = if path.is_empty() {
                index.to_string()
            } else {
                format!("{path}-{index}")
            };
            let element_id = ElementId::Name(format!("{}-item-{item_path}", self.id).into());
            let (focus, is_focused) = keyed_focus_handle(element_id.clone(), window, cx);
            let focus = focus.tab_stop(true);
            if is_focused {
                self.focused_row = Some(self.rows.len());
            }
            let active = item
                .value
                .as_ref()
                .is_some_and(|value| Some(value) == self.active);
            let colors = &self.theme.color;
            let base_color = if active {
                colors.text_primary
            } else {
                colors.text_secondary
            };
            let border_color = if active {
                colors.line_brand
            } else {
                colors.line_generic
            };

            let mut link = div()
                .id(element_id)
                .relative()
                .flex()
                .flex_shrink_0()
                .items_center()
                .min_h(px(30.0))
                .py(px(6.0))
                // TocItem.scss leaves its physical left padding in place in RTL.
                .when_else(
                    self.rtl,
                    |link| link.pl(spacing::X3).pr(depth_padding(depth) + px(2.0)),
                    |link| link.pr(px(6.0)).pl(depth_padding(depth) + px(2.0)),
                )
                .rounded(px(4.0))
                .text_color(base_color)
                .font_family(self.theme.body_font())
                .text_size(self.theme.typography.body_1.font_size)
                .line_height(self.theme.typography.body_1.line_height)
                .cursor_pointer()
                .track_focus(&focus)
                .child(
                    div()
                        .absolute()
                        .when_else(self.rtl, Styled::right_0, Styled::left_0)
                        .top_0()
                        .bottom_0()
                        .w(px(2.0))
                        .bg(border_color),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .when(self.rtl, |content| {
                            content.flex().flex_row_reverse().text_right()
                        })
                        .child(div().min_w_0().max_w_full().child(item.content)),
                );

            if !active {
                link = link.hover(|style| style.text_color(colors.text_complementary));
            }

            let update = self.on_update.cloned();
            let click = self.on_item_click.cloned();
            let navigate = self.on_navigate.cloned();
            let value = item.value;
            let href = item.href;
            if update.is_some() || click.is_some() || href.is_some() && navigate.is_some() {
                let has_href = href.is_some();
                let activate = Rc::new(
                    move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
                        if let Some(handler) = &click {
                            handler(event, window, cx);
                        }
                        if let (Some(value), Some(handler)) = (value.as_ref(), &update) {
                            handler(value.clone(), window, cx);
                        }
                        if let (Some(href), Some(handler)) = (href.as_ref(), &navigate) {
                            handler(href.clone(), window, cx);
                        }
                    },
                );
                let pointer_activate = activate.clone();
                let bounds = Rc::new(Cell::new(Bounds::default()));
                let measure = bounds.clone();
                let handle = focus.clone();
                link = link
                    .child(
                        canvas(move |bounds, _, _| measure.set(bounds), |_, (), _, _| {})
                            .absolute()
                            .inset_0(),
                    )
                    .on_click(move |event, window, cx| {
                        if matches!(event, ClickEvent::Mouse(_)) {
                            pointer_activate(event, window, cx);
                        }
                    })
                    .on_key_down(move |event, window, cx| {
                        if event.keystroke.modifiers.modified()
                            || !handle.is_focused(window)
                            || window.default_prevented()
                        {
                            return;
                        }
                        let button = match event.keystroke.key.as_str() {
                            "enter" => KeyboardButton::Enter,
                            "space" if !has_href => KeyboardButton::Space,
                            _ => return,
                        };
                        window.prevent_default();
                        cx.stop_propagation();
                        activate(
                            &ClickEvent::Keyboard(KeyboardClickEvent {
                                button,
                                bounds: bounds.get(),
                            }),
                            window,
                            cx,
                        );
                    });
            }
            self.rows.push(
                keyboard_focus_ring(link, &focus, colors.line_focus, px(-2.0), window, cx)
                    .into_any_element(),
            );

            if depth < TOC_MAX_DEPTH {
                self.append(item.children, depth + 1, &item_path, window, cx);
            }
        }
    }
}

struct TocScroll {
    scroll: ScrollHandle,
    scrollbar: ScrollContainerState,
    focused_row: Option<usize>,
}

impl RenderOnce for Toc {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let direction = direction(cx);
        let rtl = direction.is_rtl();
        let mut contents = TocRows {
            id: &self.id,
            active: self.value.as_ref(),
            on_update: self.on_update.as_ref(),
            on_item_click: self.on_item_click.as_ref(),
            on_navigate: self.on_navigate.as_ref(),
            theme: &theme,
            rtl,
            rows: Vec::new(),
            focused_row: None,
        };
        contents.append(self.items, 1, "", window, cx);

        let list = v_flex()
            .id(ElementId::Name(self.id.clone()))
            .children(contents.rows);
        if let Some(height) = self.max_height {
            let state = window.use_keyed_state(
                ElementId::Name(format!("{}-toc-scroll", self.id).into()),
                cx,
                |_, _| TocScroll {
                    scroll: ScrollHandle::new(),
                    scrollbar: ScrollContainerState::default(),
                    focused_row: None,
                },
            );
            let (scroll, scrollbar) = state.update(cx, |state, _| {
                if state.focused_row != contents.focused_row {
                    state.focused_row = contents.focused_row;
                    if let Some(index) = state.focused_row {
                        state.scroll.scroll_to_item(index);
                    }
                }
                (state.scroll.clone(), state.scrollbar.clone())
            });
            scrollbar
                .wrap_with_direction(
                    list.max_h(height),
                    &scroll,
                    ScrollAxes::Vertical,
                    direction,
                    &theme,
                )
                .into_any_element()
        } else {
            list.into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn keyboard_reveal_preserves_full_row_width(cx: &mut gpui::TestAppContext) {
        struct Contents;
        impl gpui::Render for Contents {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .w(px(200.))
                    .child(Toc::new("contents").max_height(px(60.)).items(
                        ["first", "second", "third"].map(|name| {
                            TocItem::new(div().debug_selector(|| name.into()).w_full().h(px(18.)))
                        }),
                    ))
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Contents);
        cx.run_until_parked();
        let first = cx.debug_bounds("first").unwrap();
        assert_eq!(first.size.width, px(180.));
        assert!(cx.debug_bounds("third").unwrap().top() >= px(60.));
        for _ in 0..3 {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
        }
        let third = cx.debug_bounds("third").unwrap();
        assert_eq!(third.size.width, first.size.width);
        assert!(third.bottom() <= px(60.) && third.top() >= px(0.));
    }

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
