//! Gravity [`Palette`] — a grid of selectable option cells.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/Palette/`: `Palette.tsx`,
//! `Palette.scss` (CSS block `.g-palette`), `utils.ts` (`getPaletteRows`) and `hooks.ts` (the
//! grid keyboard handler). Options are Gravity [`crate::Button`]s in the `flat` view; a selected option
//! uses the `normal` + `selected` combination (selection background + brand-heavy text) exactly
//! like the web component.
//!
//! Layout follows the SCSS: the root is an inline column with an 8px gap, each row an inline flex
//! row with an 8px gap, and every option is a square button of the requested size whose font size
//! comes from the palette size map (14/16/17/20/22px for `xs`/`s`/`m`/`l`/`xl`).
//!
//! Deviations:
//!
//! * Selection is controlled (`value` + `on_update`) as in the web component, but the palettes in
//!   the gallery own the state in an entity.
//! * The web grid is a single tab stop with arrow-key roving focus (`usePaletteGrid`). Here every
//!   enabled option is its own tab stop with Gravity's focus ring; Enter/Space activate it. Arrow
//!   key navigation is left to GPUI's focus system (documented desktop simplification).
//! * `aria-*`/`title` DOM attributes are not part of GPUI; `PaletteOption::title` is not ported.

use std::fmt;
use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Styled, Window,
    div, prelude::*, px,
};

use crate::styling::{h_flex, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, spacing};

/// The size of palette options (Gravity `size` prop, `xs`…`xl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PaletteSize {
    /// 20px square, 14px glyph (`xs`).
    Xs,
    /// 24px square, 16px glyph (`s`).
    S,
    /// 28px square, 17px glyph (`m`). The default.
    #[default]
    M,
    /// 36px square, 20px glyph (`l`).
    L,
    /// 44px square, 22px glyph (`xl`).
    Xl,
}

impl PaletteSize {
    pub const ALL: [Self; 5] = [Self::Xs, Self::S, Self::M, Self::L, Self::Xl];

    /// The Gravity CSS name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// The square side length of an option (Gravity's `size` button height).
    pub const fn height(self) -> Pixels {
        match self {
            Self::Xs => px(20.0),
            Self::S => px(24.0),
            Self::M => px(28.0),
            Self::L => px(36.0),
            Self::Xl => px(44.0),
        }
    }

    /// The glyph font size (`Palette.scss` `_size_*` overrides).
    pub const fn font_size(self) -> Pixels {
        match self {
            Self::Xs => px(14.0),
            Self::S => px(16.0),
            Self::M => px(17.0),
            Self::L => px(20.0),
            Self::Xl => px(22.0),
        }
    }

    /// The corner radius of an option (Gravity's button size radius).
    pub fn radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::Xs => theme.radius.xs,
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
    }
}

/// One option of a [`Palette`] (Gravity `PaletteOption`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteOption {
    value: SharedString,
    content: Option<SharedString>,
    disabled: bool,
}

impl PaletteOption {
    /// An option with `value` as its content.
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            content: None,
            disabled: false,
        }
    }

    /// Custom content shown in the cell (emoji, letter, symbol, …). Uses `value` when absent.
    pub fn content(mut self, content: impl Into<SharedString>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Disables just this option (`aria-readonly` in Gravity).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The option value used in the controlled selection list.
    pub fn value(&self) -> &SharedString {
        &self.value
    }

    /// The rendered content: the explicit content or the value.
    pub fn display_content(&self) -> &SharedString {
        self.content.as_ref().unwrap_or(&self.value)
    }

    /// Whether the option is disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }
}

type PaletteUpdateHandler = Rc<dyn Fn(Vec<SharedString>, &mut Window, &mut App) + 'static>;

/// A grid of selectable options (emoji, letters, symbols, …).
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Palette, PaletteOption};
/// # fn build() -> impl gpui::IntoElement {
/// Palette::new("reactions")
///     .options([PaletteOption::new("+1").content("👍")])
///     .value(["👍"])
///     .on_update(|_value, _window, _cx| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct Palette {
    id: SharedString,
    options: Vec<PaletteOption>,
    value: Vec<SharedString>,
    multiple: bool,
    columns: usize,
    size: PaletteSize,
    disabled: bool,
    on_update: Option<PaletteUpdateHandler>,
}

