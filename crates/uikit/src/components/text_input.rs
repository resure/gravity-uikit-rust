//! Gravity [`TextInput`], [`TextArea`] and [`PasswordInput`] — real editable text fields.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0: `controls/TextInput/TextInput.{tsx,scss}`,
//! `controls/TextArea/TextArea.{tsx,scss}`, `controls/PasswordInput/*`, `controls/mixins.scss`,
//! `controls/common/ClearButton/*` and `controls/common/OuterAdditionalContent/*`. Sizes, paddings,
//! border radii, colours and focus treatment come from those SCSS files and the generated Gravity
//! design tokens.
//!
//! # Architecture
//!
//! Like the web component, the input owns a real editing state. The app creates a
//! [`TextInputState`] entity and passes it to the stateless [`TextInput`] / [`TextArea`] /
//! [`PasswordInput`] builders:
//!
//! ```ignore
//! let state = cx.new(|cx| TextInputState::new(cx, "initial"));
//! TextInput::new("email", state.clone())
//!     .placeholder("you@example.com")
//!     .size(TextInputSize::M)
//!     .on_change(move |value, _window, _cx| println!("{value}"));
//! ```
//!
//! [`TextInputState`] is itself a GPUI view: it implements [`Render`], [`EntityInputHandler`] (IME,
//! clipboard target, accessibility cursor queries), [`Focusable`], and owns cursor/selection
//! painting, scrolling and the single-line/multiline text layout, while the builders draw the
//! Gravity chrome around it. This split means typing only re-renders what is needed, the same
//! state powers all three components, and the value can be read or set programmatically at any
//! time ([`TextInputState::value`], [`TextInputState::set_value`]).
//!
//! # Key bindings
//!
//! Keyboard editing uses GPUI actions registered by [`init`]. Call it once during application
//! start-up (after `gravity_uikit::init`):
//!
//! ```ignore
//! gravity_uikit::init(cx);
//! gravity_uikit::components::text_input::init(cx);
//! ```
//!
//! The actions are scoped to the `TextInput` key context, so they only run while a field is
//! focused. Character input itself goes through the platform IME (`EntityInputHandler`), which is
//! what makes composition (Japanese, Chinese, Korean, …) and dead keys work.
//!
//! # Deliberate deviations
//!
//! * No `type=email|url|tel` validation and no `autocomplete`/form semantics; use `on_change`.
//! * Password inputs do not offer the browser's "copy password" button (that is Gravity's
//!   `ClipboardButton`, a separate component).
//! * Error messages render below the field (`errorPlacement="outside"`); the inline error popover
//!   of the web component is not implemented.
//! * Text selection is painted by the input itself, so the browser's system-blue `::selection`
//!   becomes the Gravity `base-selection` token.
//! * There is no undo/redo history yet.
//! * `xs` is accepted as an extra size that matches the 20px [`crate::Button`] height; Gravity's
//!   own input controls start at `s` (24px).

use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, BoxShadow, ClipboardItem, Context, DispatchPhase,
    Element, ElementId, ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable,
    FontWeight, GlobalElementId, Hsla, InspectorElementId, InteractiveElement, IntoElement,
    KeyBinding, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad,
    ParentElement, Pixels, Point, Render, RenderOnce, ScrollDelta, ScrollWheelEvent, SharedString,
    StatefulInteractiveElement, Style, Styled, Subscription, Task, TextAlign, TextRun,
    UTF16Selection, UnderlineStyle, Window, actions, div, fill, point, prelude::*, px, relative,
    size,
};

use crate::icons::{Icon, IconName};
use crate::styling::{CornerRadii, RoundCorners as _};
use crate::theme::{ActiveTheme, TextMetrics, Theme, control_heights};
use crate::typography::{Text, TextColor, TextStyled as _, TextVariant};

// ---------------------------------------------------------------------------------------------
// Actions and key bindings
// ---------------------------------------------------------------------------------------------

actions!(
    gravity_uikit_text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        SelectHome,
        SelectEnd,
        WordLeft,
        WordRight,
        SelectWordLeft,
        SelectWordRight,
        DeleteWordBackward,
        Up,
        Down,
        SelectUp,
        SelectDown,
        Submit,
        SubmitAnyway,
        Paste,
        Cut,
        Copy,
        ShowCharacterPalette,
    ]
);

struct TextInputKeysInstalled;
impl gpui::Global for TextInputKeysInstalled {}

/// Installs the keyboard bindings used by all text inputs.
///
/// Call once after the application has been set up (next to `gravity_uikit::init`). The bindings
/// are scoped to the `TextInput` key context, so they never interfere with other components or
/// the app's own shortcuts outside a focused text field.
pub fn init(cx: &mut App) {
    if cx.try_global::<TextInputKeysInstalled>().is_some() {
        return;
    }
    cx.set_global(TextInputKeysInstalled);

    let context = Some("TextInput");
    let bindings = [
        KeyBinding::new("backspace", Backspace, context),
        KeyBinding::new("delete", Delete, context),
        KeyBinding::new("left", Left, context),
        KeyBinding::new("right", Right, context),
        KeyBinding::new("shift-left", SelectLeft, context),
        KeyBinding::new("shift-right", SelectRight, context),
        KeyBinding::new("cmd-a", SelectAll, context),
        KeyBinding::new("ctrl-a", SelectAll, context),
        KeyBinding::new("home", Home, context),
        KeyBinding::new("end", End, context),
        KeyBinding::new("shift-home", SelectHome, context),
        KeyBinding::new("shift-end", SelectEnd, context),
        KeyBinding::new("cmd-left", Home, context),
        KeyBinding::new("cmd-right", End, context),
        KeyBinding::new("shift-cmd-left", SelectHome, context),
        KeyBinding::new("shift-cmd-right", SelectEnd, context),
        KeyBinding::new("alt-left", WordLeft, context),
        KeyBinding::new("alt-right", WordRight, context),
        KeyBinding::new("ctrl-left", WordLeft, context),
        KeyBinding::new("ctrl-right", WordRight, context),
        KeyBinding::new("shift-alt-left", SelectWordLeft, context),
        KeyBinding::new("shift-alt-right", SelectWordRight, context),
        KeyBinding::new("alt-backspace", DeleteWordBackward, context),
        KeyBinding::new("cmd-backspace", DeleteWordBackward, context),
        KeyBinding::new("up", Up, context),
        KeyBinding::new("down", Down, context),
        KeyBinding::new("shift-up", SelectUp, context),
        KeyBinding::new("shift-down", SelectDown, context),
        KeyBinding::new("enter", Submit, context),
        KeyBinding::new("shift-enter", Submit, context),
        KeyBinding::new("cmd-enter", SubmitAnyway, context),
        KeyBinding::new("ctrl-enter", SubmitAnyway, context),
        KeyBinding::new("cmd-v", Paste, context),
        KeyBinding::new("ctrl-v", Paste, context),
        KeyBinding::new("cmd-c", Copy, context),
        KeyBinding::new("ctrl-c", Copy, context),
        KeyBinding::new("cmd-x", Cut, context),
        KeyBinding::new("ctrl-x", Cut, context),
        KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, context),
    ];
    cx.bind_keys(bindings);
}

// ---------------------------------------------------------------------------------------------
// Sizes, views and pins
// ---------------------------------------------------------------------------------------------

/// The size of an input control, mirroring Gravity's `InputControlSize`.
///
/// Gravity only defines `s`, `m`, `l` and `xl`; [`TextInputSize::Xs`] is provided as a 20px
/// extension for dense desktop layouts (it matches the `xs` [`crate::Button`] height).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextInputSize {
    /// 20px tall (extension; Gravity's inputs start at `s`).
    Xs,
    /// 24px tall (`s`).
    S,
    /// 28px tall (`m`). The default.
    #[default]
    M,
    /// 36px tall (`l`).
    L,
    /// 44px tall (`xl`).
    Xl,
}

impl TextInputSize {
    /// Every size, smallest first.
    pub const ALL: [TextInputSize; 5] = [Self::Xs, Self::S, Self::M, Self::L, Self::Xl];

    /// The Gravity CSS size name (`"s"`, `"m"`, `"l"`, `"xl"`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// The outer control height (`$height-*`).
    pub fn height(self) -> Pixels {
        match self {
            Self::Xs => control_heights::XS,
            Self::S => control_heights::S,
            Self::M => control_heights::M,
            Self::L => control_heights::L,
            Self::Xl => control_heights::XL,
        }
    }

    /// The border radius of the control (`--g-border-radius-*`).
    pub fn radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::Xs => theme.radius.xs,
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
            Self::Xl => theme.radius.xl,
        }
    }

    /// Horizontal padding of the text control (`--_--padding-inline`).
    pub fn padding_inline(self) -> Pixels {
        match self {
            Self::Xs => px(6.0),
            Self::S | Self::M => px(8.0),
            Self::L | Self::Xl => px(12.0),
        }
    }

    /// Vertical padding of the control (`--_--padding-block`).
    pub fn padding_block(self, theme: &Theme) -> Pixels {
        (self.content_height() - self.text_metrics(theme).line_height) / 2.0
    }

    /// The height of the bordered content box (`height - 2 * border-width`).
    pub fn content_height(self) -> Pixels {
        self.height() - px(2.0)
    }

    /// Typography of the value/placeholder: `body-short`, or `body-2` for `xl`.
    pub fn text_metrics(self, theme: &Theme) -> TextMetrics {
        match self {
            Self::Xl => theme.typography.body_2,
            _ => theme.typography.body_short,
        }
    }

    /// Typography of the inline label (accent weight).
    pub fn label_metrics(self, theme: &Theme) -> TextMetrics {
        let mut metrics = self.text_metrics(theme);
        metrics.font_weight = FontWeight::SEMIBOLD;
        metrics
    }

    /// Height of the inline clear/reveal buttons (Gravity maps input sizes to button sizes).
    pub fn action_side(self) -> Pixels {
        match self {
            Self::Xs | Self::S => control_heights::XS,
            Self::M => control_heights::S,
            Self::L => control_heights::M,
            Self::Xl => control_heights::L,
        }
    }

    /// Border radius of the inline action buttons.
    pub fn action_radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::Xs | Self::S => theme.radius.xs,
            Self::M => theme.radius.s,
            Self::L => theme.radius.m,
            Self::Xl => theme.radius.l,
        }
    }

    /// Icon size of the inline action buttons.
    pub fn action_icon_size(self) -> Pixels {
        match self {
            Self::Xs => px(12.0),
            _ => px(16.0),
        }
    }

    /// End margin of the clear button (`margin-inline-end`).
    pub fn clear_margin_end(self) -> Pixels {
        match self {
            Self::Xs | Self::S | Self::M => px(1.0),
            Self::L | Self::Xl => px(2.0),
        }
    }

    /// Inline padding added to the start/end content (`additional-content` placement padding).
    pub fn additional_content_padding(self) -> Pixels {
        match self {
            Self::Xs | Self::S | Self::M => px(1.0),
            Self::L | Self::Xl => px(3.0),
        }
    }

    /// Padding of the inline label (`padding-inline: 8px 4px` / `12px 4px`).
    pub fn label_padding_start(self) -> Pixels {
        match self {
            Self::Xs | Self::S | Self::M => px(8.0),
            Self::L | Self::Xl => px(12.0),
        }
    }
}

/// The border view of an input, mirroring Gravity's `view` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextInputView {
    /// Bordered field. The default.
    #[default]
    Normal,
    /// Borderless field with only a bottom error line (used inline).
    Clear,
}

/// The corner treatment of an input, mirroring Gravity's `pin` prop for input controls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextInputPin {
    /// Both sides rounded. The default.
    #[default]
    RoundRound,
    /// Both sides square.
    BrickBrick,
    /// Both sides square with the side borders removed.
    ClearClear,
    RoundBrick,
    BrickRound,
    RoundClear,
    ClearRound,
    BrickClear,
    ClearBrick,
}

impl TextInputPin {
    /// Every pin, matching Gravity's `InputControlPin` (without the circle variants).
    pub const ALL: [TextInputPin; 9] = [
        Self::RoundRound,
        Self::BrickBrick,
        Self::ClearClear,
        Self::RoundBrick,
        Self::BrickRound,
        Self::RoundClear,
        Self::ClearRound,
        Self::BrickClear,
        Self::ClearBrick,
    ];

