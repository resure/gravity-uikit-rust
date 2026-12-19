//! Gravity [`Select`] — an option popup or bottom sheet for single and multiple selection.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `src/components/Select/`: `Select.tsx`,
//! `components/SelectControl/` (`SelectControl.scss`, `.g-select-control`), `components/SelectClear/`
//! (`SelectClear.scss`, `.g-select-clear`), `components/SelectCounter/` (`SelectCounter.scss`,
//! `.g-select-counter`), `components/SelectFilter/` (`SelectFilter.scss`, `.g-select-filter`),
//! `components/SelectList/` (`SelectList.scss`, `.g-select-list`), `components/SelectPopup/`
//! (`SelectPopup.scss`, `.g-select-popup`), `components/EmptyOptions/` (`.g-select-empty-placeholder`)
//! and `Select/variables.scss` (the per-size horizontal padding).
//!
//! The **control** reproduces the web component's anatomy: a 1px `line-generic` border (`::before`
//! in the web), the size's height/radius/inline padding (24/28/36/44px, `s`–`xl` radii,
//! 8/8/12/12px + 1px border), `text-body-short` in `s`/`m`/`l` and `text-body-2` in `xl`, the
//! optional accent label, the placeholder in `text-hint`, one or several selected option labels,
//! the clear button, the multiple-selection counter and the 16px chevron. Hover paints
//! `base-simple-hover` and `line-generic-hover`, the open/focused control paints
//! `line-generic-active`, `error` paints `line-danger`, `disabled` paints
//! `base-generic-accent-disabled` and hint text, and `view(SelectView::Clear)` removes the border.
//!
//! The **popup** is an ordinary [`Popup`] with the web's `bottom-start` default placement and the
//! `SelectList` block: `padding: 4px`, rounded `ListItemView` rows of the control's size
//! (`base-selection` for the selected single option, `base-generic-medium` for the keyboard cursor,
//! `base-simple-hover` on hover, a brand check slot for multiple selection), `List.SectionHeader`
//! group headers (with the separating line above every header that is not the first row) and an
//! empty-options message. A `filterable` select gets the web `SelectFilter` `TextInput` at the top
//! of the popup (padding `4px 4px 0`) and the list below it.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{IconName, Select, SelectOption};
//! # fn build() -> impl gpui::IntoElement {
//! Select::new("country")
//!     .placeholder("Country")
//!     .has_clear(true)
//!     .options([
//!         SelectOption::new("ru", "Russia").icon(IconName::Globe),
//!         SelectOption::new("kz", "Kazakhstan"),
//!         SelectOption::new("us", "United States").disabled(true),
//!     ])
//!     .value(["ru"])
//!     .on_change(|_value, _window, _cx| {})
//! # }
//! ```
//!
//! # State and keyboard
//!
//! Selection starts empty unless initialized with [`Select::default_value`] or controlled with
//! [`Select::value`]. [`Select::default_open`] sets initial visibility and [`Select::on_open_change`]
//! reports changes. In a mobile theme scope, the options appear in a bottom sheet with XL rows.
//! The component owns one [`TextInputState`] per id for
//! the filter field, so editing, selection and IME work exactly like in [`crate::TextInput`].
//!
//! * Clicking the control toggles the popup; a click outside or Escape closes it (the [`Popup`]
//!   handles both); the selected value is applied by clicking an option or pressing Enter.
//! * Opening highlights the first selected, enabled option or the first enabled option. The list
//!   keeps the highlight in view when opening and navigating with the keyboard.
//! * Enter, Space and ArrowUp/Down open the popup. While open ArrowUp/Down move the highlight,
//!   PageUp/PageDown move ten options, Home/End jump from the trigger and Escape closes. Enter
//!   applies the highlighted option. In plain lists, typing jumps to a matching prefix without
//!   changing the selection. Repeated letters cycle through matches, and a pause resets the search.
//! * Hover moves the highlight, so Enter applies what the mouse points at. Single select closes
//!   the popup on apply, multiple select stays open (like the web component) and toggles options.
//! * The desktop popup focuses the filter when it opens. The mobile sheet keeps focus on its
//!   content until the user enters the filter. Arrow and Enter keys navigate and apply options.
//! * [`Select::virtualization`] enables viewport-based rendering for long lists. Its threshold
//!   counts options before filtering, without group headers. Use [`SelectOption::height`] for
//!   custom content that needs a taller row.
//! * Overflowing lists use the scrollbar width and colors from Gravity's scrollbar mixin.
//! * [`Select::loading`] appends a loader, and [`Select::on_load_more`] observes it for paging.
//! * The surrounding theme direction controls inline placement and the reading order of controls.
//!   Use [`Select::inline`] when the desktop popup should stay inside an ancestor's clip.
//!
//! # Deviations from the web component
//!
//! * Option render props are replaced by the [`SelectOption`] builder (label, optional icon and
//!   description, custom content).
//! * Hidden HTML form fields and ARIA properties are browser-specific.
//! * A virtualized popup follows the control width with a 100px minimum. Without virtualization
//!   the popup follows its content with the trigger width as a minimum. [`Select::popup_width`] and
//!   [`Select::match_popup_width`] set the width explicitly.
//! * The web `Select` can be used with `children` (`<Select.Option>`); here options and groups are
//!   builder values.

use std::cell::Cell;
use std::fmt;
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::Focusable as _;
use gpui::{
    AnyElement, App, Axis, Bounds, ClickEvent, DispatchPhase, ElementId, Entity, FocusHandle,
    FontWeight, Hsla, IntoElement, KeyboardButton, Keystroke, MouseButton, MouseExitEvent,
    MouseUpEvent, ParentElement, Pixels, RenderOnce, ScrollHandle, SharedString, Styled, TextAlign,
    Window, canvas, div, point, prelude::*, px, relative,
};

use gpui_base::A11yDisabledExt;

use super::list::{Typeahead, matches_typeahead};
use super::list_virtualizer::{
    VirtualRow, VirtualRowKind, VirtualizationScope, capture_virtualization_scope,
};
use crate::components::alert::{Alert, AlertSize, AlertTheme};
use crate::components::list::{
    ListSelectionMode, SelectionGesture, SelectionRange, SelectionRow, update_selection,
};
use crate::components::loader::Loader;
use crate::components::overlay::{OverlayEasing, OverlayMotion, OverlayTransition};
use crate::components::popover::{Popover, PopoverTrigger};
use crate::components::popup::{Popup, PopupPlacement};
use crate::components::scroll_container::{ScrollAxes, container_scrollbar, track_scroll_input};
use crate::components::scrollbar::ScrollbarState;
use crate::components::sheet::{SHEET_MAX_HEIGHT_COEFFICIENT, SHEET_TOP_BAR_HEIGHT, Sheet};
use crate::components::text_input::{
    Down, SelectDown, SelectUp, Submit, TextInput, TextInputPin, TextInputSize, TextInputState, Up,
};
use crate::components::virtualizer::{nearest_scroll_offset, reveal_measured_row};
use crate::icons::{Icon, IconName};
use crate::styling::{
    RoundCorners, h_flex, keyboard_focus_ring, keyboard_focus_visible, keyed_focus_handle, v_flex,
};
use crate::theme::{ActiveTheme, Theme, control_heights, direction, is_mobile, spacing};
use crate::typography::{Text, TextColor, TextVariant};

const POPUP_VIEWPORT_PADDING: Pixels = px(10.0);
const POPUP_CROSS_OFFSET: Pixels = px(1.0);
const TRIGGER_PRESS_DURATION: Duration = Duration::from_millis(100);
const TRIGGER_PRESSED_SCALE: f32 = 0.96;

type SelectHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App) + 'static>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
type FilterChangeHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;
type LoadMoreHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
type OptionSelectHandler = Rc<dyn Fn(SharedString, bool, &mut Window, &mut App)>;
type OptionHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>;
type OptionFilter = Box<dyn Fn(&SelectOption, &str) -> bool>;
type SelectionRenderer = Box<dyn FnOnce(&[SharedString], &[SharedString], &App) -> AnyElement>;
type CounterRenderer = Box<dyn FnOnce(usize, bool, &App) -> Option<AnyElement>>;
type EmptyOptionsRenderer = Box<dyn FnOnce(&str, &App) -> AnyElement>;
type PopupRenderer = Box<dyn FnOnce(SelectPopupParts, &App) -> AnyElement>;

const OPTIONS_PER_PAGE: usize = 10;

fn range_key(stroke: &Keystroke, multiple: bool) -> bool {
    let mods = stroke.modifiers;
    multiple
        && mods.shift
        && !(mods.alt || mods.control || mods.platform || mods.function)
        && matches!(stroke.key.as_str(), "up" | "down")
}

/// The size of the select control, mirroring Gravity's `SelectSize` (`s`/`m`/`l`/`xl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectSize {
    /// 24px control (`s`).
    S,
    /// 28px control (`m`). The default.
    #[default]
    M,
    /// 36px control (`l`).
    L,
    /// 44px control (`xl`).
    Xl,
}

impl SelectSize {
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

    /// The control height: `$height-s`…`$height-xl` (24/28/36/44px).
    pub const fn height(self) -> Pixels {
        match self {
            Self::S => control_heights::S,
            Self::M => control_heights::M,
            Self::L => control_heights::L,
            Self::Xl => control_heights::XL,
        }
    }

    /// The control radius: `--g-border-radius-s`…`-xl`.
    pub fn radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
    }

    /// The inline padding of the control: `Select/variables.scss` (`$*-hor-padding`) plus the
    /// 1px border that the web pads up for (8/8/12/12 + 1).
    pub const fn padding_inline(self) -> Pixels {
        match self {
            Self::S | Self::M => px(9.0),
            Self::L | Self::Xl => px(13.0),
        }
    }

    /// The inline padding of a list row: `ListItemView.scss` (8/12/16/16px).
    pub const fn row_padding_inline(self) -> Pixels {
        match self {
            Self::S => spacing::X2,
            Self::M => spacing::X3,
            Self::L | Self::Xl => spacing::X4,
        }
    }

    /// The row line height (`ListItemView.scss`: 18px, or 20px for `xl`).
    pub const fn row_line_height(self) -> Pixels {
        match self {
            Self::Xl => px(20.0),
            _ => px(18.0),
        }
    }

    /// The block padding of a list row: `(min-height − line-height) / 2`.
    pub fn row_padding_block(self) -> Pixels {
        (self.height() - self.row_line_height()) / 2.0
    }

    /// The row radius (`--g-list-item-view-border-radius` per size).
    pub fn row_radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
    }

    /// The size of the multiple-selection check slot (`--_--controls-size`: 20/24/24/24px).
    pub const fn controls_size(self) -> Pixels {
        match self {
            Self::S => px(20.0),
            Self::M | Self::L | Self::Xl => px(24.0),
        }
    }

    /// The typography of the control itself: `text-body-short`, `text-body-2` in `xl`.
    pub fn control_variant(self) -> TextVariant {
        match self {
            Self::Xl => TextVariant::Body2,
            _ => TextVariant::BodyShort,
        }
    }

    /// The typography of a list row: `text-body-1`, `text-body-2` in `xl`.
    pub fn row_variant(self) -> TextVariant {
        match self {
            Self::Xl => TextVariant::Body2,
            _ => TextVariant::Body1,
        }
    }

    /// The counter box metrics (`height`, `min-width` and radius of `.g-select-counter`).
    pub fn counter_height(self) -> Pixels {
        match self {
            Self::S => px(20.0),
            Self::M => px(24.0),
            Self::L => px(28.0),
            Self::Xl => px(36.0),
        }
    }

    /// The counter corner radius (`--g-border-radius-xs`…`-l`).
    pub fn counter_radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::S => theme.radius.xs,
            Self::M => theme.radius.s,
            Self::L => theme.radius.m,
            Self::Xl => theme.radius.l,
        }
    }

    /// The matching [`TextInputSize`] for the filter field.
    pub fn filter_size(self) -> TextInputSize {
        match self {
            Self::S => TextInputSize::S,
            Self::M => TextInputSize::M,
            Self::L => TextInputSize::L,
            Self::Xl => TextInputSize::Xl,
        }
    }
}

/// The border view of the select control, mirroring Gravity's `view` prop (`normal`/`clear`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectView {
    /// The regular bordered control.
    #[default]
    Normal,
    /// No border, no background — the control blends into its container.
    Clear,
}

impl SelectView {
    /// The Gravity CSS name, `"normal"` or `"clear"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Clear => "clear",
        }
    }
}

/// Placement of a validation message (Gravity `errorPlacement`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectErrorPlacement {
    /// Shows the message below the control.
    #[default]
    Outside,
    /// Shows a focusable warning icon that opens the message in a popover.
    Inside,
}

/// The width strategy of the control.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SelectWidth {
    /// Fit the content (default).
    #[default]
    Auto,
    /// Take all available width.
    Max,
    /// A fixed width.
    Fixed(Pixels),
}

/// One option of a [`Select`] (Gravity `Select.Option`).
///
/// ```no_run
/// # use gravity_uikit::{IconName, SelectOption};
/// SelectOption::new("ru", "Russia").icon(IconName::Globe);
/// ```
pub struct SelectOption {
    value: SharedString,
    label: SharedString,
    content: Option<AnyElement>,
    icon: Option<IconName>,
    description: Option<SharedString>,
    disabled: bool,
    height: Option<Pixels>,
}

