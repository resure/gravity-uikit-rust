//! Gravity [`DefinitionList`] — a `<dl>`-style list of term/definition pairs.
//!
//! Ported from `@gravity-ui/uikit`'s `DefinitionList` (`DefinitionList.tsx`,
//! `components/DefinitionListItem.tsx`, `DefinitionList.scss`, v8.3.0): horizontal lists with a
//! 300px term column and a dotted leader, vertical lists, the `responsive` mode, `nameMaxWidth` /
//! `contentMaxWidth`, the `copyText` clipboard button and the `note` help marker. CSS class block:
//! `.g-definition-list`.
//!
//! Deviations from the web component:
//! * Items are added through [`DefinitionList::item`] (Gravity's `<DefinitionList.Item>`),
//!   because the list passes its direction and width options down to the items.
//! * `copyText` writes to the system clipboard; the copy button is invisible until hovered or
//!   focused (as on the web), where the web shows it when the definition is hovered — GPUI has no
//!   group-hover, so the button reacts to its own hover instead.
//! * The `note` help marker is rendered as a `circle-question` icon with a native GPUI tooltip
//!   styled after the Gravity popup; the full `HelpMark` popover is a separate component.
//! * The dotted leader uses GPUI's dashed border (GPUI only supports solid and dashed borders).
//! * A browser `<dl>` has no fixed term width on narrow screens; this port keeps Gravity's fixed
//!   300px term column unless `responsive` or `direction: vertical` is used.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::*, px,
};

use crate::icons::{Icon, IconName};
use crate::styling::keyed_focus_handle;
use crate::theme::{ActiveTheme, Theme};
use crate::typography::TextStyled;

/// The default term column width (`--_--term-width`).
const DEFAULT_TERM_WIDTH: Pixels = px(300.0);
/// The gap between terms and definitions (`--g-spacing-1`).
const COLUMN_GAP: Pixels = px(4.0);
/// The vertical gap between horizontal items (`--_--item-block-start`).
const HORIZONTAL_ITEM_GAP: Pixels = px(16.0);
/// The vertical gap between vertical items (`--g-spacing-3`).
const VERTICAL_ITEM_GAP: Pixels = px(12.0);
/// The horizontal space reserved on the end of the list for copy buttons (`--g-spacing-7`).
const COPY_BUTTON_SPACE: Pixels = px(28.0);

/// The layout direction of a definition list, mirroring Gravity's `direction` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DefinitionListDirection {
    /// Terms and values side by side (default).
    #[default]
    Horizontal,
    /// Term above the value.
    Vertical,
}

impl DefinitionListDirection {
    /// The Gravity CSS name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Tooltip content for a term note, styled after the Gravity tooltip.
struct NoteTooltip {
    text: SharedString,
}

impl Render for NoteTooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .max_w(px(240.0))
            .rounded(theme.radius.m)
            .border_1()
            .border_color(theme.color.line_generic)
            .bg(theme.color.base_float)
            .px(px(8.0))
            .py(px(4.0))
            .shadow(theme.shadows.float.clone())
            .text_color(theme.color.text_primary)
            .text_metrics(theme.typography.body_1, theme)
            .child(self.text.clone())
    }
}

type CopyHandler = Rc<dyn Fn(&str) + 'static>;

/// One term/definition pair (Gravity's `<DefinitionList.Item>`).
#[derive(IntoElement)]
pub struct DefinitionListItem {
    id: Option<SharedString>,
    name: Option<AnyElement>,
    content: Option<AnyElement>,
    note: Option<SharedString>,
    copy_text: Option<SharedString>,
    on_copy: Option<CopyHandler>,
    term_width: Option<Pixels>,
    content_width: Option<Pixels>,
    direction: DefinitionListDirection,
    responsive: bool,
}

impl DefinitionListItem {
    /// An item whose term is `name` (Gravity's `name` prop) and with no value yet.
    pub fn new(name: impl IntoElement) -> Self {
        Self {
            id: None,
            name: Some(name.into_any_element()),
            content: None,
            note: None,
            copy_text: None,
            on_copy: None,
            term_width: None,
            content_width: None,
            direction: DefinitionListDirection::Horizontal,
            responsive: false,
        }
    }