    /// The Gravity CSS name, e.g. `"round-brick"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::RoundRound => "round-round",
            Self::BrickBrick => "brick-brick",
            Self::ClearClear => "clear-clear",
            Self::RoundBrick => "round-brick",
            Self::BrickRound => "brick-round",
            Self::RoundClear => "round-clear",
            Self::ClearRound => "clear-round",
            Self::BrickClear => "brick-clear",
            Self::ClearBrick => "clear-brick",
        }
    }

    fn corners(self, size: TextInputSize, theme: &Theme) -> (CornerRadii, bool, bool) {
        let round = size.radius(theme);
        let zero = px(0.0);
        match self {
            Self::RoundRound => (CornerRadii::all(round), false, false),
            Self::BrickBrick => (CornerRadii::none(), false, false),
            Self::ClearClear => (CornerRadii::none(), true, true),
            Self::RoundBrick => (
                CornerRadii {
                    top_left: round,
                    top_right: zero,
                    bottom_right: zero,
                    bottom_left: round,
                },
                false,
                false,
            ),
            Self::BrickRound => (
                CornerRadii {
                    top_left: zero,
                    top_right: round,
                    bottom_right: round,
                    bottom_left: zero,
                },
                false,
                false,
            ),
            Self::RoundClear => (
                CornerRadii {
                    top_left: round,
                    top_right: zero,
                    bottom_right: zero,
                    bottom_left: round,
                },
                false,
                true,
            ),
            Self::ClearRound => (
                CornerRadii {
                    top_left: zero,
                    top_right: round,
                    bottom_right: round,
                    bottom_left: zero,
                },
                true,
                false,
            ),
            Self::BrickClear => (CornerRadii::none(), false, true),
            Self::ClearBrick => (CornerRadii::none(), true, false),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Text navigation helpers (grapheme clusters and words)
// ---------------------------------------------------------------------------------------------

/// The Unicode bullet used to mask passwords (what browsers render for `type=password`).
const MASK_CHAR: &str = "\u{2022}";

fn is_combining_mark(c: char) -> bool {
    matches!(
        c as u32,
        0x0300..=0x036F     // combining diacritical marks
        | 0x0483..=0x0489
        | 0x0591..=0x05BD
        | 0x05BF
        | 0x05C1..=0x05C2
        | 0x05C4..=0x05C5
        | 0x05C7
        | 0x0610..=0x061A
        | 0x064B..=0x065F
        | 0x0670
        | 0x06D6..=0x06DC
        | 0x06DF..=0x06E4
        | 0x06E7..=0x06E8
        | 0x06EA..=0x06ED
        | 0x0900..=0x0903
        | 0x093A..=0x093C
        | 0x093E..=0x094F
        | 0x0951..=0x0957
        | 0x0962..=0x0963
        | 0x1AB0..=0x1AFF
        | 0x1DC0..=0x1DFF
        | 0x20D0..=0x20F0
        | 0xFE00..=0xFE0F     // variation selectors
        | 0xFE20..=0xFE2F
        | 0x1F3FB..=0x1F3FF   // emoji skin-tone modifiers
        | 0xE0100..=0xE01EF   // variation selectors supplement
    )
}

fn is_regional_indicator(c: char) -> bool {
    matches!(c as u32, 0x1F1E6..=0x1F1FF)
}

const ZERO_WIDTH_JOINER: char = '\u{200D}';

/// Byte offsets at which extended grapheme clusters start, plus the end of the text.
///
/// A deliberately small implementation of the Unicode grapheme rules that matter in a text field:
/// combining marks and variation selectors stay with their base, emoji ZWJ sequences stay
/// together, flags (regional-indicator pairs) stay together and keycap sequences stay together. It
/// is not a full UAX #29 implementation, but it keeps deletion and cursor movement from splitting
/// what a user types.
fn grapheme_boundaries(text: &str) -> Vec<usize> {
    let mut boundaries = vec![0];
    let mut regional_run = 0usize;
    let mut join_next = false;
    for (index, c) in text.char_indices() {
        if index == 0 {
            regional_run = usize::from(is_regional_indicator(c));
            join_next = c == ZERO_WIDTH_JOINER;
            continue;
        }
        let regional = is_regional_indicator(c);
        if regional {
            regional_run += 1;
        } else {
            regional_run = 0;
        }
        let extends = is_combining_mark(c)
            || join_next
            || c == ZERO_WIDTH_JOINER
            || (regional && regional_run % 2 == 0);
        if !extends {
            boundaries.push(index);
        }
        join_next = c == ZERO_WIDTH_JOINER;
    }
    // The end of the text is always a cursor position; only the cluster *starts* are collected
    // above, so append it unless the text is empty.
    if !text.is_empty() {
        boundaries.push(text.len());
    }
    boundaries
}

fn previous_boundary(text: &str, offset: usize) -> usize {
    let offset = offset.min(text.len());
    grapheme_boundaries(text)
        .into_iter()
        .rev()
        .find(|boundary| *boundary < offset)
        .unwrap_or(0)
}

fn next_boundary(text: &str, offset: usize) -> usize {
    let offset = offset.min(text.len());
    grapheme_boundaries(text)
        .into_iter()
        .find(|boundary| *boundary > offset)
        .unwrap_or(text.len())
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The byte offset at which the word before `offset` starts (separators are skipped first).
fn previous_word_boundary(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while offset > 0 {
        let previous = previous_boundary(text, offset);
        match text[previous..offset].chars().next() {
            Some(c) if !is_word_char(c) => offset = previous,
            _ => break,
        }
    }
    while offset > 0 {
        let previous = previous_boundary(text, offset);
        match text[previous..offset].chars().next() {
            Some(c) if is_word_char(c) => offset = previous,
            _ => break,
        }
    }
    offset
}

/// The byte offset at which the word after `offset` ends (separators are skipped first).
fn next_word_boundary(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while offset < text.len() {
        let next = next_boundary(text, offset);
        match text[offset..next].chars().next() {
            Some(c) if !is_word_char(c) => offset = next,
            _ => break,
        }
    }
    while offset < text.len() {
        let next = next_boundary(text, offset);
        match text[offset..next].chars().next() {
            Some(c) if is_word_char(c) => offset = next,
            _ => break,
        }
    }
    offset
}

/// The word (or separator run) around `offset`, used for double-click selection.
fn word_range_at(text: &str, offset: usize) -> Range<usize> {
    if text.is_empty() {
        return 0..0;
    }
    let offset = offset.min(text.len());
    let mut probe = offset;
    if probe == text.len() {
        probe = previous_boundary(text, text.len());
    }
    let Some(ch) = text[probe..].chars().next() else {
        return offset..offset;
    };
    let mut start = probe;
    let mut end = next_boundary(text, probe);
    let word = is_word_char(ch);
    while start > 0 {
        let previous = previous_boundary(text, start);
        let Some(c) = text[previous..start].chars().next() else {
            break;
        };
        if is_word_char(c) != word || (!word && c == '\n') {
            break;
        }
        start = previous;
    }
    while end < text.len() {
        let next = next_boundary(text, end);
        let Some(c) = text[end..next].chars().next() else {
            break;
        };
        if is_word_char(c) != word || (!word && c == '\n') {
            break;
        }
        end = next;
    }
    start..end
}

// ---------------------------------------------------------------------------------------------
// Editing model (pure, unit-tested)
// ---------------------------------------------------------------------------------------------

/// The pure text/cursor/selection model behind [`TextInputState`].
///
/// It contains no GPUI types so the editing rules (insert, delete, selection, word jumps) can be
/// unit-tested without a window.
#[derive(Clone, Debug, Default)]
struct EditBuffer {
    text: String,
    /// A sorted UTF-8 byte range. An empty range is a plain caret.
    selection: Range<usize>,
    /// Whether the selection was made backwards (the caret is at `selection.start`).
    reversed: bool,
}

impl EditBuffer {
    fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let end = text.len();
        Self {
            text,
            selection: end..end,
            reversed: false,
        }
    }

    fn cursor(&self) -> usize {
        if self.reversed {
            self.selection.start
        } else {
            self.selection.end
        }
    }

    fn has_selection(&self) -> bool {
        self.selection.start != self.selection.end
    }

    fn move_to(&mut self, offset: usize) {
        let offset = offset.min(self.text.len());
        self.selection = offset..offset;
        self.reversed = false;
    }

    fn select_to(&mut self, offset: usize) {
        let offset = offset.min(self.text.len());
        if self.reversed {
            self.selection.start = offset;
        } else {
            self.selection.end = offset;
        }
        if self.selection.end < self.selection.start {
            self.reversed = !self.reversed;
            self.selection = self.selection.end..self.selection.start;
        }
    }

    fn select_all(&mut self) {
        self.selection = 0..self.text.len();
        self.reversed = false;
    }

    /// Replaces the selection with `inserted`. Returns whether the text changed.
    fn insert(&mut self, inserted: &str) -> bool {
        if inserted.is_empty() && !self.has_selection() {
            return false;
        }
        let mut text = String::with_capacity(self.text.len() + inserted.len());
        text.push_str(&self.text[..self.selection.start]);
        text.push_str(inserted);
        let caret = text.len();
        text.push_str(&self.text[self.selection.end..]);
        self.text = text;
        self.selection = caret..caret;
        self.reversed = false;
        true
    }

    /// Replaces `range` with `inserted`. Returns whether the text changed.
    fn replace_range(&mut self, range: Range<usize>, inserted: &str) -> bool {
        let start = range.start.min(self.text.len());
        let end = range.end.min(self.text.len()).max(start);
        if start == end && inserted.is_empty() {
            return false;
        }
        self.selection = start..end;
        self.reversed = false;
        self.insert(inserted)
    }

    fn remove_selection(&mut self) -> bool {
        if !self.has_selection() {
            return false;
        }
        self.insert("")
    }

    fn delete_backward(&mut self) -> bool {
        if self.has_selection() {
            return self.remove_selection();
        }
        let cursor = self.cursor();
        if cursor == 0 {
            return false;
        }
        let start = previous_boundary(&self.text, cursor);
        self.replace_range(start..cursor, "")
    }

    fn delete_forward(&mut self) -> bool {
        if self.has_selection() {
            return self.remove_selection();
        }
        let cursor = self.cursor();
        if cursor >= self.text.len() {
            return false;
        }
        let end = next_boundary(&self.text, cursor);
        self.replace_range(cursor..end, "")
    }

    fn delete_word_backward(&mut self) -> bool {
        if self.has_selection() {
            return self.remove_selection();
        }
        let cursor = self.cursor();
        let start = previous_word_boundary(&self.text, cursor);
        self.replace_range(start..cursor, "")
    }

    fn move_left(&mut self) {
        if self.has_selection() {
            self.move_to(self.selection.start);
        } else {
            let cursor = self.cursor();
            self.move_to(previous_boundary(&self.text, cursor));
        }
    }

    fn move_right(&mut self) {
        if self.has_selection() {
            self.move_to(self.selection.end);
        } else {
            let cursor = self.cursor();
            self.move_to(next_boundary(&self.text, cursor));
        }
    }

    fn select_left(&mut self) {
        let cursor = self.cursor();
        self.select_to(previous_boundary(&self.text, cursor));
    }

    fn select_right(&mut self) {
        let cursor = self.cursor();
        self.select_to(next_boundary(&self.text, cursor));
    }

    fn move_word_left(&mut self) {
        if self.has_selection() {
            self.move_to(self.selection.start);
        } else {
            let cursor = self.cursor();
            self.move_to(previous_word_boundary(&self.text, cursor));
        }
    }

    fn move_word_right(&mut self) {
        if self.has_selection() {
            self.move_to(self.selection.end);
        } else {
            let cursor = self.cursor();
            self.move_to(next_word_boundary(&self.text, cursor));
        }
    }

    fn select_word_left(&mut self) {
        let cursor = self.cursor();
        self.select_to(previous_word_boundary(&self.text, cursor));
    }

    fn select_word_right(&mut self) {
        let cursor = self.cursor();
        self.select_to(next_word_boundary(&self.text, cursor));
    }

    fn line_start(&self, offset: usize) -> usize {
        let offset = offset.min(self.text.len());
        self.text[..offset]
            .rfind('\n')
            .map(|index| index + 1)
            .unwrap_or(0)
    }

    fn line_end(&self, offset: usize) -> usize {
        let offset = offset.min(self.text.len());
        self.text[offset..]
            .find('\n')
            .map(|index| offset + index)
            .unwrap_or(self.text.len())
    }

    fn selected_text(&self) -> &str {
        &self.text[self.selection.clone()]
    }
}

// ---------------------------------------------------------------------------------------------
// Text layout
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct VisualLine {
    /// Global display-text byte offset of the line start.
    start: usize,
    /// Global display-text byte offset of the line end (exclusive; the newline is not included).
    end: usize,
}

#[derive(Clone, Debug)]
struct ParagraphLayout {
    /// Global display-text byte offset of the paragraph start.
    start: usize,
    len: usize,
    shaped: gpui::WrappedLine,
    visual: Vec<VisualLine>,
}

/// The laid-out display text: paragraphs shaped with wrapping plus the mapping between byte
/// offsets and screen positions. Cloned into the state so IME queries can use it between frames.
#[derive(Clone, Debug, Default)]
struct TextLayout {
    paragraphs: Vec<ParagraphLayout>,
    line_height: Pixels,
    width: Pixels,
}

impl TextLayout {
    fn from_wrapped(
        lines: impl IntoIterator<Item = gpui::WrappedLine>,
        line_height: Pixels,
        width: Pixels,
    ) -> Self {
        let mut paragraphs = Vec::new();
        let mut start = 0usize;
        for shaped in lines {
            let len = shaped.text.len();
            let mut boundaries = vec![0usize];
            for boundary in shaped.wrap_boundaries() {
                if let Some(run) = shaped.runs().get(boundary.run_ix)
                    && let Some(glyph) = run.glyphs.get(boundary.glyph_ix)
                {
                    boundaries.push(glyph.index.min(len));
                }
            }
            boundaries.push(len);
            boundaries.sort_unstable();
            boundaries.dedup();
            let mut visual = Vec::with_capacity(boundaries.len());
            for window in boundaries.windows(2) {
                visual.push(VisualLine {
                    start: start + window[0],
                    end: start + window[1],
                });
            }
            if visual.is_empty() {
                visual.push(VisualLine {
                    start,
                    end: start + len,
                });
            }
            paragraphs.push(ParagraphLayout {
                start,
                len,
                shaped,
                visual,
            });
            start += len + 1;
        }
        Self {
            paragraphs,
            line_height,
            width,
        }
    }

    fn total_visual_lines(&self) -> usize {
        self.paragraphs
            .iter()
            .map(|paragraph| paragraph.visual.len())
            .sum()
    }

    fn height(&self) -> Pixels {
        self.line_height * self.total_visual_lines().max(1) as f32
    }

    fn paragraph_top(&self, index: usize) -> Pixels {
        let lines: usize = self
            .paragraphs
            .iter()
            .take(index)
            .map(|paragraph| paragraph.visual.len())
            .sum();
        self.line_height * lines as f32
    }

    /// The paragraph and visual-line index that contains the given display offset.
    fn locate(&self, offset: usize) -> (usize, usize) {
        if self.paragraphs.is_empty() {
            return (0, 0);
        }
        let last = self.paragraphs.len() - 1;
        for (index, paragraph) in self.paragraphs.iter().enumerate() {
            let end = paragraph.start + paragraph.len;
            if offset <= end || index == last {
                let local = offset.saturating_sub(paragraph.start).min(paragraph.len);
                let mut chosen = 0;
                for (visual_index, line) in paragraph.visual.iter().enumerate() {
                    if local >= line.start - paragraph.start {
                        chosen = visual_index;
                    }
                }
                return (index, chosen);
            }
        }
        (last, 0)
    }

    /// The caret position for a display offset, relative to the text origin.
    fn cursor_point(&self, offset: usize) -> Point<Pixels> {
        let (paragraph_index, _) = self.locate(offset);
        let Some(paragraph) = self.paragraphs.get(paragraph_index) else {
            return Point::default();
        };
        let local = offset.saturating_sub(paragraph.start).min(paragraph.len);
        let position = paragraph
            .shaped
            .position_for_index(local, self.line_height)
            .unwrap_or_default();
        point(position.x, position.y + self.paragraph_top(paragraph_index))
    }

    /// The byte range of the visual line that contains `offset`.
    fn visual_line_range(&self, offset: usize) -> Range<usize> {
        let (paragraph_index, visual_index) = self.locate(offset);
        match self.paragraphs.get(paragraph_index) {
            Some(paragraph) => match paragraph.visual.get(visual_index) {
                Some(line) => line.start..line.end,
                None => paragraph.start..paragraph.start + paragraph.len,
            },
            None => 0..0,
        }
    }

    /// The display offset closest to a point relative to the text origin.
    fn index_for_point(&self, position: Point<Pixels>) -> usize {
        if self.paragraphs.is_empty() {
            return 0;
        }
        let y = position.y.max(px(0.0));
        let mut paragraph_index = self.paragraphs.len() - 1;
        let mut top = px(0.0);
        for (index, paragraph) in self.paragraphs.iter().enumerate() {
            let height = self.line_height * paragraph.visual.len() as f32;
            if y < top + height {
                paragraph_index = index;
                break;
            }
            top = top + height;
        }
        let paragraph = &self.paragraphs[paragraph_index];
        let local_y = (y - top).max(px(0.0));
        let index = paragraph
            .shaped
            .closest_index_for_position(point(position.x, local_y), self.line_height);
        let local = match index {
            Ok(index) | Err(index) => index.min(paragraph.len),
        };
        paragraph.start + local
    }

    /// The caret x position of a display offset on its own visual line.
    fn x_for_offset(&self, offset: usize) -> Pixels {
        self.cursor_point(offset).x
    }

    /// The painted rectangles for a display selection range.
    fn selection_quads(&self, range: Range<usize>) -> Vec<Bounds<Pixels>> {
        let mut quads = Vec::new();
        if range.is_empty() {
            return quads;
        }
        for (paragraph_index, paragraph) in self.paragraphs.iter().enumerate() {
            let top = self.paragraph_top(paragraph_index);
            for (visual_index, line) in paragraph.visual.iter().enumerate() {
                if range.end <= line.start || range.start > line.end {
                    continue;
                }
                let overlap_start = range.start.max(line.start);
                let overlap_end = range.end.min(line.end);
                if overlap_start > overlap_end {
                    continue;
                }
                let y = top + self.line_height * visual_index as f32;
                let x_start = if overlap_start <= line.start {
                    px(0.0)
                } else {
                    self.x_for_offset(overlap_start)
                };
                let extends_past_line = range.end > line.end;
                let x_end = if extends_past_line {
                    self.width.max(self.x_for_offset(line.end))
                } else if overlap_end <= overlap_start {
                    continue;
                } else {
                    self.x_for_offset(overlap_end)
                };
                if x_end <= x_start && !extends_past_line {
                    continue;
                }
                quads.push(Bounds::new(
                    point(x_start, y),
                    size(x_end - x_start, self.line_height),
                ));
            }
        }
        quads
    }
}

// ---------------------------------------------------------------------------------------------
// Input filtering and numeric helpers
// ---------------------------------------------------------------------------------------------

/// How inserted text is filtered, mirroring the differences between text, number and pin inputs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextInputFilter {
    /// Any text (the default).
    #[default]
    Text,
    /// Only ASCII digits (Gravity `PinInput` with `type="numeric"`).
    Digits,
    /// Only ASCII alphanumerics (Gravity `PinInput` with `type="alphanumeric"`).
    Alphanumeric,
    /// A syntactically valid number: digits, an optional sign and (optionally) one decimal
    /// separator. Used by [`crate::NumberInput`].
    Number {
        /// Whether a fractional part is allowed.
        allow_decimal: bool,
    },
}

/// Extracts the number out of arbitrary pasted text, mirroring Gravity's
/// `getPossibleNumberSubstring` (`"-$123.45k"` → `"-123.45"`). Returns `None` when the text does
/// not contain anything numeric. A lone sign is returned while the user is still typing.
///
/// Commas are treated as thousands separators and dropped, so `"$1,234.5"` becomes `"1234.5"`.
/// (Gravity's web parser treats the first comma as a decimal separator instead; desktop number
/// fields follow the grouping convention, which is unambiguous once the comma is removed.)
pub(crate) fn extract_number(value: &str, allow_decimal: bool) -> Option<String> {
    let prepared: String = value
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-' || *c == '+')
        .collect();
    let sign_len = usize::from(prepared.starts_with('-') || prepared.starts_with('+'));
    let (sign, rest) = prepared.split_at(sign_len);
    let mut integer = String::new();
    let mut fraction = String::new();
    let mut seen_dot = false;
    for c in rest.chars() {
        match c {
            c if c.is_ascii_digit() => {
                if seen_dot {
                    fraction.push(c);
                } else {
                    integer.push(c);
                }
            }
            '.' if allow_decimal && !seen_dot => {
                seen_dot = true;
                fraction.push('.');
            }
            // Without decimals the dot starts a fractional part that is not part of the value:
            // stop instead of gluing that part's digits onto the integer (`"1.2"` → `"1"`).
            '.' => break,
            _ => {}
        }
    }
    if integer.is_empty() && fraction.is_empty() {
        // Keep a lone `-`/`+` so partial input can be typed (Gravity's
        // `getPossibleNumberSubstring("-")` → `"-"`).
        return (!sign.is_empty()).then(|| sign.to_string());
    }
    let mut result = String::new();
    result.push_str(sign);
    result.push_str(if integer.is_empty() { "0" } else { &integer });
    result.push_str(&fraction);
    Some(result)
}

/// Whether `value` is a syntactically complete number (a leading `+`/`-` and a trailing decimal
/// separator are allowed while typing).
fn valid_number(value: &str, allow_decimal: bool) -> bool {
    let value = value.strip_prefix(['-', '+']).unwrap_or(value);
    let mut parts = value.splitn(2, '.');
    let integer = parts.next().unwrap_or("");
    match parts.next() {
        Some(fraction) => {
            allow_decimal
                && integer.chars().all(|c| c.is_ascii_digit())
                && fraction.chars().all(|c| c.is_ascii_digit())
        }
        None => integer.chars().all(|c| c.is_ascii_digit()),
    }
}

/// Filters `inserted` so it can be inserted into `text` at `range`, mirroring the web component's
/// input filtering. Returns the text that should actually be inserted (possibly empty).
pub(crate) fn filter_insert(
    filter: TextInputFilter,
    text: &str,
    range: &Range<usize>,
    inserted: &str,
) -> String {
    match filter {
        TextInputFilter::Text => inserted.to_string(),
        TextInputFilter::Digits => inserted.chars().filter(char::is_ascii_digit).collect(),
        TextInputFilter::Alphanumeric => inserted
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .collect(),
        TextInputFilter::Number { allow_decimal } => {
            let extracted = extract_number(inserted, allow_decimal).unwrap_or_default();
            if extracted.is_empty() {
                return String::new();
            }
            let mut candidate = String::with_capacity(text.len() + extracted.len());
            candidate.push_str(&text[..range.start.min(text.len())]);
            candidate.push_str(&extracted);
            candidate.push_str(&text[range.end.min(text.len())..]);
            if valid_number(&candidate, allow_decimal) {
                extracted
            } else {
                String::new()
            }
        }
    }
}

/// Format a number the way Gravity's `NumberInput` writes it back into the field.
pub(crate) fn format_number(value: f64, allow_decimal: bool) -> String {
    if !allow_decimal {
        return format!("{value:.0}");
    }
    let mut formatted = format!("{value}");
    if let Some(stripped) = formatted.strip_suffix(".0") {
        formatted = stripped.to_string();
    }
    formatted
}

fn format_step_precision(value: f64, step: f64) -> f64 {
    let decimals = step
        .to_string()
        .split_once('.')
        .map(|(_, fraction)| fraction.len())
        .unwrap_or(0);
    let factor = 10f64.powi(decimals as i32);
    (value * factor).round() / factor
}

/// Numeric bounds and step for [`crate::NumberInput`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NumberConfig {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub shift_multiplier: f64,
    pub allow_decimal: bool,
}

