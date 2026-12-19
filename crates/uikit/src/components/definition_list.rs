//! Gravity [`DefinitionList`] — a `<dl>`-style list of term/definition pairs.
//!
//! Ported from `@gravity-ui/uikit`'s `DefinitionList` (`DefinitionList.tsx`,
//! `components/DefinitionListItem.tsx`, `DefinitionList.scss`, v8.3.0): horizontal lists with a
//! 300px term column and a dotted leader, vertical lists, the `responsive` mode, `nameMaxWidth` /
//! `contentMaxWidth`, the `copyText` clipboard button and the `note` help marker. CSS class block:
//! `.g-definition-list`.
//!
//! Terms and values accept rich GPUI elements. Plain terms use Gravity's intrinsic-width
//! calculation in responsive rows.

use std::{panic::Location, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, ElementId, Hsla, IntoElement, Pixels, RenderOnce, SharedString,
    Styled, TextRun, Window, canvas, div, fill, font, point, prelude::*, px, size,
};

use crate::components::{
    button::{ButtonSize, ButtonView},
    clipboard_button::ClipboardButton,
    help_mark::HelpMark,
};
use crate::selectable_text::selectable_plain_text;
use crate::styling::keyed_focus_handle;
use crate::theme::{ActiveTheme, Theme, direction};
use crate::typography::{TextStyled, TextVariant, TextWordBreak, selectable_wrapped_text};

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

const NOTE_WIDTH: Pixels = px(16.0);
const NOTE_GAP: Pixels = px(4.0);
const LEADER_MIN_WIDTH: Pixels = px(25.0);
const LEADER_MARGIN: Pixels = px(2.0);

type CopyHandler = Rc<dyn Fn(&str) + 'static>;
type NoteBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

enum Note {
    Text(SharedString),
    Rich(NoteBuilder),
}

#[derive(Clone, Copy, Default)]
struct ListLayout {
    direction: DefinitionListDirection,
    responsive: bool,
    term_width: Option<Pixels>,
    content_width: Option<Pixels>,
}

/// One term/definition pair (Gravity's `<DefinitionList.Item>`).
#[derive(IntoElement)]
pub struct DefinitionListItem {
    id: Option<SharedString>,
    location: &'static Location<'static>,
    name: AnyElement,
    content: Option<AnyElement>,
    note: Option<Note>,
    copy_text: Option<SharedString>,
    on_copy: Option<CopyHandler>,
    layout: ListLayout,
    index: Option<usize>,
}

impl DefinitionListItem {
    /// An item whose term is `name` (Gravity's `name` prop) and with no value yet.
    #[track_caller]
    pub fn new(name: impl IntoElement) -> Self {
        Self {
            id: None,
            location: Location::caller(),
            name: name.into_any_element(),
            content: None,
            note: None,
            copy_text: None,
            on_copy: None,
            layout: ListLayout::default(),
            index: None,
        }
    }

    /// The definition/value (Gravity `children`). A missing value renders an em dash, like the
    /// `—` the web component substitutes.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// A help note shown after the term (Gravity `note`).
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        let note = note.into();
        self.note = (!note.is_empty()).then_some(Note::Text(note));
        self
    }

    /// A builder for rich or interactive help content.
    pub fn note_content(
        mut self,
        build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.note = Some(Note::Rich(Rc::new(build)));
        self
    }

    /// Text copied by the copy button (Gravity `copyText`).
    pub fn copy_text(mut self, copy_text: impl Into<SharedString>) -> Self {
        let copy_text = copy_text.into();
        self.copy_text = (!copy_text.is_empty()).then_some(copy_text);
        self
    }

    /// Called after the copy button wrote the text to the clipboard.
    pub fn on_copy(mut self, handler: impl Fn(&str) + 'static) -> Self {
        self.on_copy = Some(Rc::new(handler));
        self
    }

    /// Overrides the row's identity so its focus follows it when the list is reordered.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    fn with_layout(mut self, layout: ListLayout, index: usize) -> Self {
        self.layout = layout;
        self.index = Some(index);
        self
    }
}

impl RenderOnce for DefinitionListItem {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let id: SharedString = self.id.clone().unwrap_or_else(|| match self.index {
            Some(index) => format!("definition-row-{index}").into(),
            None => self.location.to_string().into(),
        });
        let horizontal = self.layout.direction == DefinitionListDirection::Horizontal;
        let rtl = direction(cx).is_rtl();
        let standalone = self.index.is_none();
        let has_copy = self.copy_text.is_some();
        let note_width = if self.note.is_some() {
            NOTE_WIDTH + NOTE_GAP
        } else {
            Pixels::ZERO
        };
        let text = plain_text(&mut self.name);
        let term_width = text
            .as_ref()
            .map(|text| text_width(text.clone(), &theme, window));
        let term_basis = text
            .as_ref()
            .filter(|_| self.layout.responsive && horizontal)
            .map(|text| {
                text.split_whitespace()
                    .map(|word| text_width(word.to_owned().into(), &theme, window))
                    .fold(Pixels::ZERO, Pixels::max)
                    + note_width
                    + LEADER_MIN_WIDTH
                    + LEADER_MARGIN * 2.0
            });
        let center_term = term_width.is_none();
        let term_content = match text {
            Some(text) => selectable_plain_text(ElementId::Name(format!("{id}-term").into()), text)
                .into_any_element(),
            None => self.name,
        };

