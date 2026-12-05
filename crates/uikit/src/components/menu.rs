//! Gravity [`Menu`] — a vertical menu of actions, plus dropdown and inline presentations.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `src/components/Menu/` (`Menu.tsx`, `Menu.scss`,
//! `MenuItem.tsx`, `MenuItem.scss`, `MenuDivider.tsx`, `MenuDivider.scss`, `MenuTrigger.tsx`) and
//! the row anatomy of `src/components/ListItemView/`:
//!
//! * [`Menu`] is the list itself: `.g-menu { padding: 4px }`, rows rendered top to bottom.
//! * [`MenuItem`] is one row: `s`/`m`/`l`/`xl` sizes with the metrics of `MenuItem.scss`
//!   (`padding-block` 3/5/9/12px, `padding-inline` 8/12/12/16px, icon box 14/16/16/20px, icon
//!   shift 4/6/6/6px, submenu-arrow shift 7/8/8/10px), the `ListItemView` row background and
//!   radius (`base-selection` when selected, `base-simple-hover` on hover, `base-generic-medium`
//!   as the active/highlighted state, `text-hint` when disabled) and `body-1` / `body-2` (xl)
//!   typography. Rows are exactly as tall as the matching `ListItemView` row.
//! * [`MenuDivider`] is Gravity's `Menu.Divider` (a `Divider` with 4px block margins).
//! * [`MenuItemTheme`] is `normal | info | success | warning | danger | utility`, mapping to the
//!   `--g-list-item-view-text-color` overrides in `MenuItem.scss`.
//! * [`MenuTrigger`] is `Menu.Trigger` (a [`Button`] with the ellipsis icon).
//! * [`DropdownMenu`] is the composed presentation: trigger + anchored [`Popup`] panel + menu.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{DropdownMenu, IconName, MenuItem, MenuTrigger};
//! # fn build() -> impl gpui::IntoElement {
//! DropdownMenu::new("actions")
//!     .trigger(MenuTrigger::new("actions-trigger"))
//!     .items([
//!         MenuItem::new("copy", "Copy").icon(IconName::Copy),
//!         MenuItem::new("delete", "Delete").theme(gravity_uikit::MenuItemTheme::Danger),
//!     ])
//!     .on_select(|_id, _window, _cx| {})
//! # }
//! ```
//!
//! # Keyboard
//!
//! * Inline menus render rows as individual tab stops (deviation: the web menu uses a single
//!   roving tab stop): ArrowUp/Down move the focus between rows, Home/End jump to the first/last
//!   row, and Enter/Space activate the focused row, with the Gravity focus ring on it.
//! * [`DropdownMenu`] keeps the focus on its trigger (like a native desktop menu button):
//!   ArrowDown/ArrowUp open the menu and move the highlight, Home/End jump, Enter activates the
//!   highlighted item, Escape closes. Pointer hover moves the highlight too, so Enter always
//!   activates what the mouse points at.
//! * The menu panel takes no focus (`Popup::focus_on_open(false)`), so a click never leaves a
//!   hidden focus owner behind; Escape and outside clicks are handled by [`Popup`], which also
//!   restores the previous focus.
//!
//! # Deviations from the web component
//!
//! * **No nested submenus.** `MenuItem` renders an `arrow` slot (the chevron or a hotkey), but a
//!   child `<Menu>` does not open a nested floating panel: GPUI 0.2.2 cannot start a deferred
//!   draw inside a deferred draw, which is what a submenu of a popup menu would need.
//! * **No hover-open menus.** The web `Menu` opens nested menus on hover; the port only toggles a
//!   [`DropdownMenu`] on click.
//! * [`MenuGroup`] is an extension: Gravity's `Menu` has no groups; the header follows the
//!   `List.SectionHeader` block that Gravity's `Select` uses for its group headers.
//! * No `href`/navigation semantics; rows call `on_select` (and a `MenuItem`'s own `on_click`).
//! * `aria-*`/`role` props and floating-ui's list-navigation middleware are not ported; the
//!   keyboard model above is native GPUI focus instead.
//! * `Menu` content is builder data rather than JSX children, so a rich label goes through
//!   [`MenuItem::content`], icons through [`MenuItem::icon`] (an `IconName`) or
//!   [`MenuItem::icon_element`], and the trailing slot through [`MenuItem::arrow`].

use std::fmt;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, FontWeight, Hsla, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, Pixels, RenderOnce, SharedString, Styled, Window,
    div, prelude::*, px,
};

use crate::components::button::{Button, ButtonSize, ButtonView};
use crate::components::popup::{Popup, PopupPlacement};
use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, spacing};
use crate::typography::TextVariant;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type SelectHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>;
type HighlightHandler = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App) + 'static>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// The size of a menu row, mirroring Gravity's `MenuSize` (`s`/`m`/`l`/`xl`).
///
/// The block padding is `MenuItem.scss`'s `--_--padding-block` override, which makes every row
/// exactly as tall as the matching `ListItemView` (`min-height` 24/28/36/44px).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuSize {
    /// 24px row (`s`).
    S,
    /// 28px row (`m`). The default.
    #[default]
    M,
    /// 36px row (`l`).
    L,
    /// 44px row with `body-2` text (`xl`).
    Xl,
}

impl MenuSize {
    /// All sizes, in Gravity order.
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

    /// The row height; equals `ListItemView`'s `--g-list-item-view-min-height`.
    pub const fn min_height(self) -> Pixels {
        match self {
            Self::S => px(24.0),
            Self::M => px(28.0),
            Self::L => px(36.0),
            Self::Xl => px(44.0),
        }
    }