impl NumberConfig {
    fn step_by(&self, value: f64, steps: i32, shift: bool) -> f64 {
        let multiplier = if shift { self.shift_multiplier } else { 1.0 };
        let delta = self.step * multiplier * steps as f64;
        let target = value + delta;
        let raw_units = (target - self.min) / self.step;
        // Gravity's `clampToNearestStepValue` resolves an exact half-step tie towards the
        // neighbouring step closer to the current value instead of rounding half away from zero:
        // stepping up prefers the lower candidate, stepping down prefers the higher one.
        let units = if raw_units.fract().abs() == 0.5 {
            if steps < 0 {
                raw_units.ceil()
            } else {
                raw_units.floor()
            }
        } else {
            raw_units.round()
        };
        let snapped = format_step_precision(self.min + units * self.step, self.step);
        snapped.clamp(self.min, self.max)
    }
}

// ---------------------------------------------------------------------------------------------
// Input state
// ---------------------------------------------------------------------------------------------

type ChangeHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type SubmitHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type BlurHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// The configuration the builders push into [`TextInputState`] every time they render.
#[derive(Clone, Debug)]
struct InputConfig {
    /// Builder id, used for the ids of the inner interactive elements.
    id: SharedString,
    placeholder: SharedString,
    font_family: SharedString,
    font_size: Pixels,
    line_height: Pixels,
    font_weight: FontWeight,
    text_color: Hsla,
    placeholder_color: Hsla,
    selection_color: Hsla,
    cursor_color: Hsla,
    multiline: bool,
    /// Fixed number of rows (TextArea `rows`) — otherwise auto-grow.
    rows: Option<usize>,
    min_rows: usize,
    max_rows: Option<usize>,
    padding_start: Pixels,
    padding_end: Pixels,
    /// Mask the value with bullets (`PasswordInput`, `PinInput` `mask`).
    password: bool,
    disabled: bool,
    read_only: bool,
    size: TextInputSize,
    clearable: bool,
    reveal_button: bool,
    filter: TextInputFilter,
    max_chars: Option<usize>,
    number: Option<NumberConfig>,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            id: SharedString::default(),
            placeholder: SharedString::default(),
            font_family: "Inter".into(),
            font_size: px(13.0),
            line_height: px(16.0),
            font_weight: FontWeight::NORMAL,
            text_color: Hsla::transparent_black(),
            placeholder_color: Hsla::transparent_black(),
            selection_color: Hsla::transparent_black(),
            cursor_color: Hsla::transparent_black(),
            multiline: false,
            rows: None,
            min_rows: 1,
            max_rows: None,
            padding_start: px(8.0),
            padding_end: px(8.0),
            password: false,
            disabled: false,
            read_only: false,
            size: TextInputSize::M,
            clearable: false,
            reveal_button: false,
            filter: TextInputFilter::Text,
            max_chars: None,
            number: None,
        }
    }
}

