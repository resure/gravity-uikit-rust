//! Gravity [`Select`] — a single/multiple select with an anchored option popup.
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
//! Like the web component the value is controlled (`value` + `on_change`); unlike it, the open
//! state and the filter string are owned by the component in window keyed state (the same pattern
//! as [`crate::Popover`]): [`Select::default_open`] is applied on the first render and
//! [`Select::on_open_change`] reports changes. The component owns one [`TextInputState`] per id for
//! the filter field, so editing, selection and IME work exactly like in [`crate::TextInput`].
//!
//! * Clicking the control toggles the popup; a click outside or Escape closes it (the [`Popup`]
//!   handles both); the selected value is applied by clicking an option or pressing Enter.
//! * With the popup closed the control handles Enter/Space (open) and ArrowDown/ArrowUp (open and
//!   highlight the first/last option); with it open ArrowUp/Down move the highlight, Home/End jump,
//!   Enter applies the highlighted option and Escape closes.
//! * Hover moves the highlight, so Enter applies what the mouse points at. Single select closes
//!   the popup on apply, multiple select stays open (like the web component) and toggles options.
//! * `filterable` selects focus the filter field when the popup opens, so typing filters the list
//!   immediately; the arrow/Enter keys are handled by the list-level handler after the input.
//!
//! # Deviations from the web component
//!
//! * **No virtualization / async loading.** The whole filtered list is laid out; `loading`,
//!   `onLoadMore`, `renderOption` and the rest of the render-prop surface are replaced by the
//!   [`SelectOption`] builder (label, optional icon and description, custom content). The list
//!   scrolls inside the popup.
//! * **No `pin`, `renderControl`, `renderPopup`, hidden form input, `errorPlacement="inside"`,
//!   mobile `Sheet` and ARIA props**: the desktop component always renders the `round-round`
//!   control, the error message below the control (the web default `"outside"`), and lists
//!   options inline.
//! * The popup width follows its content; the web `sameWidthMiddleware` (min width = control
//!   width) is approximated by [`Select::popup_width`] / the natural content width, because GPUI
//!   cannot size a deferred panel from the anchor's measured width.
//! * The web `Select` can be used with `children` (`<Select.Option>`); here options and groups are
//!   builder values.
//! * The web `Select` keeps a `filter`/`onFilterChange` controlled pair; the port owns the filter
//!   in keyed state (call [`Select::on_filter_change`] to observe it).
//! * The web `hasClear` clear button is focusable with its own outline; the port paints it as a
//!   mouse target (the whole control is the keyboard target).

use std::fmt;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, Entity, FocusHandle, FontWeight, Hsla, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, Pixels, RenderOnce, SharedString, Styled, Window,
    div, prelude::*, px,
};

use crate::components::popup::{Popup, PopupPlacement};
use crate::components::text_input::{TextInput, TextInputSize, TextInputState};
use crate::icons::{Icon, IconName};
use crate::styling::{h_flex, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, Theme, control_heights, spacing};
use crate::typography::{Text, TextColor, TextVariant};

type SelectHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App) + 'static>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
type FilterChangeHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;
type OptionHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App) + 'static>;
type OptionHighlightHandler = Rc<dyn Fn(Option<SharedString>, &mut Window, &mut App) + 'static>;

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
}

impl SelectGroup {
    /// A group with a header title (an empty title renders a separator instead).
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            options: Vec::new(),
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
    GroupHeader { title: SharedString, first: bool },
    Separator,
    Option(SelectOption),
}

/// The visual style of a rendered option row.
struct RowColors {
    background: Hsla,
    background_hover: Hsla,
    text: Hsla,
    description: Hsla,
}

fn row_colors(
    theme: &Theme,
    selected: bool,
    highlighted: bool,
    disabled: bool,
) -> RowColors {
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
    filter: String,
    highlighted: Option<SharedString>,
    /// Whether the initial highlight of a `default_open` popup has been applied.
    initialized: bool,
    input: Entity<TextInputState>,
}

