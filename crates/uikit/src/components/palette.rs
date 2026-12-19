//! Gravity UI’s grid of selectable options.

use std::rc::Rc;
use std::time::Duration;
use std::{cell::Cell, fmt};

use gpui::{
    App, Bounds, ElementId, IntoElement, KeyDownEvent, Pixels, RenderOnce, SharedString, Styled,
    Window, canvas, div, point, prelude::*, px, size as dimensions,
};

use crate::components::button::{Button, ButtonIcon, ButtonSize, ButtonView};
use crate::components::tooltip::Tooltip;
use crate::icons::{Icon, IconName};
use crate::styling::{
    h_flex, keyboard_focus_visible, keyed_focus_handle, v_flex, with_alpha_value,
};
use crate::theme::{ActiveTheme, Theme, direction, spacing};
use gpui_base::A11yDisabledExt;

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

    fn button_size(self) -> ButtonSize {
        match self {
            Self::Xs => ButtonSize::Xs,
            Self::S => ButtonSize::S,
            Self::M => ButtonSize::M,
            Self::L => ButtonSize::L,
            Self::Xl => ButtonSize::Xl,
        }
    }
}

/// One option of a [`Palette`] (Gravity `PaletteOption`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteOption {
    value: SharedString,
    content: Option<SharedString>,
    icon: Option<IconName>,
    title: Option<SharedString>,
    disabled: bool,
}

