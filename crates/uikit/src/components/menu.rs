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
//!   radius (`base-selection` when selected, `base-simple-hover` for pointer hover,
//!   `base-generic-medium` for keyboard highlight and `text-hint` when disabled) and `body-1` / `body-2` (xl)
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
//!     .trigger_button(MenuTrigger::new("actions-trigger"))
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
//! * Inline menus use one roving tab stop. ArrowUp/Down and Home/End move focus, and Enter/Space
//!   activate the focused row.
//! * [`DropdownMenu`] keeps the focus on its trigger (like a native desktop menu button):
//!   ArrowDown/ArrowUp open the menu and move the highlight, Home/End jump, Enter activates the
//!   highlighted item, Escape closes. Pointer hover moves the highlight too, so Enter always
//!   activates what the mouse points at.
//! * The dropdown keeps its trigger as the keyboard focus owner while open. Escape, outside
//!   clicks and focus leaving the trigger dismiss the popup.
//!
//! # Deviations from the web component
//!
//! * Submenus are supported in [`DropdownMenu`]. Pointer hover opens a submenu after 100 ms.
//!   Right opens it from the keyboard and Left returns to its parent. The trigger retains
//!   keyboard focus while the highlighted item moves between panels.
//! * [`MenuGroup`] is an extension: Gravity's `Menu` has no groups; the header follows the
//!   `List.SectionHeader` block that Gravity's `Select` uses for its group headers.
//! * `aria-*`/`role` props and floating-ui's list-navigation middleware are not ported; the
//!   keyboard model above is native GPUI focus instead.
//! * `Menu` content is builder data rather than JSX children, so a rich label goes through
//!   [`MenuItem::content`], icons through [`MenuItem::icon`] (an `IconName`) or
//!   [`MenuItem::icon_element`], and the trailing slot through [`MenuItem::arrow`].

use std::{cell::Cell, fmt, rc::Rc, time::Duration};

use gpui::{
    AnyElement, App, Bounds, ClickEvent, DispatchPhase, Element, ElementId, Entity, FocusHandle,
    FontWeight, GlobalElementId, Hsla, IntoElement, KeyDownEvent, KeyboardButton,
    KeyboardClickEvent, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement,
    Pixels, Point, RenderOnce, ScrollHandle, SharedString, Styled, Task, Window, canvas, div,
    prelude::*, px,
};

use crate::components::button::{Button, ButtonSize, ButtonView};
use crate::components::overlay::{OverlayEasing, overlay_progress, viewport_bounds};
use crate::components::popup::{
    PlacementStrategy, Popup, PopupPlacement, TRANSITION_DURATION, submenu_origin,
};
use crate::components::scroll_container::{ScrollAxes, ScrollContainerState};
use crate::components::virtualizer::reveal_measured_row;
use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyboard_focus_ring, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, spacing};
use crate::typography::TextVariant;
use gpui_base::A11yDisabledExt;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type SelectHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>;
type HighlightHandler = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App) + 'static>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
type CloseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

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

enum MenuItemContent {
    Static(AnyElement),
    Highlighted(Box<dyn FnOnce(bool) -> AnyElement>),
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
    content: Option<MenuItemContent>,
    icon: Option<IconName>,
    icon_element: Option<AnyElement>,
    arrow: Option<AnyElement>,
    submenu: Option<Box<Menu>>,
    departing_child: Option<Option<SharedString>>,
    theme: MenuItemTheme,
    selected: bool,
    active: bool,
    disabled: bool,
    href: Option<SharedString>,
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
            submenu: None,
            departing_child: None,
            theme: MenuItemTheme::Normal,
            selected: false,
            active: false,
            disabled: false,
            href: None,
            on_click: None,
        }
    }

    /// A row with a custom label (the equivalent of JSX children).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(MenuItemContent::Static(content.into_any_element()));
        self
    }

    pub(crate) fn content_with_highlight<E: IntoElement>(
        mut self,
        render: impl FnOnce(bool) -> E + 'static,
    ) -> Self {
        self.content = Some(MenuItemContent::Highlighted(Box::new(move |highlighted| {
            render(highlighted).into_any_element()
        })));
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

    /// A submenu for this row in a [`DropdownMenu`]. The parent menu supplies its row size.
    pub fn submenu(mut self, submenu: Menu) -> Self {
        self.submenu = Some(Box::new(submenu));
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

    /// Marks the current item with the legacy menu's selection fill.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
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

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        let href = href.into();
        self.href = (!href.is_empty()).then_some(href);
        self
    }

    fn activation(&self) -> Option<ClickHandler> {
        let handler = self.on_click.clone();
        let Some(href) = self
            .href
            .clone()
            .filter(|_| self.submenu.is_none() && self.departing_child.is_none())
        else {
            return handler;
        };
        Some(Rc::new(move |event, window, cx| {
            if let Some(handler) = &handler {
                handler(event, window, cx);
            }
            if !window.default_prevented() {
                cx.open_url(href.as_ref());
            }
        }))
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
    legacy_style: bool,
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
            legacy_style: false,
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

    /// Uses the padding, colors, and grouping of Gravity's legacy Menu.
    pub fn legacy_style(mut self) -> Self {
        self.legacy_style = true;
        self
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

    fn indexed_items(&self) -> impl Iterator<Item = (usize, &MenuItem)> {
        let mut end = 0;
        let mut first_row = true;
        let mut previous_group = false;
        let legacy = self.legacy_style;
        self.entries.iter().flat_map(move |entry| {
            let (prefix, items) = match entry {
                MenuEntry::Item(item) => (
                    usize::from(legacy && previous_group),
                    std::slice::from_ref(item),
                ),
                MenuEntry::Group(group) => (
                    1 + usize::from(legacy && !first_row),
                    group.items.as_slice(),
                ),
                MenuEntry::Divider(_) => (1, &[][..]),
            };
            first_row &= matches!(entry, MenuEntry::Divider(_));
            previous_group = matches!(entry, MenuEntry::Group(_));
            let start = end + prefix;
            end = start + items.len();
            (start..end).zip(items)
        })
    }

    fn items_ref(&self) -> impl Iterator<Item = &MenuItem> {
        self.indexed_items().map(|(_, item)| item)
    }

    fn submenu_item(&mut self, id: &SharedString) -> Option<&mut MenuItem> {
        self.entries
            .iter_mut()
            .flat_map(|entry| match entry {
                MenuEntry::Item(item) => std::slice::from_mut(item),
                MenuEntry::Group(group) => group.items.as_mut_slice(),
                MenuEntry::Divider(_) => &mut [],
            })
            .find(|item| &item.id == id && !item.disabled)
    }

    fn take_submenu(&mut self, id: &SharedString) -> Option<Menu> {
        self.submenu_item(id)?
            .submenu
            .take()
            .map(|submenu| *submenu)
    }

    fn take_departed_submenu(&mut self, path: &[SharedString]) -> Option<Menu> {
        let (branch, tail) = path.split_first()?;
        let item = self.submenu_item(branch)?;
        if tail.is_empty() {
            let child = item.submenu.take()?;
            item.departing_child = Some(
                child
                    .items_ref()
                    .find(|row| !row.disabled)
                    .map(|row| row.id.clone()),
            );
            Some(*child)
        } else {
            item.submenu.as_mut()?.take_departed_submenu(tail)
        }
    }

    fn render_menu(
        self,
        level: Option<&MenuLevel>,
        departing_scroll: Option<&ScrollHandle>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let closing = departing_scroll.is_some();
        let theme = cx.theme().clone();
        let direction = crate::theme::direction(cx);
        let rtl = direction.is_rtl();
        let any_icon = self.any_icon();
        let any_arrow = self.items_ref().any(|item| {
            item.arrow.is_some()
                || item.departing_child.is_some()
                || (closing && item.submenu.is_some())
                || level.is_some_and(|level| {
                    item.submenu.is_some() || level.branch.as_ref() == Some(&item.id)
                })
        });
        let inline_rows = if self.focusable {
            self.indexed_items()
                .filter(|(_, row)| !row.disabled)
                .map(|(index, row)| {
                    let id = item_id(&self.id, &row.id);
                    (index, keyed_focus_handle(id, window, cx).0)
                })
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let tab_stop = inline_rows
            .iter()
            .find(|(_, handle)| handle.is_focused(window))
            .or_else(|| inline_rows.first())
            .map(|(index, _)| *index);
        let Self {
            id,
            entries,
            legacy_style,
            size,
            selected,
            highlighted,
            on_select,
            on_highlight,
            focusable,
            width,
            max_height,
        } = self;

        let scrolling = max_height.filter(|_| !closing).map(|height| {
            let (inline_scroll, scrollbar) = ScrollContainerState::keyed(
                ElementId::Name(format!("{id}-menu-scrollbar").into()),
                window,
                cx,
            );
            let scroll = level.map_or(inline_scroll, |level| level.scroll.clone());
            (height, scroll, scrollbar)
        });

        let mut list = v_flex()
            .id(ElementId::Name(id.clone()))
            .when(!closing, |list| list.role(gpui::Role::Menu))
            .flex_shrink_0()
            .py(spacing::X1)
            .when(!legacy_style, |list| list.px(spacing::X1))
            .when(legacy_style && level.is_none() && !closing, |list| {
                list.bg(theme.color.base_float)
            })
            .when_some(width, |list, width| list.w(width))
            .when_some(max_height.filter(|_| closing), |list, height| {
                list.max_h(height).overflow_hidden()
            });

        if let Some(scroll) = departing_scroll {
            list = list.track_scroll(scroll);
        }

        if let Some((height, _, _)) = &scrolling {
            list = list.max_h(*height);
        }

        let mut first_row = true;
        let mut previous_group = false;
        let mut row_focus = inline_rows.iter();
        let mut keys = level.into_iter().flat_map(|level| level.rows.iter());
        let mut render_row = |item: MenuItem| {
            let focus = if focusable && !item.disabled {
                row_focus
                    .next()
                    .map(|(index, handle)| handle.clone().tab_stop(tab_stop == Some(*index)))
            } else {
                None
            };
            let bounds = if item.disabled {
                None
            } else {
                keys.next().map(|key| {
                    debug_assert_eq!(key.id, item.id);
                    key.bounds.clone()
                })
            };
            render_menu_item(
                item,
                bounds,
                size,
                &selected,
                &highlighted,
                any_icon,
                any_arrow,
                focus,
                &id,
                on_select.clone(),
                on_highlight.clone(),
                level,
                &theme,
                rtl,
                closing,
                legacy_style,
            )
        };
        for entry in entries {
            match entry {
                MenuEntry::Item(item) => {
                    if legacy_style && previous_group {
                        list = list.child(legacy_separator(&theme, spacing::X1));
                    }
                    list = list.child(render_row(item));
                    first_row = false;
                    previous_group = false;
                }
                MenuEntry::Divider(_) => {
                    if legacy_style && !first_row {
                        list = list.child(legacy_separator(&theme, px(6.5)));
                    } else {
                        list = list.child(render_divider(&theme, first_row));
                    }
                    previous_group = false;
                }
                MenuEntry::Group(group) => {
                    if legacy_style && !first_row {
                        list = list.child(legacy_separator(&theme, spacing::X1));
                    }
                    list = list.child(render_group_header(
                        &group.title,
                        size,
                        first_row,
                        &theme,
                        rtl,
                        legacy_style,
                    ));
                    first_row = false;
                    previous_group = true;
                    for item in group.items {
                        list = list.child(render_row(item));
                    }
                }
            }
        }

        if !inline_rows.is_empty() {
            let scroll = scrolling.as_ref().map(|(_, handle, _)| handle.clone());
            list = list.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let current = inline_rows
                    .iter()
                    .position(|(_, handle)| handle.is_focused(window));
                let key = event.keystroke.key.as_str();
                let Some(next) =
                    menu_row_target(key, current, inline_rows.len(), false).or_else(|| {
                        menu_page_target(
                            key,
                            current,
                            inline_rows.len(),
                            scroll.as_ref()?,
                            |index| inline_rows[index].0,
                        )
                    })
                else {
                    return;
                };
                let (index, handle) = &inline_rows[next];
                if let Some(scroll) = &scroll {
                    reveal_measured_row(scroll.clone(), *index, window, cx);
                }
                window.focus(handle, cx);
                window.refresh();
                window.prevent_default();
                cx.stop_propagation();
            });
        }

        if let Some((_, scroll, scrollbar)) = scrolling {
            scrollbar
                .wrap_with_direction(list, &scroll, ScrollAxes::Vertical, direction, &theme)
                .into_any_element()
        } else {
            list.into_any_element()
        }
    }
}

fn item_id(menu: &SharedString, row: &SharedString) -> ElementId {
    ElementId::Name(format!("{menu}-item-{row}").into())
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
        self.render_menu(None, None, window, cx)
    }
}