/// The editable state of a Gravity [`TextInput`], [`TextArea`] or [`PasswordInput`].
///
/// The state owns the value, the cursor/selection, the IME marked text, the scroll offset and the
/// password reveal toggle. It is itself a GPUI view: the builders draw the Gravity chrome around
/// it. Create it with `cx.new(|cx| TextInputState::new(cx, "initial"))`.
pub struct TextInputState {
    focus_handle: FocusHandle,
    edit: EditBuffer,
    marked_range: Option<Range<usize>>,
    selecting: bool,
    scroll: Point<Pixels>,
    /// Caret x position kept while moving vertically through a multiline value.
    goal_x: Option<Pixels>,
    last_layout: Option<TextLayout>,
    last_bounds: Option<Bounds<Pixels>>,
    password_revealed: bool,
    cursor_visible: bool,
    blink_task: Option<Task<()>>,
    blur_subscription: Option<Subscription>,
    config: InputConfig,
    on_change: Option<ChangeHandler>,
    on_submit: Option<SubmitHandler>,
    on_blur: Option<BlurHandler>,
}

impl std::fmt::Debug for TextInputState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TextInputState")
            .field("value", &self.edit.text)
            .field("selection", &self.edit.selection)
            .finish_non_exhaustive()
    }
}

impl TextInputState {
    /// A new state with an initial value and the caret at the end.
    pub fn new(cx: &mut Context<Self>, initial: impl Into<String>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            edit: EditBuffer::new(initial),
            marked_range: None,
            selecting: false,
            scroll: Point::default(),
            goal_x: None,
            last_layout: None,
            last_bounds: None,
            password_revealed: false,
            cursor_visible: true,
            blink_task: None,
            blur_subscription: None,
            config: InputConfig::default(),
            on_change: None,
            on_submit: None,
            on_blur: None,
        }
    }

    /// A new empty state.
    pub fn empty(cx: &mut Context<Self>) -> Self {
        Self::new(cx, "")
    }

    /// The current value.
    pub fn value(&self) -> &str {
        &self.edit.text
    }

    /// The current selection (a sorted UTF-8 byte range).
    pub fn selected_range(&self) -> Range<usize> {
        self.edit.selection.clone()
    }

    /// The selected text.
    pub fn selected_text(&self) -> &str {
        self.edit.selected_text()
    }

    /// The caret offset (UTF-8 bytes).
    pub fn cursor_offset(&self) -> usize {
        self.edit.cursor()
    }

    /// The value split into characters (helper for [`crate::PinInput`]).
    pub fn chars(&self) -> Vec<char> {
        self.edit.text.chars().collect()
    }

    /// Replace the value programmatically. Does not run the change callback.
    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.edit = EditBuffer::new(value);
        self.marked_range = None;
        self.goal_x = None;
        self.password_revealed = false;
        cx.notify();
    }

    /// Clear the value programmatically. Does not run the change callback.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set_value("", cx);
    }

    /// Select the whole value.
    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        self.edit.select_all();
        self.goal_x = None;
        cx.notify();
    }

    /// Set the selection to a byte range.
    pub fn set_selection(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        let start = range.start.min(self.edit.text.len());
        let end = range.end.min(self.edit.text.len()).max(start);
        self.edit.selection = start..end;
        self.edit.reversed = false;
        self.goal_x = None;
        cx.notify();
    }

    /// Set the caret to a byte offset.
    pub fn set_cursor(&mut self, offset: usize, cx: &mut Context<Self>) {
        let offset = offset.min(self.edit.text.len());
        self.edit.move_to(offset);
        self.goal_x = None;
        cx.notify();
    }

    /// Set the text input filter (used by [`crate::PinInput`] and [`crate::NumberInput`]).
    pub fn set_filter(&mut self, filter: TextInputFilter) {
        self.config.filter = filter;
    }

    /// Focus the field.
    pub fn focus(&self, window: &mut Window) {
        self.focus_handle.focus(window);
    }

    /// Drop focus from the field.
    pub fn blur(&self, window: &mut Window) {
        if self.focus_handle.is_focused(window) {
            window.blur();
        }
    }

    /// Whether the field is focused.
    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus_handle.is_focused(window)
    }

    /// Whether the password value is currently revealed.
    pub fn password_revealed(&self) -> bool {
        self.password_revealed
    }

    /// Toggle the password mask.
    pub fn set_password_revealed(&mut self, revealed: bool, cx: &mut Context<Self>) {
        self.password_revealed = revealed;
        cx.notify();
    }

    fn set_config(&mut self, config: InputConfig, cx: &mut Context<Self>) {
        if self.config.filter != config.filter {
            cx.notify();
        }
        self.config = config;
    }

    fn set_callbacks(
        &mut self,
        on_change: Option<ChangeHandler>,
        on_submit: Option<SubmitHandler>,
        on_blur: Option<BlurHandler>,
    ) {
        self.on_change = on_change;
        self.on_submit = on_submit;
        self.on_blur = on_blur;
    }

    // -- display mapping (masking) ------------------------------------------------------------

    fn masked(&self) -> bool {
        self.config.password && !self.password_revealed
    }

    fn display_text(&self) -> SharedString {
        if self.masked() {
            MASK_CHAR.repeat(self.edit.text.chars().count()).into()
        } else {
            SharedString::from(self.edit.text.clone())
        }
    }

    /// Content byte offset → display byte offset.
    fn display_offset(&self, content_offset: usize) -> usize {
        if self.masked() {
            let chars = self.edit.text[..content_offset.min(self.edit.text.len())]
                .chars()
                .count();
            chars * MASK_CHAR.len()
        } else {
            content_offset
        }
    }

    fn display_range(&self, range: &Range<usize>) -> Range<usize> {
        self.display_offset(range.start)..self.display_offset(range.end)
    }

    /// Display byte offset → content byte offset.
    fn content_offset(&self, display_offset: usize) -> usize {
        if self.masked() {
            let chars = display_offset / MASK_CHAR.len();
            self.edit
                .text
                .char_indices()
                .nth(chars)
                .map(|(index, _)| index)
                .unwrap_or(self.edit.text.len())
        } else {
            display_offset.min(self.edit.text.len())
        }
    }

    // -- callbacks ---------------------------------------------------------------------------

    fn emit_change_cx(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(handler) = self.on_change.clone() {
            handler(&self.edit.text, window, cx);
        }
    }

    fn emit_submit_cx(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(handler) = self.on_submit.clone() {
            handler(&self.edit.text, window, cx);
        }
    }

    // -- editing -----------------------------------------------------------------------------

    fn editable(&self) -> bool {
        !self.config.disabled && !self.config.read_only
    }

    /// Replace `range` with `text` (already filtered by the caller when needed).
    fn splice(
        &mut self,
        text: &str,
        range: Range<usize>,
        selected_range: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let start = range.start.min(self.edit.text.len());
        let end = range.end.min(self.edit.text.len()).max(start);
        let mut next = String::with_capacity(self.edit.text.len() + text.len());
        next.push_str(&self.edit.text[..start]);
        next.push_str(text);
        next.push_str(&self.edit.text[end..]);
        if let Some(limit) = self.config.max_chars {
            let too_long = next.chars().count() > limit;
            if too_long {
                next = next.chars().take(limit).collect();
            }
        }
        if next == self.edit.text && selected_range.is_none() && !self.edit.has_selection() {
            return false;
        }
        self.edit.text = next;
        let caret = (start + text.len()).min(self.edit.text.len());
        self.edit.selection = match selected_range {
            Some(range) => {
                range.start.min(self.edit.text.len())..range.end.min(self.edit.text.len())
            }
            None => caret..caret,
        };
        self.edit.reversed = false;
        self.cursor_visible = true;
        self.goal_x = None;
        self.emit_change_cx(window, cx);
        cx.notify();
        true
    }

    fn insert_text(
        &mut self,
        text: &str,
        range: Range<usize>,
        selected_range: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.editable() {
            return false;
        }
        let filtered = filter_insert(self.config.filter, &self.edit.text, &range, text);
        if filtered.is_empty() && !self.edit.has_selection() {
            return false;
        }
        self.splice(&filtered, range, selected_range, window, cx)
    }

    fn backspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() {
            return;
        }
        if self.edit.delete_backward() {
            self.after_simple_edit(window, cx);
        }
    }

    fn delete_forward(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() {
            return;
        }
        if self.edit.delete_forward() {
            self.after_simple_edit(window, cx);
        }
    }

    fn delete_word_backward(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() {
            return;
        }
        if self.edit.delete_word_backward() {
            self.after_simple_edit(window, cx);
        }
    }

    fn after_simple_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        self.cursor_visible = true;
        self.goal_x = None;
        self.emit_change_cx(window, cx);
        cx.notify();
    }

    fn move_left(&mut self, cx: &mut Context<Self>) {
        self.goal_x = None;
        self.edit.move_left();
        cx.notify();
    }

    fn move_right(&mut self, cx: &mut Context<Self>) {
        self.goal_x = None;
        self.edit.move_right();
        cx.notify();
    }

    fn select_left(&mut self, cx: &mut Context<Self>) {
        self.goal_x = None;
        self.edit.select_left();
        cx.notify();
    }

    fn select_right(&mut self, cx: &mut Context<Self>) {
        self.goal_x = None;
        self.edit.select_right();
        cx.notify();
    }

    fn move_word_left(&mut self, cx: &mut Context<Self>) {
        self.goal_x = None;
        self.edit.move_word_left();
        cx.notify();
    }

    fn move_word_right(&mut self, cx: &mut Context<Self>) {
        self.goal_x = None;
        self.edit.move_word_right();
        cx.notify();
    }

    fn select_word_left(&mut self, cx: &mut Context<Self>) {
        self.goal_x = None;
        self.edit.select_word_left();
        cx.notify();
    }

    fn select_word_right(&mut self, cx: &mut Context<Self>) {
        self.goal_x = None;
        self.edit.select_word_right();
        cx.notify();
    }

    fn select_all_action(&mut self, cx: &mut Context<Self>) {
        self.goal_x = None;
        self.edit.select_all();
        cx.notify();
    }

    fn select_home(&mut self, cx: &mut Context<Self>) {
        let offset = self.visual_line_range(self.edit.cursor()).start;
        self.edit.select_to(offset);
        cx.notify();
    }

    fn select_end(&mut self, cx: &mut Context<Self>) {
        let offset = self.visual_line_range(self.edit.cursor()).end;
        self.edit.select_to(offset);
        cx.notify();
    }

    fn visual_line_range(&self, offset: usize) -> Range<usize> {
        match self.last_layout.as_ref() {
            Some(layout) => layout.visual_line_range(self.display_offset(offset)),
            None => self.edit.line_start(offset)..self.edit.line_end(offset),
        }
    }

    fn home(&mut self, cx: &mut Context<Self>) {
        self.goal_x = None;
        let offset = self.visual_line_range(self.edit.cursor()).start;
        self.edit.move_to(offset);
        cx.notify();
    }

    fn end(&mut self, cx: &mut Context<Self>) {
        self.goal_x = None;
        let offset = self.visual_line_range(self.edit.cursor()).end;
        self.edit.move_to(offset);
        cx.notify();
    }

    fn move_up(&mut self, select: bool, cx: &mut Context<Self>) {
        if !self.config.multiline {
            return;
        }
        let Some(layout) = self.last_layout.clone() else {
            return;
        };
        let display_cursor = self.display_offset(self.edit.cursor());
        let current = layout.cursor_point(display_cursor);
        let goal_x = self.goal_x.unwrap_or(current.x);
        let target = layout.index_for_point(point(goal_x, current.y - layout.line_height));
        let offset = self.content_offset(target);
        self.goal_x = Some(goal_x);
        if select {
            self.edit.select_to(offset);
        } else {
            self.edit.move_to(offset);
        }
        cx.notify();
    }

    fn move_down(&mut self, select: bool, cx: &mut Context<Self>) {
        if !self.config.multiline {
            return;
        }
        let Some(layout) = self.last_layout.clone() else {
            return;
        };
        let display_cursor = self.display_offset(self.edit.cursor());
        let current = layout.cursor_point(display_cursor);
        let goal_x = self.goal_x.unwrap_or(current.x);
        let target = layout.index_for_point(point(goal_x, current.y + layout.line_height));
        let offset = self.content_offset(target);
        self.goal_x = Some(goal_x);
        if select {
            self.edit.select_to(offset);
        } else {
            self.edit.move_to(offset);
        }
        cx.notify();
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.multiline {
            if self.editable() {
                self.insert_text("\n", self.edit.selection.clone(), None, window, cx);
            }
        } else {
            self.emit_submit_cx(window, cx);
        }
    }

    fn submit_anyway(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.emit_submit_cx(window, cx);
    }

    fn copy(&self, cx: &mut App) {
        if self.edit.has_selection() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.edit.selected_text().to_string(),
            ));
        }
    }

    fn cut(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() {
            return;
        }
        if self.edit.has_selection() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.edit.selected_text().to_string(),
            ));
            if self.edit.remove_selection() {
                self.after_simple_edit(window, cx);
            }
        }
    }

    fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() {
            return;
        }
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        let text = if self.config.multiline {
            text.replace("\r\n", "\n")
        } else {
            text.replace(['\n', '\r'], " ")
        };
        if text.is_empty() {
            return;
        }
        self.insert_text(&text, self.edit.selection.clone(), None, window, cx);
    }

    fn show_character_palette(&mut self, window: &mut Window) {
        window.show_character_palette();
    }

    /// Increment/decrement a numeric value (used by [`crate::NumberInput`]).
    pub fn step_by(
        &mut self,
        steps: i32,
        shift: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.editable() {
            return;
        }
        let Some(config) = self.config.number else {
            return;
        };
        let current = self
            .edit
            .text
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .unwrap_or(if steps >= 0 { config.min } else { config.max });
        let next = config.step_by(current, steps, shift);
        let formatted = format_number(next, config.allow_decimal);
        if formatted != self.edit.text {
            self.edit.text = formatted;
            let end = self.edit.text.len();
            self.edit.selection = end..end;
            self.edit.reversed = false;
            self.marked_range = None;
            self.cursor_visible = true;
            self.emit_change_cx(window, cx);
            cx.notify();
        }
    }

    /// Normalise the value on blur: numbers are clamped and formatted.
    fn commit_on_blur(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(config) = self.config.number
            && self.editable()
        {
            let parsed = self.edit.text.trim().parse::<f64>().ok();
            let next = match parsed {
                Some(value) if value.is_finite() => {
                    let clamped = value.clamp(config.min, config.max);
                    format_number(
                        format_step_precision(clamped, config.step),
                        config.allow_decimal,
                    )
                }
                _ => String::new(),
            };
            if next != self.edit.text {
                self.edit.text = next;
                let end = self.edit.text.len();
                self.edit.selection = end..end;
                self.edit.reversed = false;
                self.goal_x = None;
                self.emit_change_cx(window, cx);
            }
        }
        self.cursor_visible = true;
        if let Some(handler) = self.on_blur.clone() {
            handler(&self.edit.text, window, cx);
        }
        cx.notify();
    }

    fn clear_value(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() {
            return;
        }
        self.edit = EditBuffer::new("");
        self.marked_range = None;
        self.goal_x = None;
        self.cursor_visible = true;
        self.emit_change_cx(window, cx);
        self.focus_handle.focus(window);
        cx.notify();
    }

    // -- mouse interactions ------------------------------------------------------------------

    fn index_for_window_point(&self, position: Point<Pixels>) -> usize {
        let (Some(layout), Some(bounds)) = (self.last_layout.as_ref(), self.last_bounds.as_ref())
        else {
            return self.edit.cursor();
        };
        let local = point(
            position.x - (bounds.origin.x - self.scroll.x),
            position.y - (bounds.origin.y - self.scroll.y),
        );
        self.content_offset(layout.index_for_point(local))
    }

    fn focus_and_place_cursor(
        &mut self,
        position: Point<Pixels>,
        click_count: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.config.disabled {
            return;
        }
        self.focus_handle.focus(window);
        let offset = self.index_for_window_point(position);
        if click_count >= 3 {
            self.edit.select_all();
        } else if click_count == 2 {
            let range = word_range_at(&self.edit.text, offset);
            self.edit.selection = range;
            self.edit.reversed = false;
        } else {
            self.edit.move_to(offset);
        }
        self.goal_x = None;
        self.cursor_visible = true;
        cx.notify();
    }

    fn extend_selection_to(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let offset = self.index_for_window_point(position);
        self.edit.select_to(offset);
        self.goal_x = None;
        cx.notify();
    }

    // -- caret blink -------------------------------------------------------------------------

    fn sync_cursor_blink(&mut self, window: &Window, cx: &mut Context<Self>) {
        let focused = self.focus_handle.is_focused(window) && !self.config.disabled;
        if focused {
            if self.blink_task.is_none() {
                self.cursor_visible = true;
                self.blink_task = Some(cx.spawn(async move |this, cx| {
                    loop {
                        cx.background_executor()
                            .timer(Duration::from_millis(530))
                            .await;
                        let keep_going = this
                            .update(cx, |state, cx| {
                                if state.blink_task.is_none() {
                                    return false;
                                }
                                if state.edit.has_selection() {
                                    state.cursor_visible = false;
                                } else {
                                    state.cursor_visible = !state.cursor_visible;
                                }
                                cx.notify();
                                true
                            })
                            .unwrap_or(false);
                        if !keep_going {
                            break;
                        }
                    }
                }));
            }
        } else {
            self.blink_task = None;
            self.cursor_visible = true;
        }
    }
}