        let mut name = div()
            .flex()
            .when(rtl, Styled::flex_row_reverse)
            .items_start()
            .min_w_0()
            .gap(NOTE_GAP)
            .when_some(term_width, |name, width| name.w(width + note_width))
            .text_color(theme.color.text_secondary)
            .child(
                div()
                    .min_w_0()
                    .when_some(term_width, |name, width| name.w(width))
                    .child(term_content),
            );
        if let Some(note) = self.note {
            let note_id = format!("{id}-note");
            let marker = match note {
                Note::Text(text) => HelpMark::new(note_id, text),
                Note::Rich(build) => {
                    HelpMark::new(note_id, "").content(move |window, cx| build(window, cx))
                }
            };
            name = name.child(div().flex_shrink_0().mt(px(1.0)).child(marker));
        }
        let mut term = div()
            .flex()
            .when(rtl, Styled::flex_row_reverse)
            .items_start()
            .when(center_term, |term| term.items_center())
            .min_w_0()
            .overflow_hidden()
            .child(name);
        if horizontal {
            term = term.child(leader(&theme, window, center_term));
            if self.layout.responsive {
                term = term
                    .flex_grow_1()
                    .min_w(LEADER_MIN_WIDTH + LEADER_MARGIN * 2.0);
                if let Some(basis) = term_basis {
                    term = term.flex_basis(basis).flex_shrink_0();
                }
            } else {
                term = term
                    .w(self.layout.term_width.unwrap_or(DEFAULT_TERM_WIDTH))
                    .flex_shrink_0();
            }
        }
        if let Some(width) = self.layout.term_width {
            term = term.w(width).max_w(width);
        }

        let mut value = self.content.unwrap_or_else(|| "—".into_any_element());
        let plain_value = plain_text(&mut value);
        let is_plain = plain_value.is_some();
        if let Some(text) = plain_value {
            let value_id = ElementId::Name(format!("{id}-value").into());
            value = if text
                .split_whitespace()
                .any(|word| word.encode_utf16().count() > 20)
            {
                selectable_wrapped_text(value_id, text, TextWordBreak::BreakAll).into_any_element()
            } else {
                selectable_plain_text(value_id, text).into_any_element()
            };
        }
        let value = match self.copy_text {
            Some(text) => copy_value(id.clone(), value, text, self.on_copy, window, cx),
            None if !is_plain => div()
                .flex()
                .when(rtl, Styled::flex_row_reverse)
                .items_start()
                .child(div().min_w_0().max_w_full().child(value))
                .into_any_element(),
            None => value,
        };
        let definition = div()
            .min_w_0()
            .max_w_full()
            .flex_shrink(1.0)
            .when_some(self.layout.content_width, |definition, width| {
                definition.w(width).max_w(width)
            })
            .child(value);

        let row = div()
            .flex()
            .when(rtl, Styled::text_right)
            .when(horizontal, |row| {
                row.when(rtl, Styled::flex_row_reverse)
                    .items_start()
                    .when(center_term, |row| row.items_center())
                    .gap(COLUMN_GAP)
            })
            .when(!horizontal, |row| row.flex_col().items_start().gap(px(2.0)))
            .when(standalone, |row| {
                row.text_variant(TextVariant::Body1, &theme)
            })
            .when(standalone && has_copy, |row| {
                row.when_else(
                    rtl,
                    |row| row.pl(COPY_BUTTON_SPACE),
                    |row| row.pr(COPY_BUTTON_SPACE),
                )
            })
            .child(term)
            .child(definition);
        // Gravity's column baseline alignment shares a physical left edge even in RTL.
        if rtl && !horizontal {
            div()
                .flex()
                .flex_row_reverse()
                .w_full()
                .child(row.min_w_0().max_w_full())
                .into_any_element()
        } else {
            row.w_full().into_any_element()
        }
    }
}

fn plain_text(node: &mut AnyElement) -> Option<SharedString> {
    if let Some(text) = node.downcast_mut::<SharedString>() {
        return Some(text.clone());
    }
    node.downcast_mut::<&'static str>()
        .map(|text| (*text).into())
}