    /// The definition/value (Gravity `children`). A missing value renders an em dash, like the
    /// `—` the web component substitutes.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// A help note shown after the term; hover the help icon to read it (Gravity `note`).
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Text copied by the copy button (Gravity `copyText`).
    pub fn copy_text(mut self, copy_text: impl Into<SharedString>) -> Self {
        self.copy_text = Some(copy_text.into());
        self
    }

    /// Called after the copy button wrote the text to the clipboard.
    pub fn on_copy(mut self, handler: impl Fn(&str) + 'static) -> Self {
        self.on_copy = Some(Rc::new(handler));
        self
    }

    /// An optional id for the item. It is only needed for keyboard focus tracking of the copy
    /// button (each focusable element needs a stable unique id); without it the copy button is
    /// still clickable with the mouse but not focusable through the keyboard.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    fn with_layout(
        mut self,
        direction: DefinitionListDirection,
        responsive: bool,
        term_width: Option<Pixels>,
        content_width: Option<Pixels>,
    ) -> Self {
        self.direction = direction;
        self.responsive = responsive;
        self.term_width = term_width;
        self.content_width = content_width;
        self
    }

    fn render_item(
        mut self,
        window: &mut Window,
        cx: &mut App,
        theme: &Theme,
        index: usize,
    ) -> AnyElement {
        let horizontal = self.direction == DefinitionListDirection::Horizontal;

        // A note is the Gravity `HelpMark`: a question icon that opens a small tooltip.
        let mut term = div()
            .flex()
            .flex_row()
            .items_baseline()
            .flex_shrink_0()
            .overflow_hidden()
            .text_color(theme.color.text_secondary);
        term = term.child(div().child(self.name.take().unwrap_or_else(|| "—".into_any_element())));
        if let Some(note) = self.note.clone() {
            let tooltip = note.clone();
            let note_id = self
                .id
                .as_ref()
                .map(|id| ElementId::Name(format!("{id}-note").into()))
                .unwrap_or_else(|| {
                    ElementId::Name(format!("gravity-definition-note-{index}").into())
                });
            term = term.child(
                div()
                    .id(note_id)
                    .ml(px(2.0))
                    .child(
                        Icon::new(IconName::CircleQuestion)
                            .size(px(16.0))
                            .color(theme.color.text_secondary),
                    )
                    .tooltip(move |_window, cx| {
                        cx.new(|_| NoteTooltip {
                            text: tooltip.clone(),
                        })
                        .into()
                    }),
            );
        }

        let mut term_container = div()
            .flex()
            .flex_row()
            .items_baseline()
            .overflow_hidden()
            .child(term);
        if horizontal {
            if self.responsive || self.term_width.is_none() {
                // `flex: 1 0 min-content` in the SCSS.
                term_container = term_container.flex_grow().flex_shrink_0();
            } else {
                let width = self.term_width.unwrap_or(DEFAULT_TERM_WIDTH);
                term_container = term_container
                    .w(width)
                    .max_w(width)
                    .flex_shrink_0();
            }
            if let Some(width) = self.content_width {
                term_container = term_container.max_w(width);
            }
            term_container = term_container.child(
                div()
                    .flex_grow()
                    .flex_shrink_0()
                    .min_w(px(25.0))
                    .mx(px(2.0))
                    .border_b_1()
                    .border_dashed()
                    .border_color(theme.color.line_generic_active),
            );
        } else {
            term_container = term_container.flex_grow().flex_shrink_0();
        }

        // The definition: the value or an em dash, plus the optional copy button.
        let value = self
            .content
            .take()
            .unwrap_or_else(|| "—".into_any_element());
        let mut definition = div()
            .flex()
            .flex_col()
            .flex_shrink()
            .min_w(px(0.0))
            .overflow_hidden();
        if let Some(width) = self.content_width {
            definition = definition.w(width).max_w(width);
        }

        if let Some(copy_text) = self.copy_text.clone() {
            let hover_background: Hsla = theme.color.base_simple_hover.into();
            let focus_ring = theme.shadows.focus_ring.clone();
            let copy_id = self
                .id
                .as_ref()
                .map(|id| ElementId::Name(format!("{id}-copy").into()))
                .unwrap_or_else(|| {
                    ElementId::Name(format!("gravity-definition-copy-{index}").into())
                });
            let mut copy_button = div()
                .absolute()
                .top(px(-3.0))
                .right(px(-28.0))
                .flex()
                .items_center()
                .justify_center()
                .w(px(24.0))
                .h(px(24.0))
                .rounded(theme.radius.s)
                .cursor_pointer()
                .opacity(0.0)
                .hover(move |style| style.opacity(1.0).bg(hover_background))
                .child(
                    Icon::new(IconName::Copy)
                        .size(px(16.0))
                        .color(theme.color.text_secondary),
                )
                .id(copy_id);

            // The copy button is only focusable when the item has a stable id.
            if let Some(id) = self.id.as_ref() {
                let handle: FocusHandle = keyed_focus_handle(
                    ElementId::Name(format!("{id}-copy").into()),
                    window,
                    cx,
                )
                .0;
                copy_button = copy_button
                    .track_focus(&handle)
                    .focus(move |style| style.opacity(1.0).shadow(focus_ring.clone()));
            }

            let on_copy = self.on_copy.clone();
            let click_text = copy_text.clone();
            copy_button = copy_button.on_click(move |_, _, cx| {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(click_text.to_string()));
                if let Some(on_copy) = on_copy.as_ref() {
                    on_copy(click_text.as_ref());
                }
            });

            definition = definition.child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .child(value)
                    .child(copy_button),
            );
        } else {
            definition = definition.child(value);
        }

        let mut item = div()
            .flex()
            .items_baseline()
            .gap(COLUMN_GAP)
            .w_full();
        if horizontal {
            item = item.flex_row();
        } else {
            item = item
                .flex_col()
                .items_start()
                .gap(px(2.0));
        }
        item.child(term_container).child(definition).into_any_element()
    }
}