impl fmt::Debug for SelectOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SelectOption")
            .field("value", &self.value)
            .field("label", &self.label)
            .field("icon", &self.icon)
            .field("description", &self.description)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl SelectOption {
    /// An option with a `value` (the identity used by [`Select::value`]) and a label.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            content: None,
            icon: None,
            description: None,
            disabled: false,
            height: None,
        }
    }

    /// Custom row content instead of the label (the web `content`/`children` and
    /// `renderOption` equivalents). The control still shows the text label.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// A leading Gravity icon in the row.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A secondary description line under the label (the row grows by one line height).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A fixed row height, corresponding to Gravity's `getOptionHeight`.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = valid_row_height(height.into());
        self
    }

    fn row_height(&self, size: SelectSize) -> Pixels {
        self.height.unwrap_or_else(|| {
            size.height()
                + if self.description.is_some() {
                    size.row_line_height()
                } else {
                    Pixels::ZERO
                }
        })
    }

    /// Disabled options cannot be selected.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The option value.
    pub fn value(&self) -> &SharedString {
        &self.value
    }

    /// The option label.
    pub fn label(&self) -> &SharedString {
        &self.label
    }

    /// Whether the option is disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }
}

/// A titled group of [`SelectOption`]s (Gravity `Select.OptionGroup`).
///
/// An empty title makes the group a separator line instead of a header, exactly like the web
/// component's empty group label. Groups whose every option is filtered out are hidden.
#[derive(Debug, Default)]
pub struct SelectGroup {
    title: SharedString,
    options: Vec<SelectOption>,
    height: Option<Pixels>,
}

impl SelectGroup {
    /// A group with a header title (an empty title renders a separator instead).
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            options: Vec::new(),
            height: None,
        }
    }

    /// Appends an option.
    pub fn option(mut self, option: SelectOption) -> Self {
        self.options.push(option);
        self
    }

    /// Appends several options.
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// A fixed header or separator height, corresponding to Gravity's `getOptionGroupHeight`.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = valid_row_height(height.into());
        self
    }

    /// The group title.
    pub fn title(&self) -> &SharedString {
        &self.title
    }
}

/// One child of a [`Select`]: a flat option or a group.
#[derive(Debug)]
pub enum SelectEntry {
    /// A single option.
    Option(SelectOption),
    /// A titled (or separator) group.
    Group(SelectGroup),
}

impl From<SelectOption> for SelectEntry {
    fn from(option: SelectOption) -> Self {
        Self::Option(option)
    }
}

impl From<SelectGroup> for SelectEntry {
    fn from(group: SelectGroup) -> Self {
        Self::Group(group)
    }
}

/// A row of the rendered option list (after filtering).
enum SelectRow {
    GroupHeader {
        title: SharedString,
        first: bool,
        height: Option<Pixels>,
    },
    Separator(Option<Pixels>),
    Option(SelectOption),
    Loading,
}

impl SelectRow {
    fn apply_estimate(&mut self, scope: &VirtualizationScope) {
        match self {
            Self::GroupHeader { title, height, .. } => {
                *height = height.or_else(|| {
                    scope.estimate(VirtualRow {
                        kind: VirtualRowKind::Section,
                        key: None,
                        title: Some(title),
                        description: None,
                    })
                });
            }
            Self::Option(option) => {
                option.height = option.height.or_else(|| {
                    scope.estimate(VirtualRow {
                        kind: VirtualRowKind::Item,
                        key: Some(&option.value),
                        title: Some(&option.label),
                        description: option
                            .description
                            .as_ref()
                            .map(|description| description.as_ref()),
                    })
                });
            }
            Self::Loading => {}
            Self::Separator(height) => {
                *height = height.or_else(|| {
                    scope.estimate(VirtualRow {
                        kind: VirtualRowKind::Section,
                        key: None,
                        title: None,
                        description: None,
                    })
                });
            }
        }
    }

    fn height(&self, size: SelectSize) -> Pixels {
        match self {
            Self::GroupHeader { first, height, .. } => {
                height.unwrap_or(size.height() + if *first { Pixels::ZERO } else { spacing::X2 })
            }
            Self::Separator(height) => height.unwrap_or(spacing::X2 + px(1.0)),
            Self::Option(option) => option.row_height(size),
            Self::Loading => size.height(),
        }
    }
}

fn valid_row_height(height: Pixels) -> Option<Pixels> {
    (f32::from(height).is_finite() && height > Pixels::ZERO).then_some(height)
}

struct SelectRowWindow {
    range: Range<usize>,
    height: Pixels,
    scroll_top: Pixels,
    leading: Pixels,
    trailing: Pixels,
}

impl SelectRowWindow {
    fn new(
        offsets: &[Pixels],
        max_height: Pixels,
        scroll_top: Pixels,
        reveal: Option<usize>,
        overscan: usize,
    ) -> Self {
        let count = offsets.len() - 1;
        let total_height = offsets[count] + spacing::X2;
        let height = total_height.min(max_height);
        let scroll_top = if let Some(index) = reveal {
            let start = offsets[index] + spacing::X1;
            let end = offsets[index + 1] + spacing::X1;
            nearest_scroll_offset(start, end, scroll_top, height)
        } else {
            scroll_top
        };
        let scroll_top = scroll_top.clamp(Pixels::ZERO, total_height - height);
        let start = offsets[1..]
            .partition_point(|end| *end <= scroll_top - spacing::X1)
            .saturating_sub(overscan);
        let end = offsets[..count]
            .partition_point(|start| *start < scroll_top + height - spacing::X1)
            .saturating_add(overscan)
            .min(count);

        Self {
            range: start..end,
            height,
            scroll_top,
            leading: offsets[start],
            trailing: offsets[count] - offsets[end],
        }
    }
}

/// The visual style of a rendered option row.
struct RowColors {
    background: Hsla,
    background_hover: Hsla,
    text: Hsla,
    description: Hsla,
}

fn row_colors(theme: &Theme, selected: bool, highlighted: bool, disabled: bool) -> RowColors {
    let c = &theme.color;
    if disabled {
        return RowColors {
            background: Hsla::transparent_black(),
            background_hover: Hsla::transparent_black(),
            text: c.text_hint.into(),
            description: c.text_hint.into(),
        };
    }
    // `ListItemView.scss`: `_selected` uses `base-selection` (`base-selection-hover` while hovered;
    // `_selected_active` resolves to the same pair), `_active` resolves to `base-generic-medium`
    // (the hover colour of an active row is the active colour as well).
    let background = if selected && highlighted {
        c.base_selection_hover.into()
    } else if selected {
        c.base_selection.into()
    } else if highlighted {
        c.base_generic_medium.into()
    } else {
        Hsla::transparent_black()
    };
    let background_hover = if selected {
        c.base_selection_hover.into()
    } else if highlighted {
        c.base_generic_medium.into()
    } else {
        c.base_simple_hover.into()
    };
    RowColors {
        background,
        background_hover,
        text: c.text_primary.into(),
        description: c.text_secondary.into(),
    }
}

struct SelectState {
    open: bool,
    closing_on_mobile: Option<bool>,
    owned_value: Vec<SharedString>,
    selection_range: Option<SelectionRange>,
    filter: String,
    highlighted: Option<SharedString>,
    typeahead: Typeahead,
    initialized: bool,
    reveal_highlighted: bool,
    scroll: ScrollHandle,
    scrollbar: Rc<ScrollbarState>,
    input: Entity<TextInputState>,
    trigger_bounds: Rc<Cell<Bounds<Pixels>>>,
    trigger_held: bool,
    trigger_motion: OverlayMotion,
    open_width: Pixels,
    loading_visible: Cell<bool>,
}

/// Viewport-based option rendering corresponding to Gravity's `ListVirtualizer`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectVirtualization {
    /// The minimum option count before filtering. The default is zero.
    pub min_items_count: usize,
    /// The number of extra rows to render on each side of the viewport. The default is five.
    pub overscan: usize,
}

impl Default for SelectVirtualization {
    fn default() -> Self {
        Self {
            min_items_count: 0,
            overscan: 5,
        }
    }
}

impl SelectVirtualization {
    fn applies_to(self, entries: &[SelectEntry]) -> bool {
        entries
            .iter()
            .map(|entry| match entry {
                SelectEntry::Option(_) => 1,
                SelectEntry::Group(group) => group.options.len(),
            })
            .sum::<usize>()
            >= self.min_items_count
    }
}

impl SelectState {
    fn show(&mut self, cx: &mut App) {
        if self.closing_on_mobile.is_some() {
            self.close(None);
            self.input.update(cx, |input, cx| input.set_value("", cx));
        }
        self.open_width = self.trigger_bounds.get().size.width;
        self.open = true;
    }

    fn close(&mut self, closing_on_mobile: Option<bool>) {
        self.open = false;
        self.loading_visible.set(false);
        self.closing_on_mobile = closing_on_mobile;
        self.initialized = false;
        self.typeahead = Typeahead::default();
        if closing_on_mobile.is_some() {
            return;
        }
        self.open_width = Pixels::ZERO;
        self.highlighted = None;
        self.selection_range = None;
        self.filter.clear();
        self.reveal_highlighted = false;
        self.scroll = ScrollHandle::new();
        self.scrollbar = Rc::default();
    }
}

#[derive(Clone, Copy)]
enum PopupWidth {
    Auto,
    MatchControl,
    Fixed(Pixels),
}

/// Built-in Select elements available to a custom popup renderer.
pub struct SelectPopupParts {
    pub filter: Option<AnyElement>,
    pub list: AnyElement,
    dismiss: Rc<dyn Fn(&mut Window, &mut App)>,
}

impl SelectPopupParts {
    /// Returns a handler that closes the Select popup.
    pub fn dismiss_handler(&self) -> impl Fn(&mut Window, &mut App) + 'static {
        let dismiss = self.dismiss.clone();
        move |window, cx| dismiss(window, cx)
    }
}

#[derive(Default)]
struct SelectCustomization {
    accessibility_label: Option<SharedString>,
    trigger: Option<AnyElement>,
    clear_icon: Option<IconName>,
    render_selection: Option<SelectionRenderer>,
    render_counter: Option<CounterRenderer>,
    render_popup: Option<PopupRenderer>,
    render_empty_options: Option<EmptyOptionsRenderer>,
    filter_option: Option<OptionFilter>,
    hide_selection: bool,
}

/// A Gravity select: a control with a popup list of options.
///
/// The selection and visibility can be controlled independently with `value` and `open`.
#[derive(IntoElement)]
pub struct Select {
    id: SharedString,
    entries: Vec<SelectEntry>,
    value: Option<Vec<SharedString>>,
    default_value: Vec<SharedString>,
    mobile: Option<bool>,
    multiple: bool,
    placeholder: Option<SharedString>,
    label: Option<SharedString>,
    has_clear: bool,
    has_counter: bool,
    disabled: bool,
    filterable: bool,
    filter: Option<SharedString>,
    filter_placeholder: Option<SharedString>,
    error_message: Option<SharedString>,
    error_placement: SelectErrorPlacement,
    hint: Option<SharedString>,
    view: SelectView,
    pin: TextInputPin,
    size: SelectSize,
    width: SelectWidth,
    popup_width: PopupWidth,
    inline: bool,
    virtualization: Option<SelectVirtualization>,
    loading: bool,
    on_load_more: Option<LoadMoreHandler>,
    placement: Option<PopupPlacement>,
    open: Option<bool>,
    default_open: bool,
    on_change: Option<SelectHandler>,
    on_open_change: Option<OpenChangeHandler>,
    on_filter_change: Option<FilterChangeHandler>,
    customization: Option<Box<SelectCustomization>>,
}