    /// `--_--padding-block` in `MenuItem.scss` (3/5/9/12px).
    pub const fn padding_block(self) -> Pixels {
        match self {
            Self::S => px(3.0),
            Self::M => px(5.0),
            Self::L => px(9.0),
            Self::Xl => px(12.0),
        }
    }

    /// `--_--padding-inline` in `MenuItem.scss` (8/12/12/16px).
    pub const fn padding_inline(self) -> Pixels {
        match self {
            Self::S => spacing::X2,
            Self::M | Self::L => spacing::X3,
            Self::Xl => spacing::X4,
        }
    }

    /// `--_--icon-size` in `MenuItem.scss` (14/16/16/20px) — also `BUTTON_ICON_SIZE_MAP`.
    pub const fn icon_size(self) -> Pixels {
        match self {
            Self::S => px(14.0),
            Self::M | Self::L => px(16.0),
            Self::Xl => px(20.0),
        }
    }

    /// `--_--icon-offset` — how far the leading icon hangs into the inline padding.
    pub const fn icon_offset(self) -> Pixels {
        match self {
            Self::S => px(4.0),
            Self::M | Self::L | Self::Xl => px(6.0),
        }
    }

    /// `--_--submenu-icon-shift` — how far the trailing slot hangs into the inline padding.
    pub const fn submenu_icon_shift(self) -> Pixels {
        match self {
            Self::S => px(7.0),
            Self::M | Self::L => px(8.0),
            Self::Xl => px(10.0),
        }
    }

    /// The row line height (18px, or 20px for `xl`).
    pub const fn line_height(self) -> Pixels {
        match self {
            Self::Xl => px(20.0),
            _ => px(18.0),
        }
    }

    /// The corner radius (`--g-list-item-view-border-radius` per size, `s`…`xl`).
    pub fn radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
    }

    /// The text variant of the row (`body-1`, or `body-2` for `xl`).
    pub fn text_variant(self) -> TextVariant {
        match self {
            Self::Xl => TextVariant::Body2,
            _ => TextVariant::Body1,
        }
    }
}

/// The theme of a menu item, mirroring Gravity's `MenuItemTheme`.
///
/// Themes override the row's text colour (`--g-list-item-view-text-color` in `MenuItem.scss`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuItemTheme {
    /// Regular primary text.
    #[default]
    Normal,
    /// Informational actions (`text-info`).
    Info,
    /// A positive action (`text-positive`).
    Success,
    /// A warning (`text-warning`).
    Warning,
    /// A destructive action (`text-danger`).
    Danger,
    /// Service/utility actions (`text-utility`).
    Utility,
}

impl MenuItemTheme {
    /// All themes, in Gravity order.
    pub const ALL: [Self; 6] = [
        Self::Normal,
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Utility,
    ];

    /// The Gravity CSS name, e.g. `"danger"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Utility => "utility",
        }
    }

    /// The `--g-list-item-view-text-color` override, if any.
    pub fn color(self, theme: &Theme) -> Option<Hsla> {
        let c = &theme.color;
        match self {
            Self::Normal => None,
            Self::Info => Some(c.text_info.into()),
            Self::Success => Some(c.text_positive.into()),
            Self::Warning => Some(c.text_warning.into()),
            Self::Danger => Some(c.text_danger.into()),
            Self::Utility => Some(c.text_utility.into()),
        }
    }
}

/// One row of a [`Menu`] (Gravity `Menu.Item`).
///
/// ```no_run
/// # use gravity_uikit::{IconName, MenuItem, MenuItemTheme};
/// MenuItem::new("delete", "Delete")
///     .icon(IconName::TrashBin)
///     .theme(MenuItemTheme::Danger);
/// ```
pub struct MenuItem {
    id: SharedString,
    label: Option<SharedString>,
    content: Option<AnyElement>,
    icon: Option<IconName>,
    icon_element: Option<AnyElement>,
    arrow: Option<AnyElement>,
    theme: MenuItemTheme,
    selected: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl fmt::Debug for MenuItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MenuItem")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("icon", &self.icon)
            .field("theme", &self.theme)
            .field("selected", &self.selected)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl MenuItem {
    /// A row with `id` (used for selection and as its element/focus id) and a text label.
    ///
    /// Use [`MenuItem::content`] instead of the label for rich content.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: Some(label.into()),
            content: None,
            icon: None,
            icon_element: None,
            arrow: None,
            theme: MenuItemTheme::Normal,
            selected: false,
            disabled: false,
            on_click: None,
        }
    }

    /// A row with a custom label (the equivalent of JSX children).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Replaces the text label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The leading Gravity icon (sized by the menu size, tinted by the row).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A custom leading element instead of a Gravity icon.
    pub fn icon_element(mut self, icon: impl IntoElement) -> Self {
        self.icon_element = Some(icon.into_any_element());
        self
    }

    /// The trailing slot: the submenu chevron, a hotkey, a counter, etc. (Gravity `arrow`).
    pub fn arrow(mut self, arrow: impl IntoElement) -> Self {
        self.arrow = Some(arrow.into_any_element());
        self
    }

    /// The row theme (text colour).
    pub fn theme(mut self, theme: MenuItemTheme) -> Self {
        self.theme = theme;
        self
    }

    /// Selected state: the `base-selection` row background.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Disabled state: hint-coloured text, no hover, no callbacks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The row id.
    pub fn id(&self) -> &SharedString {
        &self.id
    }

    /// Whether the row is disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// The row activation handler (in addition to the [`Menu::on_select`] callback).
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// A horizontal divider between menu rows (Gravity `Menu.Divider`).
///
/// Gravity renders a `Divider` with `margin-block: 4px`; the port paints the same 1px
/// `line-generic` line with the same margins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MenuDivider;