impl RenderOnce for DefinitionListItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        self.render_item(window, cx, &theme, 0)
    }
}

/// A Gravity definition list.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{DefinitionList, DefinitionListItem};
/// # fn build() -> impl gpui::IntoElement {
/// DefinitionList::new()
///     .item(DefinitionListItem::new("Name").content("Value"))
///     .item(DefinitionListItem::new("Copied").content("Value").copy_text("Value").id("copied"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct DefinitionList {
    direction: DefinitionListDirection,
    responsive: bool,
    name_max_width: Option<Pixels>,
    content_max_width: Option<Pixels>,
    items: Vec<DefinitionListItem>,
}

impl DefinitionList {
    /// A horizontal definition list.
    pub fn new() -> Self {
        Self {
            direction: DefinitionListDirection::Horizontal,
            responsive: false,
            name_max_width: None,
            content_max_width: None,
            items: Vec::new(),
        }
    }

    /// Terms above values (`vertical`) or side by side (`horizontal`, the default).
    pub fn direction(mut self, direction: DefinitionListDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Lets the term column take the available width instead of Gravity's fixed 300px
    /// (Gravity `responsive`).
    pub fn responsive(mut self, responsive: bool) -> Self {
        self.responsive = responsive;
        self
    }

    /// Overrides the term column width (Gravity `nameMaxWidth`).
    pub fn name_max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.name_max_width = Some(width.into());
        self
    }

    /// Overrides the definition width (Gravity `contentMaxWidth`).
    pub fn content_max_width(mut self, width: impl Into<Pixels>) -> Self {
        self.content_max_width = Some(width.into());
        self
    }

    /// Appends one item.
    pub fn item(mut self, item: DefinitionListItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends several items.
    pub fn items(mut self, items: impl IntoIterator<Item = DefinitionListItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl Default for DefinitionList {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for DefinitionList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let has_copy = self.items.iter().any(|item| item.copy_text.is_some());
        let vertical = self.direction == DefinitionListDirection::Vertical;
        let gap = if vertical {
            VERTICAL_ITEM_GAP
        } else {
            HORIZONTAL_ITEM_GAP
        };

        let mut root = div()
            .flex()
            .flex_col()
            .gap(gap)
            .w_full()
            .text_metrics(theme.typography.body_1, &theme);
        if has_copy {
            root = root.pr(COPY_BUTTON_SPACE);
        }

        for (index, item) in self.items.into_iter().enumerate() {
            let item = item.with_layout(
                self.direction,
                self.responsive,
                self.name_max_width,
                self.content_max_width,
            );
            root = root.child(item.render_item(window, cx, &theme, index));
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_names_match_gravity_classes() {
        assert_eq!(DefinitionListDirection::Horizontal.name(), "horizontal");
        assert_eq!(DefinitionListDirection::Vertical.name(), "vertical");
    }
}
