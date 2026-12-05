//! Gravity [`List`] + [`ListItemView`] — desktop list rows in the Gravity visual language.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/List/` (`List.tsx`, `List.scss`, CSS
//! block `.g-list`) and `src/components/ListItemView/` (`ListItemView.tsx`,
//! `ListItemView.scss` + `constants.ts`, CSS block `.g-list-item-view`). This is a *desktop*
//! list, not the full web List: the web component owns item data, keyboard cursor, typeahead,
//! drag & drop and virtualization — the port keeps the visual anatomy and the controlled
//! selection model, which is what a native app needs:
//!
//! * [`ListItemView`] is one row: `startContent`/icon, title/description or custom content,
//!   `endContent`, `s`/`m`/`l`/`xl` sizes, `selected`/`active`/`hovered`/`disabled` states and
//!   `nestedLevel` indentation, with the exact metrics from `ListItemView.scss`
//!   (`min-height` 24/28/36/44px, inline padding 8/12/16/16px, radius `s`…`xl`, line-height
//!   18px/20px, block padding = (min-height − line-height) / 2, `text-body-1` / `text-body-2`).
//!   A description adds one line-height to the row height, like `&_has-description`.
//! * [`List`] is a controlled container: rows are rendered top to bottom with optional 1px
//!   separators, and when `selectable` is on it injects `selected`/`active` from its props and
//!   turns row activation into an `on_select(id)` callback.
//!
//! Deviations from web:
//!
//! * **No virtualization**: all rows are laid out by GPUI (a plain flex column). The gallery
//!   demos are small; `use_native_list`-style virtualized lists can wrap [`ListItemView`] later.
//! * **No drag & drop, no typeahead, no roving keyboard cursor**: rows are individual tab stops
//!   (focus ring added for keyboard accessibility, which the web row suppresses) and Enter/Space
//!   activate them; `active` is app-controlled (`ListItemView::active` / `List::active`).
//! * **No `check` selection box chrome in the row's grid slots**: `selection_style` supports
//!   `highlight` (default), `check` (the brand check mark slot) and `none`, but there is no
//!   drag-handle/collapsed-toggle slot (no drag & drop and no collapsible rows).
//! * The web `background: base-fill` token does not exist in the ported theme; an unselected row
//!   is transparent (which is what the token falls back to in the web too — see the storybook).
//! * `aria-*`/`role` attributes and the CSS custom-property API (`--g-list-item-view-*`) are not
//!   ported; sizes and content are builder methods instead.

use std::fmt;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Hsla, IntoElement, Pixels, RenderOnce, SharedString,
    Styled, Window, div, prelude::*, px,
};

use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, spacing};

/// The size of a list row (Gravity `size`, `s`/`m`/`l`/`xl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListSize {
    /// 24px row (`s`).
    S,
    /// 28px row (`m`). The default.
    #[default]
    M,
    /// 36px row (`l`).
    L,
    /// 44px row, `body-2` text (`xl`).
    Xl,
}

impl ListSize {
    pub const ALL: [Self; 4] = [Self::S, Self::M, Self::L, Self::Xl];

    /// The Gravity CSS name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// `--g-list-item-view-min-height` / `$height-*` (24/28/36/44px).
    pub const fn min_height(self) -> Pixels {
        match self {
            Self::S => px(24.0),
            Self::M => px(28.0),
            Self::L => px(36.0),
            Self::Xl => px(44.0),
        }
    }

    /// `--g-list-item-view-padding-inline` (8/12/16/16px).
    pub const fn padding_inline(self) -> Pixels {
        match self {
            Self::S => spacing::X2,
            Self::M => spacing::X3,
            Self::L | Self::Xl => spacing::X4,
        }
    }

    /// The row's line height (18px, or 20px for `xl`).
    pub const fn line_height(self) -> Pixels {
        match self {
            Self::Xl => px(20.0),
            _ => px(18.0),
        }
    }

    /// The block padding: `(min-height − line-height) / 2`.
    pub fn padding_block(self) -> Pixels {
        (self.min_height() - self.line_height()) / 2.0
    }