impl Focusable for TextInputState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for TextInputState {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = utf16_range_to_utf8(&self.edit.text, &range_utf16);
        actual_range.replace(utf8_range_to_utf16(&self.edit.text, &range));
        Some(self.edit.text[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        if ignore_disabled_input && self.config.disabled {
            return None;
        }
        Some(UTF16Selection {
            range: utf8_range_to_utf16(&self.edit.text, &self.edit.selection),
            reversed: self.edit.reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| utf8_range_to_utf16(&self.edit.text, range))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marked_range = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.editable() {
            return;
        }
        let range = match range_utf16 {
            Some(range) => utf16_range_to_utf8(&self.edit.text, &range),
            None => self
                .marked_range
                .clone()
                .unwrap_or_else(|| self.edit.selection.clone()),
        };
        self.insert_text(new_text, range, None, window, cx);
        self.marked_range = None;
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.editable() {
            return;
        }
        let range = match range_utf16 {
            Some(range) => utf16_range_to_utf8(&self.edit.text, &range),
            None => self
                .marked_range
                .clone()
                .unwrap_or_else(|| self.edit.selection.clone()),
        };
        let start = range.start;
        let selected_range = new_selected_range_utf16.map(|range| {
            let start_offset = utf16_offset_to_utf8(new_text, range.start);
            let end_offset = utf16_offset_to_utf8(new_text, range.end);
            start..start + end_offset.min(end_offset.max(start_offset)) - start_offset
        });
        self.insert_text(new_text, range, None, window, cx);
        if new_text.is_empty() {
            self.marked_range = None;
        } else {
            self.marked_range = Some(start..(start + new_text.len()).min(self.edit.text.len()));
        }
        if let Some(selected_range) = selected_range {
            let end = selected_range.end.min(self.edit.text.len());
            let start = selected_range.start.min(end);
            self.edit.selection = start..end;
            self.edit.reversed = false;
        }
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.last_layout.as_ref()?;
        let range = utf16_range_to_utf8(&self.edit.text, &range_utf16);
        let display = self.display_range(&range);
        let start = layout.cursor_point(display.start);
        let end = layout.cursor_point(display.end);
        let origin = point(
            element_bounds.origin.x - self.scroll.x,
            element_bounds.origin.y - self.scroll.y,
        );
        Some(Bounds::from_corners(
            point(origin.x + start.x, origin.y + start.y),
            point(
                origin.x
                    + if end.y == start.y {
                        end.x
                    } else {
                        layout.width
                    },
                origin.y + end.y + layout.line_height,
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let layout = self.last_layout.as_ref()?;
        let bounds = self.last_bounds.as_ref()?;
        let origin = point(
            bounds.origin.x - self.scroll.x,
            bounds.origin.y - self.scroll.y,
        );
        let local = point(position.x - origin.x, position.y - origin.y);
        let display = layout.index_for_point(local);
        Some(utf8_offset_to_utf16(
            &self.edit.text,
            self.content_offset(display),
        ))
    }
}

/// Convert a UTF-16 offset into a UTF-8 byte offset.
fn utf16_offset_to_utf8(text: &str, offset_utf16: usize) -> usize {
    let mut utf16 = 0usize;
    for (index, c) in text.char_indices() {
        if utf16 >= offset_utf16 {
            return index;
        }
        utf16 += c.len_utf16();
    }
    text.len()
}

/// Convert a UTF-16 range into a UTF-8 byte range.
fn utf16_range_to_utf8(text: &str, range: &Range<usize>) -> Range<usize> {
    utf16_offset_to_utf8(text, range.start)..utf16_offset_to_utf8(text, range.end)
}

/// Convert a UTF-8 byte offset into a UTF-16 offset.
fn utf8_offset_to_utf16(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())].encode_utf16().count()
}

/// Convert a UTF-8 byte range into a UTF-16 range.
fn utf8_range_to_utf16(text: &str, range: &Range<usize>) -> Range<usize> {
    utf8_offset_to_utf16(text, range.start)..utf8_offset_to_utf16(text, range.end)
}

// ---------------------------------------------------------------------------------------------
// The text element: shaping, painting, IME input, mouse selection and scrolling
// ---------------------------------------------------------------------------------------------

fn text_runs(
    config: &InputConfig,
    color: Hsla,
    marked: Option<Range<usize>>,
    len: usize,
) -> Vec<TextRun> {
    let mut font = gpui::font(config.font_family.clone());
    font.weight = config.font_weight;
    let base = TextRun {
        len,
        font,
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    match marked {
        Some(marked) if !marked.is_empty() => {
            let ranges = [
                (0, marked.start, None),
                (
                    marked.start,
                    marked.end,
                    Some(UnderlineStyle {
                        color: Some(color),
                        thickness: px(1.0),
                        wavy: false,
                    }),
                ),
                (marked.end, len, None),
            ];
            ranges
                .into_iter()
                .filter(|(start, end, _)| end > start)
                .map(|(start, end, underline)| TextRun {
                    len: end - start,
                    underline,
                    ..base.clone()
                })
                .collect()
        }
        _ => vec![base],
    }
}

struct InputElement {
    state: Entity<TextInputState>,
    config: InputConfig,
}

struct PrepaintState {
    layout: TextLayout,
    origin: Point<Pixels>,
    clip: Bounds<Pixels>,
    selection: Vec<PaintQuad>,
    cursor: Option<PaintQuad>,
}

impl IntoElement for InputElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl InputElement {
    fn shape(&self, window: &mut Window, cx: &App, width: Pixels) -> TextLayout {
        let state = self.state.read(cx);
        let display = state.display_text();
        let placeholder = display.is_empty();
        let (text, color) = if placeholder {
            (
                self.config.placeholder.clone(),
                self.config.placeholder_color,
            )
        } else {
            (display, self.config.text_color)
        };
        let marked = if placeholder {
            None
        } else {
            state
                .marked_range
                .as_ref()
                .map(|range| state.display_range(range))
        };
        let runs = text_runs(&self.config, color, marked, text.len());
        let line_height = self.config.line_height;
        let wrapped = window
            .text_system()
            .shape_text(
                text,
                self.config.font_size,
                &runs,
                if self.config.multiline {
                    Some(width)
                } else {
                    None
                },
                None,
            )
            .unwrap_or_default();
        TextLayout::from_wrapped(wrapped, line_height, width)
    }
}

impl Element for InputElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        if self.config.multiline && self.config.rows.is_none() {
            style.size.height = gpui::auto();
            let state = self.state.clone();
            let config = self.config.clone();
            let layout_id = window.request_measured_layout(
                style,
                move |known_dimensions, available_space, window, cx| {
                    let width = known_dimensions
                        .width
                        .unwrap_or(match available_space.width {
                            AvailableSpace::Definite(width) => width,
                            AvailableSpace::MinContent | AvailableSpace::MaxContent => px(0.0),
                        });
                    let mut rows = config.min_rows.max(1);
                    if width > px(0.0) {
                        let element = InputElement {
                            state: state.clone(),
                            config: config.clone(),
                        };
                        rows = rows.max(element.shape(window, cx, width).total_visual_lines());
                    }
                    if let Some(max_rows) = config.max_rows {
                        rows = rows.min(max_rows.max(1));
                    }
                    size(width, config.line_height * rows.max(1) as f32)
                },
            );
            return (layout_id, ());
        }
        style.size.height = if let Some(rows) = self.config.rows {
            self.config.line_height * rows.max(1) as f32
        } else {
            self.config.line_height
        }
        .into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let layout = self.shape(window, cx, bounds.size.width);
        let (
            content_cursor,
            display_selection,
            stored_scroll,
            focused,
            has_selection,
            cursor_visible,
        ) = {
            let state = self.state.read(cx);
            (
                state.display_offset(state.edit.cursor()),
                state.display_range(&state.edit.selection),
                state.scroll,
                state.focus_handle.is_focused(window) && !state.config.disabled,
                state.edit.has_selection(),
                state.cursor_visible,
            )
        };
        let cursor_point = layout.cursor_point(content_cursor);
        let visible_height = if self.config.multiline {
            bounds.size.height
        } else {
            self.config.line_height
        };
        let mut scroll_x = px(0.0);
        let mut scroll_y = px(0.0);
        if self.config.multiline {
            scroll_y = stored_scroll.y.max(px(0.0));
            if cursor_point.y < scroll_y {
                scroll_y = cursor_point.y;
            } else if cursor_point.y + self.config.line_height > scroll_y + visible_height {
                scroll_y = cursor_point.y + self.config.line_height - visible_height;
            }
            let max_scroll = (layout.height() - visible_height).max(px(0.0));
            scroll_y = scroll_y.clamp(px(0.0), max_scroll);
        } else {
            if cursor_point.x > bounds.size.width {
                scroll_x = cursor_point.x - bounds.size.width + px(2.0);
            }
            let max_scroll = (layout.width - bounds.size.width + px(2.0)).max(px(0.0));
            scroll_x = scroll_x.clamp(px(0.0), max_scroll);
        }
        let scroll = point(scroll_x, scroll_y);
        let origin = point(bounds.origin.x - scroll.x, bounds.origin.y - scroll.y);

        let selection = layout
            .selection_quads(display_selection)
            .into_iter()
            .map(|quad| {
                fill(
                    Bounds::new(
                        point(quad.origin.x + origin.x, quad.origin.y + origin.y),
                        size(quad.size.width, quad.size.height - px(1.0)),
                    ),
                    self.config.selection_color,
                )
            })
            .collect();

        let cursor = if focused && !has_selection && cursor_visible {
            Some(fill(
                Bounds::new(
                    point(
                        cursor_point.x + origin.x,
                        cursor_point.y + origin.y + px(1.0),
                    ),
                    size(px(1.5), self.config.line_height - px(2.0)),
                ),
                self.config.cursor_color,
            ))
        } else {
            None
        };

        self.state.update(cx, |state, _cx| {
            state.last_layout = Some(layout.clone());
            state.last_bounds = Some(bounds);
            state.scroll = scroll;
        });

        PrepaintState {
            layout,
            origin,
            clip: bounds,
            selection,
            cursor,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.state.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.state.clone()),
            cx,
        );

        // Extend the selection while the left mouse button is held, including outside the field.
        let state = self.state.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _window, cx| {
            if phase != DispatchPhase::Bubble || !event.dragging() {
                return;
            }
            if !state.read(cx).selecting {
                return;
            }
            state.update(cx, |state, cx| {
                state.extend_selection_to(event.position, cx)
            });
        });
        let state = self.state.clone();
        window.on_mouse_event(move |_: &MouseUpEvent, phase, _window, cx| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            if state.read(cx).selecting {
                state.update(cx, |state, _cx| state.selecting = false);
            }
        });