/// Renders one [`MenuItem`] row, optionally creating its keyed focus handle.
///
/// Returns the row element and its focus handle (when the row is focusable).
#[allow(clippy::too_many_arguments)]
fn render_menu_item(
    item: MenuItem,
    bounds: Option<MenuBounds>,
    size: MenuSize,
    selected: &Option<SharedString>,
    highlighted: &Option<SharedString>,
    any_icon: bool,
    any_arrow: bool,
    focus: Option<FocusHandle>,
    menu_id: &SharedString,
    on_select: Option<SelectHandler>,
    on_highlight: Option<HighlightHandler>,
    level: Option<&MenuLevel>,
    theme: &Theme,
    rtl: bool,
    closing: bool,
    legacy: bool,
) -> AnyElement {
    let on_click = item.activation();
    let MenuItem {
        id: item_id,
        label,
        content,
        icon,
        icon_element,
        arrow,
        submenu,
        departing_child,
        theme: item_theme,
        selected: item_selected,
        active: item_active,
        disabled,
        ..
    } = item;

    let enabled = !disabled;
    let branch_open = level.is_some_and(|level| level.branch.as_ref() == Some(&item_id));
    let has_submenu = (level.is_some() || closing)
        && (submenu.is_some() || departing_child.is_some() || branch_open);
    let radio = selected.is_some() && !has_submenu && submenu.is_none();
    let selected = item_selected || selected.as_ref() == Some(&item_id);
    let highlighted = highlighted.as_ref() == Some(&item_id);
    let themed = item_theme.color(theme);
    let text_color: Hsla = if !enabled && legacy {
        theme.color.text_secondary.into()
    } else if !enabled {
        // `--_--text-color-disabled: var(--g-list-item-view-text-color, --g-color-text-hint)`:
        // the themed colour wins over the hint colour when the item sets one.
        themed.unwrap_or_else(|| theme.color.text_hint.into())
    } else {
        themed.unwrap_or_else(|| theme.color.text_primary.into())
    };

    let brand_fill = item_active || (selected && !legacy);
    let background: Hsla = if !enabled {
        Hsla::transparent_black()
    } else if brand_fill && highlighted {
        theme.color.base_selection_hover.into()
    } else if brand_fill {
        theme.color.base_selection.into()
    } else if legacy && selected {
        theme.color.base_simple_hover.into()
    } else if highlighted && !legacy && !level.is_some_and(|level| level.pointer_highlighted) {
        theme.color.base_generic_medium.into()
    } else if highlighted || branch_open {
        theme.color.base_simple_hover.into()
    } else {
        Hsla::transparent_black()
    };
    let hover_background: Hsla = if !enabled {
        Hsla::transparent_black()
    } else if brand_fill {
        theme.color.base_selection_hover.into()
    } else {
        theme.color.base_simple_hover.into()
    };

    let metrics = size.text_variant().metrics(theme);
    let row_height = if legacy {
        legacy_row_height(size)
    } else {
        size.min_height()
    };
    let padding = if legacy {
        legacy_inline_padding(size)
    } else {
        size.padding_inline()
    };
    let gap = if size == MenuSize::Xl {
        spacing::X3
    } else {
        spacing::X2
    };
    let mut row = h_flex()
        .id(self::item_id(menu_id, &item_id))
        .debug_selector(|| format!("menu-row-{item_id}"))
        .when(!closing, |row| {
            let row = if radio {
                row.role(gpui::Role::MenuItemRadio)
                    .aria_toggled(if selected {
                        gpui::accesskit::Toggled::True
                    } else {
                        gpui::accesskit::Toggled::False
                    })
            } else {
                row.role(gpui::Role::MenuItem)
            };
            row.when_some(label.clone(), |row, label| row.aria_label(label))
                .when(has_submenu, |row| {
                    row.aria_expanded(branch_open)
                        .a11y_synthetic_children(|tree| {
                            tree.parent_node()
                                .set_has_popup(gpui::accesskit::HasPopup::Menu)
                        })
                })
        })
        .when(rtl, Styled::flex_row_reverse)
        .flex_shrink_0()
        .items_center()
        .min_h(row_height)
        .when(!legacy, |row| {
            row.py(size.padding_block()).rounded(size.radius(theme))
        })
        .px(padding)
        .bg(background)
        .font_family(theme.body_font())
        .text_size(metrics.font_size)
        .line_height(size.line_height())
        .text_color(text_color);

    if let Some(handle) = &focus {
        let active = if legacy || brand_fill {
            hover_background
        } else {
            theme.color.base_generic_medium.into()
        };
        row = row.track_focus(handle).focus(move |row| row.bg(active));
    }

    // Leading icon column. Gravity gives every row a spacer of the icon width when any sibling
    // has an icon (`::before`), and shifts the icon by `--_--icon-offset` into the padding.
    if if legacy {
        icon.is_some() || icon_element.is_some()
    } else {
        any_icon
    } {
        let mut icon_box = h_flex()
            .flex_shrink_0()
            .relative()
            .when(!legacy, |icon| {
                icon.left(if rtl {
                    size.icon_offset()
                } else {
                    -size.icon_offset()
                })
            })
            .when(legacy, |icon| if rtl { icon.ml(gap) } else { icon.mr(gap) })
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
    let content = content.map(|content| match content {
        MenuItemContent::Static(element) => element,
        MenuItemContent::Highlighted(render) => render(enabled && highlighted),
    });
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
            .when(rtl, |label| label.text_align(gpui::TextAlign::Right))
            .child(label),
        (None, None) => div().flex_1(),
    };
    row = row.child(content);

    // Trailing slot (`__arrow`): `margin-inline-start: auto`, shifted by
    // `--_--submenu-icon-shift` into the padding, secondary colour.
    if if legacy {
        arrow.is_some() || has_submenu
    } else {
        any_arrow
    } {
        let mut arrow_box = h_flex()
            .flex_shrink_0()
            .relative()
            .when(!legacy, |arrow| {
                arrow.left(if rtl {
                    -size.submenu_icon_shift()
                } else {
                    size.submenu_icon_shift()
                })
            })
            .items_center()
            .justify_center()
            .when(rtl, |arrow| {
                arrow.mr(if legacy { gap.into() } else { gpui::auto() })
            })
            .when(!rtl, |arrow| {
                arrow.ml(if legacy { gap.into() } else { gpui::auto() })
            })
            .min_w(size.icon_size())
            .h(size.icon_size())
            .text_color(if legacy {
                text_color
            } else {
                theme.color.text_secondary.into()
            });
        if let Some(arrow) = arrow {
            arrow_box = arrow_box.child(arrow);
        } else if has_submenu {
            arrow_box = arrow_box.child(Icon::new(submenu_chevron(rtl)).size(size.icon_size()));
        }
        row = row.child(arrow_box);
    }

    if enabled && !closing {
        row = row.cursor_pointer();
        if let Some(handler) = on_click {
            let owner = level.map(|level| level.pointer.state.clone());
            row = row.on_click(move |event, window, cx| {
                if owner.as_ref().is_none_or(|state| state.read(cx).open) {
                    handler(event, window, cx);
                }
            });
        }
        if let Some(on_select) = on_select.filter(|_| !has_submenu) {
            let selected_id = item_id.clone();
            row = row.on_click(move |_event, window, cx| {
                on_select(selected_id.clone(), window, cx);
            });
        }
        if let Some(handle) = focus {
            row = row.on_mouse_move(move |_, window, cx| {
                if !handle.is_focused(window) {
                    handle.focus(window, cx);
                }
            });
        }
        if level.is_none()
            && let Some(on_highlight) = on_highlight.clone()
        {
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

    if let (Some(level), Some(bounds)) = (level, bounds) {
        let row_id = item_id;
        row = row.relative().child(
            canvas(
                move |frame, window, _| {
                    bounds.set(
                        frame
                            .intersects(&window.content_mask().bounds)
                            .then_some(frame),
                    );
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        );
        let level = level.pointer.clone();
        row = row.on_hover(move |hovered, window, cx| {
            level.hover(&row_id, has_submenu, *hovered, window, cx);
            if let Some(handler) = &on_highlight {
                handler(hovered.then(|| row_id.clone()), window, cx);
            }
        });
    }

    row.a11y_disabled(disabled).into_any_element()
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
fn submenu_chevron(rtl: bool) -> IconName {
    if rtl {
        IconName::ChevronLeft
    } else {
        IconName::ChevronRight
    }
}

fn legacy_row_height(size: MenuSize) -> Pixels {
    match size {
        MenuSize::L => px(32.0),
        MenuSize::Xl => px(36.0),
        _ => size.min_height(),
    }
}

fn legacy_inline_padding(size: MenuSize) -> Pixels {
    match size {
        MenuSize::S | MenuSize::M => spacing::X3,
        MenuSize::L | MenuSize::Xl => spacing::X4,
    }
}

fn legacy_separator(theme: &Theme, margin: Pixels) -> gpui::Div {
    div()
        .w_full()
        .flex_shrink_0()
        .my(margin)
        .h(px(1.0))
        .bg(theme.color.line_generic)
}

fn render_group_header(
    title: &SharedString,
    size: MenuSize,
    first_row: bool,
    theme: &Theme,
    rtl: bool,
    legacy: bool,
) -> AnyElement {
    let metrics = size.text_variant().metrics(theme);
    if legacy {
        return h_flex()
            .w_full()
            .items_center()
            .min_h(legacy_row_height(size))
            .flex_shrink_0()
            .when(rtl, Styled::flex_row_reverse)
            .px(legacy_inline_padding(size))
            .font_family(theme.body_font())
            .font_weight(theme.accent_weights.body)
            .text_size(metrics.font_size)
            .line_height(size.line_height())
            .text_color(theme.color.text_hint)
            .child(title.clone())
            .into_any_element();
    }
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
        .font_family(theme.body_font())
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
    header
        .when(rtl, |header| header.text_align(gpui::TextAlign::Right))
        .child(title.clone())
        .into_any_element()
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

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Builds the underlying [`Button`] with an explicit id.
    pub fn into_button(self, id: impl Into<SharedString>) -> Button {
        let button = Button::new(id).view(self.view).size(button_size(self.size));
        match self.label {
            Some(label) => button.label(label),
            None => button
                .accessibility_label("More actions")
                .start_icon(if self.vertical {
                    IconName::EllipsisVertical
                } else {
                    IconName::Ellipsis
                }),
        }
    }
}

impl From<MenuTrigger> for Button {
    fn from(trigger: MenuTrigger) -> Self {
        let id = trigger.id.clone();
        trigger.into_button(id)
    }
}

impl RenderOnce for MenuTrigger {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        Button::from(self)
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

const SUBMENU_HOVER_DELAY: Duration = Duration::from_millis(100);
type MenuBounds = Rc<Cell<Option<Bounds<Pixels>>>>;

#[derive(Clone)]
struct PaintedSubmenu {
    path: Vec<SharedString>,
    anchor: Bounds<Pixels>,
    width: Pixels,
    scroll: ScrollHandle,
}

fn submenu_motion_id(menu: &SharedString, path: &[SharedString]) -> ElementId {
    ElementId::Name(format!("{menu}-submenu-motion-{path:?}").into())
}

#[derive(Default)]
struct DropdownMenuState {
    trigger_reveal: crate::styling::FocusReveal,
    open: bool,
    owned_open: bool,
    requested_highlight: Option<SharedString>,
    highlighted: Option<SharedString>,
    depth: usize,
    path: Vec<SharedString>,
    painted: Vec<PaintedSubmenu>,
    departing: Vec<PaintedSubmenu>,
    pending_hover: Option<(usize, SharedString, Task<()>)>,
    scrolls: Vec<ScrollHandle>,
    reveal: bool,
    pointer_highlight: bool,
}

impl DropdownMenuState {
    fn sync_open(&mut self, controlled: Option<bool>, disabled: bool) {
        let open = controlled.unwrap_or(self.owned_open) && !disabled;
        if open == self.open {
            return;
        }
        if open {
            let highlighted = self.requested_highlight.take();
            *self = Self {
                open: true,
                owned_open: self.owned_open,
                reveal: highlighted.is_some(),
                highlighted,
                ..Default::default()
            };
        } else {
            self.open = false;
            self.pending_hover = None;
        }
    }

    fn request_open(
        &mut self,
        open: bool,
        controlled: Option<bool>,
        disabled: bool,
        highlighted: Option<SharedString>,
    ) -> bool {
        if disabled || open == controlled.unwrap_or(self.owned_open) {
            return false;
        }
        self.requested_highlight = highlighted;
        if controlled.is_none() {
            self.owned_open = open;
            self.sync_open(None, disabled);
        }
        true
    }

    fn trim_to(&mut self, depth: usize) {
        if self.depth > depth {
            self.highlighted = self.path.get(depth).cloned();
            self.depth = depth;
            self.reveal = false;
            self.pointer_highlight = false;
        }
        if self.open && depth < self.path.len() {
            self.departing.extend(
                self.painted
                    .extract_if(.., |panel| panel.path.len() > depth),
            );
        }
        self.path.truncate(depth);
        self.scrolls.truncate(depth + 1);
        if self
            .pending_hover
            .as_ref()
            .is_some_and(|(pending, _, _)| *pending > depth)
        {
            self.pending_hover = None;
        }
    }

    fn highlight(&mut self, depth: usize, item: Option<SharedString>, reveal: bool) {
        self.depth = depth;
        self.highlighted = item;
        self.reveal = reveal;
        self.pointer_highlight = !reveal;
    }

    fn open_branch(&mut self, depth: usize, id: SharedString) {
        self.trim_to(depth);
        self.path.push(id);
    }
}

struct KeyboardRow {
    id: SharedString,
    bounds: MenuBounds,
    on_click: Option<ClickHandler>,
    child: Option<Option<SharedString>>,
    scroll_index: usize,
}

struct SubmenuLayer {
    anchor: MenuBounds,
    bounds: Cell<Option<Bounds<Pixels>>>,
}

impl SubmenuLayer {
    fn contains(&self, position: Point<Pixels>) -> bool {
        self.bounds
            .get()
            .is_some_and(|bounds| bounds.contains(&position))
    }

    fn keeps_open(&self, position: Point<Pixels>) -> bool {
        match (self.anchor.get(), self.bounds.get()) {
            (Some(anchor), Some(panel)) => {
                anchor.contains(&position)
                    || panel.contains(&position)
                    || in_submenu_bridge(anchor, panel, position)
            }
            _ => false,
        }
    }
}

fn in_submenu_bridge(
    anchor: Bounds<Pixels>,
    panel: Bounds<Pixels>,
    position: Point<Pixels>,
) -> bool {
    let (start, end) = if panel.origin.x > anchor.origin.x {
        (anchor.right(), panel.left())
    } else {
        (anchor.left(), panel.right())
    };
    let distance = end - start;
    if distance == px(0.0) {
        return false;
    }
    let progress = (position.x - start) / distance;
    let top = anchor.top() + (panel.top() - anchor.top()) * progress;
    let bottom = anchor.bottom() + (panel.bottom() - anchor.bottom()) * progress;
    (0.0..=1.0).contains(&progress) && position.y >= top && position.y <= bottom
}

#[derive(Clone)]
struct MenuPointer {
    state: Entity<DropdownMenuState>,
    depth: usize,
    layer: Option<Rc<SubmenuLayer>>,
}

impl MenuPointer {
    fn hover(
        &self,
        id: &SharedString,
        has_submenu: bool,
        entered: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let depth = self.depth;
        let state = self.state.read(cx);
        if !state.open {
            return;
        }
        if !entered {
            let cancel =
                state
                    .pending_hover
                    .as_ref()
                    .is_some_and(|(pending_depth, pending_id, _)| {
                        *pending_depth == depth && pending_id == id
                    });
            let clear = state.pointer_highlight
                && state.depth == depth
                && state.highlighted.as_ref() == Some(id)
                && state.path.get(depth) != Some(id);
            if cancel || clear {
                self.state.update(cx, |state, cx| {
                    if cancel {
                        state.pending_hover = None;
                    }
                    if clear {
                        state.highlighted = None;
                        cx.notify();
                    }
                });
            }
            return;
        }

        let is_open = state.path.get(depth) == Some(id);
        if !is_open
            && self
                .layer
                .as_ref()
                .is_some_and(|layer| layer.keeps_open(window.mouse_position()))
        {
            return;
        }
        self.state.update(cx, |state, cx| {
            state.pending_hover = None;
            if !is_open {
                state.trim_to(depth);
            }
            state.highlight(depth, Some(id.clone()), false);
            cx.notify();
        });
        if has_submenu && !is_open {
            let weak = self.state.downgrade();
            let branch = id.clone();
            let task = window.spawn(cx, async move |cx| {
                cx.background_executor().timer(SUBMENU_HOVER_DELAY).await;
                let _ = weak.update(cx, |state, cx| {
                    state.open_branch(depth, branch);
                    cx.notify();
                });
            });
            self.state.update(cx, |state, _| {
                state.pending_hover = Some((depth, id.clone(), task))
            });
        }
    }
}

struct MenuLevel {
    pointer: MenuPointer,
    rows: Rc<Vec<KeyboardRow>>,
    branch: Option<SharedString>,
    pointer_highlighted: bool,
    scroll: ScrollHandle,
}

#[derive(IntoElement)]
struct DropdownList {
    menu: Menu,
    level: MenuLevel,
}

impl RenderOnce for DropdownList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.menu.render_menu(Some(&self.level), None, window, cx)
    }
}

struct MenuKeyLevel {
    rows: Rc<Vec<KeyboardRow>>,
    select: SelectHandler,
}

struct SubmenuPanel {
    path: Vec<SharedString>,
    layer: Rc<SubmenuLayer>,
    element: AnyElement,
    scroll: ScrollHandle,
    progress: f32,
}

struct MenuCascade {
    root: AnyElement,
    panels: Vec<SubmenuPanel>,
    departing: Vec<SubmenuPanel>,
    state: Entity<DropdownMenuState>,
    context_close: Option<CloseHandler>,
}

impl Element for MenuCascade {
    type RequestLayoutState = ();
    type PrepaintState = Bounds<Pixels>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.root.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.root.prepaint(window, cx);
        let viewport = viewport_bounds(window);
        let direction = crate::theme::direction(cx);
        let reduced = crate::prefers_reduced_motion(cx);
        let mut painted = Vec::with_capacity(self.panels.len());
        for (panel, closing) in self
            .departing
            .iter_mut()
            .map(|panel| (panel, true))
            .chain(self.panels.iter_mut().map(|panel| (panel, false)))
        {
            let Some(anchor) = panel.layer.anchor.get() else {
                continue;
            };
            let size = panel
                .element
                .layout_as_root(viewport.size.into(), window, cx);
            let travel = if reduced { 1.0 } else { panel.progress };
            let origin = submenu_origin(anchor, size, viewport, travel, direction);
            panel.element.prepaint_at(origin, window, cx);
            let bounds = Bounds { origin, size };
            panel.layer.bounds.set(Some(bounds));
            if closing {
                window.insert_hitbox(bounds, gpui::HitboxBehavior::BlockMouse);
            } else {
                painted.push(PaintedSubmenu {
                    path: panel.path.clone(),
                    anchor,
                    width: size.width,
                    scroll: panel.scroll.clone(),
                });
            }
        }
        self.state.update(cx, |state, _| state.painted = painted);
        bounds
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        bounds: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.root.paint(window, cx);
        for panel in self
            .departing
            .iter_mut()
            .chain(&mut self.panels)
            .filter(|panel| panel.layer.bounds.get().is_some())
        {
            panel.element.paint(window, cx);
        }
        if let Some(close) = self.context_close.clone() {
            let bounds = *bounds;
            let layers: Vec<_> = self
                .panels
                .iter()
                .chain(&self.departing)
                .map(|panel| panel.layer.clone())
                .collect();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture
                    && event.button == MouseButton::Right
                    && !bounds.contains(&event.position)
                    && !layers.iter().any(|layer| layer.contains(event.position))
                {
                    close(window, cx);
                }
            });
        }
        if self.panels.is_empty() {
            return;
        }
        let layers: Vec<_> = self
            .panels
            .iter()
            .map(|panel| panel.layer.clone())
            .collect();
        let state = self.state.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
            if phase != DispatchPhase::Bubble || !state.read(cx).open {
                return;
            }
            let keep = layers
                .iter()
                .rposition(|layer| layer.keeps_open(event.position))
                .map_or(0, |i| i + 1);
            if keep < state.read(cx).path.len() {
                state.update(cx, |state, cx| {
                    state.trim_to(keep);
                    cx.notify();
                });
            }
        });
    }
}