impl MenuDivider {
    /// A divider.
    pub fn new() -> Self {
        Self
    }
}

/// A titled group of menu rows.
///
/// Gravity's `Menu` has no groups; this is an extension whose header follows the
/// `List.SectionHeader` block Gravity uses for the group headers of its `Select` (accent
/// `body-1`/`body-2` text, sized like a row, a 1px separator line above every header that is not
/// the first row).
pub struct MenuGroup {
    title: SharedString,
    items: Vec<MenuItem>,
}

impl fmt::Debug for MenuGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MenuGroup")
            .field("title", &self.title)
            .field("items", &self.items.len())
            .finish()
    }
}

impl MenuGroup {
    /// A group with the given header title.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            items: Vec::new(),
        }
    }

    /// Appends a row.
    pub fn item(mut self, item: MenuItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends several rows.
    pub fn items(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.items.extend(items);
        self
    }
}

/// One child of a [`Menu`]: an item, a divider or a group.
pub enum MenuEntry {
    /// A single row.
    Item(MenuItem),
    /// A 1px divider.
    Divider(MenuDivider),
    /// A titled group of rows.
    Group(MenuGroup),
}

impl fmt::Debug for MenuEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Item(item) => f.debug_tuple("Item").field(item).finish(),
            Self::Divider(divider) => f.debug_tuple("Divider").field(divider).finish(),
            Self::Group(group) => f.debug_tuple("Group").field(group).finish(),
        }
    }
}

impl From<MenuItem> for MenuEntry {
    fn from(item: MenuItem) -> Self {
        Self::Item(item)
    }
}

impl From<MenuGroup> for MenuEntry {
    fn from(group: MenuGroup) -> Self {
        Self::Group(group)
    }
}

impl From<MenuDivider> for MenuEntry {
    fn from(divider: MenuDivider) -> Self {
        Self::Divider(divider)
    }
}

/// A vertical Gravity menu.
///
/// The menu is a controlled component: the selected row is passed in, and activating a row calls
/// [`Menu::on_select`]. It renders the menu list only — use [`DropdownMenu`] when the menu should
/// be anchored to a trigger.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Menu, MenuItem, MenuItemTheme};
/// # fn build(selected: Option<gpui::SharedString>) -> impl gpui::IntoElement {
/// Menu::new("file-menu")
///     .selected(selected)
///     .items([
///         MenuItem::new("copy", "Copy"),
///         MenuItem::new("delete", "Delete").theme(MenuItemTheme::Danger),
///     ])
///     .on_select(|_id, _window, _cx| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct Menu {
    id: SharedString,
    entries: Vec<MenuEntry>,
    size: MenuSize,
    selected: Option<SharedString>,
    highlighted: Option<SharedString>,
    on_select: Option<SelectHandler>,
    on_highlight: Option<HighlightHandler>,
    focusable: bool,
    width: Option<Pixels>,
    max_height: Option<Pixels>,
}