        // Scroll a multiline field with the wheel while the pointer is over it.
        if self.config.multiline {
            let state = self.state.clone();
            let clip = prepaint.clip;
            window.on_mouse_event(move |event: &ScrollWheelEvent, phase, _window, cx| {
                if phase != DispatchPhase::Bubble || !clip.contains(&event.position) {
                    return;
                }
                let delta = match event.delta {
                    ScrollDelta::Pixels(delta) => delta.y / px(1.0),
                    ScrollDelta::Lines(delta) => delta.y * 18.0,
                };
                state.update(cx, |state, cx| {
                    state.scroll.y = (state.scroll.y - px(delta)).max(px(0.0));
                    cx.notify();
                });
            });
        }

        let prepaint = std::mem::replace(
            prepaint,
            PrepaintState {
                layout: TextLayout::default(),
                origin: Point::default(),
                clip: Bounds::default(),
                selection: Vec::new(),
                cursor: None,
            },
        );

        window.paint_layer(prepaint.clip, |window| {
            for quad in prepaint.selection {
                window.paint_quad(quad);
            }
            let mut top = prepaint.origin.y;
            for paragraph in &prepaint.layout.paragraphs {
                let origin = point(prepaint.origin.x, top);
                let _ = paragraph.shaped.paint(
                    origin,
                    prepaint.layout.line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                top = top + prepaint.layout.line_height * paragraph.visual.len() as f32;
            }
            if let Some(cursor) = prepaint.cursor {
                window.paint_quad(cursor);
            }
        });
    }
}

impl Render for TextInputState {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_cursor_blink(window, cx);
        if self.blur_subscription.is_none() {
            let handle = self.focus_handle.clone();
            self.blur_subscription = Some(cx.on_blur(&handle, window, |state, window, cx| {
                state.commit_on_blur(window, cx);
            }));
        }

        let config = self.config.clone();
        let has_value = !self.edit.text.is_empty();
        let masked = self.masked();
        let theme = cx.theme().clone();
        let entity = cx.entity();

        let mut root = div()
            .key_context("TextInput")
            .track_focus(&self.focus_handle)
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .pl(config.padding_start)
            .pr(config.padding_end)
            .when(!config.multiline, |element| element.h_full())
            .when(config.multiline, |element| element.items_start());

        root = root.child(div().flex_1().min_w_0().child(InputElement {
            state: entity.clone(),
            config: config.clone(),
        }));

        if config.clearable && has_value && !config.disabled && !config.read_only {
            let state = entity.clone();
            let id = ElementId::Name(format!("{}-clear", config.id).into());
            let side = config.size.action_side();
            let hover_color = theme.color.text_primary;
            let base_color = theme.color.text_hint;
            let radius = config.size.action_radius(&theme);
            root = root.child(
                div()
                    .id(id)
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .w(side)
                    .h(side)
                    .mr(config.size.clear_margin_end())
                    .rounded(radius)
                    .cursor_pointer()
                    .text_color(base_color)
                    .hover(move |style| style.text_color(hover_color))
                    .child(
                        Icon::new(IconName::Xmark)
                            .size(config.size.action_icon_size())
                            .color(base_color),
                    )
                    .on_click(move |_event, window, cx| {
                        state.update(cx, |state, cx| state.clear_value(window, cx));
                    }),
            );
        }

        if config.reveal_button {
            let state = entity.clone();
            let id = ElementId::Name(format!("{}-reveal", config.id).into());
            let side = config.size.action_side();
            let radius = config.size.action_radius(&theme);
            let icon_size = config.size.action_icon_size();
            let icon = if masked {
                IconName::Eye
            } else {
                IconName::EyeSlash
            };
            let base_color = theme.color.text_secondary;
            let hover_color = theme.color.text_primary;
            let hover_background = theme.color.base_simple_hover;
            root = root.child(
                div()
                    .id(id)
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .w(side)
                    .h(side)
                    .rounded(radius)
                    .cursor_pointer()
                    .text_color(base_color)
                    .hover(move |style| style.text_color(hover_color).bg(hover_background))
                    .child(Icon::new(icon).size(icon_size).color(base_color))
                    .on_click(move |_event, _window, cx| {
                        state.update(cx, |state, cx| {
                            let revealed = state.password_revealed;
                            state.set_password_revealed(!revealed, cx);
                        });
                    }),
            );
        }

        root.on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_action(cx.listener(Self::on_backspace))
            .on_action(cx.listener(Self::on_delete))
            .on_action(cx.listener(Self::on_left))
            .on_action(cx.listener(Self::on_right))
            .on_action(cx.listener(Self::on_select_left))
            .on_action(cx.listener(Self::on_select_right))
            .on_action(cx.listener(Self::on_select_all))
            .on_action(cx.listener(Self::on_home))
            .on_action(cx.listener(Self::on_end))
            .on_action(cx.listener(Self::on_select_home))
            .on_action(cx.listener(Self::on_select_end))
            .on_action(cx.listener(Self::on_word_left))
            .on_action(cx.listener(Self::on_word_right))
            .on_action(cx.listener(Self::on_select_word_left))
            .on_action(cx.listener(Self::on_select_word_right))
            .on_action(cx.listener(Self::on_delete_word_backward))
            .on_action(cx.listener(Self::on_up))
            .on_action(cx.listener(Self::on_down))
            .on_action(cx.listener(Self::on_select_up))
            .on_action(cx.listener(Self::on_select_down))
            .on_action(cx.listener(Self::on_submit))
            .on_action(cx.listener(Self::on_submit_anyway))
            .on_action(cx.listener(Self::on_paste))
            .on_action(cx.listener(Self::on_cut))
            .on_action(cx.listener(Self::on_copy))
            .on_action(cx.listener(Self::on_show_character_palette))
    }
}