impl Palette {
    /// An empty palette; fill it with [`Palette::options`].
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            value: Vec::new(),
            multiple: true,
            columns: 6,
            size: PaletteSize::M,
            disabled: false,
            on_update: None,
        }
    }

    /// The list of options (Gravity `options`).
    pub fn options(mut self, options: impl IntoIterator<Item = PaletteOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    /// Appends one option.
    pub fn option(mut self, option: PaletteOption) -> Self {
        self.options.push(option);
        self
    }

    /// The selected values (Gravity `value`).
    pub fn value(mut self, value: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.value = value.into_iter().map(Into::into).collect();
        self
    }

    /// Whether several options can be selected at once (Gravity `multiple`, default `true`).
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// The number of options per row (Gravity `columns`, default `6`).
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// The option size (Gravity `size`, default `m`).
    pub fn size(mut self, size: PaletteSize) -> Self {
        self.size = size;
        self
    }

    /// Disables the whole palette.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the next selection when an option is activated.
    pub fn on_update(
        mut self,
        handler: impl Fn(Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_update = Some(Rc::new(handler));
        self
    }

}

/// Gravity's `handleSelection`: toggle in multiple mode, replace in single mode.
fn next_selection(
    multiple: bool,
    current: &[SharedString],
    value: &SharedString,
) -> Vec<SharedString> {
    if multiple {
        if let Some(index) = current.iter().position(|item| item == value) {
            let mut next = current.to_vec();
            next.remove(index);
            next
        } else {
            let mut next = current.to_vec();
            next.push(value.clone());
            next
        }
    } else if current.iter().any(|item| item == value) {
        current.to_vec()
    } else {
        vec![value.clone()]
    }
}

impl fmt::Debug for Palette {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Palette")
            .field("id", &self.id)
            .field("options", &self.options)
            .field("value", &self.value)
            .field("multiple", &self.multiple)
            .field("columns", &self.columns)
            .field("size", &self.size)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

/// The visual state colours of one option, resolved once per render.
#[derive(Clone, Copy)]
struct OptionStyle {
    text: Hsla,
    background: Hsla,
    background_hover: Hsla,
}

/// Resolves the Gravity button state colours of one palette option.
fn option_style(selected: bool, disabled: bool, theme: &Theme) -> OptionStyle {
    let c = &theme.color;
    if disabled {
        return OptionStyle {
            text: c.text_hint.into(),
            background: Hsla::transparent_black(),
            background_hover: Hsla::transparent_black(),
        };
    }
    if selected {
        // Button view="normal" selected: selection background + brand-heavy text.
        OptionStyle {
            text: c.text_brand_heavy.into(),
            background: c.base_selection.into(),
            background_hover: c.base_selection_hover.into(),
        }
    } else {
        // Button view="flat".
        OptionStyle {
            text: c.text_primary.into(),
            background: Hsla::transparent_black(),
            background_hover: c.base_simple_hover.into(),
        }
    }
}

impl RenderOnce for Palette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            options,
            value,
            multiple,
            columns,
            size,
            disabled,
            on_update,
        } = self;

        let theme = cx.theme().clone();
        let height = size.height();
        let font_size = size.font_size();
        let radius = size.radius(&theme);
        let font_family = theme.font_sans;
        let focus_ring = theme.shadows.focus_ring.clone();

        let mut rows: Vec<Vec<PaletteOption>> = Vec::new();
        let mut row: Vec<PaletteOption> = Vec::new();
        for option in options {
            row.push(option);
            if row.len() >= columns {
                rows.push(std::mem::take(&mut row));
            }
        }
        if !row.is_empty() {
            rows.push(row);
        }

        let mut grid = v_flex().gap(spacing::X2).items_start();
        for (row_index, row_options) in rows.into_iter().enumerate() {
            let mut row_element = h_flex().gap(spacing::X2);
            for (column_index, option) in row_options.into_iter().enumerate() {
                let selected = value.iter().any(|item| item == option.value());
                let option_disabled = disabled || option.is_disabled();
                let style = option_style(selected, option_disabled, &theme);
                let element_id =
                    ElementId::Name(format!("{id}-option-{row_index}-{column_index}").into());
                let focus_handle = if option_disabled {
                    None
                } else {
                    Some(keyed_focus_handle(element_id.clone(), window, cx).0)
                };

                let mut cell = div()
                    .id(element_id)
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .w(height)
                    .h(height)
                    .rounded(radius)
                    .bg(style.background)
                    .text_color(style.text)
                    .font_family(font_family)
                    .text_size(font_size)
                    .line_height(height)
                    .child(option.display_content().clone());

                if let Some(focus_handle) = focus_handle.as_ref() {
                    cell = cell.track_focus(focus_handle);
                }

                if option_disabled {
                    cell = cell.cursor_default();
                } else {
                    let focus_ring = focus_ring.clone();
                    cell = cell
                        .cursor_pointer()
                        .hover(move |cell| cell.bg(style.background_hover))
                        .focus(move |cell| cell.shadow(focus_ring.clone()));
                    if let Some(handler) = on_update.clone() {
                        let current = value.clone();
                        let option_value = option.value().clone();
                        cell = cell.on_click(move |_event: &ClickEvent, window, cx| {
                            let next = next_selection(multiple, &current, &option_value);
                            handler(next, window, cx);
                        });
                    }
                }
                row_element = row_element.child(cell);
            }
            grid = grid.child(row_element);
        }
        grid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(items: &[&str]) -> Vec<SharedString> {
        items
            .iter()
            .map(|item| SharedString::from(item.to_string()))
            .collect()
    }

    #[test]
    fn multiple_selection_toggles() {
        let current = values(&["a", "c"]);
        assert_eq!(
            next_selection(true, &current, &"b".into()),
            values(&["a", "c", "b"])
        );
        assert_eq!(next_selection(true, &current, &"a".into()), values(&["c"]));
    }

    #[test]
    fn single_selection_replaces() {
        let current = values(&["a"]);
        assert_eq!(
            next_selection(false, &current, &"b".into()),
            values(&["b"])
        );
        assert_eq!(next_selection(false, &current, &"a".into()), values(&["a"]));
    }

    #[test]
    fn size_map_matches_scss() {
        assert_eq!(PaletteSize::Xs.height(), px(20.0));
        assert_eq!(PaletteSize::M.height(), px(28.0));
        assert_eq!(PaletteSize::Xl.height(), px(44.0));
        assert_eq!(PaletteSize::Xs.font_size(), px(14.0));
        assert_eq!(PaletteSize::S.font_size(), px(16.0));
        assert_eq!(PaletteSize::M.font_size(), px(17.0));
        assert_eq!(PaletteSize::L.font_size(), px(20.0));
        assert_eq!(PaletteSize::Xl.font_size(), px(22.0));
    }
}