    /// The corner radius (`--g-list-item-view-border-radius` per size).
    pub fn radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
    }

    /// The size of the control slots (`--_--controls-size`: 20/24/24/24px).
    pub const fn controls_size(self) -> Pixels {
        match self {
            Self::S => px(20.0),
            Self::M | Self::L | Self::Xl => px(24.0),
        }
    }

    /// The gap between slots (`--g-list-item-view-controls-gap`, 8px).
    pub const fn controls_gap(self) -> Pixels {
        spacing::X2
    }

    /// The size of the icons inside the slots (`--_--controls-icon-size`: 12px for `s`, 16px
    /// otherwise).
    pub const fn controls_icon_size(self) -> Pixels {
        match self {
            Self::S => px(12.0),
            Self::M | Self::L | Self::Xl => px(16.0),
        }
    }

    /// The typography variant of the row content.
    pub fn text_variant(self) -> crate::typography::TextVariant {
        match self {
            Self::Xl => crate::typography::TextVariant::Body2,
            _ => crate::typography::TextVariant::Body1,
        }
    }
}

/// How a selected row is indicated (Gravity `selectionStyle`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListSelectionStyle {
    /// Selection background (`base-selection`) — the default.
    #[default]
    Highlight,
    /// A brand-coloured check mark in front of the content.
    Check,
    /// No selection indication (the app is expected to draw its own).
    None,
}

impl ListSelectionStyle {
    /// The Gravity CSS/JS name, e.g. `"highlight"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Highlight => "highlight",
            Self::Check => "check",
            Self::None => "none",
        }
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// One row of a [`List`] (Gravity `ListItemView`).
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{ListItemView, ListSize, IconName};
/// # fn build() -> impl gpui::IntoElement {
/// ListItemView::new("inbox")
///     .title("Inbox")
///     .description("Unread first")
///     .icon(IconName::Envelope)
///     .size(ListSize::M)
/// # }
/// ```
#[derive(IntoElement)]
pub struct ListItemView {
    id: SharedString,
    title: Option<SharedString>,
    description: Option<SharedString>,
    content: Option<AnyElement>,
    start_content: Option<AnyElement>,
    end_content: Option<AnyElement>,
    icon: Option<IconName>,
    size: Option<ListSize>,
    selected: bool,
    active: bool,
    hovered: bool,
    disabled: bool,
    indent: usize,
    selection_style: ListSelectionStyle,
    focusable: bool,
    on_click: Option<ClickHandler>,
}