// Action handlers.
impl TextInputState {
    fn on_backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        self.backspace(window, cx);
    }

    fn on_delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        self.delete_forward(window, cx);
    }

    fn on_left(&mut self, _: &Left, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_left(cx);
    }

    fn on_right(&mut self, _: &Right, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_right(cx);
    }

    fn on_select_left(&mut self, _: &SelectLeft, _window: &mut Window, cx: &mut Context<Self>) {
        self.select_left(cx);
    }

    fn on_select_right(&mut self, _: &SelectRight, _window: &mut Window, cx: &mut Context<Self>) {
        self.select_right(cx);
    }

    fn on_select_all(&mut self, _: &SelectAll, _window: &mut Window, cx: &mut Context<Self>) {
        self.select_all_action(cx);
    }

    fn on_home(&mut self, _: &Home, _window: &mut Window, cx: &mut Context<Self>) {
        self.home(cx);
    }

    fn on_end(&mut self, _: &End, _window: &mut Window, cx: &mut Context<Self>) {
        self.end(cx);
    }

    fn on_select_home(&mut self, _: &SelectHome, _window: &mut Window, cx: &mut Context<Self>) {
        self.select_home(cx);
    }

    fn on_select_end(&mut self, _: &SelectEnd, _window: &mut Window, cx: &mut Context<Self>) {
        self.select_end(cx);
    }

    fn on_word_left(&mut self, _: &WordLeft, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_word_left(cx);
    }

    fn on_word_right(&mut self, _: &WordRight, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_word_right(cx);
    }

    fn on_select_word_left(
        &mut self,
        _: &SelectWordLeft,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_word_left(cx);
    }

    fn on_select_word_right(
        &mut self,
        _: &SelectWordRight,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_word_right(cx);
    }

    fn on_delete_word_backward(
        &mut self,
        _: &DeleteWordBackward,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.delete_word_backward(window, cx);
    }

    fn on_up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.number.is_some() {
            self.step_by(1, false, window, cx);
        } else {
            self.move_up(false, cx);
        }
    }

    fn on_down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.number.is_some() {
            self.step_by(-1, false, window, cx);
        } else {
            self.move_down(false, cx);
        }
    }

    fn on_select_up(&mut self, _: &SelectUp, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_up(true, cx);
    }

    fn on_select_down(&mut self, _: &SelectDown, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_down(true, cx);
    }

    fn on_submit(&mut self, _: &Submit, window: &mut Window, cx: &mut Context<Self>) {
        self.submit(window, cx);
    }

    fn on_submit_anyway(&mut self, _: &SubmitAnyway, window: &mut Window, cx: &mut Context<Self>) {
        self.submit_anyway(window, cx);
    }

    fn on_paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        self.paste(window, cx);
    }

    fn on_cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        self.cut(window, cx);
    }

    fn on_copy(&mut self, _: &Copy, _window: &mut Window, cx: &mut Context<Self>) {
        self.copy(cx);
    }

    fn on_show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        self.show_character_palette(window);
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.button != MouseButton::Left {
            return;
        }
        self.selecting = true;
        self.focus_and_place_cursor(event.position, event.click_count, window, cx);
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.selecting && event.dragging() {
            self.extend_selection_to(event.position, cx);
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, _cx: &mut Context<Self>) {
        self.selecting = false;
    }
}

// ---------------------------------------------------------------------------------------------
// Builders
// ---------------------------------------------------------------------------------------------

/// Shared visual + behavioural properties of the input family.
#[derive(Default)]
pub(crate) struct InputProps {
    id: SharedString,
    state: Option<Entity<TextInputState>>,
    placeholder: SharedString,
    label: Option<SharedString>,
    size: TextInputSize,
    view: TextInputView,
    pin: TextInputPin,
    disabled: bool,
    read_only: bool,
    invalid: bool,
    error_message: Option<SharedString>,
    hint: Option<SharedString>,
    clearable: bool,
    password: bool,
    reveal_button: bool,
    multiline: bool,
    rows: Option<usize>,
    min_rows: Option<usize>,
    max_rows: Option<usize>,
    start_content: Option<AnyElement>,
    end_content: Option<AnyElement>,
    on_change: Option<ChangeHandler>,
    on_submit: Option<SubmitHandler>,
    on_blur: Option<BlurHandler>,
    filter: TextInputFilter,
    max_chars: Option<usize>,
    number: Option<NumberConfig>,
}

impl std::fmt::Debug for InputProps {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("InputProps")
            .field("id", &self.id)
            .field("size", &self.size)
            .field("multiline", &self.multiline)
            .finish_non_exhaustive()
    }
}

impl InputProps {
    pub(crate) fn new(id: impl Into<SharedString>, state: Entity<TextInputState>) -> Self {
        Self {
            id: id.into(),
            state: Some(state),
            size: TextInputSize::M,
            ..Default::default()
        }
    }

    fn state(&self) -> &Entity<TextInputState> {
        self.state.as_ref().expect("input state")
    }

    fn is_multiline(&self) -> bool {
        self.multiline
    }

    fn config(&self, theme: &Theme) -> InputConfig {
        let metrics = self.size.text_metrics(theme);
        let text_color: Hsla = if self.disabled {
            theme.color.text_hint.into()
        } else {
            theme.color.text_primary.into()
        };
        let padding_inline = self.size.padding_inline();
        let mut padding_start = padding_inline;
        let mut padding_end = padding_inline;
        if self.view == TextInputView::Clear {
            padding_start = px(0.0);
            padding_end = px(0.0);
        }
        if self.label.is_some() {
            padding_start = px(0.0);
        }
        if self.start_content.is_some() {
            padding_start = padding_start + px(2.0);
        }
        if self.end_content.is_some() {
            padding_end = padding_end + px(2.0);
        }
        InputConfig {
            id: self.id.clone(),
            placeholder: self.placeholder.clone(),
            font_family: theme.font_sans.into(),
            font_size: metrics.font_size,
            line_height: metrics.line_height,
            font_weight: metrics.font_weight,
            text_color,
            placeholder_color: theme.color.text_hint.into(),
            selection_color: theme.color.base_selection.into(),
            cursor_color: text_color,
            multiline: self.is_multiline(),
            rows: self.rows,
            min_rows: self.min_rows.unwrap_or(1).max(1),
            max_rows: self.max_rows,
            padding_start,
            padding_end,
            password: self.password,
            disabled: self.disabled,
            read_only: self.read_only,
            size: self.size,
            clearable: self.clearable,
            reveal_button: self.reveal_button,
            filter: self.filter,
            max_chars: self.max_chars,
            number: self.number,
        }
    }

    fn install(&self, cx: &mut App) {
        let config = self.config(cx.theme());
        let state = self.state().clone();
        let on_change = self.on_change.clone();
        let on_submit = self.on_submit.clone();
        let on_blur = self.on_blur.clone();
        state.update(cx, |state, cx| {
            state.set_config(config, cx);
            state.set_callbacks(on_change, on_submit, on_blur);
        });
    }

    pub(crate) fn render(mut self, _window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = cx.theme().clone();
        self.install(cx);

        let state = self.state().clone();
        let size = self.size;
        let view = self.view;
        let invalid = self.invalid;
        let is_multiline = self.is_multiline();
        let has_label = self.label.is_some();
        let has_start_content = self.start_content.is_some();
        let has_end_content = self.end_content.is_some();

        let (corners, remove_left, remove_right) = if view == TextInputView::Clear {
            (CornerRadii::none(), true, true)
        } else {
            self.pin.corners(size, &theme)
        };
        let transparent = Hsla::transparent_black();
        let border_color: Hsla = if self.disabled {
            transparent
        } else if invalid {
            theme.color.line_danger.into()
        } else {
            theme.color.line_generic.into()
        };
        let border_hover: Hsla = if self.disabled || invalid {
            border_color
        } else {
            theme.color.line_generic_hover.into()
        };
        let border_focus: Hsla = if self.disabled {
            border_color
        } else if invalid {
            theme.color.line_danger.into()
        } else {
            theme.color.line_generic_active.into()
        };
        let background: Hsla = if self.disabled {
            theme.color.base_generic_accent_disabled.into()
        } else {
            transparent
        };
        let ring_color: Hsla = if invalid {
            theme.color.line_danger.into()
        } else {
            theme.color.line_focus.into()
        };
        let focus_ring = vec![BoxShadow {
            color: ring_color,
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(2.0),
        }];

        let mut content = div()
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .border_1()
            .border_color(border_color)
            .bg(background)
            .corners(corners)
            .when(!self.disabled, |element| {
                element
                    .hover(move |style| style.border_color(border_hover))
                    .in_focus(move |style| {
                        style.border_color(border_focus).shadow(focus_ring.clone())
                    })
            })
            .when(remove_left, |element| element.border_l_0())
            .when(remove_right, |element| element.border_r_0());

        if view == TextInputView::Clear {
            if invalid {
                content = content.border_b_1().border_color(theme.color.line_danger);
            }
        } else if is_multiline {
            content = content.min_h(size.content_height());
        } else {
            content = content.h(size.content_height());
        }

        if let Some(label) = self.label.clone() {
            let metrics = size.label_metrics(&theme);
            let label_color: Hsla = if self.disabled {
                theme.color.text_hint.into()
            } else {
                theme.color.text_primary.into()
            };
            content = content.child(
                div()
                    .flex_shrink_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .max_w(relative(0.5))
                    .pl(size.label_padding_start())
                    .pr(px(4.0))
                    .text_metrics(metrics, &theme)
                    .text_color(label_color)
                    .child(label),
            );
        }

        if let Some(start) = self.start_content.take() {
            content = content.child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .pl(size.additional_content_padding())
                    .child(start),
            );
        }

        let mut state_wrapper = div().flex_1().min_w_0().child(state.clone());
        if !is_multiline {
            state_wrapper = state_wrapper.h_full();
        }
        content = content.child(state_wrapper);
        if is_multiline {
            let padding_block = size.padding_block(&theme);
            content = content.py(padding_block);
        }

        if let Some(end) = self.end_content.take() {
            content = content.child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .pr(size.additional_content_padding())
                    .child(end),
            );
        }

        let _ = (has_label, has_start_content, has_end_content);
        let mut root = div().w_full().flex().flex_col().child(content);

        if (invalid && self.error_message.is_some()) || self.hint.is_some() {
            let mut additional = div().flex().flex_row().justify_between().w_full();
            if invalid && let Some(message) = self.error_message.clone() {
                additional = additional.child(
                    div().mt(px(2.0)).child(
                        Text::new(message)
                            .variant(TextVariant::Body1)
                            .color(TextColor::Danger),
                    ),
                );
            }
            if let Some(hint) = self.hint.clone() {
                additional = additional.child(
                    div().ml(gpui::auto()).mt(px(2.0)).child(
                        Text::new(hint)
                            .variant(TextVariant::Body1)
                            .color(TextColor::Secondary),
                    ),
                );
            }
            root = root.child(additional);
        }

        let _ = state;
        root.into_any_element()
    }
}