enum DropdownTrigger {
    Custom(AnyElement),
    Button(Box<Button>),
}

/// A menu anchored to a trigger: Gravity's `Menu` with a trigger, composed from [`Popup`] and
/// [`Menu`].
///
/// Menus can own their open state or let the caller control it through [`DropdownMenu::open`].
/// The trigger, Escape, outside clicks, and item activation report visibility changes.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{DropdownMenu, MenuItem, MenuTrigger};
/// # fn build() -> impl gpui::IntoElement {
/// DropdownMenu::new("actions")
///     .trigger_button(MenuTrigger::new("actions-trigger"))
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
    trigger: Option<DropdownTrigger>,
    trigger_focus: Option<FocusHandle>,
    trigger_label: Option<SharedString>,
    anchor: Option<Bounds<Pixels>>,
    menu: Menu,
    placement: PlacementStrategy,
    offset: gpui::Point<Pixels>,
    default_open: bool,
    open: Option<bool>,
    disabled: bool,
    width: Option<Pixels>,
    max_width: Option<Pixels>,
    wrap_navigation: bool,
    trigger_outline: Option<Pixels>,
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
            trigger_focus: None,
            trigger_label: None,
            anchor: None,
            placement: PlacementStrategy::Preferred(PopupPlacement::BottomStart),
            offset: gpui::Point::default(),
            default_open: false,
            open: None,
            disabled: false,
            width: None,
            max_width: None,
            wrap_navigation: false,
            trigger_outline: None,
            on_open_change: None,
        }
    }

    /// The element that toggles the menu and anchors the popup. [`MenuTrigger`] is the Gravity
    /// default.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(DropdownTrigger::Custom(trigger.into_any_element()));
        self.anchor = None;
        self
    }

    pub fn trigger_button(mut self, trigger: impl Into<Button>) -> Self {
        self.trigger = Some(DropdownTrigger::Button(Box::new(trigger.into())));
        self.anchor = None;
        self
    }

    /// Anchors a context menu to window-space bounds. Use `open` to show it.
    pub fn anchor_to(mut self, bounds: Bounds<Pixels>) -> Self {
        self.anchor = Some(bounds);
        self.trigger = None;
        self.trigger_focus = None;
        self
    }

    pub fn trigger_label(mut self, label: impl Into<SharedString>) -> Self {
        self.trigger_label = Some(label.into());
        self
    }

    pub(crate) fn trigger_focus(mut self, focus: FocusHandle) -> Self {
        self.trigger_focus = Some(focus);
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

    /// Controls whether the menu is open. User actions report requests through `on_open_change`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Hides the menu and suppresses open requests while preserving its open state.
    /// When supplying a custom trigger, apply its disabled styling separately.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A floating placement (default [`PopupPlacement::BottomStart`], Gravity's `bottom-start`).
    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = PlacementStrategy::Preferred(placement);
        self
    }

    pub(crate) fn placements(
        mut self,
        placements: impl IntoIterator<Item = PopupPlacement>,
    ) -> Self {
        self.placement = PlacementStrategy::ordered(placements, PopupPlacement::BottomStart);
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

    pub(crate) fn max_width(mut self, width: Pixels) -> Self {
        self.max_width = Some(width);
        self
    }

    pub(crate) fn wrap_navigation(mut self) -> Self {
        self.wrap_navigation = true;
        self
    }

    /// Keeps a custom trigger’s outline visible only for keyboard focus.
    pub fn trigger_outline(mut self, radius: Pixels) -> Self {
        self.trigger_outline = Some(radius);
        self
    }

    /// The maximum height of the menu content.
    pub fn max_height(mut self, max_height: impl Into<Pixels>) -> Self {
        self.menu = self.menu.max_height(max_height);
        self
    }

    /// Called when a user action changes owned state or requests a controlled state change.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    fn keyboard_rows(menu: &Menu) -> Vec<KeyboardRow> {
        menu.indexed_items()
            .filter(|(_, item)| !item.disabled)
            .map(|(scroll_index, item)| KeyboardRow {
                id: item.id.clone(),
                bounds: Rc::default(),
                on_click: item.activation(),
                child: item
                    .submenu
                    .as_ref()
                    .map(|menu| {
                        menu.items_ref()
                            .find(|item| !item.disabled)
                            .map(|item| item.id.clone())
                    })
                    .or_else(|| item.departing_child.clone()),
                scroll_index,
            })
            .collect()
    }
}