impl Menu {
    /// An empty menu with `id` (also the prefix of its element ids).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            size: MenuSize::M,
            selected: None,
            highlighted: None,
            on_select: None,
            on_highlight: None,
            focusable: true,
            width: None,
            max_height: None,
        }
    }

    /// The row size (Gravity `size`, default `m`).
    pub fn size(mut self, size: MenuSize) -> Self {
        self.size = size;
        self
    }

    /// Appends a child (a row, a divider or a group).
    pub fn child(mut self, entry: impl Into<MenuEntry>) -> Self {
        self.entries.push(entry.into());
        self
    }

    /// Appends one row.
    pub fn item(self, item: MenuItem) -> Self {
        self.child(item)
    }

    /// Appends several rows.
    pub fn items(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        for item in items {
            self.entries.push(MenuEntry::Item(item));
        }
        self
    }

    /// Appends a divider.
    pub fn divider(self) -> Self {
        self.child(MenuDivider)
    }

    /// Appends a titled group.
    pub fn group(self, group: MenuGroup) -> Self {
        self.child(group)
    }

    /// The selected row id (Gravity controlled selection); renders the `base-selection` row.
    pub fn selected(mut self, selected: Option<SharedString>) -> Self {
        self.selected = selected;
        self
    }

    /// The highlighted row id (the active/keyboard cursor state, `base-simple-hover`).
    ///
    /// [`DropdownMenu`] sets this from its keyboard/hover state; an inline [`Menu`] normally
    /// leaves it empty and relies on focus instead.
    pub fn highlighted(mut self, highlighted: Option<SharedString>) -> Self {
        self.highlighted = highlighted;
        self
    }

    /// Called with the id of an activated row.
    pub fn on_select(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Called when the pointer enters (or leaves) a row — the hook [`DropdownMenu`] uses to keep
    /// its keyboard highlight under the mouse. `None` means the pointer left the menu.
    pub fn on_highlight(
        mut self,
        handler: impl Fn(Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_highlight = Some(Rc::new(handler));
        self
    }

    /// Whether rows take keyboard focus (default `true`).
    ///
    /// Inline menus should stay focusable; a menu rendered inside a [`Popup`] that keeps the
    /// focus on its trigger passes `false` so the rows do not become hidden tab stops.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// A fixed menu width.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// The maximum height of the menu; the list scrolls when it does not fit.
    pub fn max_height(mut self, max_height: impl Into<Pixels>) -> Self {
        self.max_height = Some(max_height.into());
        self
    }

    /// The row size.
    pub fn row_size(&self) -> MenuSize {
        self.size
    }

    /// Whether any row carries a leading icon (the web CSS decides the icon column by sibling
    /// selectors; the port precomputes it).
    fn any_icon(&self) -> bool {
        self.entries.iter().any(|entry| match entry {
            MenuEntry::Item(item) => item.icon.is_some() || item.icon_element.is_some(),
            MenuEntry::Group(group) => group
                .items
                .iter()
                .any(|item| item.icon.is_some() || item.icon_element.is_some()),
            MenuEntry::Divider(_) => false,
        })
    }

    /// Whether any row carries a trailing slot.
    fn any_arrow(&self) -> bool {
        self.entries.iter().any(|entry| match entry {
            MenuEntry::Item(item) => item.arrow.is_some(),
            MenuEntry::Group(group) => group.items.iter().any(|item| item.arrow.is_some()),
            MenuEntry::Divider(_) => false,
        })
    }

    /// Renders the menu list. [`RenderOnce`] delegates here; [`DropdownMenu`] adds the result as
    /// the content of its [`Popup`].
    fn render_menu(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = cx.theme().clone();
        let any_icon = self.any_icon();
        let any_arrow = self.any_arrow();
        let Self {
            id,
            entries,
            size,
            selected,
            highlighted,
            on_select,
            on_highlight,
            focusable,
            width,
            max_height,
        } = self;

        let mut children: Vec<AnyElement> = Vec::new();
        // Focus handles of the focusable rows, in visual order (for the roving ArrowUp/Down).
        let mut row_handles: Vec<FocusHandle> = Vec::new();
        let mut first_row = true;

        for entry in entries {
            match entry {
                MenuEntry::Item(item) => {
                    let (row, focus_handle) = render_menu_item(
                        item,
                        size,
                        &selected,
                        &highlighted,
                        any_icon,
                        any_arrow,
                        focusable,
                        id.as_ref(),
                        on_select.clone(),
                        on_highlight.clone(),
                        &theme,
                        window,
                        cx,
                    );
                    if let Some(handle) = focus_handle {
                        row_handles.push(handle);
                    }
                    children.push(row);
                    first_row = false;
                }
                MenuEntry::Divider(_) => {
                    children.push(render_divider(&theme, first_row));
                }
                MenuEntry::Group(group) => {
                    children.push(render_group_header(&group.title, size, first_row, &theme));
                    first_row = false;
                    for item in group.items {
                        let (row, focus_handle) = render_menu_item(
                            item,
                            size,
                            &selected,
                            &highlighted,
                            any_icon,
                            any_arrow,
                            focusable,
                            id.as_ref(),
                            on_select.clone(),
                            on_highlight.clone(),
                            &theme,
                            window,
                            cx,
                        );
                        if let Some(handle) = focus_handle {
                            row_handles.push(handle);
                        }
                        children.push(row);
                    }
                }
            }
        }

        let mut list = v_flex()
            .id(ElementId::Name(id.clone()))
            .flex_shrink_0()
            .p(spacing::X1)
            .bg(Hsla::transparent_black());

        if let Some(width) = width {
            list = list.w(width);
        }
        if let Some(max_height) = max_height {
            list = list.max_h(max_height).overflow_y_scroll();
        }

        // Roving keyboard navigation over the focusable rows (ArrowUp/Down/Home/End).
        if !row_handles.is_empty() {
            let handles = Rc::new(row_handles);
            list = list.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                let current = handles
                    .iter()
                    .position(|handle| handle.is_focused(window));
                let target = match (key, current) {
                    ("down", Some(index)) if index + 1 < handles.len() => Some(index + 1),
                    ("down", None) => Some(0),
                    ("up", Some(index)) if index > 0 => Some(index - 1),
                    ("up", None) => Some(handles.len() - 1),
                    ("home", _) => Some(0),
                    ("end", _) => Some(handles.len() - 1),
                    _ => None,
                };
                if let Some(target) = target {
                    window.focus(&handles[target]);
                    cx.stop_propagation();
                }
            });
        }

        for child in children {
            list = list.child(child);
        }

        list.into_any_element()
    }
}

impl fmt::Debug for Menu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Menu")
            .field("id", &self.id)
            .field("entries", &self.entries.len())
            .field("size", &self.size)
            .field("selected", &self.selected)
            .field("focusable", &self.focusable)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.render_menu(window, cx)
    }
}