impl SelectState {
    fn close(&mut self) {
        self.open = false;
        self.highlighted = None;
        self.filter.clear();
    }
}

/// A Gravity select: a control with a popup list of options.
///
/// The selected values are controlled (`value` + `on_change`); the open state and the filter are
/// internal (see the [module docs](self)).
#[derive(IntoElement)]
pub struct Select {
    id: SharedString,
    entries: Vec<SelectEntry>,
    value: Vec<SharedString>,
    multiple: bool,
    placeholder: Option<SharedString>,
    label: Option<SharedString>,
    has_clear: bool,
    has_counter: bool,
    disabled: bool,
    filterable: bool,
    filter_placeholder: Option<SharedString>,
    error_message: Option<SharedString>,
    hint: Option<SharedString>,
    view: SelectView,
    size: SelectSize,
    width: SelectWidth,
    popup_width: Option<Pixels>,
    placement: PopupPlacement,
    default_open: bool,
    on_change: Option<SelectHandler>,
    on_open_change: Option<OpenChangeHandler>,
    on_filter_change: Option<FilterChangeHandler>,
}

impl Select {
    /// An empty select with `id` (the prefix of its focus/element ids and its keyed state).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            value: Vec::new(),
            multiple: false,
            placeholder: None,
            label: None,
            has_clear: false,
            has_counter: false,
            disabled: false,
            filterable: false,
            filter_placeholder: None,
            error_message: None,
            hint: None,
            view: SelectView::Normal,
            size: SelectSize::M,
            width: SelectWidth::Auto,
            popup_width: None,
            placement: PopupPlacement::BottomStart,
            default_open: false,
            on_change: None,
            on_open_change: None,
            on_filter_change: None,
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
        self.value = value.into_iter().map(Into::into).collect();
        self
    }

    /// Multiple selection (a check slot per row, values toggled instead of replaced).
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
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
        self.popup_width = Some(width.into());
        self
    }

    /// The floating placement of the popup (default `bottom-start`, Gravity's default).
    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = placement;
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

    /// Called whenever the popup opens or closes.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Called whenever the filter string changes (the component owns the filter).
    pub fn on_filter_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_filter_change = Some(Rc::new(handler));
        self
    }

    fn find_label(entries: &[SelectEntry], value: &str) -> Option<SharedString> {
        for entry in entries {
            match entry {
                SelectEntry::Option(option) => {
                    if option.value.as_ref() == value {
                        return Some(option.label.clone());
                    }
                }
                SelectEntry::Group(group) => {
                    for option in &group.options {
                        if option.value.as_ref() == value {
                            return Some(option.label.clone());
                        }
                    }
                }
            }
        }
        None
    }

    fn build_rows(entries: Vec<SelectEntry>, filter: &str) -> Vec<SelectRow> {
        let needle = filter.trim().to_lowercase();
        let matches = |option: &SelectOption| {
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
                            rows.push(SelectRow::Separator);
                        }
                    } else if !visible.is_empty() {
                        rows.push(SelectRow::GroupHeader {
                            title: group.title,
                            first: rows.is_empty(),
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
    multiple: bool,
    selected: bool,
    highlighted: bool,
    on_select: Option<OptionHandler>,
    on_highlight: Option<OptionHighlightHandler>,
    theme: &Theme,
) -> AnyElement {
    let SelectOption {
        value,
        label,
        content,
        icon,
        description,
        disabled,
    } = option;
    // A multiple select uses `selectionStyle="check"`: the check slot shows the selection and the
    // row keeps the plain (non-`base-selection`) background.
    let colors = row_colors(theme, selected && !multiple, highlighted, disabled);
    let row_height = size.height()
        + if description.is_some() {
            size.row_line_height()
        } else {
            px(0.0)
        };
    let mut row = h_flex()
        .id(ElementId::Name(format!("select-option-{value}").into()))
        .flex_shrink_0()
        .items_center()
        .w_full()
        .min_h(row_height)
        .py(size.row_padding_block())
        .px(size.row_padding_inline())
        .rounded(size.row_radius(theme))
        .bg(colors.background)
        .text_color(colors.text)
        .font_family(theme.font_sans)
        .text_size(size.row_variant().metrics(theme).font_size)
        .line_height(size.row_line_height());

    // Multiple selection: the `selectionStyle="check"` slot (always reserved, brand check mark
    // when selected), followed by the row's normal content.
    if multiple {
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
                .mr(px(8.0))
                .child(check),
        );
    }

    if let Some(icon) = icon {
        row = row.child(
            h_flex()
                .flex_shrink_0()
                .mr(px(8.0))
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
            row = row.on_click(move |_event, window, cx| {
                on_select(option_value.clone(), window, cx);
            });
        }
        if let Some(on_highlight) = on_highlight {
            let option_value = value.clone();
            row = row.on_hover(move |hovered, window, cx| {
                on_highlight(hovered.then(|| option_value.clone()), window, cx);
            });
        }
        let hover_background = colors.background_hover;
        row = row.hover(move |style| style.bg(hover_background));
    } else {
        row = row.cursor_default();
    }

    row.into_any_element()
}

/// A group header, following `List.SectionHeader.scss`.
fn render_group_header(title: &SharedString, size: SelectSize, first: bool, theme: &Theme) -> AnyElement {
    let metrics = size.row_variant().metrics(theme);
    let block = size.row_padding_block();
    let extra = if first { px(0.0) } else { spacing::X2 };
    let mut header = div()
        .relative()
        .flex()
        .items_center()
        .flex_shrink_0()
        .w_full()
        .min_h(size.height())
        .pt(block + extra)
        .pb(block)
        .px(size.row_padding_inline())
        .font_family(theme.font_sans)
        .text_size(metrics.font_size)
        .line_height(theme.typography.body_1.line_height)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.color.text_primary);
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

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let Self {
            id,
            entries,
            value,
            multiple,
            placeholder,
            label,
            has_clear,
            has_counter,
            disabled,
            filterable,
            filter_placeholder,
            error_message,
            hint,
            view,
            size,
            width,
            popup_width,
            placement,
            default_open,
            on_change,
            on_open_change,
            on_filter_change,
        } = self;

        let state: Entity<SelectState> = window.use_keyed_state(
            ElementId::Name(format!("{id}-select-state").into()),
            cx,
            |_, cx| SelectState {
                open: default_open,
                filter: String::new(),
                highlighted: None,
                initialized: false,
                input: cx.new(|cx| TextInputState::new(cx, "")),
            },
        );
        let (open, filter, highlighted) = {
            let state = state.read(cx);
            (state.open, state.filter.clone(), state.highlighted.clone())
        };
        let input = state.read(cx).input.clone();
        let filterable = filterable && !disabled;
        let enabled = !disabled;

        // The label of every selected value (the value itself when no option holds it).
        let selected_labels: Vec<SharedString> = value
            .iter()
            .map(|value| Select::find_label(&entries, value).unwrap_or_else(|| value.clone()))
            .collect();
        // The option rows after the filter, and the enabled values in visual order.
        let rows = Select::build_rows(entries, &filter);
        let enabled_values: Vec<SharedString> = rows
            .iter()
            .filter_map(|row| match row {
                SelectRow::Option(option) if !option.disabled => Some(option.value.clone()),
                _ => None,
            })
            .collect();
        let enabled_values = Rc::new(enabled_values);
        let first_value = enabled_values.first().cloned();
        let last_value = enabled_values.last().cloned();
        // A popup that starts open (`default_open`) gets the web component's initial cursor: the
        // first enabled option.
        if open && !state.read(cx).initialized {
            let first_value = first_value.clone();
            state.update(cx, |state, cx| {
                state.initialized = true;
                if state.highlighted.is_none() {
                    state.highlighted = first_value;
                }
                cx.notify();
            });
        }

        // -- state transitions -------------------------------------------------------------
        let close = {
            let state = state.clone();
            let input = input.clone();
            let on_open_change = on_open_change.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                let was_open = state.read(cx).open;
                state.update(cx, |state, cx| {
                    state.close();
                    cx.notify();
                });
                input.update(cx, |input, cx| input.set_value("", cx));
                if was_open {
                    if let Some(handler) = on_open_change.as_ref() {
                        handler(false, window, cx);
                    }
                }
            })
        };
        let open_popup = {
            let state = state.clone();
            let on_open_change = on_open_change.clone();
            let first_value = first_value.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                let was_open = state.read(cx).open;
                state.update(cx, |state, cx| {
                    state.open = true;
                    state.highlighted = first_value.clone();
                    cx.notify();
                });
                if !was_open {
                    if let Some(handler) = on_open_change.as_ref() {
                        handler(true, window, cx);
                    }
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
        let current_value = Rc::new(value.clone());
        let select = {
            let close = close.clone();
            let on_change = on_change.clone();
            let value = current_value.clone();
            Rc::new(move |option_value: SharedString, window: &mut Window, cx: &mut App| {
                let mut next: Vec<SharedString> = value.as_ref().clone();
                if multiple {
                    if let Some(index) = next.iter().position(|item| item == &option_value) {
                        next.remove(index);
                    } else {
                        next.push(option_value);
                    }
                } else {
                    next = vec![option_value];
                }
                if let Some(handler) = on_change.as_ref() {
                    handler(&next, window, cx);
                }
                if !multiple {
                    close(window, cx);
                }
            })
        };

        // -- the control -------------------------------------------------------------------
        let on_click_toggle = toggle.clone();
        let on_click_select = select.clone();
        let on_hover_highlight = {
            let state = state.clone();
            Rc::new(move |highlighted: Option<SharedString>, _window: &mut Window, cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.highlighted = highlighted;
                    cx.notify();
                });
            }) as OptionHighlightHandler
        };

        let control_focus_handle: Option<FocusHandle> = if enabled {
            Some(
                keyed_focus_handle(
                    ElementId::Name(format!("{id}-control").into()),
                    window,
                    cx,
                )
                .0,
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
            let border_color: Hsla = if disabled {
                c.line_generic.into()
            } else if error_message.is_some() {
                c.line_danger.into()
            } else if open {
                c.line_generic_active.into()
            } else if view == SelectView::Clear {
                Hsla::transparent_black()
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

        let control_metrics = size.control_variant().metrics(&theme);
        let label_metrics = size.control_variant().metrics(&theme);
        let mut control = h_flex()
            .id(ElementId::Name(format!("{id}-control").into()))
            .items_center()
            .flex_shrink_0()
            .h(size.height())
            .px(size.padding_inline())
            .gap(px(0.0))
            .rounded(size.radius(&theme))
            .border_1()
            .border_color(border_color)
            .bg(background)
            .text_color(text_color)
            .font_family(theme.font_sans)
            .text_size(control_metrics.font_size)
            .line_height(control_metrics.line_height)
            .when(enabled, |control| control.cursor_pointer())
            .when(!enabled, |control| control.cursor_default())
            .when_some(control_focus_handle.clone(), |control, handle| {
                let focus_ring = if error_message.is_some() {
                    theme.shadows.focus_ring_danger.clone()
                } else {
                    theme.shadows.focus_ring.clone()
                };
                control
                    .track_focus(&handle)
                    .focus(move |control| control.shadow(focus_ring.clone()))
            });

        if enabled {
            let hover_background = theme.color.base_simple_hover;
            let hover_border = if error_message.is_some() {
                theme.color.line_danger.into()
            } else if open {
                theme.color.line_generic_active.into()
            } else if view == SelectView::Clear {
                Hsla::transparent_black()
            } else {
                theme.color.line_generic_hover.into()
            };
            control = control
                .hover(move |control| control.bg(hover_background).border_color(hover_border))
                .on_mouse_down(MouseButton::Left, {
                    let toggle = on_click_toggle.clone();
                    move |_event, window, cx| toggle(window, cx)
                });
        }

        // The keyboard handler: opens the popup from the control, moves the highlight and applies
        // the highlighted option while open. The same handler is attached to the popup content
        // (where the filter field lives), so navigation works in both focus locations.
        let on_key = {
            let state = state.clone();
            let open_popup = open_popup.clone();
            let close = close.clone();
            let select = select.clone();
            let enabled_values = enabled_values.clone();
            let first_value = first_value.clone();
            let last_value = last_value.clone();
            let filterable = filterable;
            Rc::new(
                move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let key = event.keystroke.key.as_str();
                    let (is_open, current) = {
                        let state = state.read(cx);
                        (state.open, state.highlighted.clone())
                    };
                    let move_highlight = |cx: &mut App, target: Option<SharedString>| {
                        state.update(cx, |state, cx| {
                            state.highlighted = target;
                            cx.notify();
                        });
                    };
                    match key {
                        "down" => {
                            if is_open {
                                let target = match &current {
                                    Some(value) => enabled_values
                                        .iter()
                                        .position(|item| item == value)
                                        .and_then(|index| enabled_values.get(index + 1).cloned())
                                        .or_else(|| first_value.clone()),
                                    None => first_value.clone(),
                                };
                                move_highlight(cx, target);
                            } else {
                                open_popup(window, cx);
                            }
                            cx.stop_propagation();
                        }
                        "up" => {
                            if is_open {
                                let target = match &current {
                                    Some(value) => enabled_values
                                        .iter()
                                        .position(|item| item == value)
                                        .and_then(|index| {
                                            index
                                                .checked_sub(1)
                                                .map(|index| enabled_values[index].clone())
                                        })
                                        .or_else(|| last_value.clone()),
                                    None => last_value.clone(),
                                };
                                move_highlight(cx, target);
                            } else {
                                open_popup(window, cx);
                            }
                            cx.stop_propagation();
                        }
                        "home" if is_open => {
                            move_highlight(cx, first_value.clone());
                            cx.stop_propagation();
                        }
                        "end" if is_open => {
                            move_highlight(cx, last_value.clone());
                            cx.stop_propagation();
                        }
                        "enter" => {
                            if is_open {
                                if let Some(value) = current {
                                    select(value, window, cx);
                                } else {
                                    move_highlight(cx, first_value.clone());
                                }
                            } else {
                                open_popup(window, cx);
                            }
                            cx.stop_propagation();
                        }
                        "space" if !is_open && !filterable => {
                            open_popup(window, cx);
                            cx.stop_propagation();
                        }
                        "escape" if is_open => {
                            close(window, cx);
                            cx.stop_propagation();
                        }
                        _ => {}
                    }
                },
            ) as Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>
        };
        {
            let on_key = on_key.clone();
            control = control.on_key_down(move |event, window, cx| on_key(event, window, cx));
        }

        // Label + value/placeholder.
        let mut text = h_flex().items_center().min_w(px(0.0)).overflow_hidden();
        if matches!(width, SelectWidth::Max | SelectWidth::Fixed(_)) {
            text = text.flex_1();
        }
        if let Some(label) = label {
            let label_color = if disabled {
                theme.color.text_hint
            } else {
                theme.color.text_primary
            };
            text = text.child(
                div()
                    .flex_shrink_0()
                    .mr(px(4.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(label_color)
                    .text_size(label_metrics.font_size)
                    .child(label),
            );
        }
        if has_value {
            text = text.child(
                div()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(selected_labels.join(", ")),
            );
        } else if let Some(placeholder) = placeholder {
            text = text.child(
                div()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_color(theme.color.text_hint)
                    .child(placeholder),
            );
        }
        control = control.child(text);

        // Counter (multiple selection).
        if has_counter && multiple && !selected_labels.is_empty() {
            let counter_color = if disabled {
                theme.color.text_hint
            } else {
                theme.color.text_primary
            };
            let count = selected_labels.len();
            control = control.child(
                h_flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .mx(spacing::X1)
                    .h(size.counter_height())
                    .min_w(size.counter_height())
                    .rounded(size.counter_radius(&theme))
                    .bg(theme.color.base_generic)
                    .text_color(counter_color)
                    .child(
                        div()
                            .px(px(4.0))
                            .child(Text::new(count.to_string()).variant(TextVariant::Body1)),
                    ),
            );
        }

        // Clear button.
        if has_clear && has_value && enabled {
            let clear_state = state.clone();
            let clear_input = input.clone();
            let on_change = on_change.clone();
            control = control.child(
                h_flex()
                    .id(ElementId::Name(format!("{id}-clear").into()))
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .w(size.height())
                    .h(size.height())
                    .rounded(size.radius(&theme))
                    .text_color(theme.color.text_secondary)
                    .cursor_pointer()
                    .hover(|style| style.text_color(theme.color.text_primary))
                    .on_mouse_down(MouseButton::Left, move |_event, window, cx| {
                        // The clear button sits inside the control: do not toggle the popup.
                        cx.stop_propagation();
                        clear_state.update(cx, |state, cx| {
                            state.highlighted = None;
                            cx.notify();
                        });
                        clear_input.update(cx, |input, cx| input.set_value("", cx));
                        if let Some(handler) = on_change.as_ref() {
                            handler(&[], window, cx);
                        }
                    })
                    .child(Icon::new(IconName::Xmark).size(px(16.0))),
            );
        }

        // Chevron.
        let chevron_color = if disabled {
            theme.color.text_hint
        } else {
            theme.color.text_secondary
        };
        control = control.child(
            h_flex()
                .flex_shrink_0()
                .ml(gpui::auto())
                .child(Icon::new(IconName::ChevronDown).size(px(16.0)).color(chevron_color)),
        );

        // Width strategy.
        control = match width {
            SelectWidth::Auto => control,
            SelectWidth::Max => control.w_full(),
            SelectWidth::Fixed(width) => control.w(width),
        };

        // -- the popup ---------------------------------------------------------------------
        let popup_id = format!("{id}-popup");
        let mut popup = Popup::new(popup_id)
            .open(open)
            .placement(placement)
            .trigger(control)
            .focus_on_open(false)
            .dismiss_on_escape(true)
            .dismiss_on_click_outside(true)
            .on_dismiss({
                let close = close.clone();
                move |window, cx| close(window, cx)
            });
        if let Some(popup_width) = popup_width {
            popup = popup.width(popup_width);
        }

        if open {
            // The filter field (Gravity `SelectFilter`: padding `4px 4px 0`, the `.g-select-filter`
            // class keeps the input border on `line-generic-active`).
            let filter_height = if filterable {
                size.height() + spacing::X1
            } else {
                px(0.0)
            };
            // `SelectPopup.scss`: `max-height: 90vh`; the list scrolls inside it.
            let viewport_height = window.viewport_size().height;
            let list_max_height = (viewport_height * 0.9 - filter_height - spacing::X2)
                .max(px(120.0));

            let mut content = v_flex()
                .flex_col()
                .w_full()
                .when(filterable, |content| {
                    let on_filter_change = on_filter_change.clone();
                    let state = state.clone();
                    let input = input.clone();
                    content.child(
                        div().px(spacing::X1).pt(spacing::X1).child(
                            TextInput::new(format!("{id}-filter"), input.clone())
                                .size(size.filter_size())
                                .placeholder(
                                    filter_placeholder
                                        .clone()
                                        .unwrap_or_else(|| "Search".into()),
                                )
                                .on_change(move |value, window, cx| {
                                    state.update(cx, |state, cx| {
                                        state.filter = value.to_string();
                                        state.highlighted = None;
                                        cx.notify();
                                    });
                                    if let Some(handler) = on_filter_change.as_ref() {
                                        handler(value, window, cx);
                                    }
                                }),
                        ),
                    )
                });

            let mut list = v_flex()
                .id(ElementId::Name(format!("{id}-list").into()))
                .flex_col()
                .p(spacing::X1)
                .max_h(list_max_height)
                .overflow_y_scroll();

            let row_on_select: Option<OptionHandler> = Some({
                let select = on_click_select.clone();
                Rc::new(move |value, window, cx| select(value, window, cx))
            });
            let row_on_highlight: Option<OptionHighlightHandler> =
                Some(on_hover_highlight.clone());

            for row in rows {
                match row {
                    SelectRow::GroupHeader { title, first } => {
                        list = list.child(render_group_header(&title, size, first, &theme));
                    }
                    SelectRow::Separator => {
                        list = list.child(
                            div()
                                .flex_shrink_0()
                                .w_full()
                                .py(spacing::X1)
                                .child(
                                    div()
                                        .w_full()
                                        .h(px(1.0))
                                        .bg(theme.color.line_generic),
                                ),
                        );
                    }
                    SelectRow::Option(option) => {
                        let selected = value.iter().any(|value| value == &option.value);
                        let highlighted =
                            highlighted.as_ref() == Some(&option.value);
                        list = list.child(render_option_row(
                            option,
                            size,
                            multiple,
                            selected,
                            highlighted,
                            row_on_select.clone(),
                            row_on_highlight.clone(),
                            &theme,
                        ));
                    }
                }
            }

            if enabled_values.is_empty() && filter.is_empty() {
                list = list.child(
                    div()
                        .m(spacing::X1)
                        .text_color(theme.color.text_hint)
                        .child("No options"),
                );
            } else if enabled_values.is_empty() && !filter.is_empty() {
                list = list.child(
                    div()
                        .m(spacing::X1)
                        .pt(px(0.0))
                        .text_color(theme.color.text_hint)
                        .child("Nothing found"),
                );
            }

            content = content.child(list);
            // List-level keyboard handling (works while the filter field has the focus).
            content = content.on_key_down(move |event, window, cx| on_key(event, window, cx));
            popup = popup.child(content);
        }

        // -- the field root: control + error/hint text --------------------------------------
        let mut root = v_flex().gap(px(2.0));
        root = match width {
            SelectWidth::Auto => root,
            SelectWidth::Max => root.w_full(),
            SelectWidth::Fixed(width) => root.w(width),
        };
        root = root.child(popup);
        if let Some(message) = error_message.clone() {
            root = root.child(
                Text::new(message)
                    .variant(TextVariant::Body1)
                    .color(TextColor::Danger),
            );
        }
        if let Some(hint) = hint.clone() {
            root = root.child(
                Text::new(hint)
                    .variant(TextVariant::Body1)
                    .color(TextColor::Secondary),
            );
        }

        // A filterable select moves the focus into the filter field while the popup is open, so
        // typing filters the list (the popup itself never takes the focus).
        if open && filterable {
            input.read(cx).focus(window);
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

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
        let all = Select::build_rows(entries, "");
        assert!(matches!(all[0], SelectRow::Option(_)));
        assert!(matches!(all[1], SelectRow::GroupHeader { first: false, .. }));
        assert_eq!(all.len(), 6);
        let entries = vec![
            SelectEntry::Group(
                SelectGroup::new("Citrus")
                    .option(SelectOption::new("b", "Lemon"))
                    .option(SelectOption::new("c", "Orange")),
            ),
            SelectEntry::Option(SelectOption::new("a", "Apple")),
        ];
        let filtered = Select::build_rows(entries, "lem");
        assert_eq!(filtered.len(), 2);
        assert!(matches!(filtered[0], SelectRow::GroupHeader { first: true, .. }));
        assert!(matches!(&filtered[1], SelectRow::Option(option) if option.value == "b"));
        let entries = vec![SelectEntry::Group(
            SelectGroup::new("Citrus").option(SelectOption::new("b", "Lemon")),
        )];
        assert!(Select::build_rows(entries, "zzz").is_empty());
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