impl fmt::Debug for DropdownMenu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DropdownMenu")
            .field("id", &self.id)
            .field("placement", &self.placement)
            .field("default_open", &self.default_open)
            .field("open", &self.open)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for DropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            trigger,
            trigger_focus,
            mut trigger_label,
            anchor,
            menu,
            placement,
            offset,
            default_open,
            open: controlled_open,
            disabled,
            width,
            max_width,
            wrap_navigation,
            trigger_outline,
            on_open_change,
        } = self;

        let disabled = disabled
            || matches!(&trigger,Some(DropdownTrigger::Button(button)) if button.is_inactive());
        let state = window.use_keyed_state(
            ElementId::Name(format!("{id}-dropdown-state").into()),
            cx,
            |_, _| DropdownMenuState {
                owned_open: default_open,
                ..Default::default()
            },
        );
        let open = state.update(cx, |state, _| {
            state.sync_open(controlled_open, disabled);
            state.open
        });
        let request = {
            let state = state.clone();
            Rc::new(
                move |open, highlighted, window: &mut Window, cx: &mut App| {
                    let changed = state.update(cx, |state, cx| {
                        let changed =
                            state.request_open(open, controlled_open, disabled, highlighted);
                        if changed {
                            cx.notify();
                        }
                        changed
                    });
                    if changed && let Some(handler) = &on_open_change {
                        handler(open, window, cx);
                    }
                },
            )
        };
        let close = {
            let request = request.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| request(false, None, window, cx))
        };

        let user_select = menu.on_select.clone();
        let size = menu.size;
        let path = state.read(cx).path.clone();
        let rtl = crate::theme::direction(cx).is_rtl();
        let theme = cx.theme().clone();
        let max_panel_size = window
            .viewport_size()
            .map(|side| (side - spacing::X2).max(px(0.0)));
        let mut current = menu;
        let mut departing = Vec::new();
        let mut exits = state.update(cx, |state, _| std::mem::take(&mut state.departing));
        exits.sort_by_key(|panel| std::cmp::Reverse(panel.path.len()));
        let mut remaining = Vec::new();
        for panel in exits {
            if path.starts_with(&panel.path) {
                continue;
            }
            let progress = overlay_progress(
                submenu_motion_id(&id, &panel.path),
                false,
                true,
                TRANSITION_DURATION,
                OverlayEasing::EaseOut,
                window,
                cx,
            );
            let Some(mut child) = (progress > 0.0)
                .then(|| current.take_departed_submenu(&panel.path))
                .flatten()
            else {
                continue;
            };
            child.width = Some(panel.width.min(max_panel_size.width));
            child.max_height = Some(
                child
                    .max_height
                    .unwrap_or(max_panel_size.height)
                    .min(max_panel_size.height),
            );
            child.size = size;
            child.focusable = false;
            departing.push(SubmenuPanel {
                path: panel.path.clone(),
                layer: Rc::new(SubmenuLayer {
                    anchor: Rc::new(Cell::new(Some(panel.anchor))),
                    bounds: Cell::default(),
                }),
                progress,
                scroll: panel.scroll.clone(),
                element: v_flex()
                    .max_w(max_panel_size.width)
                    .bg(theme.popup_background())
                    .rounded(theme.popup.border_radius)
                    .shadow(theme.popup_shadows())
                    .opacity(progress)
                    .child(child.render_menu(None, Some(&panel.scroll), window, cx))
                    .into_any_element(),
            });
            remaining.push(panel);
        }
        state.update(cx, |state, _| state.departing = remaining);
        departing.reverse();
        let mut root = None;
        let mut panels = Vec::new();
        let mut key_levels = Vec::new();
        let mut incoming = None;
        loop {
            let depth = key_levels.len();
            let rows = Rc::new(Self::keyboard_rows(&current));
            let next = path.get(depth).and_then(|branch| {
                let row = rows.iter().find(|row| &row.id == branch)?;
                let child = current.take_submenu(branch)?;
                let layer = Rc::new(SubmenuLayer {
                    anchor: row.bounds.clone(),
                    bounds: Cell::default(),
                });
                Some((branch.clone(), child, layer))
            });
            let (highlighted, pointer_highlighted, scroll, reveal) =
                state.update(cx, |state, _| {
                    if next.is_none() && depth < state.path.len() {
                        state.trim_to(depth);
                    }
                    if depth == state.scrolls.len() {
                        state.scrolls.push(ScrollHandle::new());
                    }
                    let scroll = state.scrolls[depth].clone();
                    let highlighted = if depth == state.depth {
                        state.highlighted.clone()
                    } else {
                        None
                    };
                    let reveal = depth == state.depth && std::mem::take(&mut state.reveal);
                    let pointer_highlighted = depth == state.depth && state.pointer_highlight;
                    (highlighted, pointer_highlighted, scroll, reveal)
                });
            if reveal
                && let Some(row) = rows
                    .iter()
                    .find(|row| Some(&row.id) == highlighted.as_ref())
            {
                reveal_measured_row(scroll.clone(), row.scroll_index, window, cx);
            }
            let local_select = (depth > 0).then(|| current.on_select.clone()).flatten();
            let select: SelectHandler = {
                let user_select = user_select.clone();
                let close = close.clone();
                let state = state.clone();
                Rc::new(move |id, window, cx| {
                    if !state.read(cx).open {
                        return;
                    }
                    if let Some(handler) = &local_select {
                        handler(id.clone(), window, cx);
                    }
                    if let Some(handler) = &user_select {
                        handler(id, window, cx);
                    }
                    close(window, cx);
                })
            };
            let level = MenuLevel {
                pointer: MenuPointer {
                    state: state.clone(),
                    depth,
                    layer: next.as_ref().map(|(_, _, layer)| layer.clone()),
                },
                rows: rows.clone(),
                branch: next.as_ref().map(|(id, _, _)| id.clone()),
                pointer_highlighted,
                scroll,
            };
            key_levels.push(MenuKeyLevel {
                rows,
                select: select.clone(),
            });
            current = current.size(size).focusable(false).highlighted(highlighted);
            current.on_select = Some(select);
            current.width = current.width.map(|width| width.min(max_panel_size.width));
            let limit = current.max_height.unwrap_or(max_panel_size.height);
            current.max_height = Some(limit.min(max_panel_size.height));
            let list = DropdownList {
                menu: current,
                level,
            };
            if let Some(layer) = incoming.take() {
                let active_path = path[..depth].to_vec();
                let progress = overlay_progress(
                    submenu_motion_id(&id, &active_path),
                    true,
                    open,
                    TRANSITION_DURATION,
                    OverlayEasing::EaseOut,
                    window,
                    cx,
                );
                panels.push(SubmenuPanel {
                    path: active_path,
                    layer,
                    scroll: list.level.scroll.clone(),
                    progress,
                    element: v_flex()
                        .id(ElementId::Name(format!("{id}-submenu-{depth}").into()))
                        .occlude()
                        .max_w(max_panel_size.width)
                        .bg(theme.popup_background())
                        .rounded(theme.popup.border_radius)
                        .shadow(theme.popup_shadows())
                        .opacity(progress)
                        .child(list)
                        .into_any_element(),
                });
            } else {
                root = Some(list.into_any_element());
            }
            let Some((_, child, layer)) = next else {
                break;
            };
            current = child;
            incoming = Some(layer);
        }
        let owned_layers: Vec<_> = panels
            .iter()
            .chain(&departing)
            .map(|panel| panel.layer.clone())
            .collect();
        let on_key_down = {
            let close = close.clone();
            let state = state.clone();
            let request = request.clone();
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                if disabled || event.keystroke.modifiers.modified() {
                    return;
                }
                let key = event.keystroke.key.as_str();
                if !state.read(cx).open {
                    if !matches!(key, "down" | "up" | "enter" | "space") || event.is_held {
                        return;
                    }
                    let rows = &key_levels[0].rows;
                    let first = if key == "up" {
                        rows.last()
                    } else {
                        rows.first()
                    };
                    request(true, first.map(|row| row.id.clone()), window, cx);
                } else if key == "escape" {
                    close(window, cx);
                } else if !handle_menu_key(
                    event,
                    &state,
                    &key_levels,
                    wrap_navigation,
                    rtl,
                    window,
                    cx,
                ) {
                    return;
                }
                window.prevent_default();
                cx.stop_propagation();
            }
        };
        let mut root = root.unwrap();
        let panel_focus = anchor.is_some().then(|| {
            let id = ElementId::Name(format!("{id}-context-focus").into());
            keyed_focus_handle(id, window, cx).0.tab_stop(false)
        });
        let on_trigger_key_down = if let Some(focus) = &panel_focus {
            root = div()
                .track_focus(focus)
                .child(root)
                .on_key_down(on_key_down)
                .into_any_element();
            None
        } else {
            Some(on_key_down)
        };
        let menu = MenuCascade {
            root,
            panels,
            departing,
            state: state.clone(),
            context_close: (open && anchor.is_some()).then(|| close.clone() as CloseHandler),
        };
        let shift_after_flip = matches!(placement, PlacementStrategy::Ordered(_));
        let mut popup = Popup::new(format!("{id}-popup"))
            .open(open)
            .placement_strategy(placement)
            .offset(offset)
            .focus_on_open(false)
            .dismiss_on_focus_out(true)
            .contains_owned_panel(move |position| {
                owned_layers.iter().any(|layer| layer.contains(position))
            })
            .on_dismiss(move |window, cx| close(window, cx))
            .child(menu);
        if shift_after_flip {
            popup = popup.shift_inside_viewport(spacing::X1, px(0.0));
        }
        if let Some(width) = width {
            popup = popup.width(width);
        }
        if let Some(width) = max_width {
            popup = popup.max_width(width);
        }
        if let (Some(anchor), Some(focus)) = (anchor, panel_focus) {
            return popup.anchor_to(anchor).initial_focus(focus);
        }

        let trigger_id = ElementId::Name(format!("{id}-trigger").into());
        let (trigger, manages_trigger_focus) = match trigger {
            Some(DropdownTrigger::Button(button)) => {
                let button = button
                    .disabled(disabled)
                    .popup_trigger(gpui::accesskit::HasPopup::Menu, open)
                    .when_some(trigger_label.take(), Button::accessibility_label);
                (Some(button.into_any_element()), true)
            }
            Some(DropdownTrigger::Custom(mut trigger)) => {
                let manages = trigger
                    .downcast_mut::<<MenuTrigger as IntoElement>::Element>()
                    .is_some();
                (Some(trigger), manages)
            }
            None => (None, false),
        };
        let draw_focus =
            !manages_trigger_focus && (trigger_focus.is_none() || trigger_outline.is_some());
        let trigger_tab_stop = trigger_focus.is_some() || !manages_trigger_focus;
        let focus = trigger_focus
            .unwrap_or_else(|| keyed_focus_handle(trigger_id.clone(), window, cx).0)
            .tab_stop(trigger_tab_stop && !disabled);
        let focus_ring = theme.shadows.focus_ring.clone();
        let trigger_state = state.clone();
        let mut trigger_container = div()
            .id(trigger_id)
            .when_some(trigger_label, |button, label| {
                button
                    .role(gpui::Role::Button)
                    .aria_label(label)
                    .aria_expanded(open)
                    .a11y_synthetic_children(|tree| {
                        tree.parent_node()
                            .set_has_popup(gpui::accesskit::HasPopup::Menu)
                    })
            })
            .flex()
            .flex_shrink_0()
            .track_focus(&focus)
            .on_click(move |event, window, cx| {
                if matches!(event, ClickEvent::Mouse(_)) {
                    request(!state.read(cx).open, None, window, cx);
                }
            })
            .on_key_down(on_trigger_key_down.unwrap());
        if draw_focus {
            if let Some(radius) = trigger_outline {
                trigger_container = trigger_container.rounded(radius);
                if open {
                    trigger_container = trigger_container.bg(theme.color.base_simple_hover);
                } else {
                    trigger_container = keyboard_focus_ring(
                        trigger_container,
                        &focus,
                        theme.color.line_focus,
                        px(0.0),
                        window,
                        cx,
                    );
                }
            } else {
                trigger_container =
                    trigger_container.focus(move |style| style.shadow(focus_ring.clone()));
            }
        }
        if let Some(trigger) = trigger {
            trigger_container = trigger_container.child(trigger);
        }

        popup.trigger(trigger_state.read(cx).trigger_reveal.reveal(
            trigger_container,
            Some(&focus),
            window,
            cx,
        ))
    }
}