/// Renders one [`MenuItem`] row, optionally creating its keyed focus handle.
///
/// Returns the row element and its focus handle (when the row is focusable).
#[allow(clippy::too_many_arguments)]
fn render_menu_item(
    item: MenuItem,
    size: MenuSize,
    selected: &Option<SharedString>,
    highlighted: &Option<SharedString>,
    any_icon: bool,
    any_arrow: bool,
    focusable: bool,
    menu_id: &str,
    on_select: Option<SelectHandler>,
    on_highlight: Option<HighlightHandler>,
    theme: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, Option<FocusHandle>) {
    let MenuItem {
        id: item_id,
        label,
        content,
        icon,
        icon_element,
        arrow,
        theme: item_theme,
        selected: item_selected,
        disabled,
        on_click,
    } = item;

    let enabled = !disabled;
    let selected = item_selected || selected.as_ref() == Some(&item_id);
    let highlighted = highlighted.as_ref() == Some(&item_id);
    let themed = item_theme.color(theme);
    let text_color: Hsla = if !enabled {
        // `--_--text-color-disabled: var(--g-list-item-view-text-color, --g-color-text-hint)`:
        // the themed colour wins over the hint colour when the item sets one.
        themed.unwrap_or_else(|| theme.color.text_hint.into())
    } else {
        themed.unwrap_or_else(|| theme.color.text_primary.into())
    };

    // `ListItemView.scss`: a selected row uses `base-selection` (`base-selection-hover` while
    // hovered/active); the active row uses `base-simple-hover` (and `base-generic-medium` while
    // hovered); everything else uses `base-simple-hover` on hover.
    let background: Hsla = if !enabled {
        Hsla::transparent_black()
    } else if selected && highlighted {
        theme.color.base_selection_hover.into()
    } else if selected {
        theme.color.base_selection.into()
    } else if highlighted {
        theme.color.base_generic_medium.into()
    } else {
        Hsla::transparent_black()
    };
    let hover_background: Hsla = if !enabled {
        Hsla::transparent_black()
    } else if selected {
        theme.color.base_selection_hover.into()
    } else if highlighted {
        // `ListItemView &_active` sets the hover colour to the active one, so hovering the
        // keyboard cursor keeps the active colour.
        theme.color.base_generic_medium.into()
    } else {
        theme.color.base_simple_hover.into()
    };

    let metrics = size.text_variant().metrics(theme);
    let element_id = ElementId::Name(format!("{menu_id}-item-{item_id}").into());
    let mut row = h_flex()
        .id(element_id.clone())
        .flex_shrink_0()
        .items_center()
        .w_full()
        .min_h(size.min_height())
        .py(size.padding_block())
        .px(size.padding_inline())
        .rounded(size.radius(theme))
        .bg(background)
        .font_family(theme.font_sans)
        .text_size(metrics.font_size)
        .line_height(size.line_height())
        .text_color(text_color);

    // Focusable rows: keyed focus handle + the Gravity focus ring.
    let focus_handle = if focusable && enabled {
        let (handle, _) = keyed_focus_handle(element_id, window, cx);
        let focus_ring = theme.shadows.focus_ring.clone();
        row = row
            .track_focus(&handle)
            .focus(move |row| row.shadow(focus_ring.clone()));
        Some(handle)
    } else {
        None
    };

    // Leading icon column. Gravity gives every row a spacer of the icon width when any sibling
    // has an icon (`::before`), and shifts the icon by `--_--icon-offset` into the padding.
    if any_icon {
        let mut icon_box = h_flex()
            .flex_shrink_0()
            .relative()
            .left(px(0.0) - size.icon_offset())
            .items_center()
            .justify_center()
            .w(size.icon_size())
            .h(size.icon_size());
        if let Some(icon) = icon {
            icon_box = icon_box.child(Icon::new(icon).size(size.icon_size()).color(text_color));
        } else if let Some(icon) = icon_element {
            icon_box = icon_box.child(icon);
        }
        row = row.child(icon_box);
    }

    // Content: custom children or the text label (ellipsised, like `ListItemView__slot_content`).
    let content = match (content, label) {
        (Some(content), _) => div()
            .flex_1()
            .min_w(px(0.0))
            .overflow_hidden()
            .child(content),
        (None, Some(label)) => div()
            .flex_1()
            .min_w(px(0.0))
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .child(label),
        (None, None) => div().flex_1(),
    };
    row = row.child(content);

    // Trailing slot (`__arrow`): `margin-inline-start: auto`, shifted by
    // `--_--submenu-icon-shift` into the padding, secondary colour.
    if any_arrow {
        let mut arrow_box = h_flex()
            .flex_shrink_0()
            .relative()
            .left(size.submenu_icon_shift())
            .items_center()
            .justify_center()
            .ml(gpui::auto())
            .min_w(size.icon_size())
            .h(size.icon_size())
            .text_color(theme.color.text_secondary);
        if let Some(arrow) = arrow {
            arrow_box = arrow_box.child(arrow);
        }
        row = row.child(arrow_box);
    }

    if enabled {
        row = row.cursor_pointer();
        if let Some(handler) = on_click {
            row = row.on_click(move |event, window, cx| handler(event, window, cx));
        }
        if let Some(on_select) = on_select {
            let selected_id = item_id.clone();
            row = row.on_click(move |_event, window, cx| {
                on_select(selected_id.clone(), window, cx);
            });
        }
        if let Some(on_highlight) = on_highlight {
            let highlighted_id = item_id.clone();
            row = row.on_hover(move |hovered, window, cx| {
                on_highlight(hovered.then(|| highlighted_id.clone()), window, cx);
            });
        }
        let hovered = hover_background;
        row = row.hover(move |style| style.bg(hovered));
    } else {
        row = row.cursor_default();
    }

    (row.into_any_element(), focus_handle)
}

/// A [`MenuDivider`]: the Gravity `Divider` with 4px block margins.
fn render_divider(theme: &Theme, first_row: bool) -> AnyElement {
    // The web `Menu.Divider` always renders; CSS margin collapsing then folds a leading divider's
    // margin into the menu padding. GPUI does not collapse margins, so a leading divider is drawn
    // as nothing (the same visual result).
    if first_row {
        return div().into_any_element();
    }
    div()
        .w_full()
        .flex_shrink_0()
        .my(spacing::X1)
        .h(px(1.0))
        .bg(theme.color.line_generic)
        .into_any_element()
}