fn text_width(text: SharedString, theme: &Theme, window: &Window) -> Pixels {
    let metrics = theme.typography.body_1;
    let mut font = font(theme.body_font());
    font.weight = metrics.font_weight;
    let run = TextRun {
        len: text.len(),
        font,
        color: theme.color.text_secondary.into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(text, metrics.font_size, &[run], None)
        .width
        .ceil()
}

fn leader(theme: &Theme, window: &Window, centered: bool) -> impl IntoElement {
    let color: Hsla = theme.color.line_generic_active.into();
    let metrics = theme.typography.body_1;
    let text_system = window.text_system();
    let font_id = text_system.resolve_font(&font(theme.body_font()));
    let ascent = text_system.ascent(font_id, metrics.font_size);
    let descent = px(f32::from(text_system.descent(font_id, metrics.font_size)).abs());
    let baseline = (metrics.line_height + ascent - descent) * 0.5;
    let offset = if centered {
        2.0 * baseline - metrics.line_height
    } else {
        baseline - px(1.0)
    };
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let mut x = bounds.left();
            while x + px(1.0) <= bounds.right() {
                window.paint_quad(fill(
                    Bounds::new(point(x, bounds.top()), size(px(1.0), px(1.0))),
                    color,
                ));
                x += px(2.0);
            }
        },
    )
    .h(px(1.0))
    .mt(px(f32::from(offset).round()))
    .mx(LEADER_MARGIN)
    .min_w(LEADER_MIN_WIDTH)
    .flex_grow_1()
    .flex_shrink_0()
}

fn copy_value(
    id: SharedString,
    value: AnyElement,
    text: SharedString,
    on_copy: Option<CopyHandler>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let rtl = direction(cx).is_rtl();
    let button_id: SharedString = format!("{id}-copy").into();
    let (focus, focused) = keyed_focus_handle(ElementId::Name(button_id.clone()), window, cx);
    let group: SharedString = format!("{id}-copy-value").into();
    let button = ClipboardButton::new(button_id, text)
        .size(ButtonSize::S)
        .view(ButtonView::FlatSecondary)
        .automatic_feedback()
        .with_focus_handle(focus)
        .when_some(on_copy, |button, handler| {
            button.on_copy(move |text, _, _, _| handler(text))
        });
    div()
        .flex()
        .when(rtl, Styled::flex_row_reverse)
        .items_start()
        .min_w_0()
        .child(
            div()
                .relative()
                .group(group.clone())
                .min_w_0()
                .max_w_full()
                .child(value)
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .when_else(
                            rtl,
                            |button| button.left(-COPY_BUTTON_SPACE),
                            |button| button.right(-COPY_BUTTON_SPACE),
                        )
                        .w(COPY_BUTTON_SPACE)
                        .flex()
                        .when(rtl, Styled::flex_row_reverse)
                        .items_center()
                        .justify_end()
                        .when(!focused, |button| {
                            button
                                .opacity(0.0)
                                .hover(|style| style.opacity(1.0))
                                .group_hover(group, |style| style.opacity(1.0))
                        })
                        .child(button),
                ),
        )
        .into_any_element()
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
    id: ElementId,
    item_gap: Option<Pixels>,
    direction: DefinitionListDirection,
    responsive: bool,
    name_max_width: Option<Pixels>,
    content_max_width: Option<Pixels>,
    items: Vec<DefinitionListItem>,
}

impl DefinitionList {
    /// A horizontal definition list.
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            item_gap: None,
            direction: DefinitionListDirection::Horizontal,
            responsive: false,
            name_max_width: None,
            content_max_width: None,
            items: Vec::new(),
        }
    }

    /// Sets the identity of this list when multiple lists share a construction site.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = ElementId::Name(id.into());
        self
    }

    /// Overrides Gravity's vertical gap between rows.
    pub fn item_gap(mut self, gap: impl Into<Pixels>) -> Self {
        self.item_gap = Some(gap.into());
        self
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
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for DefinitionList {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let rtl = direction(cx).is_rtl();
        let has_copy = self.items.iter().any(|item| item.copy_text.is_some());
        let gap = self.item_gap.unwrap_or(match self.direction {
            DefinitionListDirection::Vertical => VERTICAL_ITEM_GAP,
            DefinitionListDirection::Horizontal => HORIZONTAL_ITEM_GAP,
        });
        let layout = ListLayout {
            direction: self.direction,
            responsive: self.responsive,
            term_width: self.name_max_width.filter(|width| *width != Pixels::ZERO),
            content_width: self.content_max_width,
        };
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .gap(gap)
            .w_full()
            .text_variant(TextVariant::Body1, theme)
            .text_color(theme.color.text_primary)
            .when(has_copy, |root| {
                root.when_else(
                    rtl,
                    |root| root.pl(COPY_BUTTON_SPACE),
                    |root| root.pr(COPY_BUTTON_SPACE),
                )
            })
            .children(self.items.into_iter().enumerate().map(|(index, item)| {
                let id = item
                    .id
                    .clone()
                    .map_or_else(|| index.into(), ElementId::Name);
                div().id(id).child(item.with_layout(layout, index))
            }))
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