fn handle_menu_key(
    event: &KeyDownEvent,
    state: &Entity<DropdownMenuState>,
    levels: &[MenuKeyLevel],
    wrap_navigation: bool,
    rtl: bool,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let view = state.read(cx);
    let depth = view.depth;
    let Some(level) = levels.get(depth) else {
        return false;
    };
    let current = level
        .rows
        .iter()
        .position(|row| Some(&row.id) == view.highlighted.as_ref());
    let current_row = current.and_then(|index| level.rows.get(index));
    let key = event.keystroke.key.as_str();
    let activate = matches!(key, "enter" | "space") && !event.is_held;
    let (enter_branch, leave_branch) = if rtl {
        ("left", "right")
    } else {
        ("right", "left")
    };
    if key == leave_branch && depth > 0 {
        state.update(cx, |state, cx| {
            state.pending_hover = None;
            state.trim_to(depth - 1);
            state.reveal = true;
            cx.notify();
        });
        return true;
    }

    if key == enter_branch || activate {
        if let Some(row) = current_row {
            if let Some(first) = &row.child {
                state.update(cx, |state, cx| {
                    state.pending_hover = None;
                    state.open_branch(depth, row.id.clone());
                    state.highlight(depth + 1, first.clone(), true);
                    cx.notify();
                });
                return true;
            }
            if activate {
                if let Some(handler) = &row.on_click {
                    let button = if key == "space" {
                        KeyboardButton::Space
                    } else {
                        KeyboardButton::Enter
                    };
                    let event = ClickEvent::Keyboard(KeyboardClickEvent {
                        button,
                        bounds: row.bounds.get().unwrap_or_default(),
                    });
                    handler(&event, window, cx);
                }
                (level.select)(row.id.clone(), window, cx);
                return true;
            }
        }
    }

    let target = if activate {
        Some(0)
    } else {
        menu_row_target(key, current, level.rows.len(), wrap_navigation).or_else(|| {
            menu_page_target(
                key,
                current,
                level.rows.len(),
                view.scrolls.get(depth)?,
                |index| level.rows[index].scroll_index,
            )
        })
    };
    let Some(target) = target else {
        return false;
    };
    if let Some(row) = level.rows.get(target) {
        state.update(cx, |state, cx| {
            state.pending_hover = None;
            state.trim_to(depth);
            state.highlight(depth, Some(row.id.clone()), true);
            cx.notify();
        });
    }
    true
}