/// A group header, following `List.SectionHeader.scss` (the block Gravity's `Select` uses).
fn render_group_header(
    title: &SharedString,
    size: MenuSize,
    first_row: bool,
    theme: &Theme,
) -> AnyElement {
    let metrics = size.text_variant().metrics(theme);
    let block = size.padding_block();
    let extra = if first_row { px(0.0) } else { spacing::X2 };
    let mut header = div()
        .relative()
        .flex()
        .items_center()
        .flex_shrink_0()
        .w_full()
        .min_h(size.min_height())
        .pt(block + extra)
        .pb(block)
        .px(size.padding_inline())
        .font_family(theme.font_sans)
        .text_size(metrics.font_size)
        .line_height(size.line_height())
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.color.text_primary);
    if !first_row {
        // The 1px line sits inside the extra top padding, 2px from the top edge.
        header = header.child(
            div()
                .absolute()
                .top(spacing::HALF)
                .left_0()
                .right_0()
                .h(px(1.0))
                .bg(theme.color.line_generic),
        );
    }
    header.child(title.clone()).into_any_element()
}

/// Gravity's `Menu.Trigger`: a [`Button`] that shows the horizontal (or vertical) ellipsis icon.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::MenuTrigger;
/// # fn build() -> impl gpui::IntoElement {
/// MenuTrigger::new("actions-trigger")
/// # }
/// ```
#[derive(Clone, Debug, IntoElement, PartialEq)]
pub struct MenuTrigger {
    id: SharedString,
    size: MenuSize,
    vertical: bool,
    label: Option<SharedString>,
    view: ButtonView,
}

impl MenuTrigger {
    /// The default horizontal-ellipsis trigger (`m` size, `normal` view).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: MenuSize::M,
            vertical: false,
            label: None,
            view: ButtonView::Normal,
        }
    }

    /// Shows the vertical ellipsis icon instead of the horizontal one.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// The button size.
    pub fn size(mut self, size: MenuSize) -> Self {
        self.size = size;
        self
    }

    /// The button view.
    pub fn view(mut self, view: ButtonView) -> Self {
        self.view = view;
        self
    }

    /// An optional text label next to the icon.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Builds the underlying [`Button`] with an explicit id.
    pub fn into_button(self, id: impl Into<SharedString>) -> Button {
        let icon = if self.vertical {
            IconName::EllipsisVertical
        } else {
            IconName::Ellipsis
        };
        let mut button = Button::new(id)
            .start_icon(icon)
            .view(self.view)
            .size(button_size(self.size));
        if let Some(label) = self.label {
            button = button.label(label);
        }
        button
    }
}

impl RenderOnce for MenuTrigger {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        self.into_button(id)
    }
}

/// Maps a [`MenuSize`] to the [`ButtonSize`] with the same height.
pub fn button_size(size: MenuSize) -> ButtonSize {
    match size {
        MenuSize::S => ButtonSize::S,
        MenuSize::M => ButtonSize::M,
        MenuSize::L => ButtonSize::L,
        MenuSize::Xl => ButtonSize::Xl,
    }
}

#[derive(Default)]
struct DropdownMenuState {
    open: bool,
    highlighted: Option<SharedString>,
}

impl DropdownMenuState {
    fn close(&mut self) {
        self.open = false;
        self.highlighted = None;
    }
}

/// A menu anchored to a trigger: Gravity's `Menu` with a trigger, composed from [`Popup`] and
/// [`Menu`].
///
/// The open state lives in window keyed state (like [`crate::Popover`]): the component stays a
/// stateless builder, the trigger toggles it, a click outside or Escape dismisses it, and
/// activating a row closes it after calling `on_select`.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{DropdownMenu, MenuItem, MenuTrigger};
/// # fn build() -> impl gpui::IntoElement {
/// DropdownMenu::new("actions")
///     .trigger(MenuTrigger::new("actions-trigger"))
///     .items([
///         MenuItem::new("copy", "Copy"),
///         MenuItem::new("paste", "Paste").disabled(true),
///     ])
///     .on_select(|id, _window, _cx| println!("{id}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct DropdownMenu {
    id: SharedString,
    trigger: Option<AnyElement>,
    menu: Menu,
    placement: PopupPlacement,
    offset: gpui::Point<Pixels>,
    default_open: bool,
    width: Option<Pixels>,
    on_open_change: Option<OpenChangeHandler>,
}

impl DropdownMenu {
    /// An empty dropdown menu with `id`.
    pub fn new(id: impl Into<SharedString>) -> Self {
        let id = id.into();
        Self {
            menu: Menu::new(format!("{id}-menu")),
            id,
            trigger: None,
            placement: PopupPlacement::BottomStart,
            offset: gpui::Point::default(),
            default_open: false,
            width: None,
            on_open_change: None,
        }
    }

    /// The element that toggles the menu and anchors the popup. [`MenuTrigger`] is the Gravity
    /// default.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// The menu data. The component appends its own selection handling to it.
    pub fn menu(mut self, menu: Menu) -> Self {
        self.menu = menu;
        self
    }

    /// Appends a row.
    pub fn item(mut self, item: MenuItem) -> Self {
        self.menu = self.menu.item(item);
        self
    }

    /// Appends several rows.
    pub fn items(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.menu = self.menu.items(items);
        self
    }

    /// Appends a divider.
    pub fn divider(mut self) -> Self {
        self.menu = self.menu.divider();
        self
    }

    /// Appends a titled group.
    pub fn group(mut self, group: MenuGroup) -> Self {
        self.menu = self.menu.group(group);
        self
    }

    /// The row size.
    pub fn size(mut self, size: MenuSize) -> Self {
        self.menu = self.menu.size(size);
        self
    }