impl PaletteOption {
    /// An option with `value` as its content.
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            content: None,
            icon: None,
            title: None,
            disabled: false,
        }
    }

    /// Custom content shown in the cell (emoji, letter, symbol, …). Uses `value` when absent.
    pub fn content(mut self, content: impl Into<SharedString>) -> Self {
        self.content = Some(content.into());
        self.icon = None;
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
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
///     .value(["+1"])
///     .on_update(|_value, _window, _cx| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct Palette {
    id: SharedString,
    options: Vec<PaletteOption>,
    accessibility_label: Option<SharedString>,
    value: Option<Vec<SharedString>>,
    default_value: Vec<SharedString>,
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
            accessibility_label: None,
            value: None,
            default_value: Vec::new(),
            multiple: true,
            columns: 6,
            size: PaletteSize::M,
            disabled: false,
            on_update: None,
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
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
        self.value = Some(value.into_iter().map(Into::into).collect());
        self
    }

    pub fn default_value(
        mut self,
        value: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_value = value.into_iter().map(Into::into).collect();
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

fn next_selection(
    multiple: bool,
    current: &[SharedString],
    value: &SharedString,
) -> Option<Vec<SharedString>> {
    match (multiple, current.contains(value)) {
        (true, true) => Some(
            current
                .iter()
                .filter(|item| *item != value)
                .cloned()
                .collect(),
        ),
        (true, false) => {
            let mut next = current.to_vec();
            next.push(value.clone());
            Some(next)
        }
        (false, true) => None,
        (false, false) => Some(vec![value.clone()]),
    }
}

fn neighbor<T>(index: usize, offset: isize, cells: &[Option<T>]) -> Option<&T> {
    let mut next = index.checked_add_signed(offset)?;
    while let Some(cell) = cells.get(next) {
        if cell.is_some() {
            return cell.as_ref();
        }
        next = next.checked_add_signed(offset)?;
    }
    None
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

impl RenderOnce for Palette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = direction(cx).is_rtl();
        let disabled_hint = cx.theme().color.text_hint;
        let Self {
            id,
            options,
            accessibility_label,
            value,
            default_value,
            multiple,
            columns,
            size,
            disabled,
            on_update,
        } = self;

        let selection = window.use_keyed_state(
            ElementId::Name(format!("{id}-selection").into()),
            cx,
            |_, _| default_value,
        );
        let visible = value.as_ref().unwrap_or_else(|| selection.read(cx)).clone();
        let handles = Rc::new(
            options
                .iter()
                .enumerate()
                .map(|(index, option)| {
                    (!disabled && !option.disabled).then(|| {
                        let key = format!("{id}-focus-{index}-{}", option.value);
                        keyed_focus_handle(ElementId::Name(key.into()), window, cx).0
                    })
                })
                .collect::<Vec<_>>(),
        );
        let first_enabled = handles.iter().position(Option::is_some);
        let focused_index = handles.iter().position(|handle| {
            handle
                .as_ref()
                .is_some_and(|handle| handle.is_focused(window))
        });
        let tab_stop_index = focused_index.or(first_enabled);
        let keyboard_index = focused_index
            .filter(|&index| keyboard_focus_visible(handles[index].as_ref().unwrap(), window, cx));
        let previous_focus = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-reveal").into()),
                cx,
                |_, _| Rc::new(Cell::new(None)),
            )
            .read(cx)
            .clone();
        let activate = Rc::new(
            move |option: &SharedString, window: &mut Window, cx: &mut App| {
                let before = value.as_ref().unwrap_or_else(|| selection.read(cx));
                let Some(next) = next_selection(multiple, before, option) else {
                    return;
                };
                if value.is_none() {
                    selection.update(cx, |selection, cx| {
                        *selection = next.clone();
                        cx.notify();
                    });
                    window.refresh();
                }
                if let Some(handler) = &on_update {
                    handler(next, window, cx);
                }
            },
        );

        let mut grid = v_flex()
            .relative()
            .gap(spacing::X2)
            .items_start()
            .when(rtl, |grid| grid.items_end())
            .id(id.clone())
            .role(gpui::Role::Grid)
            .aria_row_count(options.len().div_ceil(columns))
            .aria_column_count(columns.min(options.len()))
            .when_some(accessibility_label, |grid, name| grid.aria_label(name));
        if first_enabled.is_none() {
            let key = ElementId::Name(format!("{id}-grid-focus").into());
            let (handle, _) = keyed_focus_handle(key, window, cx);
            grid = grid.track_focus(&handle.tab_stop(true));
        }
        let keyboard = handles.clone();
        let focused_value = focused_index.map(|index| options[index].value.clone());
        let keyboard_activate = activate.clone();
        grid = grid.on_key_down(move |event: &KeyDownEvent, window, cx| {
            let modifiers = event.keystroke.modifiers;
            if modifiers.alt || modifiers.control || modifiers.platform {
                return;
            }
            let Some(index) = keyboard.iter().position(|handle| {
                handle
                    .as_ref()
                    .is_some_and(|handle| handle.is_focused(window))
            }) else {
                return;
            };
            if event.keystroke.key == "space" && !modifiers.shift {
                window.prevent_default();
                cx.stop_propagation();
                if !event.is_held
                    && focused_index == Some(index)
                    && let Some(value) = &focused_value
                {
                    keyboard_activate(value, window, cx);
                }
                return;
            }
            let stride = columns.min(isize::MAX as usize) as isize;
            let inline_step = if rtl { -1 } else { 1 };
            let offset = match event.keystroke.key.as_str() {
                "left" => -inline_step,
                "right" => inline_step,
                "up" => -stride,
                "down" => stride,
                _ => return,
            };
            window.prevent_default();
            cx.stop_propagation();
            if let Some(target) = neighbor(index, offset, &keyboard) {
                target.focus(window, cx);
            }
        });

        let selected =
            (visible.len() > 1).then(|| visible.iter().collect::<std::collections::HashSet<_>>());
        for (row_index, options) in options.chunks(columns).enumerate() {
            let mut row = h_flex()
                .id(("palette-row", row_index))
                .role(gpui::Role::Row)
                .aria_row_index(row_index)
                .when(rtl, |row| row.flex_row_reverse())
                .gap(spacing::X2);
            for (column_index, option) in options.iter().enumerate() {
                let index = row_index * columns + column_index;
                let is_selected = selected.as_ref().map_or_else(
                    || visible.first() == Some(option.value()),
                    |set| set.contains(option.value()),
                );
                let disabled = handles[index].is_none();
                let content = match option.icon {
                    Some(icon) => ButtonIcon::from(Icon::new(icon)),
                    None => ButtonIcon::Element(
                        div()
                            .text_size(size.font_size())
                            .line_height(size.font_size())
                            .whitespace_nowrap()
                            .when(disabled, |content| {
                                content
                                    .text_color(with_alpha_value(disabled_hint, 1.0))
                                    .opacity(disabled_hint.a)
                            })
                            .child(option.display_content().clone())
                            .into_any_element(),
                    ),
                };
                let mut cell = Button::icon(format!("{id}-option-{index}"), content)
                    .accessibility_label(
                        option
                            .title
                            .as_ref()
                            .filter(|title| !title.is_empty())
                            .unwrap_or_else(|| option.display_content())
                            .clone(),
                    )
                    .size(size.button_size())
                    .view(if is_selected {
                        ButtonView::Normal
                    } else {
                        ButtonView::Flat
                    })
                    .selected(is_selected)
                    .disabled(disabled);

                if let Some(handle) = &handles[index] {
                    let tab_stop = Some(index) == tab_stop_index;
                    let activate = activate.clone();
                    let option = option.value.clone();
                    let focus = handle.clone();
                    cell = cell
                        .with_focus_handle(handle.clone())
                        .tab_stop(tab_stop)
                        .on_click(move |event, window, cx| {
                            if matches!(event, gpui::ClickEvent::Keyboard(key) if key.button == gpui::KeyboardButton::Space) {
                                return;
                            }
                            focus.focus(window, cx);
                            activate(&option, window, cx);
                        });
                }
                let slot = div()
                    .id(("palette-cell", column_index))
                    .role(gpui::Role::GridCell)
                    .aria_row_index(row_index)
                    .aria_column_index(column_index)
                    .when(focused_index == Some(index), |slot| {
                        slot.aria_selected(true)
                    });
                let slot = if !disabled && let Some(title) = &option.title {
                    slot.child(
                        Tooltip::new(title.clone())
                            .trigger(format!("{id}-option-title-{index}"), cell)
                            .hover_only()
                            .open_delay(Duration::from_millis(500)),
                    )
                } else {
                    slot.child(cell)
                };
                row = row.child(slot);
            }
            grid = grid.child(row);
        }
        grid.child(
            canvas(
                move |bounds: Bounds<Pixels>, window, _| {
                    let previous = previous_focus.replace(keyboard_index);
                    if let Some(index) = keyboard_index.filter(|_| previous != keyboard_index) {
                        let side = size.height();
                        let step = side + spacing::X2;
                        let x = step * (index % columns) as f32;
                        let y = step * (index / columns) as f32;
                        let left = if rtl {
                            bounds.right() - x - side
                        } else {
                            bounds.left() + x
                        };
                        window.request_autoscroll(Bounds::new(
                            point(left, bounds.top() + y),
                            dimensions(side, side),
                        ));
                    }
                },
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        )
        .a11y_disabled(disabled)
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
            Some(values(&["a", "c", "b"]))
        );
        assert_eq!(
            next_selection(true, &current, &"a".into()),
            Some(values(&["c"]))
        );
    }

    #[test]
    fn single_selection_replaces() {
        let current = values(&["a"]);
        assert_eq!(
            next_selection(false, &current, &"b".into()),
            Some(values(&["b"]))
        );
        assert_eq!(next_selection(false, &current, &"a".into()), None);
    }

    #[test]
    fn arrows_keep_their_stride_and_stop_at_the_edge() {
        let cells = [
            Some('a'),
            None,
            Some('c'),
            Some('d'),
            Some('e'),
            None,
            Some('g'),
        ];
        assert_eq!(neighbor(0, 1, &cells), Some(&'c'));
        assert_eq!(neighbor(2, 1, &cells), Some(&'d'));
        assert_eq!(neighbor(2, 3, &cells), None);
        assert_eq!(neighbor(0, 3, &cells), Some(&'d'));
        assert_eq!(neighbor(6, -3, &cells), Some(&'d'));
        assert_eq!(neighbor(6, 3, &cells), None);
        assert_eq!(neighbor(0, -1, &cells), None);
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

    #[gpui::test]
    fn grid_focus_and_button_selection_are_independent(cx: &mut gpui::TestAppContext) {
        struct Page;
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Palette::new("reactions")
                    .accessibility_label("Reactions")
                    .columns(3)
                    .option(PaletteOption::new("like").content("👍").title("Like"))
                    .option(PaletteOption::new("blocked").disabled(true))
                    .option(PaletteOption::new("love").content("Heart"))
                    .option(
                        PaletteOption::new("star")
                            .icon(IconName::Gear)
                            .title("Settings"),
                    )
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Page);
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        let tree = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, _| window.debug_a11y_tree_json())
                .unwrap()
        };
        let initial = tree(cx);
        for label in ["Reactions", "Like", "blocked", "Heart", "Settings"] {
            assert!(
                initial.contains(&format!(r#""label": "{label}""#)),
                "{initial}"
            );
        }
        assert!(initial.contains(r#""role": "Grid""#));
        assert_eq!(initial.matches(r#""role": "Row""#).count(), 2);
        assert_eq!(initial.matches(r#""role": "GridCell""#).count(), 4);
        assert_eq!(initial.matches(r#""selected": true"#).count(), 1);
        assert_eq!(initial.matches(r#""toggled": "True""#).count(), 0);
        cx.simulate_keystrokes("space");
        assert_eq!(tree(cx).matches(r#""toggled": "True""#).count(), 1);
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("space").unwrap(),
        });
        cx.simulate_keystrokes("right");
        let moved = tree(cx);
        assert_eq!(moved.matches(r#""selected": true"#).count(), 1);
        assert_eq!(moved.matches(r#""toggled": "True""#).count(), 1);
        cx.simulate_keystrokes("enter");
        assert_eq!(tree(cx).matches(r#""toggled": "True""#).count(), 2);
    }
}