fn menu_page_target(
    key: &str,
    current: Option<usize>,
    len: usize,
    scroll: &ScrollHandle,
    row_index: impl Fn(usize) -> usize,
) -> Option<usize> {
    let forward = match key {
        "pagedown" => true,
        "pageup" => false,
        _ => return None,
    };
    let last = len.checked_sub(1)?;
    let Some(current) = current else {
        return Some(if forward { 0 } else { last });
    };
    let height = scroll.bounds().size.height;
    let row = |index| scroll.bounds_for_item(row_index(index));
    let start = row(current)?;
    let mut target = current;
    while let Some(next) = target
        .checked_add_signed(if forward { 1 } else { -1 })
        .filter(|&next| next < len)
    {
        let Some(candidate) = row(next) else { break };
        let span = if forward {
            candidate.bottom() - start.top()
        } else {
            start.bottom() - candidate.top()
        };
        if span > height && target != current {
            break;
        }
        target = next;
    }
    Some(target)
}

fn menu_row_target(key: &str, current: Option<usize>, len: usize, wrap: bool) -> Option<usize> {
    let last = len.checked_sub(1)?;
    match key {
        "down" if wrap && current == Some(last) => Some(0),
        "down" => Some(current.map_or(0, |index| (index + 1).min(last))),
        "up" if wrap && current == Some(0) => Some(last),
        "up" => Some(current.map_or(last, |index| index.saturating_sub(1))),
        "home" => Some(0),
        "end" => Some(last),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn dropdown_button_owns_one_tab_stop_and_keeps_focus_after_escape(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Page(FocusHandle, FocusHandle);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                v_flex()
                    .child(
                        DropdownMenu::new("locked")
                            .disabled(true)
                            .trigger_button(MenuTrigger::new("more")),
                    )
                    .child(
                        DropdownMenu::new("actions")
                            .trigger_button(
                                Button::new("edit")
                                    .label("Edit")
                                    .with_focus_handle(self.0.clone()),
                            )
                            .items([MenuItem::new("copy", "Copy")]),
                    )
                    .child(
                        Button::new("next")
                            .label("Next")
                            .with_focus_handle(self.1.clone()),
                    )
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (page, cx) = cx.add_window_view(|_, cx| Page(cx.focus_handle(), cx.focus_handle()));
        cx.simulate_accessibility_activation();
        cx.update(|window, _| window.activate_window());
        let tree = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, _| window.debug_a11y_tree_json())
                .unwrap()
        };
        let initial = tree(cx);
        assert!(initial.contains(r#""label": "More actions""#));
        assert_eq!(initial.matches(r#""role": "Button""#).count(), 3);
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.update(|window, cx| assert!(page.read(cx).0.is_focused(window)));
        cx.simulate_keystrokes("down");
        let open = tree(cx);
        assert!(open.contains(r#""expanded": true"#) && open.contains(r#""label": "Copy""#));
        cx.simulate_keystrokes("escape");
        assert!(!tree(cx).contains(r#""expanded": true"#));
        cx.update(|window, cx| {
            assert!(page.read(cx).0.is_focused(window));
            window.focus_next(cx);
        });
        cx.run_until_parked();
        cx.update(|window, cx| assert!(page.read(cx).1.is_focused(window)));
        cx.simulate_click(gpui::point(px(12.), px(12.)), Default::default());
        assert!(!tree(cx).contains(r#""expanded": true"#));
        cx.simulate_click(gpui::point(px(12.), px(46.)), Default::default());
        assert!(tree(cx).contains(r#""expanded": true"#));
        let row = cx.debug_bounds("menu-row-copy").unwrap();
        cx.simulate_click(row.center(), Default::default());
        assert!(!tree(cx).contains(r#""expanded": true"#));
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn controlled_menu_exposes_checked_choice_separately_from_highlight(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Example;
        impl gpui::Render for Example {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                v_flex()
                    .child(
                        Menu::new("theme")
                            .selected(Some("dark".into()))
                            .highlighted(Some("light".into()))
                            .items([
                                MenuItem::new("light", "Light"),
                                MenuItem::new("dark", "Dark"),
                                MenuItem::new("system", "System").disabled(true),
                            ]),
                    )
                    .child(Menu::new("actions").item(MenuItem::new("copy", "Copy")))
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Example);
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert_eq!(tree.matches(r#""role": "MenuItemRadio""#).count(), 3);
        assert_eq!(tree.matches(r#""role": "MenuItem""#).count(), 1);
        assert_eq!(tree.matches(r#""toggled": "False""#).count(), 2);
        assert_eq!(tree.matches(r#""toggled": "True""#).count(), 1);
        let dark = tree
            .split('}')
            .find(|node| node.contains(r#""label": "Dark""#))
            .unwrap();
        assert!(dark.contains(r#""toggled": "True""#), "{tree}");
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn inline_menu_overflow_preserves_row_width(cx: &mut gpui::TestAppContext) {
        struct Example;
        impl gpui::Render for Example {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                v_flex()
                    .w(px(180.))
                    .children([("short", 1), ("long", 12)].map(|(name, count)| {
                        Menu::new(name).max_height(px(96.)).items(
                            (0..count)
                                .map(|index| MenuItem::new(format!("{name}-{index}"), "Action")),
                        )
                    }))
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Example);
        cx.run_until_parked();
        let short = cx.debug_bounds("menu-row-short-0").unwrap();
        let long = cx.debug_bounds("menu-row-long-0").unwrap();
        assert_eq!(short.size.width, long.size.width);
        assert_eq!(short.left(), long.left());
    }

    #[gpui::test]
    fn closed_dropdown_defers_custom_row_content(cx: &mut gpui::TestAppContext) {
        struct Page(Rc<Cell<usize>>);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let builds = self.0.clone();
                DropdownMenu::new("actions")
                    .trigger_button(MenuTrigger::new("more"))
                    .item(
                        MenuItem::new("copy", "Copy").content_with_highlight(move |_| {
                            builds.set(builds.get() + 1);
                            div().child("Copy")
                        }),
                    )
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let builds = Rc::new(Cell::new(0));
        let (_, cx) = cx.add_window_view(|_, _| Page(builds.clone()));
        cx.run_until_parked();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        assert_eq!(builds.get(), 0);
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
        assert!(builds.get() > 0);
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        cx.executor().advance_clock(TRANSITION_DURATION);
        builds.set(0);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        assert_eq!(builds.get(), 0);
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[ignore]
    fn benchmark_menu_render(cx: &mut gpui::TestAppContext) {
        struct Page(usize, bool);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                DropdownMenu::new("actions")
                    .trigger_button(MenuTrigger::new("more"))
                    .width(px(220.))
                    .max_height(px(200.))
                    .open(self.1)
                    .items((0..self.0).map(|index| {
                        MenuItem::new(format!("id-{index}"), format!("Item {index}"))
                            .disabled(index % 10 == 0)
                    }))
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        for (count, open) in [(100, true), (1000, true), (1000, false)] {
            let (_, cx) = cx.add_window_view(|_, _| Page(count, open));
            cx.run_until_parked();
            assert_eq!(cx.debug_bounds("menu-row-id-1").is_some(), open);
            let mut times = Vec::new();
            for _ in 0..15 {
                let now = std::time::Instant::now();
                cx.update(|window, _| window.refresh());
                cx.run_until_parked();
                times.push(now.elapsed());
            }
            times.sort();
            eprintln!("{count} rows open={open} median {:?}", times[7]);
        }
    }

    #[gpui::test]
    fn inline_menu_activates_links_from_the_keyboard(cx: &mut gpui::TestAppContext) {
        struct Page;
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Menu::new("inline")
                    .item(MenuItem::new("docs", "Docs").href("https://example.org/docs"))
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Page);
        cx.run_until_parked();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        cx.run_until_parked();
        assert_eq!(cx.opened_url().as_deref(), Some("https://example.org/docs"));
    }

    #[gpui::test]
    fn menu_page_keys_keep_outer_scroll_still_and_measure_headers(cx: &mut gpui::TestAppContext) {
        struct Page(ScrollHandle, Option<SharedString>);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                crate::ScrollContainer::new("outer")
                    .height(px(150.))
                    .with_scroll_handle(self.0.clone())
                    .child(
                        Menu::new("commands")
                            .max_height(px(100.))
                            .item(MenuItem::new("A", "A"))
                            .item(MenuItem::new("B", "B"))
                            .group(
                                MenuGroup::new("Formats").items(
                                    ["C", "D", "E", "F", "G"].map(|id| MenuItem::new(id, id)),
                                ),
                            )
                            .on_select(cx.processor(|page: &mut Self, id: SharedString, _, _| {
                                page.1 = Some(id)
                            })),
                    )
                    .child(div().h(px(500.)).flex_none())
            }
        }
        cx.update(crate::init);
        let (page, cx) = cx.add_window_view(|_, _| Page(ScrollHandle::new(), None));
        cx.run_until_parked();
        cx.update(|window, cx| window.focus_prev(cx));
        cx.run_until_parked();
        for (keys, expected) in [
            ("pagedown enter", "B"),
            ("pagedown enter", "C"),
            ("pagedown enter", "E"),
            ("pagedown pagedown enter", "G"),
            ("pageup enter", "E"),
        ] {
            cx.simulate_keystrokes(keys);
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse("enter").unwrap(),
            });
            cx.run_until_parked();
            cx.update(|_, cx| {
                let page = page.read(cx);
                assert_eq!(page.1.as_deref(), Some(expected));
                assert_eq!(page.0.offset().y, px(0.));
            });
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn menu_page_keys_follow_the_open_submenu_and_skip_disabled_rows(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Page(Option<SharedString>);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let child = Menu::new("formats").max_height(px(100.)).items(
                    ["A", "B", "C", "D", "E", "F", "G", "H", "I"]
                        .map(|name| MenuItem::new(name, name).disabled(name == "C")),
                );
                DropdownMenu::new("actions")
                    .trigger_button(MenuTrigger::new("more"))
                    .item(MenuItem::new("export", "Export").submenu(child))
                    .on_select(
                        cx.processor(|page: &mut Self, id: SharedString, _, _| page.0 = Some(id)),
                    )
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (page, cx) = cx.add_window_view(|_, _| Page(None));
        cx.simulate_resize(gpui::size(px(600.), px(400.)));
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("down right");
        cx.run_until_parked();
        let first = cx.debug_bounds("menu-row-A").unwrap();
        cx.simulate_keystrokes("pagedown pagedown pagedown");
        cx.run_until_parked();
        let visible = cx.debug_bounds("menu-row-F").unwrap();
        assert!(
            visible.bottom() <= first.top() + px(100.),
            "{first:?} {visible:?}"
        );
        cx.simulate_keystrokes("pageup enter");
        cx.run_until_parked();
        cx.update(|_, cx| assert_eq!(page.read(cx).0.as_deref(), Some("D")));
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn menu_links_follow_enabled_activations_and_allow_cancellation(cx: &mut gpui::TestAppContext) {
        struct Page;
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                DropdownMenu::new("actions")
                    .trigger_button(MenuTrigger::new("more"))
                    .items([
                        MenuItem::new("first", "First").href("https://example.org/first"),
                        MenuItem::new("disabled", "Disabled")
                            .href("https://example.org/disabled")
                            .disabled(true),
                        MenuItem::new("local", "Local")
                            .on_click(|_, window, _| window.prevent_default())
                            .href("#local"),
                        MenuItem::new("last", "Last").href("https://example.org/last"),
                    ])
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (_, cx) = cx.add_window_view(|_, _| Page);
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
        for id in ["menu-row-disabled", "menu-row-local"] {
            let point = cx.debug_bounds(id).unwrap().center();
            cx.simulate_click(point, Default::default());
            cx.run_until_parked();
            assert_eq!(cx.opened_url(), None);
        }
        cx.simulate_keystrokes("down end enter");
        cx.run_until_parked();
        assert_eq!(cx.opened_url().as_deref(), Some("https://example.org/last"));
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
        let point = cx.debug_bounds("menu-row-first").unwrap().center();
        cx.simulate_click(point, Default::default());
        cx.run_until_parked();
        assert_eq!(
            cx.opened_url().as_deref(),
            Some("https://example.org/first")
        );
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn menu_pointer_at_rest_preserves_keyboard_selection(cx: &mut gpui::TestAppContext) {
        struct Example(Option<SharedString>);
        impl gpui::Render for Example {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    DropdownMenu::new("actions")
                        .trigger(div().w(px(180.)).h(px(32.)).child("Actions"))
                        .width(px(180.))
                        .max_height(px(100.))
                        .items(
                            "A B C D E F G H I J K L"
                                .split_whitespace()
                                .map(|name| MenuItem::new(name, name).disabled(name == "K")),
                        )
                        .on_select(cx.processor(|this: &mut Self, id: SharedString, _, _| {
                            this.0 = Some(id)
                        })),
                )
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (example, cx) = cx.add_window_view(|_, _| Example(None));
        cx.simulate_resize(gpui::size(px(500.), px(400.)));
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
        let pointer = cx.debug_bounds("menu-row-B").unwrap().center();
        cx.simulate_mouse_move(pointer, None, Default::default());
        cx.run_until_parked();
        cx.simulate_keystrokes("end");
        cx.run_until_parked();
        assert!(cx.debug_bounds("menu-row-L").unwrap().bottom() <= px(150.));
        cx.simulate_keystrokes("up enter");
        cx.run_until_parked();
        cx.update(|_, cx| assert_eq!(example.read(cx).0.as_deref(), Some("J")));
    }

    #[test]
    fn keyboard_indices_include_legacy_group_separators() {
        let item = |id| MenuItem::new(id, id);
        let menu = Menu::new("legacy")
            .legacy_style()
            .item(item("first"))
            .group(MenuGroup::new("A").items([item("a")]))
            .item(item("middle"))
            .divider()
            .group(MenuGroup::new("B").items([item("b")]))
            .item(item("last"));
        assert_eq!(
            menu.indexed_items()
                .map(|(index, _)| index)
                .collect::<Vec<_>>(),
            [0, 3, 5, 9, 11],
        );
    }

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
    fn keyboard_navigation_handles_edges_and_empty_menus() {
        assert_eq!(menu_row_target("down", None, 0, true), None);
        assert_eq!(menu_row_target("down", Some(2), 3, false), Some(2));
        assert_eq!(menu_row_target("down", Some(2), 3, true), Some(0));
        assert_eq!(menu_row_target("up", Some(0), 3, false), Some(0));
        assert_eq!(menu_row_target("up", Some(0), 3, true), Some(2));
        assert_eq!(menu_row_target("home", Some(1), 3, false), Some(0));
        assert_eq!(menu_row_target("end", Some(1), 3, false), Some(2));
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
        let ids = DropdownMenu::keyboard_rows(&menu)
            .into_iter()
            .map(|row| row.id)
            .collect::<Vec<_>>();
        assert_eq!(ids, vec![SharedString::from("a"), SharedString::from("c")]);
    }

    #[test]
    fn controlled_menu_waits_for_the_owner_and_keeps_the_keyboard_highlight() {
        let mut state = DropdownMenuState::default();
        assert!(state.request_open(true, Some(false), false, Some("first".into())));
        state.sync_open(Some(false), false);
        assert!(!state.open);
        state.sync_open(Some(true), false);
        assert!(state.open);
        assert_eq!(state.highlighted, Some("first".into()));
        assert!(state.reveal);
        assert!(state.request_open(false, Some(true), false, None));
        assert!(state.open);
        state.sync_open(Some(false), false);
        assert!(!state.open);
    }

    #[test]
    fn disabled_menu_hides_without_discarding_owned_open_state() {
        let mut state = DropdownMenuState::default();
        assert!(state.request_open(true, None, false, None));
        state.sync_open(None, true);
        assert!(!state.open);
        assert!(!state.request_open(false, None, true, None));
        state.sync_open(None, false);
        assert!(state.open);
        assert!(state.request_open(false, None, false, None));
        assert!(!state.open);
    }

    #[test]
    fn retreat_focuses_the_parent_branch() {
        let mut state = DropdownMenuState::default();
        state.open_branch(0, "copy".into());
        state.open_branch(1, "image".into());
        state.highlight(2, Some("png".into()), true);
        state.trim_to(1);
        assert_eq!(state.path, [SharedString::from("copy")]);
        assert_eq!(state.depth, 1);
        assert_eq!(state.highlighted, Some("image".into()));
    }

    #[test]
    fn consecutive_retreats_retain_both_departing_submenus() {
        let mut state = DropdownMenuState {
            open: true,
            ..DropdownMenuState::default()
        };
        state.open_branch(0, "copy".into());
        state.open_branch(1, "image".into());
        state.painted = (1..=2)
            .map(|depth| PaintedSubmenu {
                path: state.path[..depth].to_vec(),
                anchor: Bounds::default(),
                width: px(120.0),
                scroll: ScrollHandle::new(),
            })
            .collect();
        state.trim_to(1);
        state.trim_to(0);
        assert!(state.path.is_empty());
        assert_eq!(
            state.departing[0].path,
            [SharedString::from("copy"), SharedString::from("image")]
        );
        assert_eq!(state.departing[1].path, [SharedString::from("copy")]);
    }

    #[test]
    fn pointer_can_cross_to_submenus_on_either_side() {
        use gpui::{point, size};
        let anchor = Bounds {
            origin: point(px(103.0), px(60.0)),
            size: size(px(100.0), px(28.0)),
        };
        for (x, bridge) in [(206.0, 204.0), (0.0, 102.0)] {
            let panel = Bounds {
                origin: point(px(x), px(56.0)),
                size: size(px(100.0), px(120.0)),
            };
            assert!(in_submenu_bridge(
                anchor,
                panel,
                point(px(bridge), px(90.0))
            ));
            assert!(!in_submenu_bridge(
                anchor,
                panel,
                point(px(bridge), px(50.0))
            ));
        }
    }
}