    /// The selected row id.
    pub fn selected(mut self, selected: Option<SharedString>) -> Self {
        self.menu = self.menu.selected(selected);
        self
    }

    /// Called with the id of an activated row; the menu closes right after.
    pub fn on_select(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.menu = self.menu.on_select(handler);
        self
    }

    /// Starts open (only applied on the first render).
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// A floating placement (default [`PopupPlacement::BottomStart`], Gravity's `bottom-start`).
    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// An additional screen-space offset (the Gravity 4px gap is applied automatically).
    pub fn offset(mut self, offset: gpui::Point<Pixels>) -> Self {
        self.offset = offset;
        self
    }

    /// A fixed panel width.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// The maximum height of the menu content.
    pub fn max_height(mut self, max_height: impl Into<Pixels>) -> Self {
        self.menu = self.menu.max_height(max_height);
        self
    }

    /// Called whenever the open state changes (the component owns the state).
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// The ids of the enabled rows, in visual order (for keyboard navigation).
    fn selectable_ids(menu: &Menu) -> Vec<SharedString> {
        let mut ids = Vec::new();
        for entry in menu.entries.iter() {
            match entry {
                MenuEntry::Item(item) if !item.disabled => ids.push(item.id.clone()),
                MenuEntry::Group(group) => {
                    for item in &group.items {
                        if !item.disabled {
                            ids.push(item.id.clone());
                        }
                    }
                }
                _ => {}
            }
        }
        ids
    }
}