impl ListItemView {
    /// A row with `id` (also used as its element/focus id inside a list).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: None,
            description: None,
            content: None,
            start_content: None,
            end_content: None,
            icon: None,
            size: None,
            selected: false,
            active: false,
            hovered: false,
            disabled: false,
            indent: 0,
            selection_style: ListSelectionStyle::Highlight,
            focusable: true,
            on_click: None,
        }
    }

    /// The title line.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The secondary description line (adds a line to the row height).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Custom content instead of the title/description pair (`children` in Gravity).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// The leading content slot (`startContent`); usually an [`Icon`].
    pub fn start_content(mut self, content: impl IntoElement) -> Self {
        self.start_content = Some(content.into_any_element());
        self
    }

    /// A Gravity icon as the leading content.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The trailing content slot (`endContent`).
    pub fn end_content(mut self, content: impl IntoElement) -> Self {
        self.end_content = Some(content.into_any_element());
        self
    }

    /// The row size (Gravity `size`); defaults to the [`List`] size, then `m`.
    pub fn size(mut self, size: ListSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Selected state (`base-selection` background or check mark, see `selection_style`).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Active state (Gravity's keyboard cursor; `base-generic-medium` background).
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Forces the hover background without an actual pointer hover (Gravity `hovered` prop).
    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    /// Disabled state: hint-coloured text, no pointer interaction, no callbacks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Indentation level of nested rows (`nestedLevel`); one level is `controls-size` wide.
    pub fn indent(mut self, indent: usize) -> Self {
        self.indent = indent;
        self
    }

    /// How selection is shown (Gravity `selectionStyle`).
    pub fn selection_style(mut self, style: ListSelectionStyle) -> Self {
        self.selection_style = style;
        self
    }

    /// Whether the row takes keyboard focus (default `true`).
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// The row activation handler.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl fmt::Debug for ListItemView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ListItemView")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("description", &self.description)
            .field("size", &self.size)
            .field("selected", &self.selected)
            .field("active", &self.active)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

/// The resolved colours of a row, following `ListItemView.scss`.
struct RowColors {
    text: Hsla,
    description: Hsla,
    background: Hsla,
    background_hover: Hsla,
}

fn row_colors(theme: &Theme, selected: bool, active: bool, disabled: bool) -> RowColors {
    let c = &theme.color;
    if disabled {
        return RowColors {
            text: c.text_hint.into(),
            description: c.text_hint.into(),
            background: Hsla::transparent_black(),
            background_hover: Hsla::transparent_black(),
        };
    }
    let background = if selected && active {
        c.base_selection_hover.into()
    } else if selected {
        c.base_selection.into()
    } else if active {
        c.base_generic_medium.into()
    } else {
        Hsla::transparent_black()
    };
    let background_hover = if selected {
        c.base_selection_hover.into()
    } else if active {
        c.base_generic_medium.into()
    } else {
        c.base_simple_hover.into()
    };
    RowColors {
        text: c.text_primary.into(),
        description: c.text_secondary.into(),
        background,
        background_hover,
    }
}

/// One Gravity list row. See [`List`] for the container.
impl RenderOnce for ListItemView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            description,
            content,
            start_content,
            end_content,
            icon,
            size,
            selected,
            active,
            hovered,
            disabled,
            indent,
            selection_style,
            focusable: row_focusable,
            on_click,
        } = self;

        let theme = cx.theme().clone();
        let size = size.unwrap_or_default();
        let colors = row_colors(&theme, selected, active, disabled);
        let line_height = size.line_height();
        let metrics = size.text_variant().metrics(&theme);
        let clickable = !disabled && on_click.is_some();
        let focusable = !disabled && row_focusable && clickable;

        let element_id = ElementId::Name(id);
        let focus_handle = if focusable {
            Some(keyed_focus_handle(element_id.clone(), window, cx).0)
        } else {
            None
        };
        let focus_ring = theme.shadows.focus_ring.clone();
        let hover_background = colors.background_hover;

        let mut row = h_flex()
            .id(element_id)
            .items_center()
            .w_full()
            .min_h(size.min_height())
            .pt(size.padding_block())
            .pb(size.padding_block())
            .pl(size.padding_inline())
            .pr(size.padding_inline())
            .gap(size.controls_gap())
            .rounded(size.radius(&theme))
            .bg(colors.background)
            .text_color(colors.text)
            .font_family(theme.font_sans)
            .text_size(metrics.font_size)
            .line_height(metrics.line_height);

        if let Some(focus_handle) = focus_handle.as_ref() {
            row = row
                .track_focus(focus_handle)
                .focus(move |row| row.shadow(focus_ring.clone()));
        }

        if disabled {
            row = row.cursor_default();
        } else if clickable {
            row = row
                .cursor_pointer()
                .hover(move |row| row.bg(hover_background))
                .on_click(move |event: &ClickEvent, window, cx| {
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                });
        } else if hovered {
            row = row.bg(hover_background);
        }

        // Nested-level spacer (`--_--nested-level`).
        if indent > 0 {
            row = row.child(
                div()
                    .flex_shrink_0()
                    .w(size.controls_size() * indent as f32)
                    .h(size.controls_size()),
            );
        }

        // Selection check slot (`selectionStyle="check"`).
        if selection_style == ListSelectionStyle::Check {
            let check_color = theme.color.text_brand;
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .w(size.controls_size())
                    .h(size.controls_size())
                    .text_color(check_color)
                    .child(if selected {
                        Icon::new(IconName::Check)
                            .size(size.controls_icon_size())
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    }),
            );
        }

        // Start content slot: an explicit element wins over the icon shortcut.
        if let Some(start_content) = start_content {
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .child(start_content),
            );
        } else if let Some(icon) = icon {
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .child(Icon::new(icon).size(size.controls_icon_size())),
            );
        }

        // Content: custom element or the title + description stack.
        if let Some(content) = content {
            row = row.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.0))
                    .justify_center()
                    .child(content),
            );
        } else {
            let mut content_column = v_flex().flex_1().min_w(px(0.0)).justify_center();
            if let Some(title) = title {
                content_column = content_column.child(div().h(line_height).child(title));
            }
            if let Some(description) = description {
                content_column = content_column.child(
                    div()
                        .h(line_height)
                        .text_color(colors.description)
                        .child(description),
                );
            }
            row = row.child(content_column);
        }

        // End content slot.
        if let Some(end_content) = end_content {
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .flex_shrink_0()
                    .child(end_content),
            );
        }

        row
    }
}

/// A controlled desktop list of [`ListItemView`] rows.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{List, ListItemView};
/// # fn build() -> impl gpui::IntoElement {
/// List::new("languages")
///     .selectable(true)
///     .selected(Some("rust".into()))
///     .item(ListItemView::new("rust").title("Rust"))
///     .on_select(|_id, _window, _cx| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct List {
    id: SharedString,
    rows: Vec<ListItemView>,
    size: Option<ListSize>,
    selectable: bool,
    selection_style: ListSelectionStyle,
    selected: Option<SharedString>,
    active: Option<SharedString>,
    separators: bool,
    on_select: Option<Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>>,
}