impl Select {
    /// An empty select with `id` (the prefix of its focus/element ids and its keyed state).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            value: None,
            default_value: Vec::new(),
            mobile: None,
            multiple: false,
            placeholder: None,
            label: None,
            has_clear: false,
            has_counter: false,
            disabled: false,
            filterable: false,
            filter: None,
            filter_placeholder: None,
            error_message: None,
            error_placement: SelectErrorPlacement::Outside,
            hint: None,
            view: SelectView::Normal,
            pin: TextInputPin::RoundRound,
            size: SelectSize::M,
            width: SelectWidth::Auto,
            popup_width: PopupWidth::Auto,
            inline: false,
            virtualization: None,
            loading: false,
            on_load_more: None,
            placement: None,
            open: None,
            default_open: false,
            on_change: None,
            on_open_change: None,
            on_filter_change: None,
            customization: None,
        }
    }

    /// Appends a child of the list (an option or a group).
    pub fn child(mut self, entry: impl Into<SelectEntry>) -> Self {
        self.entries.push(entry.into());
        self
    }

    /// Appends one option.
    pub fn option(self, option: SelectOption) -> Self {
        self.child(option)
    }

    /// Appends several flat options.
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        for option in options {
            self.entries.push(SelectEntry::Option(option));
        }
        self
    }

    /// Appends a group of options.
    pub fn group(self, group: SelectGroup) -> Self {
        self.child(group)
    }

    /// Appends several groups of options.
    pub fn groups(mut self, groups: impl IntoIterator<Item = SelectGroup>) -> Self {
        for group in groups {
            self.entries.push(SelectEntry::Group(group));
        }
        self
    }

    /// Appends a separator line (an empty-titled [`SelectGroup`]).
    pub fn separator(self) -> Self {
        self.child(SelectGroup::new(""))
    }

    /// The selected values (Gravity controlled `value`).
    pub fn value(mut self, value: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.value = Some(value.into_iter().map(Into::into).collect());
        self.default_value.clear();
        self
    }

    /// Starts with these values and lets the select manage subsequent selections.
    pub fn default_value(
        mut self,
        value: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_value = value.into_iter().map(Into::into).collect();
        self.value = None;
        self
    }

    /// Overrides the enclosing theme scope's mobile setting for the options sheet.
    pub fn mobile(mut self, mobile: bool) -> Self {
        self.mobile = Some(mobile);
        self
    }

    /// Multiple selection (a check slot per row, values toggled instead of replaced).
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.customization().accessibility_label = Some(label.into());
        self
    }

    /// The placeholder shown while nothing is selected.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// An accent label rendered before the value inside the control (Gravity `label`).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Shows the clear (×) button while something is selected (Gravity `hasClear`).
    pub fn has_clear(mut self, has_clear: bool) -> Self {
        self.has_clear = has_clear;
        self
    }

    /// Shows the selected-count counter (Gravity `hasCounter`, for multiple selects).
    pub fn has_counter(mut self, has_counter: bool) -> Self {
        self.has_counter = has_counter;
        self
    }

    /// Disabled state: no interaction, `base-generic-accent-disabled` background, hint text.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Adds the filter field at the top of the popup (Gravity `filterable`).
    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    pub fn filter(mut self, filter: impl Into<SharedString>) -> Self {
        self.filter = Some(filter.into());
        self
    }

    /// The placeholder of the filter field.
    pub fn filter_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.filter_placeholder = Some(placeholder.into());
        self
    }

    /// Marks the control as invalid and shows the message below it (Gravity
    /// `validationState="invalid"` + `errorMessage`, the default outside placement).
    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.error_message = Some(message.into());
        self
    }

    /// Places validation below the control or behind its warning icon.
    pub fn error_placement(mut self, placement: SelectErrorPlacement) -> Self {
        self.error_placement = placement;
        self
    }

    /// A neutral note below the control (extension, like [`crate::TextInput::hint`]).
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// The border view (Gravity `view`).
    pub fn view(mut self, view: SelectView) -> Self {
        self.view = view;
        self
    }

    /// Sets the control's corner and side-border treatment.
    pub fn pin(mut self, pin: TextInputPin) -> Self {
        self.pin = pin;
        self
    }

    /// The control size (Gravity `size`).
    pub fn size(mut self, size: SelectSize) -> Self {
        self.size = size;
        self
    }

    /// The control width.
    pub fn width(mut self, width: SelectWidth) -> Self {
        self.width = width;
        self
    }

    /// A fixed width for the popup panel (the web `popupWidth`).
    pub fn popup_width(mut self, width: impl Into<Pixels>) -> Self {
        self.popup_width = PopupWidth::Fixed(width.into());
        self
    }

    /// Sets the popup width to the measured width of the control.
    pub fn match_popup_width(mut self) -> Self {
        self.popup_width = PopupWidth::MatchControl;
        self
    }

    /// Keeps the desktop popup inside the surrounding layout and clipping region
    /// (Gravity `disablePortal`). Mobile options still open in a bottom sheet.
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }

    /// Enables viewport-based option rendering. The default lays out every filtered row.
    pub fn virtualization(mut self, virtualization: SelectVirtualization) -> Self {
        self.virtualization = Some(virtualization);
        self
    }

    /// The floating placement of the popup (default `bottom-start`, Gravity's default).
    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = Some(placement);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Starts open (only applied on the first render).
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// Called with the next selected values when the selection changes (controlled `value`).
    pub fn on_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called when an interaction requests a change in popup visibility.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Called when the user edits the filter or an uncontrolled filter resets.
    pub fn on_filter_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_filter_change = Some(Rc::new(handler));
        self
    }

    /// Appends Gravity's loader below the options, including when the list is empty.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Runs when the loading indicator enters view after at least one option. Load the first page
    /// from the application when there are no options yet.
    pub fn on_load_more(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_load_more = Some(Rc::new(handler));
        self
    }

    fn customization(&mut self) -> &mut SelectCustomization {
        self.customization.get_or_insert_with(Box::default)
    }

    /// Replaces the visible trigger while Select retains focus and keyboard handling.
    pub fn trigger(mut self, content: impl IntoElement) -> Self {
        self.customization().trigger = Some(content.into_any_element());
        self
    }

    /// Replaces the clear action's icon.
    pub fn clear_icon(mut self, icon: IconName) -> Self {
        self.customization().clear_icon = Some(icon);
        self
    }

    /// Renders the selected values and their labels in the standard trigger.
    pub fn render_selection(
        mut self,
        render: impl FnOnce(&[SharedString], &[SharedString], &App) -> AnyElement + 'static,
    ) -> Self {
        self.customization().render_selection = Some(Box::new(render));
        self
    }

    /// Renders the counter for a multiple selection.
    pub fn render_counter(
        mut self,
        render: impl FnOnce(usize, bool, &App) -> Option<AnyElement> + 'static,
    ) -> Self {
        self.customization().render_counter = Some(Box::new(render));
        self
    }

    pub fn render_empty_options(
        mut self,
        render: impl FnOnce(&str, &App) -> AnyElement + 'static,
    ) -> Self {
        self.customization().render_empty_options = Some(Box::new(render));
        self
    }

    /// Arranges the built-in filter and list with caller-provided popup content.
    pub fn render_popup(
        mut self,
        render: impl FnOnce(SelectPopupParts, &App) -> AnyElement + 'static,
    ) -> Self {
        self.customization().render_popup = Some(Box::new(render));
        self
    }

    /// Overrides the matching rule for a nonempty filter.
    pub fn filter_option(mut self, filter: impl Fn(&SelectOption, &str) -> bool + 'static) -> Self {
        self.customization().filter_option = Some(Box::new(filter));
        self
    }

    /// Hides the built-in selection treatment when option content draws its own indicators.
    pub fn hide_option_selection(mut self, hide: bool) -> Self {
        self.customization().hide_selection = hide;
        self
    }

    fn selected_labels(entries: &[SelectEntry], values: &[SharedString]) -> Vec<SharedString> {
        let options = || {
            entries.iter().flat_map(|entry| match entry {
                SelectEntry::Option(option) => std::slice::from_ref(option),
                SelectEntry::Group(group) => group.options.as_slice(),
            })
        };
        if values.len() <= 16 {
            return values
                .iter()
                .map(|value| {
                    options()
                        .find(|option| &option.value == value)
                        .map_or_else(|| value.clone(), |option| option.label.clone())
                })
                .collect();
        }
        let mut labels: std::collections::HashMap<_, Option<&SharedString>> =
            values.iter().map(|value| (value, None)).collect();
        let mut remaining = labels.len();
        for option in options() {
            if let Some(slot @ None) = labels.get_mut(&option.value) {
                *slot = Some(&option.label);
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
        values
            .iter()
            .map(|value| labels[value].unwrap_or(value).clone())
            .collect()
    }

    fn build_rows(
        entries: Vec<SelectEntry>,
        filter: &str,
        custom_filter: Option<&OptionFilter>,
    ) -> Vec<SelectRow> {
        let needle = filter.to_lowercase();
        let matches = |option: &SelectOption| {
            if let Some(custom_filter) = custom_filter {
                return filter.is_empty() || custom_filter(option, filter);
            }
            needle.is_empty()
                || option.label.to_lowercase().contains(&needle)
                || option
                    .description
                    .as_ref()
                    .is_some_and(|description| description.to_lowercase().contains(&needle))
        };
        let mut rows = Vec::new();
        for entry in entries {
            match entry {
                SelectEntry::Option(option) => {
                    if matches(&option) {
                        rows.push(SelectRow::Option(option));
                    }
                }
                SelectEntry::Group(group) => {
                    let visible: Vec<SelectOption> =
                        group.options.into_iter().filter(matches).collect();
                    if group.title.is_empty() {
                        if !rows.is_empty() && !visible.is_empty() {
                            rows.push(SelectRow::Separator(group.height));
                        }
                    } else if !visible.is_empty() {
                        rows.push(SelectRow::GroupHeader {
                            title: group.title,
                            first: rows.is_empty(),
                            height: group.height,
                        });
                    }
                    for option in visible {
                        rows.push(SelectRow::Option(option));
                    }
                }
            }
        }
        rows
    }
}

impl fmt::Debug for Select {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Select")
            .field("id", &self.id)
            .field("entries", &self.entries.len())
            .field("value", &self.value)
            .field("multiple", &self.multiple)
            .field("size", &self.size)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

/// The option rows of the popup: one row per rendered [`SelectRow`].
#[allow(clippy::too_many_arguments)]
fn render_option_row(
    option: SelectOption,
    size: SelectSize,
    virtualized: bool,
    multiple: bool,
    selected: bool,
    hide_selection: bool,
    position: usize,
    total: usize,
    highlighted: bool,
    rtl: bool,
    on_select: Option<OptionSelectHandler>,
    on_highlight: Option<OptionHandler>,
    theme: &Theme,
) -> AnyElement {
    let row_height = option.row_height(size);
    let fixed_height = virtualized || option.height.is_some();
    let block_padding = if fixed_height {
        ((row_height - size.row_line_height()) / 2.0).clamp(Pixels::ZERO, size.row_padding_block())
    } else {
        size.row_padding_block()
    };
    let SelectOption {
        value,
        label,
        content,
        icon,
        description,
        disabled,
        ..
    } = option;
    // A multiple select uses `selectionStyle="check"`: the check slot shows the selection and the
    // row keeps the plain (non-`base-selection`) background.
    let colors = row_colors(
        theme,
        selected && !multiple && !hide_selection,
        highlighted,
        disabled,
    );
    let mut row = h_flex()
        .id(ElementId::Name(format!("select-option-{value}").into()))
        .role(gpui::Role::ListBoxOption)
        .aria_label(label.clone())
        .aria_selected(selected)
        .aria_position_in_set(position)
        .aria_size_of_set(total)
        .when_some(description.clone(), |row, text| row.aria_description(text))
        .when(highlighted, |row| row.aria_active_descendant())
        .debug_selector(|| {
            if highlighted {
                "select-active-option".into()
            } else {
                format!("select-option-{value}")
            }
        })
        .flex_shrink_0()
        .items_center()
        .when(rtl, |row| row.flex_row_reverse().text_right())
        .w_full()
        .min_h(row_height)
        .py(block_padding)
        .px(size.row_padding_inline())
        .rounded(size.row_radius(theme))
        .bg(colors.background)
        .text_color(colors.text)
        .font_family(theme.body_font())
        .text_size(size.row_variant().metrics(theme).font_size)
        .line_height(size.row_line_height())
        .when(fixed_height, |row| row.h(row_height).overflow_hidden());

    // Multiple selection: the `selectionStyle="check"` slot (always reserved, brand check mark
    // when selected), followed by the row's normal content.
    if multiple && !hide_selection {
        let check = if selected {
            Icon::new(IconName::Check)
                .size(px(16.0))
                .color(theme.color.text_brand)
                .into_any_element()
        } else {
            div().into_any_element()
        };
        row = row.child(
            h_flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .w(size.controls_size())
                .h(size.controls_size())
                .my(-block_padding)
                .when(rtl, |slot| slot.ml(spacing::X2))
                .when(!rtl, |slot| slot.mr(spacing::X2))
                .child(check),
        );
    }

    if let Some(icon) = icon {
        row = row.child(
            h_flex()
                .flex_shrink_0()
                .when(rtl, |slot| slot.ml(spacing::X2))
                .when(!rtl, |slot| slot.mr(spacing::X2))
                .child(Icon::new(icon).size(px(16.0))),
        );
    }

    let content: AnyElement = if let Some(content) = content {
        content
    } else {
        v_flex()
            .flex_1()
            .min_w(px(0.0))
            .justify_center()
            .child(
                div()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(label),
            )
            .when_some(description, |column, description| {
                column.child(
                    div()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_color(colors.description)
                        .child(description),
                )
            })
            .into_any_element()
    };
    row = row.child(div().flex_1().min_w(px(0.0)).child(content));

    if !disabled {
        row = row.cursor_pointer();
        if let Some(on_select) = on_select {
            let option_value = value.clone();
            row = row.on_click(move |event, window, cx| {
                on_select(option_value.clone(), event.modifiers().shift, window, cx);
            });
        }
        if !highlighted && let Some(on_highlight) = on_highlight {
            row = row.on_mouse_move(move |event, window, cx| {
                if !event.dragging() {
                    on_highlight(value.clone(), window, cx);
                }
            });
        }
        let hover_background = colors.background_hover;
        row = row.hover(move |style| style.bg(hover_background));
    } else {
        row = row.cursor_default();
    }

    row.a11y_disabled(disabled).into_any_element()
}

/// A group header, following `List.SectionHeader.scss`.
fn render_group_header(
    title: &SharedString,
    size: SelectSize,
    first: bool,
    fixed_height: Option<Pixels>,
    rtl: bool,
    theme: &Theme,
) -> AnyElement {
    let metrics = size.row_variant().metrics(theme);
    let block = size.row_padding_block();
    let extra = if first { px(0.0) } else { spacing::X2 };
    let mut header = div()
        .relative()
        .flex()
        .items_center()
        .when(rtl, |header| header.justify_end().text_right())
        .flex_shrink_0()
        .w_full()
        .min_h(size.height())
        .pt(block + extra)
        .pb(block)
        .px(size.row_padding_inline())
        .font_family(theme.body_font())
        .text_size(metrics.font_size)
        .line_height(theme.typography.body_1.line_height)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.color.text_primary)
        .when_some(fixed_height, |header, height| {
            header
                .min_h(height)
                .h(height)
                .pt(extra.min(height))
                .pb(Pixels::ZERO)
                .overflow_hidden()
        });
    if !first {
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

fn render_loading_row(
    id: &SharedString,
    height: Option<Pixels>,
    state: &Entity<SelectState>,
    on_load_more: Option<LoadMoreHandler>,
) -> impl IntoElement {
    let indicator = h_flex()
        .relative()
        .h(px(20.0))
        .w_full()
        .items_center()
        .justify_center()
        .child(Loader::new(format!("{id}-loading")))
        .when_some(on_load_more, |indicator, load_more| {
            let state = state.downgrade();
            indicator.child(
                canvas(
                    move |bounds, window, cx| {
                        let Some(state) = state.upgrade() else { return };
                        let select = state.read(cx);
                        let visible =
                            select.open && bounds.intersects(&window.content_mask().bounds);
                        let previously_visible = select.loading_visible.replace(visible);
                        if visible && !previously_visible {
                            let state = state.downgrade();
                            let load_more = load_more.clone();
                            window.defer(cx, move |window, cx| {
                                if state.upgrade().is_some_and(|state| {
                                    let select = state.read(cx);
                                    select.open && select.loading_visible.get()
                                }) {
                                    load_more(window, cx);
                                }
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
        });

    h_flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .py(spacing::X1)
        .when_some(height, |row, height| row.h(height))
        .child(indicator)
}

fn trigger_release_listener(state: Entity<SelectState>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            let release = move |cx: &mut App| {
                if state.read(cx).trigger_held {
                    state.update(cx, |state, cx| {
                        state.trigger_held = false;
                        cx.notify();
                    });
                }
            };
            let mouse_up = release.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    mouse_up(cx);
                }
            });
            window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture {
                    release(cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let direction = direction(cx);
        let rtl = direction.is_rtl();
        let Self {
            id,
            entries,
            value,
            default_value,
            mobile,
            multiple,
            placeholder,
            label,
            has_clear,
            has_counter,
            disabled,
            filterable,
            filter: controlled_filter,
            filter_placeholder,
            error_message,
            error_placement,
            hint,
            view,
            pin,
            size,
            width,
            popup_width,
            inline,
            virtualization,
            loading,
            on_load_more,
            placement,
            open: controlled_open,
            default_open,
            on_change,
            on_open_change,
            on_filter_change,
            customization,
        } = self;
        let SelectCustomization {
            accessibility_label,
            trigger: custom_trigger,
            clear_icon,
            render_selection,
            render_counter,
            render_popup,
            render_empty_options,
            filter_option,
            hide_selection,
        } = customization
            .map(|customization| *customization)
            .unwrap_or_default();
        let custom_control = custom_trigger.is_some();
        let mobile = mobile.unwrap_or_else(|| is_mobile(cx));

        let owned = value.is_none();
        let state: Entity<SelectState> = window.use_keyed_state(
            ElementId::Name(format!("{id}-select-state").into()),
            cx,
            |_, cx| SelectState {
                open: controlled_open.unwrap_or(default_open),
                closing_on_mobile: None,
                owned_value: default_value,
                selection_range: None,
                filter: String::new(),
                highlighted: None,
                typeahead: Typeahead::default(),
                initialized: false,
                reveal_highlighted: false,
                scroll: ScrollHandle::new(),
                scrollbar: Rc::default(),
                input: cx.new(|cx| TextInputState::new(cx, "")),
                trigger_bounds: Rc::new(Cell::new(Bounds::default())),
                trigger_held: false,
                trigger_motion: OverlayMotion::default(),
                open_width: Pixels::ZERO,
                loading_visible: Cell::new(false),
            },
        );
        if state
            .read(cx)
            .closing_on_mobile
            .is_some_and(|platform| platform != mobile)
        {
            let input = state.read(cx).input.clone();
            state.update(cx, |state, _| state.close(None));
            input.update(cx, |input, cx| input.set_value("", cx));
        }
        if let Some(next) = controlled_open
            && next != state.read(cx).open
        {
            state.update(cx, |state, cx| {
                if next {
                    state.show(cx);
                } else {
                    state.close(Some(mobile));
                }
            });
        }
        let filter_owned = controlled_filter.is_none();
        if let Some(query) = controlled_filter.as_ref()
            && state.read(cx).open
        {
            let input = state.read(cx).input.clone();
            if input.read(cx).value() != query.as_ref() {
                input.update(cx, |input, cx| input.set_value(query.to_string(), cx));
            }
            if state.read(cx).filter != query.as_ref() {
                state.update(cx, |state, _| {
                    state.filter = query.to_string();
                    state.reveal_highlighted = true;
                });
            }
        }
        let (open, closing, filter, input, trigger_bounds, value) = {
            let state = state.read(cx);
            (
                state.open && !disabled,
                state.closing_on_mobile.is_some(),
                state.filter.clone(),
                state.input.clone(),
                state.trigger_bounds.clone(),
                value.unwrap_or_else(|| state.owned_value.clone()),
            )
        };
        let filterable = filterable && !disabled;
        let enabled = !disabled;
        let scope = virtualization
            .is_none()
            .then(capture_virtualization_scope)
            .flatten();
        let virtualization = virtualization
            .or_else(|| scope.as_ref().map(|scope| scope.select()))
            .filter(|config| config.applies_to(&entries));

        let selected_labels = Select::selected_labels(&entries, &value);
        // The option rows after the filter, and the enabled values in visual order.
        let mut rows = Select::build_rows(entries, &filter, filter_option.as_ref());
        if let Some(scope) = scope.filter(|_| virtualization.is_some()) {
            for row in &mut rows {
                row.apply_estimate(&scope);
            }
        }
        let on_load_more = on_load_more.filter(|_| open && loading && !rows.is_empty());
        if on_load_more.is_none() {
            state.read(cx).loading_visible.set(false);
        }
        if loading {
            rows.push(SelectRow::Loading);
        }
        let selection_rows: Rc<[SelectionRow]> = rows
            .iter()
            .filter_map(|row| match row {
                SelectRow::Option(option) => Some(SelectionRow {
                    id: option.value.clone(),
                    disabled: option.disabled,
                }),
                _ => None,
            })
            .collect();
        let enabled_values: Vec<_> = selection_rows
            .iter()
            .filter(|row| !row.disabled)
            .map(|row| row.id.clone())
            .collect();
        let searchable_labels = if filterable {
            Vec::new()
        } else {
            rows.iter()
                .filter_map(|row| match row {
                    SelectRow::Option(option) if !option.disabled => Some(option.label.clone()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let enabled_values = Rc::new(enabled_values);
        let first_value = enabled_values.first().cloned();
        let last_value = enabled_values.last().cloned();
        let (just_opened, reveal_highlighted, highlighted, scroll, scrollbar) =
            state.update(cx, |state, _| {
                let just_opened = open && !state.initialized;
                let mut reveal_highlighted = std::mem::take(&mut state.reveal_highlighted);
                if open {
                    state.initialized = true;
                    let next = match state.highlighted.as_ref() {
                        Some(current) if enabled_values.contains(current) => Some(current.clone()),
                        Some(_) => first_value.clone(),
                        None if value.len() > 16 => {
                            let selected: std::collections::HashSet<_> = value.iter().collect();
                            enabled_values
                                .iter()
                                .find(|option| selected.contains(*option))
                                .cloned()
                                .or_else(|| first_value.clone())
                        }
                        None => enabled_values
                            .iter()
                            .find(|option| value.contains(option))
                            .cloned()
                            .or_else(|| first_value.clone()),
                    };
                    reveal_highlighted |= next != state.highlighted;
                    state.highlighted = next;
                }
                (
                    just_opened,
                    reveal_highlighted,
                    state.highlighted.clone(),
                    state.scroll.clone(),
                    state.scrollbar.clone(),
                )
            });

        // -- state transitions -------------------------------------------------------------
        let close = {
            let state = state.clone();
            let on_open_change = on_open_change.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                if !state.read(cx).open {
                    return;
                }
                if controlled_open.is_none() {
                    state.update(cx, |state, cx| {
                        state.close(Some(mobile));
                        cx.notify();
                    });
                }
                if let Some(handler) = on_open_change.as_ref() {
                    handler(false, window, cx);
                }
            })
        };
        let finish_close = {
            let on_filter_change = on_filter_change.clone();
            let state = state.downgrade();
            let input = input.clone();
            move |event, window: &mut Window, cx: &mut App| {
                if event == OverlayTransition::Closed
                    && let Some(state) = state.upgrade()
                    && state.read(cx).closing_on_mobile == Some(mobile)
                {
                    let reset = filter_owned && !state.read(cx).filter.is_empty();
                    state.update(cx, |state, cx| {
                        state.close(None);
                        cx.notify();
                    });
                    input.update(cx, |input, cx| input.set_value("", cx));
                    if reset && let Some(handler) = &on_filter_change {
                        handler("", window, cx);
                    }
                }
            }
        };
        let open_popup = {
            let state = state.clone();
            let on_open_change = on_open_change.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                if state.read(cx).open {
                    return;
                }
                if controlled_open.is_none() {
                    state.update(cx, |state, cx| {
                        state.show(cx);
                        cx.notify();
                    });
                }
                if let Some(handler) = on_open_change.as_ref() {
                    handler(true, window, cx);
                }
            })
        };
        let toggle = {
            let state = state.clone();
            let open_popup = open_popup.clone();
            let close = close.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                if state.read(cx).open {
                    close(window, cx);
                } else {
                    open_popup(window, cx);
                }
            })
        };
        let option_count = selection_rows.len();
        let current_value = Rc::new(value.clone());
        let select: OptionSelectHandler = {
            let close = close.clone();
            let on_change = on_change.clone();
            let value = current_value.clone();
            let state = state.clone();
            Rc::new(move |option_value, extend, window, cx| {
                if !enabled || !state.read(cx).open {
                    return;
                }
                let Some(index) = selection_rows.iter().position(|row| row.id == option_value)
                else {
                    return;
                };
                let mode = if multiple {
                    ListSelectionMode::Multiple
                } else {
                    ListSelectionMode::Single
                };
                let gesture = if extend {
                    SelectionGesture::Extend(index)
                } else {
                    SelectionGesture::Toggle(index)
                };
                let next = state.update(cx, |state, cx| {
                    let current = if owned {
                        &state.owned_value
                    } else {
                        value.as_ref()
                    };
                    let next = update_selection(
                        mode,
                        &selection_rows,
                        &mut state.selection_range,
                        current,
                        gesture,
                    );
                    if owned && let Some(next) = &next {
                        state.owned_value.clone_from(next);
                        cx.notify();
                    }
                    next
                });
                if let Some(next) = next
                    && let Some(handler) = on_change.as_ref()
                {
                    handler(&next, window, cx);
                }
                if !multiple {
                    close(window, cx);
                }
            })
        };

        let on_click_toggle = toggle.clone();
        let on_hover_highlight = {
            let state = state.clone();
            Rc::new(
                move |highlighted: SharedString, _window: &mut Window, cx: &mut App| {
                    state.update(cx, |state, cx| {
                        state.highlighted = Some(highlighted);
                        state.reveal_highlighted = false;
                        cx.notify();
                    });
                },
            ) as OptionHandler
        };

        let control_focus_handle: Option<FocusHandle> = if enabled {
            Some(
                keyed_focus_handle(ElementId::Name(format!("{id}-control").into()), window, cx)
                    .0
                    .tab_stop(true),
            )
        } else {
            None
        };

        let has_value = !selected_labels.is_empty();
        let (border_color, background, text_color) = {
            let c = &theme.color;
            let text_color: Hsla = if disabled {
                c.text_hint.into()
            } else {
                c.text_primary.into()
            };
            let border_color: Hsla = if !disabled && error_message.is_some() {
                c.line_danger.into()
            } else if view == SelectView::Clear {
                Hsla::transparent_black()
            } else if enabled && open {
                c.line_generic_active.into()
            } else {
                c.line_generic.into()
            };
            let background: Hsla = if disabled {
                c.base_generic_accent_disabled.into()
            } else {
                Hsla::transparent_black()
            };
            (border_color, background, text_color)
        };

        let trigger = trigger_bounds.get();
        let can_animate = enabled && !custom_control && !crate::prefers_reduced_motion(cx);
        let (scale, moving) = state.update(cx, |state, _| {
            state.trigger_held &= can_animate;
            let progress = state.trigger_motion.progress(
                state.trigger_held,
                can_animate,
                Instant::now(),
                TRIGGER_PRESS_DURATION,
                OverlayEasing::EaseOut,
            );
            (
                1.0 - (1.0 - TRIGGER_PRESSED_SCALE) * progress,
                state.trigger_motion.is_transitioning(),
            )
        });

        let control_metrics = size.control_variant().metrics(&theme);
        let text_end_padding = (size.padding_inline() - px(1.0)) * scale;
        let (mut corners, mut remove_left, mut remove_right) =
            pin.corners(size.filter_size(), &theme);
        if rtl {
            std::mem::swap(&mut corners.top_left, &mut corners.top_right);
            std::mem::swap(&mut corners.bottom_left, &mut corners.bottom_right);
            std::mem::swap(&mut remove_left, &mut remove_right);
        }
        corners.top_left *= scale;
        corners.top_right *= scale;
        corners.bottom_left *= scale;
        corners.bottom_right *= scale;
        // GPUI only reports an active descendant under the focused node, and the popup is a sibling.
        let accessibility = window.is_a11y_active();
        let focus_list = accessibility && open && !mobile && !filterable && render_popup.is_none();
        let name = accessibility_label
            .or_else(|| label.clone())
            .or_else(|| placeholder.clone());
        let selected_text = SharedString::from(selected_labels.join(", "));
        let active_label = highlighted
            .as_ref()
            .filter(|_| accessibility && open)
            .and_then(|active| {
                rows.iter().find_map(|row| match row {
                    SelectRow::Option(option) if &option.value == active => {
                        Some(option.label.clone())
                    }
                    _ => None,
                })
            });
        let mut control = h_flex()
            .id(ElementId::Name(format!("{id}-control").into()))
            .debug_selector(|| format!("select-control-{id}"))
            .min_w_0()
            .max_w_full()
            .role(gpui::Role::ComboBox)
            .aria_expanded(open)
            .a11y_synthetic_children(|tree| {
                tree.parent_node()
                    .set_has_popup(gpui::accesskit::HasPopup::Listbox)
            })
            .when_some(name.clone(), |control, name| control.aria_label(name))
            .when_some(placeholder.clone(), |control, text| {
                control.aria_placeholder(text)
            })
            .when(has_value, |control| {
                control.aria_value(selected_text.clone())
            })
            .when_some(
                active_label
                    .clone()
                    .or_else(|| error_message.clone())
                    .or_else(|| hint.clone()),
                |control, text| control.aria_description(text),
            )
            .items_center()
            .when(rtl, |control| control.flex_row_reverse().text_right())
            .flex_shrink_0()
            .h(size.height() * scale)
            .px(text_end_padding)
            .gap(px(0.0))
            .corners(corners)
            .border(px(scale))
            .border_color(border_color)
            .when(remove_left, |control| control.border_l_0())
            .when(remove_right, |control| control.border_r_0())
            .bg(background)
            .when(custom_control, |control| {
                control
                    .p_0()
                    .border_0()
                    .gap(px(6.0))
                    .bg(Hsla::transparent_black())
            })
            .text_color(text_color)
            .font_family(theme.body_font())
            .text_size(control_metrics.font_size * scale)
            .line_height(control_metrics.line_height * scale)
            .when(enabled, |control| control.cursor_pointer())
            .when(!enabled, |control| control.cursor_default())
            .when_some(control_focus_handle.clone(), |control, handle| {
                let focus_color = if error_message.is_some() {
                    theme.color.text_danger
                } else {
                    theme.color.line_focus
                };
                keyboard_focus_ring(
                    control.when(!focus_list, |control| control.track_focus(&handle)),
                    &handle,
                    focus_color,
                    px(-1.0),
                    window,
                    cx,
                )
            });

        if enabled {
            let hover_background = theme.color.base_simple_hover;
            let hover_border = if error_message.is_some() {
                theme.color.line_danger.into()
            } else if view == SelectView::Clear {
                Hsla::transparent_black()
            } else if open {
                theme.color.line_generic_active.into()
            } else {
                theme.color.line_generic_hover.into()
            };
            if !custom_control {
                control = control
                    .hover(move |control| control.bg(hover_background).border_color(hover_border));
            }
        }

        let on_key = {
            let state = state.clone();
            let open_popup = open_popup.clone();
            let close = close.clone();
            let select = select.clone();
            let enabled_values = enabled_values.clone();
            let first_value = first_value.clone();
            let last_value = last_value.clone();
            Rc::new(
                move |key: &str, extend: bool, window: &mut Window, cx: &mut App| {
                    let (is_open, current) = {
                        let state = state.read(cx);
                        (state.open, state.highlighted.clone())
                    };
                    if !is_open {
                        if !extend && matches!(key, "up" | "down" | "enter" | "space") {
                            open_popup(window, cx);
                            cx.stop_propagation();
                        }
                        return;
                    }

                    let current_index = || {
                        current
                            .as_ref()
                            .and_then(|value| enabled_values.iter().position(|item| item == value))
                    };
                    let target = match key {
                        "down" => current_index()
                            .and_then(|index| enabled_values.get(index + 1).cloned())
                            .or_else(|| {
                                if extend {
                                    current.clone()
                                } else {
                                    first_value.clone()
                                }
                            }),
                        "up" => current_index()
                            .and_then(|index| index.checked_sub(1))
                            .map(|index| enabled_values[index].clone())
                            .or_else(|| {
                                if extend {
                                    current.clone()
                                } else {
                                    last_value.clone()
                                }
                            }),
                        "pagedown" => current_index()
                            .map(|index| {
                                enabled_values
                                    [(index + OPTIONS_PER_PAGE).min(enabled_values.len() - 1)]
                                .clone()
                            })
                            .or_else(|| first_value.clone()),
                        "pageup" => current_index()
                            .map(|index| {
                                enabled_values[index.saturating_sub(OPTIONS_PER_PAGE)].clone()
                            })
                            .or_else(|| last_value.clone()),
                        "home" => first_value.clone(),
                        "end" => last_value.clone(),
                        "enter" | "space" => {
                            if let Some(value) = current {
                                select(value, false, window, cx);
                                cx.stop_propagation();
                                return;
                            }
                            first_value.clone()
                        }
                        "escape" => {
                            close(window, cx);
                            cx.stop_propagation();
                            return;
                        }
                        _ => return,
                    };
                    if extend
                        && target != current
                        && let Some(target) = target.clone()
                    {
                        select(target, true, window, cx);
                    }
                    state.update(cx, |state, cx| {
                        state.highlighted = target;
                        state.reveal_highlighted = true;
                        cx.notify();
                    });
                    cx.stop_propagation();
                },
            )
        };
        let on_typeahead = {
            let state = state.clone();
            let enabled_values = enabled_values.clone();
            Rc::new(
                move |stroke: &Keystroke, window: &mut Window, cx: &mut App| {
                    if filterable || !state.read(cx).open {
                        return false;
                    }
                    let now = Instant::now();
                    let Some(ch) = state.read(cx).typeahead.character(stroke, now) else {
                        return false;
                    };
                    state.update(cx, |state, cx| {
                        let current = state.highlighted.as_ref().and_then(|value| {
                            enabled_values.iter().position(|option| option == value)
                        });
                        if let Some(index) = state.typeahead.search(
                            ch,
                            now,
                            current,
                            searchable_labels.len(),
                            |index, query| matches_typeahead(&searchable_labels[index], query),
                        ) {
                            state.highlighted = Some(enabled_values[index].clone());
                            state.reveal_highlighted = true;
                            cx.notify();
                        }
                    });
                    window.prevent_default();
                    cx.stop_propagation();
                    true
                },
            )
        };
        if let Some(focus) = control_focus_handle.clone() {
            let on_key = on_key.clone();
            let on_typeahead = on_typeahead.clone();
            let activate = toggle.clone();
            let activate_focus = focus.clone();
            control = control
                .on_a11y_action(gpui::accesskit::Action::Click, move |_, window, cx| {
                    window.focus(&activate_focus, cx);
                    activate(window, cx);
                })
                .on_key_down(move |event, window, cx| {
                    let extend = range_key(&event.keystroke, multiple);
                    if focus.is_focused(window)
                        && !on_typeahead(&event.keystroke, window, cx)
                        && (extend || !event.keystroke.modifiers.modified())
                    {
                        on_key(&event.keystroke.key, extend, window, cx);
                    }
                });
        }

        // Label + value/placeholder.
        let mut text = h_flex()
            .items_center()
            .when(rtl, |text| text.flex_row_reverse())
            .min_w(px(0.0))
            .overflow_hidden();
        if matches!(width, SelectWidth::Max | SelectWidth::Fixed(_)) {
            text = text.flex_1();
        }
        if let Some(label) = label.clone() {
            let label_color = if disabled {
                theme.color.text_hint
            } else {
                theme.color.text_primary
            };
            text = text.child(
                div()
                    .flex_shrink_0()
                    .when(rtl, |label| label.ml(spacing::X1 * scale))
                    .when(!rtl, |label| label.mr(spacing::X1 * scale))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(label_color)
                    .text_size(control_metrics.font_size * scale)
                    .child(label),
            );
        }
        if has_value {
            let content = render_selection
                .map(|render| render(&value, &selected_labels, cx))
                .unwrap_or_else(|| selected_text.into_any_element());
            let padding = text_end_padding
                + if disabled && has_clear {
                    size.height() * scale
                } else {
                    Pixels::ZERO
                };
            text = text.child(
                div()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .when(rtl, |text| text.pl(padding))
                    .when(!rtl, |text| text.pr(padding))
                    .child(content),
            );
        } else if let Some(placeholder) = placeholder {
            text = text.child(
                div()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_color(theme.color.text_hint)
                    .when(rtl, |text| text.pl(text_end_padding))
                    .when(!rtl, |text| text.pr(text_end_padding))
                    .child(placeholder),
            );
        }
        control = match custom_trigger {
            Some(content) => control.child(content),
            None => control.child(text),
        };

        // Counter (multiple selection).
        if !custom_control && has_counter && multiple {
            if let Some(render_counter) = render_counter {
                control = control.children(render_counter(selected_labels.len(), disabled, cx));
            } else {
                let counter_color = if disabled {
                    theme.color.text_hint
                } else {
                    theme.color.text_primary
                };
                let count = selected_labels.len();
                let counter_metrics = TextVariant::Body1.metrics(&theme);
                control = control.child(
                    h_flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .mx(spacing::X1 * scale)
                        .h(size.counter_height() * scale)
                        .min_w(size.counter_height() * scale)
                        .rounded(size.counter_radius(&theme) * scale)
                        .bg(theme.color.base_generic)
                        .text_color(counter_color)
                        .child(
                            div()
                                .px(px(4.0) * scale)
                                .text_size(counter_metrics.font_size * scale)
                                .line_height(counter_metrics.line_height * scale)
                                .child(count.to_string()),
                        ),
                );
            }
        }

        if has_clear && enabled {
            let id = ElementId::Name(format!("{id}-clear").into());
            let focus = keyed_focus_handle(id.clone(), window, cx).0;
            if has_value {
                let border = if keyboard_focus_visible(&focus, window, cx) {
                    theme.color.line_generic_active.into()
                } else {
                    Hsla::transparent_black()
                };
                let clear = {
                    let state = state.clone();
                    let on_change = on_change.clone();
                    Rc::new(move |window: &mut Window, cx: &mut App| {
                        if owned {
                            state.update(cx, |state, cx| {
                                state.owned_value.clear();
                                cx.notify();
                            });
                        }
                        if let Some(handler) = &on_change {
                            handler(&[], window, cx);
                        }
                    })
                };
                let clear_on_enter = clear.clone();
                let pointer_focus = focus.clone();
                control = control.child(
                    h_flex()
                        .id(id)
                        .track_focus(&focus.tab_stop(true))
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .size(size.height() * scale)
                        .rounded(size.radius(&theme) * scale)
                        .border_1()
                        .border_color(border)
                        .text_color(theme.color.text_secondary)
                        .cursor_pointer()
                        .hover(|style| style.text_color(theme.color.text_primary))
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            window.focus(&pointer_focus, cx);
                            cx.stop_propagation();
                        })
                        .on_key_down(move |event, window, cx| {
                            if event.keystroke.key == "enter" && !event.keystroke.modifiers.modified() {
                                window.prevent_default();
                                cx.stop_propagation();
                                if !event.is_held {
                                    clear_on_enter(window, cx);
                                }
                            }
                        })
                        .on_click(move |event, window, cx| {
                            cx.stop_propagation();
                            if !matches!(event, ClickEvent::Keyboard(event) if event.button == KeyboardButton::Enter) {
                                clear(window, cx);
                            }
                        })
                        .child(Icon::new(clear_icon.unwrap_or(IconName::Xmark)).size(px(16.0) * scale)),
                );
            } else if focus.is_focused(window) {
                if open && filterable && !mobile {
                    input.read(cx).focus_handle(cx).focus(window, cx);
                } else {
                    // Clearing removes the button but should leave Tab and Shift-Tab in sequence.
                    control = control.child(div().size_0().track_focus(&focus.tab_stop(false)));
                }
            }
        }

        if error_placement == SelectErrorPlacement::Inside
            && let Some(message) = error_message.clone()
        {
            let icon_size = px(if size == SelectSize::S { 12.0 } else { 16.0 }) * scale;
            let icon_id = ElementId::Name(format!("{id}-validation-icon").into());
            let focus = keyed_focus_handle(icon_id.clone(), window, cx)
                .0
                .tab_stop(true);
            let warning = keyboard_focus_ring(
                div()
                    .id(icon_id)
                    .track_focus(&focus)
                    .px(spacing::X1 * scale)
                    .text_color(theme.color.text_danger)
                    .child(Icon::new(IconName::TriangleExclamation).size(icon_size)),
                &focus,
                theme.color.line_focus,
                px(0.0),
                window,
                cx,
            );
            control = control.child(
                div()
                    .flex_shrink_0()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        Popover::new(format!("{id}-validation"))
                            .placement(if rtl {
                                PopupPlacement::Left
                            } else {
                                PopupPlacement::Right
                            })
                            .trigger_mode(PopoverTrigger::All)
                            .arrow(true)
                            .max_width(px(300.0))
                            .trigger(warning)
                            .content(move |_, _| {
                                Alert::new("select-validation")
                                    .theme(AlertTheme::Clear)
                                    .size(AlertSize::L)
                                    .message(message.clone())
                                    .when(rtl, |alert| {
                                        alert.message_element(
                                            div().text_right().child(message.clone()),
                                        )
                                    })
                                    .into_any_element()
                            }),
                    ),
            );
        }

        // Chevron.
        let chevron_color = if disabled {
            theme.color.text_hint
        } else {
            theme.color.text_secondary
        };
        control = control.when(!custom_control, |control| {
            control.child(
                h_flex()
                    .debug_selector(|| format!("select-chevron-{id}"))
                    .flex_shrink_0()
                    .when(rtl, |chevron| chevron.mr(gpui::auto()))
                    .when(!rtl, |chevron| chevron.ml(gpui::auto()))
                    .child(
                        Icon::new(IconName::ChevronDown)
                            .size(px(16.0) * scale)
                            .color(chevron_color),
                    ),
            )
        });

        let measured_width = trigger.size.width;
        let scaling = scale != 1.0 && measured_width > Pixels::ZERO;
        let frame = h_flex()
            .id(ElementId::Name(format!("{id}-control-frame").into()))
            .min_w_0()
            .max_w_full()
            .relative()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .h(size.height());
        let frame = match width {
            SelectWidth::Auto if scaling => frame.w(measured_width),
            SelectWidth::Auto => frame,
            SelectWidth::Max | SelectWidth::Fixed(_) => frame.w_full(),
        };
        let control = if scaling {
            control.w(relative(scale))
        } else if matches!(width, SelectWidth::Max | SelectWidth::Fixed(_)) {
            control.w_full()
        } else {
            control
        };
        let mut control = frame.child(control.a11y_disabled(disabled));
        if enabled {
            let focus = control_focus_handle.clone();
            control = control.on_click(move |event, window, cx| {
                if !event.is_keyboard() && event.standard_click() {
                    if let Some(focus) = &focus {
                        window.focus(focus, cx);
                    }
                    on_click_toggle(window, cx);
                }
            });
        }
        if can_animate {
            let pressed = state.clone();
            control = control
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    pressed.update(cx, |state, cx| {
                        state.trigger_held = true;
                        cx.notify();
                    });
                })
                .child(trigger_release_listener(state.clone()));
        }

        let open_width = state.update(cx, |state, _| {
            if open && state.open_width == Pixels::ZERO {
                state.open_width = measured_width;
            }
            if open || closing {
                state.open_width
            } else {
                measured_width
            }
        });
        let resolved_popup_width = match popup_width {
            PopupWidth::Fixed(width) => Some(width),
            PopupWidth::MatchControl => (open_width > px(2.0)).then_some(open_width - px(2.0)),
            PopupWidth::Auto => virtualization.map(|_| open_width.max(px(100.0))),
        };
        control = control.child(
            canvas(
                move |bounds, window, cx| {
                    if moving {
                        crate::styling::request_visible_frame(bounds, window);
                    }
                    if trigger_bounds.replace(bounds) != bounds && open {
                        window.defer(cx, |window, _| window.refresh());
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        );

        let mobile_focus = mobile.then(|| {
            keyed_focus_handle(
                ElementId::Name(format!("{id}-sheet-content").into()),
                window,
                cx,
            )
            .0
            .tab_stop(!filterable)
        });
        let row_size = if mobile { SelectSize::Xl } else { size };
        let focus_on_row = mobile && !filterable && highlighted.is_some();
        let mut panel_content = None;
        if open || closing {
            // The filter field (Gravity `SelectFilter`: padding `4px 4px 0`, the `.g-select-filter`
            // class keeps the input border on `line-generic-active`).
            let filter_height = if filterable {
                size.height() + spacing::X1
            } else {
                px(0.0)
            };
            // `SelectPopup.scss`: `max-height: 90vh`; the list scrolls inside it.
            let viewport_height = window.viewport_size().height;
            let list_max_height = if mobile {
                let title_height = if label.is_some() {
                    px(36.0)
                } else {
                    Pixels::ZERO
                };
                (viewport_height * SHEET_MAX_HEIGHT_COEFFICIENT
                    - SHEET_TOP_BAR_HEIGHT
                    - title_height
                    - filter_height)
                    .max(Pixels::ZERO)
            } else {
                let vertical_space = if trigger.size.height > Pixels::ZERO && placement.is_none() {
                    trigger.top().max(viewport_height - trigger.bottom())
                        - POPUP_VIEWPORT_PADDING
                        - px(4.0)
                } else {
                    viewport_height - POPUP_VIEWPORT_PADDING * 2.0
                };
                ((viewport_height * 0.9).min(vertical_space) - filter_height).max(Pixels::ZERO)
            };

            let filter_field = filterable.then(|| {
                let on_filter_change = on_filter_change.clone();
                let state = state.clone();
                div()
                    .px(spacing::X1)
                    .pt(spacing::X1)
                    .child(
                        TextInput::new(format!("{id}-filter"), input.clone())
                            .select_filter(active_label)
                            .when_some(name.clone(), |input, name| input.accessibility_label(name))
                            .size(size.filter_size())
                            .placeholder(
                                filter_placeholder
                                    .clone()
                                    .unwrap_or_else(|| "Search".into()),
                            )
                            .on_change(move |value, window, cx| {
                                state.update(cx, |state, cx| {
                                    if filter_owned {
                                        state.filter = value.to_string();
                                        state.reveal_highlighted = true;
                                    }
                                    cx.notify();
                                });
                                if let Some(handler) = on_filter_change.as_ref() {
                                    handler(value, window, cx);
                                }
                            }),
                    )
                    .into_any_element()
            });

            let mut list = v_flex()
                .id(ElementId::Name(format!("{id}-list").into()))
                .debug_selector(|| format!("select-list-{id}"))
                .role(gpui::Role::ListBox)
                .when_some(
                    control_focus_handle.as_ref().filter(|_| focus_list),
                    |list, handle| list.track_focus(handle),
                )
                .when(multiple, |list| {
                    list.a11y_synthetic_children(|tree| tree.parent_node().set_multiselectable())
                })
                .when_some(name, |list, name| list.aria_label(name))
                .aria_size_of_set(option_count)
                .flex_col()
                .p(spacing::X1)
                .min_h_0()
                .max_h(list_max_height)
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .when(rtl, |list| list.pl(spacing::X1 + scrollbar.gutter()))
                .when(!rtl, |list| list.scrollbar_width(scrollbar.gutter()));

            let previous = scroll.bounds();
            let scroll_top = -scroll.offset().y;
            let shrinking = open && list_max_height < previous.size.height;
            let was_visible = |top: Pixels, bottom: Pixels| {
                bottom > scroll_top && top < scroll_top + previous.size.height
            };
            let reveal = if reveal_highlighted || shrinking {
                rows.iter().position(|row| {
                    matches!(row, SelectRow::Option(option) if highlighted.as_ref() == Some(&option.value))
                })
            } else {
                None
            };
            let has_rows = !rows.is_empty();
            let (range, trailing) = if let Some(virtualization) =
                virtualization.filter(|_| has_rows)
            {
                let mut offsets = Vec::with_capacity(rows.len() + 1);
                offsets.push(Pixels::ZERO);
                for row in &rows {
                    offsets.push(offsets[offsets.len() - 1] + row.height(row_size));
                }
                let visible = SelectRowWindow::new(
                    &offsets,
                    list_max_height,
                    scroll_top,
                    reveal.filter(|&i| {
                        reveal_highlighted
                            || was_visible(offsets[i] + spacing::X1, offsets[i + 1] + spacing::X1)
                    }),
                    virtualization.overscan,
                );
                scroll.set_offset(point(Pixels::ZERO, -visible.scroll_top));
                list = list.h(visible.height).flex_shrink_0();
                if visible.leading > Pixels::ZERO {
                    list = list.child(div().h(visible.leading).flex_shrink_0());
                }
                (visible.range, visible.trailing)
            } else {
                if let Some(index) = reveal.filter(|&i| {
                    reveal_highlighted
                        || scroll.bounds_for_item(i).is_some_and(|row| {
                            was_visible(row.top() - previous.top(), row.bottom() - previous.top())
                        })
                }) {
                    reveal_measured_row(scroll.clone(), index, window, cx);
                }
                (0..rows.len(), Pixels::ZERO)
            };
            if loading && !range.contains(&(rows.len() - 1)) {
                state.read(cx).loading_visible.set(false);
            }
            let row_on_select: Option<OptionSelectHandler> = Some({
                let select = select.clone();
                let highlight = on_hover_highlight.clone();
                let filter = input.clone();
                let focus = if mobile {
                    mobile_focus.clone()
                } else {
                    control_focus_handle.clone()
                };
                Rc::new(move |value, extend, window, cx| {
                    if multiple && enabled {
                        let filter = filter.read(cx);
                        if filterable && (!mobile || filter.is_focused(window)) {
                            filter.focus_handle(cx).focus(window, cx);
                        } else if let Some(focus) = &focus {
                            window.focus(focus, cx);
                        }
                    }
                    highlight(value.clone(), window, cx);
                    select(value, extend, window, cx);
                })
            });
            let row_on_highlight = Some(on_hover_highlight);

            let mut position = if accessibility {
                rows[..range.start]
                    .iter()
                    .filter(|row| matches!(row, SelectRow::Option(_)))
                    .count()
            } else {
                0
            };
            for row in rows.into_iter().skip(range.start).take(range.len()) {
                let virtual_height = virtualization.is_some().then(|| row.height(row_size));
                match row {
                    SelectRow::GroupHeader {
                        title,
                        first,
                        height,
                    } => {
                        list = list.child(render_group_header(
                            &title,
                            row_size,
                            first,
                            height.or(virtual_height),
                            rtl,
                            &theme,
                        ));
                    }
                    SelectRow::Separator(height) => {
                        list = list.child(
                            div()
                                .flex_shrink_0()
                                .w_full()
                                .flex()
                                .items_center()
                                .h(height.or(virtual_height).unwrap_or(spacing::X2 + px(1.0)))
                                .overflow_hidden()
                                .child(div().w_full().h(px(1.0)).bg(theme.color.line_generic)),
                        );
                    }
                    SelectRow::Loading => {
                        list = list.child(render_loading_row(
                            &id,
                            virtual_height,
                            &state,
                            on_load_more.clone(),
                        ));
                    }
                    SelectRow::Option(option) => {
                        let selected = value.iter().any(|value| value == &option.value);
                        let highlighted = highlighted.as_ref() == Some(&option.value);
                        position += 1;
                        let row = render_option_row(
                            option,
                            row_size,
                            virtualization.is_some(),
                            multiple,
                            selected,
                            hide_selection,
                            position,
                            option_count,
                            highlighted,
                            rtl,
                            row_on_select.clone(),
                            row_on_highlight.clone(),
                            &theme,
                        );
                        if let Some(focus) = mobile_focus
                            .as_ref()
                            .filter(|_| focus_on_row && highlighted)
                        {
                            list = list.child(div().flex_shrink_0().track_focus(focus).child(row));
                        } else {
                            list = list.child(row);
                        }
                    }
                }
            }
            if trailing > Pixels::ZERO {
                list = list.child(div().h(trailing).flex_shrink_0());
            }

            if !has_rows {
                let message = match render_empty_options {
                    Some(render) => render(&filter, cx),
                    None if filter.is_empty() => "No options".into_any_element(),
                    None => "Nothing found".into_any_element(),
                };
                list = list.child(
                    div()
                        .m(spacing::X1)
                        .text_color(theme.color.text_hint)
                        .when(rtl, |empty| empty.text_right())
                        .child(message),
                );
            }

            let (list, capture) = track_scroll_input(list, &scroll, ScrollAxes::Vertical);
            let list = div()
                .relative()
                .child(list)
                .child(capture)
                .child(container_scrollbar(
                    scroll,
                    scrollbar,
                    &theme,
                    direction,
                    Axis::Vertical,
                ));
            let contents = if let Some(render_popup) = render_popup {
                vec![render_popup(
                    SelectPopupParts {
                        filter: filter_field,
                        list: list.into_any_element(),
                        dismiss: close.clone(),
                    },
                    cx,
                )]
            } else {
                filter_field
                    .into_iter()
                    .chain([list.into_any_element()])
                    .collect()
            };
            let mut content = v_flex()
                .w_full()
                .when_some(
                    mobile_focus.as_ref().filter(|_| !focus_on_row),
                    |content, focus| content.track_focus(focus),
                )
                .children(contents)
                .when(open && filterable, |content| {
                    let on_up = on_key.clone();
                    let on_down = on_key.clone();
                    let on_submit = on_key.clone();
                    content
                        .capture_action(move |_: &Up, window, cx| on_up("up", false, window, cx))
                        .capture_action(move |_: &Down, window, cx| {
                            on_down("down", false, window, cx)
                        })
                        .when(multiple, |content| {
                            let on_up = on_key.clone();
                            let on_down = on_key.clone();
                            content
                                .capture_action(move |_: &SelectUp, window, cx| {
                                    on_up("up", true, window, cx)
                                })
                                .capture_action(move |_: &SelectDown, window, cx| {
                                    on_down("down", true, window, cx)
                                })
                        })
                        .capture_action(move |_: &Submit, window, cx| {
                            if !window.modifiers().modified() {
                                on_submit("enter", false, window, cx);
                            }
                        })
                });
            content = content.when(open && (filterable || mobile || focus_list), |content| {
                let input = input.clone();
                content.on_key_down(move |event, window, cx| {
                    let extend = range_key(&event.keystroke, multiple);
                    if !on_typeahead(&event.keystroke, window, cx)
                        && (extend || !event.keystroke.modifiers.modified())
                        && (focus_list
                            || mobile && (!filterable || !input.read(cx).is_focused(window))
                            || matches!(
                                event.keystroke.key.as_str(),
                                "pageup" | "pagedown" | "escape"
                            ))
                    {
                        on_key(&event.keystroke.key, extend, window, cx);
                    }
                })
            });
            panel_content = Some(content.into_any_element());
        }

        // -- the field root: control + error/hint text --------------------------------------
        let mut root = v_flex().min_w_0().max_w_full().gap(px(2.0));
        root = match width {
            SelectWidth::Auto => root,
            // A percentage width alone can collapse to the trigger's intrinsic width in flex layout.
            SelectWidth::Max => root.min_w(relative(1.0)).max_w(relative(1.0)),
            SelectWidth::Fixed(width) => root.w(width),
        };
        if mobile {
            let mut sheet = Sheet::new(format!("{id}-sheet"))
                .open(open)
                .on_close(move |window, cx| close(window, cx))
                .on_transition(finish_close)
                .children(panel_content);
            if let Some(title) = label {
                sheet = sheet.title(title);
            }
            if let Some(handle) = mobile_focus {
                sheet = sheet.initial_focus(handle);
            }
            if let Some(handle) = control_focus_handle {
                sheet = sheet.return_focus(handle);
            }
            root = root.child(control).child(sheet);
        } else {
            let viewport_width = window.viewport_size().width;
            let max_width = (viewport_width * 0.9)
                .max(open_width - px(2.0))
                .min(viewport_width - POPUP_VIEWPORT_PADDING * 2.0)
                .max(Pixels::ZERO);
            let mut popup = Popup::new(format!("{id}-popup"))
                .stretch_trigger()
                .open(open)
                .inline(inline)
                .max_width(max_width)
                .shift_inside_viewport(POPUP_VIEWPORT_PADDING, POPUP_CROSS_OFFSET)
                .trigger(control)
                .focus_on_open(false)
                .dismiss_on_escape(true)
                .dismiss_on_click_outside(true)
                .dismiss_on_focus_out(true)
                .on_dismiss(move |window, cx| close(window, cx))
                .on_transition(finish_close)
                .children(panel_content);
            popup = if let Some(placement) = placement {
                popup.placement(placement)
            } else {
                popup.placements([
                    PopupPlacement::BottomStart,
                    PopupPlacement::BottomEnd,
                    PopupPlacement::TopStart,
                    PopupPlacement::TopEnd,
                ])
            };
            if let Some(width) = resolved_popup_width {
                popup = popup.width(width);
            } else if matches!(popup_width, PopupWidth::Auto) && open_width > px(2.0) {
                popup = popup.min_width((open_width - px(2.0)).min(max_width));
            }
            root = root.child(popup);
        }
        if error_placement == SelectErrorPlacement::Outside
            && let Some(message) = error_message
        {
            root = root.child(
                Text::new(message)
                    .variant(TextVariant::Body1)
                    .color(TextColor::Danger)
                    .when(rtl, |error| error.align(TextAlign::Right)),
            );
        }
        if let Some(hint) = hint.clone() {
            root = root.child(
                Text::new(hint)
                    .variant(TextVariant::Body1)
                    .color(TextColor::Secondary)
                    .when(rtl, |hint| hint.align(TextAlign::Right)),
            );
        }

        if just_opened && filterable && !mobile {
            // Let Popup save the trigger's focus before the filter takes it.
            window.defer(cx, move |window, cx| {
                input.read(cx).focus_handle(cx).focus(window, cx)
            });
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

    #[test]
    fn selected_labels_preserve_order_duplicates_and_missing_values() {
        let entries = [
            SelectEntry::Option(SelectOption::new("a", "Alpha")),
            SelectEntry::Group(SelectGroup::new("Group").options([
                SelectOption::new("a", "Later"),
                SelectOption::new("b", "Beta").disabled(true),
            ])),
        ];
        for repetitions in [1, 10] {
            let values = ["b", "missing", "a", "b"]
                .repeat(repetitions)
                .into_iter()
                .map(SharedString::from)
                .collect::<Vec<_>>();
            let labels = Select::selected_labels(&entries, &values);
            assert_eq!(
                labels
                    .iter()
                    .map(|label| label.as_ref())
                    .collect::<Vec<&str>>(),
                ["Beta", "missing", "Alpha", "Beta"].repeat(repetitions)
            );
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    #[ignore]
    fn benchmark_select_render(cx: &mut gpui::TestAppContext) {
        struct Page(usize, bool);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Select::new("large")
                    .multiple(true)
                    .has_counter(true)
                    .virtualization(SelectVirtualization::default())
                    .open(self.1)
                    .value((self.0 / 2..self.0).map(|i| format!("id-{i}")))
                    .options(
                        (0..self.0)
                            .map(|i| SelectOption::new(format!("id-{i}"), format!("Item {i}"))),
                    )
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        for (count, open) in [
            (100, true),
            (1000, true),
            (1000, false),
            (5000, true),
            (5000, false),
        ] {
            let (_, cx) = cx.add_window_view(|_, _| Page(count, open));
            cx.run_until_parked();
            assert_eq!(cx.debug_bounds("select-list-large").is_some(), open);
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

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn select_filter_owner_controls_edits_and_reopening(cx: &mut gpui::TestAppContext) {
        struct Example {
            query: Option<&'static str>,
            edits: Vec<String>,
        }
        impl gpui::Render for Example {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    Select::new("search")
                        .filterable(true)
                        .when_some(self.query, |select, query| select.filter(query))
                        .options([
                            SelectOption::new("a", "Alpha"),
                            SelectOption::new("b", "Beta"),
                        ])
                        .on_filter_change(
                            cx.listener(|this, text: &str, _, _| this.edits.push(text.to_string())),
                        ),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        for query in [Some("alp"), None] {
            let (view, cx) = cx.add_window_view(|_, _| Example {
                query,
                edits: Vec::new(),
            });
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
            let keys = |cx: &mut gpui::VisualTestContext, keys: &str| {
                cx.simulate_keystrokes(keys);
                cx.run_until_parked();
            };
            keys(cx, "down");
            keys(cx, "b");
            if query.is_some() {
                assert!(cx.debug_bounds("select-active-option").is_some());
                cx.update(|_, cx| {
                    view.update(cx, |view, cx| {
                        view.query = Some("bet");
                        cx.notify();
                    })
                });
                cx.run_until_parked();
            }
            keys(cx, "escape");
            cx.update(|_, cx| assert_eq!(view.read(cx).edits.len(), 1));
            cx.executor()
                .advance_clock(crate::components::popup::TRANSITION_DURATION);
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
            assert!(cx.debug_bounds("select-list-search").is_none());
            cx.update(|_, cx| {
                let edits = &view.read(cx).edits;
                if query.is_some() {
                    assert_eq!(edits, &["alpb"]);
                } else {
                    assert_eq!(edits, &["b", ""]);
                }
            });
            keys(cx, "down");
            assert!(cx.debug_bounds("select-active-option").is_some());
            assert_eq!(
                cx.debug_bounds("select-option-b").is_some(),
                query.is_none()
            );
            keys(cx, "a");
            cx.update(|_, cx| {
                assert_eq!(
                    view.read(cx).edits.last().unwrap(),
                    if query.is_some() { "beta" } else { "a" }
                )
            });
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn controlled_select_waits_for_visibility_changes(cx: &mut gpui::TestAppContext) {
        #[derive(Default)]
        struct Example {
            open: bool,
            requests: Vec<bool>,
            values: Vec<SharedString>,
        }
        impl gpui::Render for Example {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    Select::new("controlled")
                        .default_open(true)
                        .open(self.open)
                        .options([
                            SelectOption::new("a", "Alpha"),
                            SelectOption::new("b", "Beta").disabled(true),
                            SelectOption::new("c", "Gamma"),
                        ])
                        .on_open_change(
                            cx.processor(|this: &mut Self, open, _, _| this.requests.push(open)),
                        )
                        .on_change(cx.listener(|this, values: &[SharedString], _, _| {
                            this.values = values.to_vec()
                        })),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (view, cx) = cx.add_window_view(|_, _| Example::default());
        cx.update(|window, cx| window.focus_next(cx));
        let visible = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.debug_bounds("select-list-controlled").is_some()
        };
        let set_open = |cx: &mut gpui::VisualTestContext, open| {
            cx.update(|_, cx| {
                view.update(cx, |view, cx| {
                    view.open = open;
                    cx.notify();
                })
            });
        };
        assert!(!visible(cx));
        cx.simulate_keystrokes("down");
        assert!(!visible(cx));
        set_open(cx, true);
        assert!(visible(cx));
        cx.simulate_keystrokes("down escape");
        assert!(visible(cx));
        cx.simulate_keystrokes("enter");
        assert!(visible(cx));
        set_open(cx, false);
        assert!(!visible(cx));
        cx.update(|_, cx| {
            let view = view.read(cx);
            assert_eq!(view.requests, [true, false, false]);
            assert_eq!(view.values, ["c"]);
        });
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn initially_open_select_fits_the_measured_trigger(cx: &mut gpui::TestAppContext) {
        struct Example(Pixels, bool);
        impl gpui::Render for Example {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    div().w(self.0).child(
                        Select::new("fit")
                            .width(SelectWidth::Fixed(px(300.)))
                            .when_else(
                                self.1,
                                |select| select.virtualization(SelectVirtualization::default()),
                                Select::match_popup_width,
                            )
                            .default_open(true)
                            .options([
                                SelectOption::new("a", "Alpha"),
                                SelectOption::new("b", "Beta"),
                            ]),
                    ),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        for (virtualized, initial, reopened) in [(false, 158., 298.), (true, 160., 300.)] {
            let (view, cx) = cx.add_window_view(|_, _| Example(px(160.), virtualized));
            cx.simulate_resize(gpui::size(px(600.), px(400.)));
            cx.run_until_parked();
            let panel = |cx: &mut gpui::VisualTestContext| {
                cx.run_until_parked();
                cx.debug_bounds("select-list-fit").unwrap().size.width
            };
            assert_eq!(
                cx.debug_bounds("select-control-fit").unwrap().size.width,
                px(160.)
            );
            assert_eq!(panel(cx), px(initial));
            cx.update(|_, cx| {
                view.update(cx, |view, cx| {
                    view.0 = px(360.);
                    cx.notify();
                })
            });
            assert_eq!(panel(cx), px(initial));
            let center = cx.debug_bounds("select-control-fit").unwrap().center();
            cx.simulate_click(center, Default::default());
            cx.run_until_parked();
            assert!(cx.debug_bounds("select-list-fit").is_none());
            cx.simulate_click(center, Default::default());
            assert_eq!(panel(cx), px(reopened));
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn select_fits_its_parent_before_and_after_resize(cx: &mut gpui::TestAppContext) {
        struct Example;
        impl gpui::Render for Example {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                v_flex().w_full().children(
                    [
                        ("natural", SelectWidth::Auto),
                        ("fixed", SelectWidth::Fixed(px(280.))),
                        ("full", SelectWidth::Max),
                    ]
                    .map(|(id, width)| {
                        h_flex().w_full().child(
                            Select::new(id)
                                .width(width)
                                .multiple(true)
                                .has_counter(true)
                                .default_value(["one", "two"])
                                .options([
                                    SelectOption::new("one", "A long first selection"),
                                    SelectOption::new("two", "A long second selection"),
                                ]),
                        )
                    }),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        let (_, cx) = cx.add_window_view(|_, _| Example);
        for width in [520., 160., 520.] {
            cx.simulate_resize(gpui::size(px(width), px(300.)));
            cx.run_until_parked();
            for (control, chevron) in [
                ("select-control-natural", "select-chevron-natural"),
                ("select-control-fixed", "select-chevron-fixed"),
                ("select-control-full", "select-chevron-full"),
            ] {
                let bounds = cx.debug_bounds(control).unwrap();
                let icon = cx.debug_bounds(chevron).unwrap();
                assert!(
                    bounds.left() >= px(0.) && bounds.right() <= px(width),
                    "{control} {bounds:?}"
                );
                assert!(
                    icon.right() <= bounds.right() && icon.size.width == px(16.),
                    "{control} {icon:?}"
                );
                match control {
                    "select-control-fixed" => assert_eq!(bounds.size.width, px(width.min(280.))),
                    "select-control-full" => assert_eq!(bounds.size.width, px(width)),
                    _ => assert!(bounds.size.width >= px(160.) && bounds.size.width < px(520.)),
                }
            }
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn select_accessibility_tracks_highlight_separately_from_selection(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Languages;
        impl gpui::Render for Languages {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    Select::new("language")
                        .accessibility_label("Language")
                        .placeholder("Choose")
                        .default_value(["js"])
                        .options([
                            SelectOption::new("js", "JavaScript"),
                            SelectOption::new("py", "Python").disabled(true),
                            SelectOption::new("rb", "Ruby"),
                        ]),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (_, cx) = cx.add_window_view(|_, _| Languages);
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("down down");
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        for property in [
            "ComboBox",
            "ListBoxOption",
            "Language",
            r#""expanded": true"#,
            r#""value": "JavaScript""#,
            r#""description": "Ruby""#,
            r#""selected": true"#,
            r#""size_of_set": 3"#,
            r#""position_in_set": 3"#,
        ] {
            assert!(tree.contains(property), "{property}: {tree}");
        }
        let (_, focus) = tree.split_once(r#""active_descendant_focus": ""#).unwrap();
        let (node, _) = focus.split_once('"').unwrap();
        let (_, focused) = tree.split_once(&format!(r#""{node}": {{"#)).unwrap();
        assert!(
            focused
                .split_once('}')
                .unwrap()
                .0
                .contains(r#""label": "Ruby""#),
            "{tree}"
        );
        assert_eq!(tree.matches(r#""Click""#).count(), 3);
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert!(
            tree.contains(r#""value": "Ruby""#) && tree.contains(r#""expanded": false"#),
            "{tree}"
        );
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn filter_accessibility_keeps_caret_and_option_navigation_separate(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Filter;
        impl gpui::Render for Filter {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    Select::new("filter-test")
                        .accessibility_label("Topic")
                        .filterable(true)
                        .options([
                            SelectOption::new("art", "Art"),
                            SelectOption::new("arc", "Architecture"),
                        ]),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (_, cx) = cx.add_window_view(|_, _| Filter);
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
        cx.simulate_keystrokes("r down home a");
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        let (_, filter) = tree
            .split_once(r#""role": "EditableComboBox""#)
            .expect("filter has a role");
        let filter = filter.split_once('}').unwrap().0;
        for property in [
            r#""value": "ar""#,
            r#""description": "Architecture""#,
            r#""label": "Topic""#,
        ] {
            assert!(filter.contains(property), "{property}: {tree}");
        }
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert!(tree.contains(r#""value": "Architecture""#), "{tree}");
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn pointer_at_rest_does_not_follow_reordered_options(cx: &mut gpui::TestAppContext) {
        struct Options {
            swapped: bool,
            virtualized: bool,
        }
        impl gpui::Render for Options {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let mut options = ["A", "B", "C"];
                if self.swapped {
                    options.swap(0, 1);
                }
                div().size_full().child(
                    Select::new("options")
                        .width(SelectWidth::Fixed(px(200.0)))
                        .default_open(true)
                        .when(self.virtualized, |select| {
                            select.virtualization(SelectVirtualization::default())
                        })
                        .options(options.map(|name| SelectOption::new(name, name))),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        for virtualized in [false, true] {
            let (options, cx) = cx.add_window_view(|_, _| Options {
                swapped: false,
                virtualized,
            });
            cx.simulate_resize(gpui::size(px(500.0), px(400.0)));
            cx.run_until_parked();
            let pointer = cx.debug_bounds("select-option-B").unwrap().center();
            cx.simulate_mouse_move(pointer, None, Default::default());
            cx.run_until_parked();
            assert_eq!(
                cx.debug_bounds("select-active-option").unwrap().center(),
                pointer
            );
            cx.update(|_, cx| {
                options.update(cx, |options, cx| {
                    options.swapped = true;
                    cx.notify();
                })
            });
            cx.run_until_parked();
            assert!(cx.debug_bounds("select-active-option").unwrap().center().y < pointer.y);
            cx.simulate_mouse_move(
                pointer + gpui::point(px(2.0), px(0.0)),
                None,
                Default::default(),
            );
            cx.run_until_parked();
            assert_eq!(
                cx.debug_bounds("select-active-option").unwrap().center(),
                pointer
            );
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn empty_options_respect_filter_disabled_matches_and_loading(cx: &mut gpui::TestAppContext) {
        struct Options(bool, &'static str, bool);
        impl gpui::Render for Options {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Select::new("languages")
                    .default_open(true)
                    .filterable(true)
                    .filter(self.1)
                    .loading(self.2)
                    .when(self.0, |select| {
                        select.virtualization(SelectVirtualization::default())
                    })
                    .options([SelectOption::new("rs", "Rust").disabled(true)])
                    .render_empty_options(|query, _| {
                        assert_eq!(query, "go");
                        div()
                            .debug_selector(|| "no-languages".into())
                            .child("No matches")
                            .into_any_element()
                    })
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        for virtualized in [false, true] {
            let (view, cx) = cx.add_window_view(|_, _| Options(virtualized, "rust", false));
            cx.run_until_parked();
            assert!(cx.debug_bounds("select-option-rs").is_some());
            assert!(cx.debug_bounds("no-languages").is_none());
            for loading in [false, true, false] {
                view.update(cx, |view, cx| {
                    view.1 = "go";
                    view.2 = loading;
                    cx.notify();
                });
                cx.run_until_parked();
                assert_eq!(cx.debug_bounds("no-languages").is_some(), !loading);
            }
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn select_resize_keeps_visible_highlight_in_view_without_undoing_scrolling(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Options(bool);
        impl gpui::Render for Options {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    Select::new("resize")
                        .default_open(true)
                        .width(SelectWidth::Fixed(px(200.)))
                        .default_value(["65"])
                        .when(self.0, |select| {
                            select.virtualization(SelectVirtualization::default())
                        })
                        .options((0..100).map(|index| {
                            SelectOption::new(index.to_string(), format!("Option {index}"))
                                .height(px(if index % 2 == 0 { 28. } else { 40. }))
                        })),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        for virtualized in [false, true] {
            let (_, cx) = cx.add_window_view(|_, _| Options(virtualized));
            for height in [500., 230., 420.] {
                cx.simulate_resize(gpui::size(px(500.), px(height)));
                cx.run_until_parked();
                let list = cx.debug_bounds("select-list-resize").unwrap();
                let row = cx.debug_bounds("select-active-option").unwrap();
                assert!(
                    row.top() >= list.top() && row.bottom() <= list.bottom(),
                    "{virtualized} {height} {row:?} {list:?}"
                );
            }
            let list = cx.debug_bounds("select-list-resize").unwrap();
            cx.simulate_event(gpui::ScrollEvent {
                position: list.center(),
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(5000.))),
                touch_phase: gpui::TouchPhase::Started,
                ..Default::default()
            });
            cx.run_until_parked();
            cx.simulate_resize(gpui::size(px(500.), px(250.)));
            cx.run_until_parked();
            let list = cx.debug_bounds("select-list-resize").unwrap();
            let first = cx.debug_bounds("select-option-0").unwrap();
            assert!(first.top() >= list.top() && first.bottom() <= list.bottom());
        }
    }

    #[gpui::test]
    fn page_keys_skip_disabled_options_under_a_pointer_at_rest(cx: &mut gpui::TestAppContext) {
        #[derive(Default)]
        struct Options(Vec<SharedString>);
        impl gpui::Render for Options {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                div().size_full().child(
                    Select::new("pages")
                        .width(SelectWidth::Fixed(px(200.0)))
                        .virtualization(SelectVirtualization::default())
                        .options((0..100).map(|index| {
                            SelectOption::new(index.to_string(), format!("Option {index}"))
                                .disabled(index == 5)
                        }))
                        .on_change(cx.listener(|this, values: &[SharedString], _, _| {
                            this.0 = values.to_vec()
                        })),
                )
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        let (options, cx) = cx.add_window_view(|_, _| Options::default());
        cx.simulate_resize(gpui::size(px(500.0), px(400.0)));
        cx.run_until_parked();
        cx.simulate_click(gpui::point(px(30.0), px(12.0)), Default::default());
        cx.run_until_parked();
        cx.simulate_mouse_move(gpui::point(px(30.0), px(121.0)), None, Default::default());
        cx.simulate_keystrokes("home pagedown pagedown pageup enter");
        cx.run_until_parked();
        cx.update(|_, cx| assert_eq!(options.read(cx).0, [SharedString::from("11")]));
    }

    #[test]
    fn sizes_match_select_control_scss() {
        assert_eq!(SelectSize::S.height(), px(24.0));
        assert_eq!(SelectSize::M.height(), px(28.0));
        assert_eq!(SelectSize::L.height(), px(36.0));
        assert_eq!(SelectSize::Xl.height(), px(44.0));
        assert_eq!(SelectSize::S.padding_inline(), px(9.0));
        assert_eq!(SelectSize::M.padding_inline(), px(9.0));
        assert_eq!(SelectSize::L.padding_inline(), px(13.0));
        assert_eq!(SelectSize::Xl.padding_inline(), px(13.0));
        assert_eq!(SelectSize::M.row_padding_inline(), px(12.0));
        assert_eq!(SelectSize::Xl.row_padding_inline(), px(16.0));
        assert_eq!(SelectSize::M.row_padding_block(), px(5.0));
        assert_eq!(SelectSize::S.row_padding_block(), px(3.0));
        assert_eq!(SelectSize::Xl.row_padding_block(), px(12.0));
        assert_eq!(SelectSize::S.counter_height(), px(20.0));
        assert_eq!(SelectSize::Xl.counter_height(), px(36.0));
        assert_eq!(SelectSize::S.control_variant(), TextVariant::BodyShort);
        assert_eq!(SelectSize::Xl.control_variant(), TextVariant::Body2);
        assert_eq!(SelectSize::S.filter_size(), TextInputSize::S);
        assert_eq!(SelectSize::Xl.filter_size(), TextInputSize::Xl);
        let theme = Theme::light();
        assert_eq!(SelectSize::M.radius(&theme), theme.radius.m);
        assert_eq!(SelectSize::M.row_radius(&theme), theme.radius.m);
    }

    #[test]
    fn rows_are_filtered_and_groups_hidden_when_empty() {
        let entries = vec![
            SelectEntry::Option(SelectOption::new("a", "Apple")),
            SelectEntry::Group(
                SelectGroup::new("Citrus")
                    .option(SelectOption::new("b", "Lemon"))
                    .option(SelectOption::new("c", "Orange")),
            ),
            SelectEntry::Group(SelectGroup::new("").option(SelectOption::new("d", "Date"))),
        ];
        let all = Select::build_rows(entries, "", None);
        assert!(matches!(all[0], SelectRow::Option(_)));
        assert!(matches!(
            all[1],
            SelectRow::GroupHeader { first: false, .. }
        ));
        assert_eq!(all.len(), 6);
        let entries = vec![
            SelectEntry::Group(
                SelectGroup::new("Citrus")
                    .option(SelectOption::new("b", "Lemon"))
                    .option(SelectOption::new("c", "Orange")),
            ),
            SelectEntry::Option(SelectOption::new("a", "Apple")),
        ];
        let filtered = Select::build_rows(entries, "lem", None);
        assert_eq!(filtered.len(), 2);
        assert!(matches!(
            filtered[0],
            SelectRow::GroupHeader { first: true, .. }
        ));
        assert!(matches!(&filtered[1], SelectRow::Option(option) if option.value == "b"));
        let entries = vec![SelectEntry::Group(
            SelectGroup::new("Citrus").option(SelectOption::new("b", "Lemon")),
        )];
        assert!(Select::build_rows(entries, "zzz", None).is_empty());
    }

    #[test]
    fn filter_preserves_spaces_between_words() {
        let entries = vec![
            SelectEntry::Option(SelectOption::new("a", "Value")),
            SelectEntry::Option(SelectOption::new("b", "Value 1")),
        ];
        let rows = Select::build_rows(entries, "value ", None);
        assert_eq!(rows.len(), 1);
        assert!(matches!(&rows[0], SelectRow::Option(option) if option.value == "b"));
    }

    #[test]
    fn virtualization_threshold_counts_options_and_preserves_group_geometry() {
        let entries = vec![
            SelectEntry::Group(SelectGroup::new("Citrus").height(px(32.0)).options([
                SelectOption::new("a", "Lemon").description("Tart"),
                SelectOption::new("b", "Orange").height(px(60.0)),
            ])),
            SelectEntry::Group(SelectGroup::new("").option(SelectOption::new("c", "Date"))),
        ];
        let mut config = SelectVirtualization {
            min_items_count: 4,
            ..Default::default()
        };
        assert!(!config.applies_to(&entries));
        config.min_items_count = 3;
        assert!(config.applies_to(&entries));

        let rows = Select::build_rows(entries, "", None);
        let heights: Vec<_> = rows.iter().map(|row| row.height(SelectSize::M)).collect();
        assert_eq!(heights, [px(32.0), px(46.0), px(60.0), px(9.0), px(28.0)]);
    }

    #[test]
    fn virtual_window_reveals_far_selection_and_clamps_after_filtering() {
        let offsets: Vec<_> = (0..=360).map(|index| px(index as f32 * 28.0)).collect();
        let full = SelectRowWindow::new(&offsets, px(120.0), Pixels::ZERO, Some(231), 5);
        assert!(full.range.contains(&231));
        assert!(full.range.len() <= 16);
        assert_eq!(full.scroll_top + full.height, offsets[232] + spacing::X1);
        assert_eq!(full.leading, offsets[full.range.start]);
        assert_eq!(full.trailing, offsets[360] - offsets[full.range.end]);

        let filtered = SelectRowWindow::new(&offsets[..3], px(120.0), full.scroll_top, None, 5);
        assert_eq!(filtered.scroll_top, Pixels::ZERO);
        assert_eq!(filtered.range, 0..2);
        assert_eq!(filtered.height, px(64.0));
    }

    #[test]
    fn virtual_window_reveals_the_nearest_edge_of_an_oversized_option() {
        let offsets = [px(0.0), px(200.0), px(840.0), px(940.0)];
        let reveal = |top| SelectRowWindow::new(&offsets, px(480.0), px(top), Some(1), 0);
        assert_eq!(reveal(0.0).scroll_top, px(204.0));
        assert_eq!(reveal(450.0).scroll_top, px(364.0));
        assert_eq!(reveal(260.0).scroll_top, px(260.0));
    }

    #[test]
    fn row_colours_follow_list_item_view_scss() {
        let theme = Theme::light();
        let selected = row_colors(&theme, true, false, false);
        assert_eq!(selected.background, theme.color.base_selection.into());
        let selected_hover = row_colors(&theme, true, true, false);
        assert_eq!(
            selected_hover.background,
            theme.color.base_selection_hover.into()
        );
        let active = row_colors(&theme, false, true, false);
        assert_eq!(active.background, theme.color.base_generic_medium.into());
        let plain = row_colors(&theme, false, false, false);
        assert_eq!(plain.background_hover, theme.color.base_simple_hover.into());
        let disabled = row_colors(&theme, false, false, true);
        assert_eq!(disabled.text, theme.color.text_hint.into());
    }
}