impl fmt::Debug for DropdownMenu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DropdownMenu")
            .field("id", &self.id)
            .field("placement", &self.placement)
            .field("default_open", &self.default_open)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for DropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            trigger,
            menu,
            placement,
            offset,
            default_open,
            width,
            on_open_change,
        } = self;

        let state: gpui::Entity<DropdownMenuState> = window.use_keyed_state(
            ElementId::Name(format!("{id}-dropdown-state").into()),
            cx,
            |_, _| DropdownMenuState {
                open: default_open,
                highlighted: None,
            },
        );
        let state_for_read = state.clone();
        let open = state_for_read.read(cx).open;
        let highlighted = state_for_read.read(cx).highlighted.clone();

        let selectable_ids = Rc::new(Self::selectable_ids(&menu));
        let first_id = selectable_ids.first().cloned();
        let last_id = selectable_ids.last().cloned();

        // Closes the menu (and clears the highlight), reporting the change to the owner.
        let close = {
            let state = state.clone();
            let on_open_change = on_open_change.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                let was_open = state.read(cx).open;
                state.update(cx, |state, cx| {
                    state.close();
                    cx.notify();
                });
                if was_open {
                    if let Some(handler) = on_open_change.as_ref() {
                        handler(false, window, cx);
                    }
                }
            })
        };
        // Opens the menu (the highlight starts empty).
        let open_menu = {
            let state = state.clone();
            let on_open_change = on_open_change.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                let was_open = state.read(cx).open;
                state.update(cx, |state, cx| {
                    state.open = true;
                    state.highlighted = None;
                    cx.notify();
                });
                if !was_open {
                    if let Some(handler) = on_open_change.as_ref() {
                        handler(true, window, cx);
                    }
                }
            })
        };
        // Selecting a row: run the user callback, then close (the web menu closes on item click).
        let user_select = menu.on_select.clone();
        let select = {
            let close = close.clone();
            Rc::new(move |id: SharedString, window: &mut Window, cx: &mut App| {
                if let Some(handler) = user_select.as_ref() {
                    handler(id, window, cx);
                }
                close(window, cx);
            })
        };

        // The trigger: toggles on click, and owns the keyboard while the menu is open (the popup
        // panel deliberately does not take focus).
        let mut trigger_container = div()
            .id(ElementId::Name(format!("{id}-trigger").into()))
            .flex()
            .flex_shrink_0()
            .on_mouse_down(MouseButton::Left, {
                let state = state.clone();
                let open_menu = open_menu.clone();
                let close = close.clone();
                move |_event, window, cx| {
                    if state.read(cx).open {
                        close(window, cx);
                    } else {
                        open_menu(window, cx);
                    }
                }
            })
            .on_key_down({
                let state = state.clone();
                let open_menu = open_menu.clone();
                let close = close.clone();
                let select = select.clone();
                let selectable_ids = selectable_ids.clone();
                let first_id = first_id.clone();
                let last_id = last_id.clone();
                move |event: &KeyDownEvent, window, cx| {
                    let key = event.keystroke.key.as_str();
                    let is_open = state.read(cx).open;
                    let current = state.read(cx).highlighted.clone();
                    let move_highlight = |cx: &mut App, target: Option<SharedString>| {
                        state.update(cx, |state, cx| {
                            state.highlighted = target;
                            cx.notify();
                        });
                    };
                    let next_after = |current: &Option<SharedString>| -> Option<SharedString> {
                        match current {
                            Some(id) => selectable_ids
                                .iter()
                                .position(|item| item == id)
                                .and_then(|index| selectable_ids.get(index + 1).cloned())
                                .or_else(|| first_id.clone()),
                            None => first_id.clone(),
                        }
                    };
                    let previous_before =
                        |current: &Option<SharedString>| -> Option<SharedString> {
                            match current {
                                Some(id) => selectable_ids
                                    .iter()
                                    .position(|item| item == id)
                                    .and_then(|index| {
                                        index.checked_sub(1).map(|index| selectable_ids[index].clone())
                                    })
                                    .or_else(|| last_id.clone()),
                                None => last_id.clone(),
                            }
                        };
                    match key {
                        "down" if is_open => {
                            let target = next_after(&current);
                            move_highlight(cx, target);
                            cx.stop_propagation();
                        }
                        "down" => {
                            open_menu(window, cx);
                            move_highlight(cx, first_id.clone());
                            cx.stop_propagation();
                        }
                        "up" if is_open => {
                            let target = previous_before(&current);
                            move_highlight(cx, target);
                            cx.stop_propagation();
                        }
                        "up" => {
                            open_menu(window, cx);
                            move_highlight(cx, last_id.clone());
                            cx.stop_propagation();
                        }
                        "home" if is_open => {
                            move_highlight(cx, first_id.clone());
                            cx.stop_propagation();
                        }
                        "end" if is_open => {
                            move_highlight(cx, last_id.clone());
                            cx.stop_propagation();
                        }
                        "enter" => {
                            if is_open {
                                if let Some(id) = current {
                                    select(id, window, cx);
                                } else {
                                    move_highlight(cx, first_id.clone());
                                }
                            } else {
                                open_menu(window, cx);
                                move_highlight(cx, first_id.clone());
                            }
                            cx.stop_propagation();
                        }
                        "escape" if is_open => {
                            close(window, cx);
                            cx.stop_propagation();
                        }
                        _ => {}
                    }
                }
            });
        if let Some(trigger) = trigger {
            trigger_container = trigger_container.child(trigger);
        }

        // Popup content: the menu wired to the internal highlight/selection state.
        let menu = menu
            .focusable(false)
            .highlighted(highlighted)
            .on_select({
                let select = select.clone();
                move |id, window, cx| select(id, window, cx)
            })
            .on_highlight({
                let state = state.clone();
                move |id, _window, cx| {
                    state.update(cx, |state, cx| {
                        state.highlighted = id;
                        cx.notify();
                    });
                }
            });
        let mut popup = Popup::new(format!("{id}-popup"))
            .open(open)
            .placement(placement)
            .offset(offset)
            .trigger(trigger_container)
            .focus_on_open(false)
            .on_dismiss({
                let close = close.clone();
                move |window, cx| close(window, cx)
            });
        if open {
            popup = popup.child(menu);
        }
        if let Some(width) = width {
            popup = popup.width(width);
        }
        popup
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

    #[test]
    fn menu_sizes_match_menu_item_scss() {
        assert_eq!(MenuSize::S.min_height(), px(24.0));
        assert_eq!(MenuSize::M.min_height(), px(28.0));
        assert_eq!(MenuSize::L.min_height(), px(36.0));
        assert_eq!(MenuSize::Xl.min_height(), px(44.0));
        assert_eq!(MenuSize::S.padding_block(), px(3.0));
        assert_eq!(MenuSize::M.padding_block(), px(5.0));
        assert_eq!(MenuSize::L.padding_block(), px(9.0));
        assert_eq!(MenuSize::Xl.padding_block(), px(12.0));
        assert_eq!(MenuSize::S.padding_inline(), px(8.0));
        assert_eq!(MenuSize::M.padding_inline(), px(12.0));
        assert_eq!(MenuSize::Xl.padding_inline(), px(16.0));
        assert_eq!(MenuSize::S.icon_size(), px(14.0));
        assert_eq!(MenuSize::M.icon_size(), px(16.0));
        assert_eq!(MenuSize::Xl.icon_size(), px(20.0));
        assert_eq!(MenuSize::M.icon_offset(), px(6.0));
        assert_eq!(MenuSize::Xl.submenu_icon_shift(), px(10.0));
        // The menu row padding must add up to the ListItemView min-heights exactly.
        for size in MenuSize::ALL {
            assert_eq!(
                size.padding_block() * 2.0 + size.line_height(),
                size.min_height(),
                "menu item height mismatch for {}",
                size.name()
            );
        }
    }

    #[test]
    fn item_themes_match_gravity() {
        let theme = Theme::light();
        assert_eq!(MenuItemTheme::Normal.color(&theme), None);
        for (theme_variant, color) in [
            (MenuItemTheme::Info, theme.color.text_info),
            (MenuItemTheme::Success, theme.color.text_positive),
            (MenuItemTheme::Warning, theme.color.text_warning),
            (MenuItemTheme::Danger, theme.color.text_danger),
            (MenuItemTheme::Utility, theme.color.text_utility),
        ] {
            assert_eq!(theme_variant.color(&theme), Some(color.into()));
        }
    }

    #[test]
    fn menu_entries_convert() {
        let menu = Menu::new("test")
            .item(MenuItem::new("a", "A"))
            .divider()
            .group(MenuGroup::new("Group").items([MenuItem::new("b", "B")]));
        assert_eq!(menu.entries.len(), 3);
        assert!(matches!(menu.entries[0], MenuEntry::Item(_)));
        assert!(matches!(menu.entries[1], MenuEntry::Divider(_)));
        assert!(matches!(menu.entries[2], MenuEntry::Group(_)));
    }

    #[test]
    fn selectable_ids_skip_disabled_rows() {
        let menu = Menu::new("test")
            .item(MenuItem::new("a", "A"))
            .item(MenuItem::new("b", "B").disabled(true))
            .group(
                MenuGroup::new("G")
                    .item(MenuItem::new("c", "C"))
                    .item(MenuItem::new("d", "D").disabled(true)),
            );
        let ids = DropdownMenu::selectable_ids(&menu);
        assert_eq!(ids, vec![SharedString::from("a"), SharedString::from("c")]);
    }
}