macro_rules! input_builder_methods {
    () => {
        /// The placeholder shown while the field is empty.
        pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
            self.props.placeholder = placeholder.into();
            self
        }

        /// An inline label rendered before the value (Gravity `label`).
        pub fn label(mut self, label: impl Into<SharedString>) -> Self {
            self.props.label = Some(label.into());
            self
        }

        /// The control size.
        pub fn size(mut self, size: TextInputSize) -> Self {
            self.props.size = size;
            self
        }

        /// The border view.
        pub fn view(mut self, view: TextInputView) -> Self {
            self.props.view = view;
            self
        }

        /// The corner treatment.
        pub fn pin(mut self, pin: TextInputPin) -> Self {
            self.props.pin = pin;
            self
        }

        /// Disabled state: no editing, Gravity's disabled background and hint text.
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.props.disabled = disabled;
            self
        }

        /// Read-only state: the value can be selected and copied but not edited.
        pub fn read_only(mut self, read_only: bool) -> Self {
            self.props.read_only = read_only;
            self
        }

        /// Marks the field as invalid (Gravity `validationState="invalid"`) without a message.
        pub fn invalid(mut self, invalid: bool) -> Self {
            self.props.invalid = invalid;
            self
        }

        /// Marks the field as invalid and shows the message below it.
        pub fn error(mut self, message: impl Into<SharedString>) -> Self {
            self.props.invalid = true;
            self.props.error_message = Some(message.into());
            self
        }

        /// Note/help text rendered below the field (Gravity `note`).
        pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
            self.props.hint = Some(hint.into());
            self
        }

        /// Shows the clear (×) button while the field has a value (Gravity `hasClear`).
        pub fn clearable(mut self, clearable: bool) -> Self {
            self.props.clearable = clearable;
            self
        }

        /// A node rendered before the label and the control (Gravity `startContent`).
        pub fn start_content(mut self, content: impl IntoElement) -> Self {
            self.props.start_content = Some(content.into_any_element());
            self
        }

        /// A node rendered after the control (Gravity `endContent`).
        pub fn end_content(mut self, content: impl IntoElement) -> Self {
            self.props.end_content = Some(content.into_any_element());
            self
        }

        /// Called whenever the user changes the value.
        pub fn on_change(
            mut self,
            handler: impl Fn(&str, &mut Window, &mut App) + 'static,
        ) -> Self {
            self.props.on_change = Some(Rc::new(handler));
            self
        }

        /// Called when the user presses Enter (single line) or submits the field.
        pub fn on_submit(
            mut self,
            handler: impl Fn(&str, &mut Window, &mut App) + 'static,
        ) -> Self {
            self.props.on_submit = Some(Rc::new(handler));
            self
        }
    };
}

macro_rules! input_builder {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(IntoElement)]
        pub struct $name {
            props: InputProps,
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter
                    .debug_struct(stringify!($name))
                    .field("id", &self.props.id)
                    .finish_non_exhaustive()
            }
        }

        impl $name {
            input_builder_methods!();
        }

        impl RenderOnce for $name {
            fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
                self.props.render(window, cx)
            }
        }
    };
}

input_builder!(
    TextInput,
    "A single-line text field.\n\nPorted from Gravity's `TextInput` (`controls/TextInput`). The editing state is a\n[`TextInputState`] entity created by the app, so the value can be read or set at any time."
);

impl TextInput {
    /// A text field with the given id (used for focus and element ids) and editing state.
    pub fn new(id: impl Into<SharedString>, state: Entity<TextInputState>) -> Self {
        Self {
            props: InputProps::new(id, state),
        }
    }

    /// Filter inserted text (used by [`crate::NumberInput`] and [`crate::PinInput`]).
    pub(crate) fn filter(mut self, filter: TextInputFilter) -> Self {
        self.props.filter = filter;
        self
    }

    /// Numeric stepping/clamping behaviour (used by [`crate::NumberInput`]).
    pub(crate) fn number_config(mut self, config: NumberConfig) -> Self {
        self.props.number = Some(config);
        self
    }

    /// Limit the number of characters (used by [`crate::PinInput`]).
    pub(crate) fn max_chars(mut self, max_chars: usize) -> Self {
        self.props.max_chars = Some(max_chars.max(1));
        self
    }
}

input_builder!(
    TextArea,
    "A multi-line text field.\n\nPorted from Gravity's `TextArea` (`controls/TextArea`). By default the height grows with\nthe content (`min_rows`/`max_rows`); pass `rows` for a fixed number of lines."
);

impl TextArea {
    /// A text area with the given id and editing state.
    pub fn new(id: impl Into<SharedString>, state: Entity<TextInputState>) -> Self {
        let mut props = InputProps::new(id, state);
        props.multiline = true;
        Self { props }
    }

    /// A fixed number of visible rows (disables auto-grow).
    pub fn rows(mut self, rows: usize) -> Self {
        self.props.rows = Some(rows.max(1));
        self
    }

    /// The minimum number of visible rows when auto-growing (default 1).
    pub fn min_rows(mut self, rows: usize) -> Self {
        self.props.min_rows = Some(rows.max(1));
        self
    }

    /// The maximum number of visible rows when auto-growing; the text scrolls inside after that.
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.props.max_rows = Some(rows.max(1));
        self
    }
}

input_builder!(
    PasswordInput,
    "A password field with a reveal (eye) toggle.\n\nPorted from Gravity's `PasswordInput` (`controls/PasswordInput`). The reveal state lives in the\n[`TextInputState`], so it also controls the mask used by the editing element."
);

impl PasswordInput {
    /// A password field with the given id and editing state.
    pub fn new(id: impl Into<SharedString>, state: Entity<TextInputState>) -> Self {
        let mut props = InputProps::new(id, state);
        props.password = true;
        props.reveal_button = true;
        Self { props }
    }

    /// Hide the reveal (eye) toggle (Gravity's `hideRevealButton`).
    pub fn hide_reveal_button(mut self) -> Self {
        self.props.reveal_button = false;
        self
    }
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn buffer(text: &str) -> EditBuffer {
        EditBuffer::new(text)
    }

    #[test]
    fn grapheme_boundaries_keep_combining_marks() {
        let text = "e\u{0301}x";
        assert_eq!(grapheme_boundaries(text), vec![0, 3, 4]);
        assert_eq!(previous_boundary(text, 4), 3);
        assert_eq!(next_boundary(text, 3), 4);
    }

    #[test]
    fn grapheme_boundaries_keep_zwj_emoji_together() {
        let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
        let text = format!("a{family}b");
        let boundaries = grapheme_boundaries(&text);
        let family_end = 1 + family.len();
        assert!(boundaries.contains(&1));
        assert!(boundaries.contains(&family_end));
        assert_eq!(previous_boundary(&text, family_end), 1);
        assert_eq!(next_boundary(&text, 1), family_end);
    }

    #[test]
    fn grapheme_boundaries_keep_flags_together() {
        let flag = "\u{1F1FA}\u{1F1F8}";
        let text = format!("a{flag}");
        assert_eq!(grapheme_boundaries(&text), vec![0, 1, 9]);
    }

    #[test]
    fn insert_and_delete() {
        let mut edit = buffer("hello");
        assert!(edit.insert("!"));
        assert_eq!(edit.text, "hello!");
        assert_eq!(edit.cursor(), 6);
        assert!(edit.delete_backward());
        assert_eq!(edit.text, "hello");
        assert!(!edit.delete_forward());
        edit.move_to(0);
        assert!(edit.delete_forward());
        assert_eq!(edit.text, "ello");
    }

    #[test]
    fn selection_replacement() {
        let mut edit = buffer("hello world");
        edit.selection = 6..11;
        assert!(edit.insert("there"));
        assert_eq!(edit.text, "hello there");
        assert_eq!(edit.cursor(), 11);
    }

    #[test]
    fn select_all_and_delete() {
        let mut edit = buffer("abc");
        edit.select_all();
        assert!(edit.delete_backward());
        assert_eq!(edit.text, "");
        assert_eq!(edit.cursor(), 0);
    }

    #[test]
    fn caret_movement_and_selection() {
        let mut edit = buffer("abc");
        edit.move_to(1);
        edit.move_right();
        assert_eq!(edit.cursor(), 2);
        edit.select_left();
        assert_eq!(edit.selection, 1..2);
        assert_eq!(edit.selected_text(), "b");
        edit.move_left();
        assert_eq!(edit.cursor(), 1);
        edit.move_right();
        assert_eq!(edit.cursor(), 2);
    }

    #[test]
    fn word_movement() {
        let mut edit = buffer("hello big world");
        edit.move_to(15);
        edit.move_word_left();
        assert_eq!(edit.cursor(), 10);
        edit.move_word_right();
        assert_eq!(edit.cursor(), 15);
        edit.move_to(0);
        edit.move_word_right();
        assert_eq!(edit.cursor(), 5);
    }

    #[test]
    fn word_range_at_selects_the_word() {
        assert_eq!(word_range_at("hello world", 7), 6..11);
        assert_eq!(word_range_at("hello world", 3), 0..5);
        assert_eq!(word_range_at("a   b", 2), 1..4);
    }

    #[test]
    fn line_start_and_end() {
        let mut edit = buffer("one\ntwo\nthree");
        edit.move_to(5);
        assert_eq!(edit.line_start(5), 4);
        assert_eq!(edit.line_end(5), 7);
    }

    #[test]
    fn filter_digits_and_alphanumerics() {
        assert_eq!(
            filter_insert(TextInputFilter::Digits, "", &(0..0), "a1b2"),
            "12"
        );
        assert_eq!(
            filter_insert(TextInputFilter::Alphanumeric, "", &(0..0), "a-1_b2"),
            "a1b2"
        );
    }

    #[test]
    fn filter_numbers() {
        let integer = TextInputFilter::Number {
            allow_decimal: false,
        };
        assert_eq!(filter_insert(integer, "", &(0..0), "12a"), "12");
        assert_eq!(filter_insert(integer, "", &(0..0), "-"), "-");
        assert_eq!(filter_insert(integer, "", &(0..0), "1.2"), "1");
        let decimal = TextInputFilter::Number {
            allow_decimal: true,
        };
        assert_eq!(filter_insert(decimal, "", &(0..0), "1.25"), "1.25");
        assert_eq!(filter_insert(decimal, "1.2", &(3..3), "3"), "3");
        assert_eq!(filter_insert(decimal, "", &(0..0), "-$123.45k"), "-123.45");
    }

    #[test]
    fn number_helpers() {
        assert_eq!(extract_number("$1,234.5", true), Some("1234.5".to_string()));
        assert_eq!(format_number(5.0, false), "5");
        assert_eq!(format_number(1.5, true), "1.5");
        let config = NumberConfig {
            min: 0.0,
            max: 10.0,
            step: 2.0,
            shift_multiplier: 10.0,
            allow_decimal: false,
        };
        assert_eq!(config.step_by(8.0, 1, false), 10.0);
        assert_eq!(config.step_by(0.0, -1, false), 0.0);
        assert_eq!(config.step_by(4.0, 1, true), 10.0);
        assert_eq!(config.step_by(3.0, 1, false), 4.0);
    }

    #[test]
    fn utf16_conversions() {
        let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
        let text = format!("a{family}b");
        assert_eq!(utf16_offset_to_utf8(&text, 0), 0);
        assert_eq!(utf16_offset_to_utf8(&text, 1), 1);
        assert_eq!(utf16_offset_to_utf8(&text, 9), 1 + family.len());
        assert_eq!(utf16_offset_to_utf8(&text, 10), text.len());
        assert_eq!(utf8_offset_to_utf16(&text, 1), 1);
        assert_eq!(utf8_range_to_utf16(&text, &(1..1 + family.len())), 1..9);
        assert_eq!(utf16_range_to_utf8(&text, &(1..9)), 1..1 + family.len());
    }

    #[test]
    fn pins_have_css_names() {
        for pin in TextInputPin::ALL {
            assert!(!pin.name().is_empty());
        }
        assert_eq!(TextInputPin::RoundBrick.name(), "round-brick");
    }

    #[test]
    fn sizes_have_css_names_and_heights() {
        assert_eq!(TextInputSize::M.name(), "m");
        assert_eq!(TextInputSize::M.height(), px(28.0));
        assert_eq!(TextInputSize::Xl.height(), px(44.0));
        let theme = Theme::light();
        for size in TextInputSize::ALL {
            assert!(size.height() > px(0.0));
            assert!(size.radius(&theme) > px(0.0));
            assert!(size.padding_block(&theme) >= px(0.0));
        }
    }

    #[test]
    fn labels_are_accent_weight() {
        let theme = Theme::light();
        assert_eq!(
            TextInputSize::M.label_metrics(&theme).font_weight,
            FontWeight::SEMIBOLD
        );
    }
}