impl List {
    /// An empty list.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            rows: Vec::new(),
            size: None,
            selectable: false,
            selection_style: ListSelectionStyle::Highlight,
            selected: None,
            active: None,
            separators: false,
            on_select: None,
        }
    }

    /// The default size of the rows (`m` when unset).
    pub fn size(mut self, size: ListSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Appends a row.
    pub fn item(mut self, row: ListItemView) -> Self {
        self.rows.push(row);
        self
    }

    /// Appends several rows.
    pub fn items(mut self, rows: impl IntoIterator<Item = ListItemView>) -> Self {
        self.rows.extend(rows);
        self
    }

    /// Enables row selection (`selected`/`on_select`/`selection_style`).
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// How selection is shown (`selectionStyle`, default `highlight`).
    pub fn selection_style(mut self, style: ListSelectionStyle) -> Self {
        self.selection_style = style;
        self
    }

    /// The selected row id (Gravity controlled selection).
    pub fn selected(mut self, selected: Option<SharedString>) -> Self {
        self.selected = selected;
        self
    }

    /// The active (keyboard cursor) row id.
    pub fn active(mut self, active: Option<SharedString>) -> Self {
        self.active = active;
        self
    }

    /// Draws a 1px `line-generic` separator between rows.
    pub fn separators(mut self, separators: bool) -> Self {
        self.separators = separators;
        self
    }

    /// Called with the row id when a row is activated.
    pub fn on_select(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl fmt::Debug for List {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("List")
            .field("id", &self.id)
            .field("rows", &self.rows.len())
            .field("size", &self.size)
            .field("selectable", &self.selectable)
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for List {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let Self {
            id,
            rows,
            size,
            selectable,
            selection_style,
            selected,
            active,
            separators,
            on_select,
        } = self;

        let mut container = v_flex().id(ElementId::Name(id.clone())).w_full();
        let row_count = rows.len();
        for (index, mut row) in rows.into_iter().enumerate() {
            if row.size.is_none() {
                if let Some(size) = size {
                    row.size = Some(size);
                }
            }
            row.selection_style = selection_style;
            if selectable || selected.is_some() || active.is_some() {
                row.selected = selected.as_ref() == Some(&row.id);
                row.active = active.as_ref() == Some(&row.id);
            }
            if row.on_click.is_none() && selectable && !row.disabled {
                if let Some(handler) = on_select.clone() {
                    let row_id = row.id.clone();
                    row.on_click = Some(Rc::new(move |_event: &ClickEvent, window, cx| {
                        handler(row_id.clone(), window, cx);
                    }));
                }
            }
            container = container.child(row);
            if separators && index + 1 < row_count {
                container = container.child(
                    div()
                        .w_full()
                        .h(px(1.0))
                        .flex_shrink_0()
                        .bg(theme.color.line_generic),
                );
            }
        }
        container
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_metrics_match_list_item_view_scss() {
        assert_eq!(ListSize::S.min_height(), px(24.0));
        assert_eq!(ListSize::M.min_height(), px(28.0));
        assert_eq!(ListSize::L.min_height(), px(36.0));
        assert_eq!(ListSize::Xl.min_height(), px(44.0));
        assert_eq!(ListSize::S.padding_inline(), px(8.0));
        assert_eq!(ListSize::M.padding_inline(), px(12.0));
        assert_eq!(ListSize::L.padding_inline(), px(16.0));
        assert_eq!(ListSize::M.padding_block(), px(5.0));
        assert_eq!(ListSize::Xl.padding_block(), px(12.0));
        assert_eq!(ListSize::S.controls_size(), px(20.0));
        assert_eq!(ListSize::M.controls_size(), px(24.0));
        assert_eq!(ListSize::S.controls_icon_size(), px(12.0));
        assert_eq!(ListSize::M.controls_icon_size(), px(16.0));
        assert_eq!(ListSize::Xl.controls_icon_size(), px(16.0));
    }

    #[test]
    fn selection_style_names_match_gravity() {
        assert_eq!(ListSelectionStyle::Highlight.name(), "highlight");
        assert_eq!(ListSelectionStyle::Check.name(), "check");
        assert_eq!(ListSelectionStyle::None.name(), "none");
    }

    #[test]
    fn row_colours_follow_scss() {
        let theme = Theme::light();
        let selected = row_colors(&theme, true, false, false);
        assert_eq!(selected.background, theme.color.base_selection.into());
        let active = row_colors(&theme, false, true, false);
        assert_eq!(active.background, theme.color.base_generic_medium.into());
        let disabled = row_colors(&theme, false, false, true);
        assert_eq!(disabled.text, theme.color.text_hint.into());
    }
}
