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
//! * Text selection is painted by the input itself, so the browser's system-blue `::selection`
//!   becomes the Gravity `base-selection` token.
//! * RTL input uses shaped glyph positions for hit testing and selection. RTL text areas
//!   wrap at spaces, tabs, zero-width spaces and hyphens, with a grapheme fallback for long words.
//! * `xs` is accepted as an extra size that matches the 20px [`crate::Button`] height; Gravity's
//!   own input controls start at `s` (24px).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::ops::{DerefMut, Range};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::number_input::{NumberConfig, format_number, parse_number};
use super::page_scroll::PageScroll;
use super::scrollbar::{ScrollbarState, vertical_scrollbar_for_layout};

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, ClipboardItem, ContentMask, Context, CursorStyle,
    DispatchPhase, Edges, Element, ElementId, ElementInputHandler, Entity, EntityInputHandler,
    FocusHandle, Focusable, FontWeight, GlobalElementId, Hsla, InspectorElementId,
    InteractiveElement, IntoElement, KeyBinding, LayoutId, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, PaintQuad, ParentElement, PathBuilder, Pixels, Point, Render,
    RenderOnce, ScrollEvent, SharedString, StatefulInteractiveElement, Style, Styled, Subscription,
    Task, TextAlign, TextRun, UTF16Selection, UnderlineStyle, Window, WrapBoundary, WrappedLine,
    WrappedLineLayout, actions, canvas, div, fill, point, prelude::*, px, relative, size,
};
use unicode_bidi::{BidiClass, Level, ParagraphBidiInfo, bidi_class};
use unicode_segmentation::{GraphemeCursor, UnicodeSegmentation};

use crate::components::{
    alert::{Alert, AlertTheme},
    button::{Button, ButtonBorderStyle, ButtonSize, ButtonView},
    clipboard_button::ClipboardButton,
    popover::Popover,
    popup::PopupPlacement,
    rounded_face::{FocusOutline, RoundedFace},
    tooltip::ActionTooltip,
};
use crate::icons::{Icon, IconName};
use crate::selectable_text::{SelectionUnit, selection_endpoints};
use crate::styling::{CornerRadii, RoundCorners as _};
use crate::theme::{
    ActiveTheme, DEFAULT_SCROLLBAR_WIDTH, Direction, FontFamily, TextMetrics, Theme,
    control_heights, direction,
};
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
        NumberHome,
        NumberEnd,
        WordLeft,
        WordRight,
        SelectWordLeft,
        SelectWordRight,
        DeleteWordBackward,
        DeleteWordForward,
        DeleteLineBackward,
        Up,
        Down,
        SelectUp,
        SelectDown,
        DocumentStart,
        DocumentEnd,
        SelectDocumentStart,
        SelectDocumentEnd,
        PageUp,
        PageDown,
        Submit,
        SubmitAnyway,
        Paste,
        Cut,
        Copy,
        Undo,
        Redo,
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
        KeyBinding::new("alt-delete", DeleteWordForward, context),
        KeyBinding::new("cmd-backspace", DeleteLineBackward, context),
        KeyBinding::new("up", Up, context),
        KeyBinding::new("down", Down, context),
        KeyBinding::new("shift-up", SelectUp, context),
        KeyBinding::new("shift-down", SelectDown, context),
        KeyBinding::new("cmd-up", DocumentStart, Some("TextArea")),
        KeyBinding::new("ctrl-home", DocumentStart, Some("TextArea")),
        KeyBinding::new("cmd-down", DocumentEnd, Some("TextArea")),
        KeyBinding::new("ctrl-end", DocumentEnd, Some("TextArea")),
        KeyBinding::new("shift-cmd-up", SelectDocumentStart, Some("TextArea")),
        KeyBinding::new("shift-ctrl-home", SelectDocumentStart, Some("TextArea")),
        KeyBinding::new("shift-cmd-down", SelectDocumentEnd, Some("TextArea")),
        KeyBinding::new("shift-ctrl-end", SelectDocumentEnd, Some("TextArea")),
        KeyBinding::new("pageup", PageUp, Some("TextArea")),
        KeyBinding::new("pagedown", PageDown, Some("TextArea")),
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
        KeyBinding::new("cmd-z", Undo, context),
        KeyBinding::new("ctrl-z", Undo, context),
        KeyBinding::new("cmd-shift-z", Redo, context),
        KeyBinding::new("ctrl-shift-z", Redo, context),
        KeyBinding::new("ctrl-y", Redo, context),
        KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, context),
        KeyBinding::new("home", NumberHome, Some("NumberInput")),
        KeyBinding::new("end", NumberEnd, Some("NumberInput")),
        KeyBinding::new("shift-home", NumberHome, Some("NumberInput")),
        KeyBinding::new("shift-end", NumberEnd, Some("NumberInput")),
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
        self.text_variant().metrics(theme)
    }

    fn text_variant(self) -> TextVariant {
        match self {
            Self::Xl => TextVariant::Body2,
            _ => TextVariant::BodyShort,
        }
    }

    /// Typography of the inline label (accent weight).
    pub fn label_metrics(self, theme: &Theme) -> TextMetrics {
        let mut metrics = self.text_metrics(theme);
        metrics.font_weight = theme.accent_weights.body;
        metrics
    }

    fn action_size(self) -> ButtonSize {
        match self {
            Self::Xs | Self::S => ButtonSize::Xs,
            Self::M => ButtonSize::S,
            Self::L => ButtonSize::M,
            Self::Xl => ButtonSize::L,
        }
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

    pub(crate) fn corners(self, size: TextInputSize, theme: &Theme) -> (CornerRadii, bool, bool) {
        self.corners_for_radius(CornerRadii::all(size.radius(theme)))
    }

    fn corners_for_radius(self, round: CornerRadii) -> (CornerRadii, bool, bool) {
        let zero = px(0.0);
        match self {
            Self::RoundRound => (round, false, false),
            Self::BrickBrick => (CornerRadii::none(), false, false),
            Self::ClearClear => (CornerRadii::none(), true, true),
            Self::RoundBrick => (
                CornerRadii {
                    top_left: round.top_left,
                    top_right: zero,
                    bottom_right: zero,
                    bottom_left: round.bottom_left,
                },
                false,
                false,
            ),
            Self::BrickRound => (
                CornerRadii {
                    top_left: zero,
                    top_right: round.top_right,
                    bottom_right: round.bottom_right,
                    bottom_left: zero,
                },
                false,
                false,
            ),
            Self::RoundClear => (
                CornerRadii {
                    top_left: round.top_left,
                    top_right: zero,
                    bottom_right: zero,
                    bottom_left: round.bottom_left,
                },
                false,
                true,
            ),
            Self::ClearRound => (
                CornerRadii {
                    top_left: zero,
                    top_right: round.top_right,
                    bottom_right: round.bottom_right,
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

fn grapheme_boundaries(text: &str) -> Vec<usize> {
    if text.is_ascii() && !text.as_bytes().contains(&b'\r') {
        return (0..=text.len()).collect();
    }
    text.grapheme_indices(true)
        .map(|(offset, _)| offset)
        .chain(std::iter::once(text.len()))
        .collect()
}

pub(crate) fn previous_boundary(text: &str, offset: usize) -> usize {
    GraphemeCursor::new(offset.min(text.len()), text.len(), true)
        .prev_boundary(text, 0)
        .expect("complete text")
        .unwrap_or(0)
}

pub(crate) fn next_boundary(text: &str, offset: usize) -> usize {
    GraphemeCursor::new(offset.min(text.len()), text.len(), true)
        .next_boundary(text, 0)
        .expect("complete text")
        .unwrap_or(text.len())
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The byte offset at which the word before `offset` starts (separators are skipped first).
pub(crate) fn previous_word_boundary(text: &str, offset: usize) -> usize {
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
pub(crate) fn next_word_boundary(text: &str, offset: usize) -> usize {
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
pub(crate) fn word_range_at(text: &str, offset: usize) -> Range<usize> {
    let offset = clip_to_char_boundary(text, offset);
    let base = text[..offset].rfind('\n').map_or(0, |i| i + 1);
    let limit = text[offset..].find('\n').map_or(text.len(), |i| offset + i);
    if base == limit {
        return base..(base + 1).min(text.len());
    }
    let text = &text[base..limit];
    let offset = offset - base;
    let boundaries = grapheme_boundaries(text);
    let char_at = |index: usize| text[boundaries[index]..].chars().next();
    let probe = boundaries
        .partition_point(|boundary| *boundary <= offset)
        .saturating_sub(1)
        .min(boundaries.len() - 2);
    let word = char_at(probe).is_some_and(is_word_char);
    let same_run = |index| char_at(index).is_some_and(|c| is_word_char(c) == word);
    let (mut start, mut end) = (probe, probe + 1);
    while start > 0 && same_run(start - 1) {
        start -= 1;
    }
    while end < boundaries.len() - 1 && same_run(end) {
        end += 1;
    }
    base + boundaries[start]..base + boundaries[end]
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
    checkpoints: RefCell<Vec<TextOffset>>,
    /// A sorted UTF-8 byte range. An empty range is a plain caret.
    selection: Range<usize>,
    /// Whether the selection was made backwards (the caret is at `selection.start`).
    reversed: bool,
}

fn clip_to_char_boundary(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

#[derive(Clone, Copy, Debug, Default)]
struct TextOffset {
    byte: usize,
    utf16: usize,
}

impl EditBuffer {
    fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let end = text.len();
        Self {
            text,
            checkpoints: RefCell::default(),
            selection: end..end,
            reversed: false,
        }
    }

    fn checkpoint(&self, target: usize, coordinate: impl Fn(TextOffset) -> usize) -> TextOffset {
        const STRIDE: usize = 512;
        if target == 0 || self.text.len() < STRIDE {
            return TextOffset::default();
        }
        let mut points = self.checkpoints.borrow_mut();
        let mut last = points.last().copied().unwrap_or_default();
        while coordinate(last) < target && last.byte + STRIDE <= self.text.len() {
            let byte = clip_to_char_boundary(&self.text, last.byte + STRIDE);
            let chunk = &self.text[last.byte..byte];
            let units = if chunk.is_ascii() {
                chunk.len()
            } else {
                chunk.encode_utf16().count()
            };
            last = TextOffset {
                byte,
                utf16: last.utf16 + units,
            };
            points.push(last);
        }
        let count = points.partition_point(|&point| coordinate(point) <= target);
        points[..count].last().copied().unwrap_or_default()
    }

    fn utf16_offset(&self, byte: usize) -> usize {
        let start = self.checkpoint(byte, |point| point.byte);
        start.utf16 + utf8_offset_to_utf16(&self.text[start.byte..], byte - start.byte)
    }

    fn byte_offset(&self, utf16: usize) -> usize {
        let start = self.checkpoint(utf16, |point| point.utf16);
        start.byte + utf16_offset_to_utf8(&self.text[start.byte..], utf16 - start.utf16)
    }

    fn utf16_range(&self, bytes: &Range<usize>) -> Range<usize> {
        let start = self.utf16_offset(bytes.start);
        let end = if bytes.start == bytes.end {
            start
        } else {
            self.utf16_offset(bytes.end)
        };
        start..end
    }

    fn byte_range(&self, units: &Range<usize>) -> Range<usize> {
        let start = self.byte_offset(units.start);
        let end = if units.start == units.end {
            start
        } else {
            self.byte_offset(units.end)
        };
        start..end
    }

    fn splice_text(&mut self, range: Range<usize>, inserted: &str) {
        let points = self.checkpoints.get_mut();
        let count = points.partition_point(|point| point.byte <= range.start);
        points.truncate(count);
        self.text.replace_range(range, inserted);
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
        let caret = self.selection.start + inserted.len();
        self.splice_text(self.selection.clone(), inserted);
        self.move_to(caret);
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

    fn deletion_range(&self, direction: DeleteDirection) -> Range<usize> {
        if self.has_selection() {
            return self.selection.clone();
        }
        let cursor = self.cursor();
        match direction {
            DeleteDirection::Backward => previous_boundary(&self.text, cursor)..cursor,
            DeleteDirection::Forward => cursor..next_boundary(&self.text, cursor),
            DeleteDirection::WordBackward => previous_word_boundary(&self.text, cursor)..cursor,
            DeleteDirection::WordForward => cursor..next_word_boundary(&self.text, cursor),
        }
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum DeleteDirection {
    Backward,
    Forward,
    WordBackward,
    WordForward,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EditKind {
    Typing,
    Paragraph,
    Delete(DeleteDirection),
    Composition,
    Atomic,
}

impl EditKind {
    fn can_follow(self, open: Self) -> bool {
        match self {
            Self::Atomic
            | Self::Delete(DeleteDirection::WordBackward | DeleteDirection::WordForward) => false,
            Self::Composition | Self::Delete(DeleteDirection::Backward) => self == open,
            _ => open != Self::Composition,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
struct EditSelection {
    range: Range<usize>,
    reversed: bool,
}

impl EditSelection {
    fn capture(edit: &EditBuffer) -> Self {
        Self {
            range: edit.selection.clone(),
            reversed: edit.reversed,
        }
    }

    fn restore(self, edit: &mut EditBuffer) {
        edit.selection = self.range;
        edit.reversed = self.reversed;
    }
}

struct EditDelta {
    start: usize,
    removed: String,
    inserted: String,
}

impl EditDelta {
    fn apply(&self, edit: &mut EditBuffer, redo: bool) {
        let (before, after) = if redo {
            (&self.removed, &self.inserted)
        } else {
            (&self.inserted, &self.removed)
        };
        edit.splice_text(self.start..self.start + before.len(), after);
    }
}

struct UndoStep {
    changes: Vec<EditDelta>,
    before: EditSelection,
    after: EditSelection,
    selects_deleted_text: bool,
}

impl UndoStep {
    fn append(&mut self, change: EditDelta) {
        if let Some(last) = self.changes.last_mut() {
            if change.removed.is_empty() && change.start == last.start + last.inserted.len() {
                last.inserted.push_str(&change.inserted);
                return;
            }
            if change.start == last.start && change.removed == last.inserted {
                last.inserted = change.inserted;
                if last.inserted == last.removed {
                    self.changes.pop();
                }
                return;
            }
        }
        self.changes.push(change);
    }
}

#[derive(Default)]
struct EditHistory {
    undo: VecDeque<UndoStep>,
    redo: Vec<UndoStep>,
    group: Option<EditKind>,
}

impl EditHistory {
    fn break_group(&mut self) {
        self.group = None;
    }

    fn record(
        &mut self,
        kind: EditKind,
        mut before: EditSelection,
        after: EditSelection,
        change: EditDelta,
    ) {
        const MAX_STEPS: usize = 1000;
        self.redo.clear();
        let same_group = self.group.filter(|open| kind.can_follow(*open));
        self.group = (kind != EditKind::Atomic).then_some(kind);
        if same_group.is_some()
            && let Some(step) = self.undo.back_mut()
            && (step.after == before || kind == EditKind::Composition)
        {
            if step.selects_deleted_text && same_group == Some(kind) {
                match kind {
                    EditKind::Delete(DeleteDirection::Backward) => {
                        step.before.range.start = change.start;
                    }
                    EditKind::Delete(DeleteDirection::Forward) => {
                        step.before.range.end += change.removed.len();
                    }
                    _ => {}
                }
            } else {
                step.selects_deleted_text = false;
            }
            step.after = after;
            step.append(change);
            let cancelled = step.changes.is_empty();
            if cancelled {
                self.undo.pop_back();
            }
            // The first character after Enter can complete Chromium's preceding undo step.
            if cancelled || (same_group == Some(EditKind::Paragraph) && kind == EditKind::Typing) {
                self.break_group();
            }
            return;
        }
        // Chromium selects text restored by character deletion on macOS.
        let selects_deleted_text = cfg!(target_os = "macos")
            && matches!(kind, EditKind::Delete(_))
            && before.range.is_empty();
        if selects_deleted_text {
            before.range = change.start..change.start + change.removed.len();
        }
        if self.undo.len() == MAX_STEPS {
            self.undo.pop_front();
        }
        self.undo.push_back(UndoStep {
            changes: vec![change],
            before,
            after,
            selects_deleted_text,
        });
    }

    fn restore(&mut self, edit: &mut EditBuffer, redo: bool) -> bool {
        self.break_group();
        if redo {
            let Some(step) = self.redo.pop() else {
                return false;
            };
            for change in &step.changes {
                change.apply(edit, true);
            }
            step.after.clone().restore(edit);
            self.undo.push_back(step);
        } else {
            let Some(step) = self.undo.pop_back() else {
                return false;
            };
            for change in step.changes.iter().rev() {
                change.apply(edit, false);
            }
            step.before.clone().restore(edit);
            self.redo.push(step);
        }
        true
    }
}

// ---------------------------------------------------------------------------------------------
// Text layout
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
struct VisualLine {
    start: usize,
    end: usize,
    width: Pixels,
}

impl VisualLine {
    fn at(self, offset: usize) -> Self {
        Self {
            start: self.start + offset,
            end: self.end + offset,
            ..self
        }
    }
}

#[derive(Clone, Debug)]
struct ParagraphLayout {
    /// Global display-text byte offset of the paragraph start.
    start: usize,
    first_row: usize,
    shape: Rc<ParagraphShape>,
}

#[derive(Clone, Debug)]
struct ParagraphShape {
    len: usize,
    prefix: usize,
    shaped: std::rc::Rc<gpui::WrappedLine>,
    visual: Vec<VisualLine>,
    directional_clusters: Vec<DirectionalCluster>,
}

/// The laid-out display text: paragraphs shaped with wrapping plus the mapping between byte
/// offsets and screen positions. Retained in the state so IME queries can use it between frames.
#[derive(Debug, Default)]
struct TextLayout {
    paragraphs: Vec<ParagraphLayout>,
    rows: usize,
    line_height: Pixels,
    width: Pixels,
    rtl_width: Option<Pixels>,
    placeholder: bool,
}

impl TextLayout {
    fn from_wrapped(
        lines: impl IntoIterator<Item = (usize, usize, gpui::WrappedLine)>,
        line_height: Pixels,
        width: Pixels,
        rtl_width: Option<Pixels>,
        placeholder: bool,
    ) -> Self {
        let mut layout = Self {
            line_height,
            width,
            rtl_width,
            placeholder,
            ..Self::default()
        };
        layout.extend_wrapped(lines);
        layout
    }

    fn extend_wrapped(
        &mut self,
        lines: impl IntoIterator<Item = (usize, usize, gpui::WrappedLine)>,
    ) {
        for (start, prefix, shaped) in lines {
            let len = shaped.text.len() - prefix;
            let mut boundaries = vec![(0usize, Pixels::ZERO)];
            for boundary in shaped.wrap_boundaries() {
                if let Some(run) = shaped.runs().get(boundary.run_ix)
                    && let Some(glyph) = run.glyphs.get(boundary.glyph_ix)
                {
                    boundaries.push((
                        glyph.index.saturating_sub(prefix).min(len),
                        glyph.position.x,
                    ));
                }
            }
            boundaries.push((len, shaped.unwrapped_layout.width));
            boundaries.sort_unstable_by_key(|(offset, _)| *offset);
            boundaries.dedup_by_key(|(offset, _)| *offset);
            let mut visual = Vec::with_capacity(boundaries.len());
            for range in boundaries.windows(2) {
                visual.push(VisualLine {
                    start: range[0].0,
                    end: range[1].0,
                    width: range[1].1 - range[0].1,
                });
            }
            if visual.is_empty() {
                visual.push(VisualLine {
                    start: 0,
                    end: len,
                    width: shaped.width(),
                });
            }
            let directional_clusters = if prefix > 0 && !self.placeholder {
                directional_clusters(&shaped, prefix, self.rtl_width.is_some())
            } else {
                Vec::new()
            };
            let first_row = self.rows;
            self.rows += visual.len();
            self.paragraphs.push(ParagraphLayout {
                start,
                first_row,
                shape: Rc::new(ParagraphShape {
                    len,
                    prefix,
                    shaped: std::rc::Rc::new(shaped),
                    visual,
                    directional_clusters,
                }),
            });
        }
    }

    fn extend_reused(&mut self, paragraphs: &[ParagraphLayout], start: usize) {
        let Some(last) = paragraphs.last() else {
            return;
        };
        let first = &paragraphs[0];
        let first_row = self.rows;
        self.paragraphs
            .extend(paragraphs.iter().map(|paragraph| ParagraphLayout {
                start: start + (paragraph.start - first.start),
                first_row: first_row + (paragraph.first_row - first.first_row),
                shape: paragraph.shape.clone(),
            }));
        self.rows += last.first_row - first.first_row + last.shape.visual.len();
    }

    fn total_visual_lines(&self) -> usize {
        self.rows
    }

    fn height(&self) -> Pixels {
        self.line_height * self.total_visual_lines().max(1) as f32
    }

    fn paragraph_top(&self, index: usize) -> Pixels {
        self.line_height * self.paragraphs[index].first_row as f32
    }

    fn first_paragraph_after(&self, y: Pixels) -> usize {
        self.paragraphs.partition_point(|paragraph| {
            self.line_height * (paragraph.first_row + paragraph.shape.visual.len()) as f32 <= y
        })
    }

    /// The paragraph and visual-line index that contains the given display offset.
    fn locate(&self, offset: usize, affinity: Option<CaretAffinity>) -> (usize, usize) {
        if self.paragraphs.is_empty() {
            return (0, 0);
        }
        let last = self.paragraphs.len() - 1;
        let first = self
            .paragraphs
            .partition_point(|paragraph| paragraph.start + paragraph.shape.len < offset)
            .min(last);
        for (index, paragraph) in self.paragraphs.iter().enumerate().skip(first) {
            let end = paragraph.start + paragraph.shape.len;
            let soft_end = self
                .paragraphs
                .get(index + 1)
                .is_some_and(|next| next.start == end);
            if offset < end
                || (offset == end
                    && (!soft_end
                        || matches!(
                            affinity,
                            Some(CaretAffinity::Trailing | CaretAffinity::LineEnd)
                        )))
                || index == last
            {
                let chosen = paragraph
                    .shape
                    .visual
                    .partition_point(|line| {
                        offset > paragraph.start + line.start
                            || (offset == paragraph.start + line.start
                                && affinity == Some(CaretAffinity::Leading))
                    })
                    .saturating_sub(1);
                return (index, chosen);
            }
        }
        (last, 0)
    }

    fn x_on_visual_line(
        &self,
        paragraph: &ParagraphLayout,
        line: &VisualLine,
        offset: usize,
        affinity: Option<CaretAffinity>,
    ) -> Pixels {
        if self.placeholder {
            return self.rtl_width.unwrap_or_default();
        }

        if affinity.is_none() {
            if offset == line.start {
                return self.line_edge_x(line, false);
            }
            if offset == line.end {
                return self.line_edge_x(line, true);
            }
        }
        if affinity == Some(CaretAffinity::LineEnd) {
            return self.line_edge_x(line, true);
        }
        let local = offset
            .saturating_sub(paragraph.start)
            .min(paragraph.shape.len);
        let x = if let Some(x) = directional_caret(
            &paragraph.shape.directional_clusters,
            local,
            affinity,
            self.rtl_width.is_some(),
        ) {
            x
        } else if offset <= line.start {
            Pixels::ZERO
        } else if offset >= line.end {
            line.width
        } else {
            paragraph
                .shape
                .shaped
                .position_for_index(local + paragraph.shape.prefix, self.line_height)
                .map_or(Pixels::ZERO, |position| position.x)
        };
        self.line_origin_x(line) + x
    }

    fn line_origin_x(&self, line: &VisualLine) -> Pixels {
        self.rtl_width
            .map_or(Pixels::ZERO, |width| width - line.width)
    }

    fn line_edge_x(&self, line: &VisualLine, end: bool) -> Pixels {
        if self.rtl_width.is_some() == end {
            self.line_origin_x(line)
        } else {
            self.line_origin_x(line) + line.width
        }
    }

    fn cursor_point_with_affinity(
        &self,
        offset: usize,
        affinity: Option<CaretAffinity>,
    ) -> Point<Pixels> {
        let (paragraph_index, line_index) = self.locate(offset, affinity);
        let Some(paragraph) = self.paragraphs.get(paragraph_index) else {
            return point(self.rtl_width.unwrap_or_default(), Pixels::ZERO);
        };
        let line = &paragraph.shape.visual[line_index].at(paragraph.start);
        if paragraph.shape.prefix == 0 && line.width > self.width {
            let end = line.end - paragraph.start;
            let visible_end = paragraph.shape.shaped.text[..end]
                .trim_end_matches(' ')
                .len()
                + paragraph.start;
            if visible_end > line.start && offset > visible_end {
                return point(
                    self.x_on_visual_line(paragraph, line, visible_end, None),
                    self.paragraph_top(paragraph_index) + self.line_height * line_index as f32,
                );
            }
        }
        if paragraph.shape.prefix > 0 || paragraph.shape.visual.len() > 1 {
            return point(
                self.x_on_visual_line(paragraph, line, offset, affinity),
                self.paragraph_top(paragraph_index) + self.line_height * line_index as f32,
            );
        }
        let local = offset
            .saturating_sub(paragraph.start)
            .min(paragraph.shape.len);
        let position = paragraph
            .shape
            .shaped
            .position_for_index(local, self.line_height)
            .unwrap_or_default();
        point(position.x, position.y + self.paragraph_top(paragraph_index))
    }

    /// The byte range of the visual line that contains `offset`.
    fn visual_line_range(&self, offset: usize, affinity: Option<CaretAffinity>) -> Range<usize> {
        let (paragraph_index, visual_index) = self.locate(offset, affinity);
        match self.paragraphs.get(paragraph_index) {
            Some(paragraph) => match paragraph.shape.visual.get(visual_index) {
                Some(line) => paragraph.start + line.start..paragraph.start + line.end,
                None => paragraph.start..paragraph.start + paragraph.shape.len,
            },
            None => 0..0,
        }
    }

    /// The display offset closest to a point relative to the text origin.
    fn caret_for_point(&self, position: Point<Pixels>) -> (usize, Option<CaretAffinity>) {
        if self.paragraphs.is_empty() {
            return (0, None);
        }
        let y = position.y.max(px(0.0));
        let paragraph_index = self.first_paragraph_after(y).min(self.paragraphs.len() - 1);
        let paragraph = &self.paragraphs[paragraph_index];
        let visual_index =
            ((y - self.paragraph_top(paragraph_index)).max(px(0.0)) / self.line_height) as usize;
        let visual_index = visual_index.min(paragraph.shape.visual.len() - 1);
        let line = &paragraph.shape.visual[visual_index].at(paragraph.start);
        let position = if paragraph.shape.prefix > 0 {
            if self.placeholder {
                return (0, None);
            }
            let x = position.x - self.line_origin_x(line);
            if !paragraph.shape.directional_clusters.is_empty() {
                let clusters = &paragraph.shape.directional_clusters;
                let rtl = self.rtl_width.is_some();
                let (start_edge, end_edge) = if rtl {
                    (line.width, Pixels::ZERO)
                } else {
                    (Pixels::ZERO, line.width)
                };
                if rtl && x >= start_edge || !rtl && x <= start_edge {
                    return (line.start, None);
                }
                if rtl && x <= end_edge || !rtl && x >= end_edge {
                    return (line.end, Some(CaretAffinity::LineEnd));
                }
                let (offset, affinity, edge) = directional_hit(clusters, x, rtl);
                if edge == start_edge {
                    return (line.start, None);
                }
                if edge == end_edge {
                    return (line.end, Some(CaretAffinity::LineEnd));
                }
                return (paragraph.start + offset, Some(affinity));
            }
            point(x, self.line_height * visual_index as f32)
        } else {
            point(position.x, self.line_height * (visual_index as f32 + 0.5))
        };
        let index = paragraph
            .shape
            .shaped
            .closest_index_for_position(position, self.line_height);
        let local = match index {
            Ok(index) | Err(index) => index
                .saturating_sub(paragraph.shape.prefix)
                .min(paragraph.shape.len),
        };
        let offset = paragraph.start + local;
        let affinity = if paragraph.shape.visual.len() > 1 {
            if offset == line.start {
                Some(CaretAffinity::Leading)
            } else if offset == line.end {
                Some(CaretAffinity::LineEnd)
            } else {
                None
            }
        } else if paragraph.shape.prefix > 0 {
            if local == 0 {
                Some(CaretAffinity::Leading)
            } else if local == paragraph.shape.len {
                Some(CaretAffinity::Trailing)
            } else {
                None
            }
        } else {
            None
        };
        (offset, affinity)
    }

    /// The painted rectangles for a display selection range.
    fn selection_quads(
        &self,
        range: Range<usize>,
        visible_y: Option<Range<Pixels>>,
    ) -> Vec<Bounds<Pixels>> {
        let mut quads = Vec::new();
        if range.is_empty() || visible_y.as_ref().is_some_and(Range::is_empty) {
            return quads;
        }
        let first = self
            .paragraphs
            .partition_point(|paragraph| paragraph.start + paragraph.shape.len < range.start);
        let first = visible_y.as_ref().map_or(first, |visible| {
            first.max(self.first_paragraph_after(visible.start))
        });
        for (paragraph_index, paragraph) in self.paragraphs.iter().enumerate().skip(first) {
            let top = self.paragraph_top(paragraph_index);
            if paragraph.start >= range.end
                || visible_y.as_ref().is_some_and(|visible| top >= visible.end)
            {
                break;
            }
            let first_line = visible_y.as_ref().map_or(0, |visible| {
                ((visible.start - top) / self.line_height).floor().max(0.0) as usize
            });
            for (visual_index, line) in paragraph.shape.visual.iter().enumerate().skip(first_line) {
                let y = top + self.line_height * visual_index as f32;
                if visible_y.as_ref().is_some_and(|visible| y >= visible.end) {
                    break;
                }
                let line = &line.at(paragraph.start);
                if range.end <= line.start || range.start > line.end {
                    continue;
                }
                let overlap_start = range.start.max(line.start);
                let overlap_end = range.end.min(line.end);
                if overlap_start > overlap_end {
                    continue;
                }
                if paragraph.shape.prefix > 0 {
                    if !paragraph.shape.directional_clusters.is_empty() {
                        let local = overlap_start - paragraph.start..overlap_end - paragraph.start;
                        let origin = point(self.line_origin_x(line), y);
                        directional_selection(
                            &paragraph.shape.directional_clusters,
                            local,
                            origin,
                            self.line_height,
                            &mut quads,
                        );
                        continue;
                    }
                    let start = self.x_on_visual_line(paragraph, line, overlap_start, None);
                    let end = self.x_on_visual_line(paragraph, line, overlap_end, None);
                    let left = start.min(end);
                    let right = start.max(end);
                    if right > left {
                        quads.push(Bounds::new(
                            point(left, y),
                            size(right - left, self.line_height),
                        ));
                    }
                    continue;
                }

                let x_start = if overlap_start <= line.start {
                    px(0.0)
                } else {
                    self.x_on_visual_line(paragraph, line, overlap_start, None)
                };
                let extends_past_line = range.end > line.end;
                let x_end = if extends_past_line {
                    self.width.max(line.width)
                } else if overlap_end <= overlap_start {
                    continue;
                } else {
                    self.x_on_visual_line(paragraph, line, overlap_end, None)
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CaretAffinity {
    Leading,
    Trailing,
    LineEnd,
}

#[derive(Clone, Debug)]
pub(crate) struct DirectionalCluster {
    pub(crate) range: Range<usize>,
    pub(crate) left: Pixels,
    pub(crate) right: Pixels,
    pub(crate) rtl: bool,
}

impl DirectionalCluster {
    fn edge(&self, affinity: CaretAffinity) -> Pixels {
        if self.rtl == (affinity == CaretAffinity::Leading) {
            self.right
        } else {
            self.left
        }
    }

    fn closest_caret(&self, x: Pixels) -> (usize, CaretAffinity) {
        if (x - self.edge(CaretAffinity::Leading)).abs()
            <= (x - self.edge(CaretAffinity::Trailing)).abs()
        {
            (self.range.start, CaretAffinity::Leading)
        } else {
            (self.range.end, CaretAffinity::Trailing)
        }
    }
}

fn directional_caret(
    clusters: &[DirectionalCluster],
    offset: usize,
    affinity: Option<CaretAffinity>,
    rtl: bool,
) -> Option<Pixels> {
    use CaretAffinity::{Leading, Trailing};
    let mut candidate = None;
    for cluster in clusters {
        let edge = if cluster.range.contains(&offset) {
            Leading
        } else if cluster.range.end == offset {
            Trailing
        } else {
            continue;
        };
        let point = cluster.edge(edge);
        if affinity == Some(edge) {
            return Some(point);
        }
        if candidate.is_none() || cluster.rtl == rtl {
            candidate = Some(point);
        }
    }
    candidate
}

fn directional_hit(
    clusters: &[DirectionalCluster],
    x: Pixels,
    rtl: bool,
) -> (usize, CaretAffinity, Pixels) {
    let index = clusters
        .partition_point(|cluster| cluster.right < x)
        .min(clusters.len() - 1);
    let cluster = &clusters[index];
    let (offset, affinity) = cluster.closest_caret(x);
    let edge = cluster.edge(affinity);
    if cluster.rtl != rtl {
        let neighbor = if edge == cluster.left {
            index.checked_sub(1).map(|index| &clusters[index])
        } else {
            clusters.get(index + 1)
        };
        if let Some(neighbor) = neighbor.filter(|neighbor| {
            neighbor.rtl == rtl && (neighbor.left == edge || neighbor.right == edge)
        }) {
            let (offset, affinity) = neighbor.closest_caret(edge);
            return (offset, affinity, edge);
        }
    }
    (offset, affinity, edge)
}

fn directional_selection(
    clusters: &[DirectionalCluster],
    selection: Range<usize>,
    origin: Point<Pixels>,
    height: Pixels,
    quads: &mut Vec<Bounds<Pixels>>,
) {
    if selection.is_empty() {
        return;
    }
    for cluster in clusters {
        if selection.start >= cluster.range.end || selection.end <= cluster.range.start {
            continue;
        }
        let left = origin.x + cluster.left;
        let right = origin.x + cluster.right;
        if let Some(last) = quads
            .last_mut()
            .filter(|last| last.origin.y == origin.y && last.origin.x + last.size.width >= left)
        {
            last.size.width = right - last.origin.x;
        } else {
            quads.push(Bounds::new(
                point(left, origin.y),
                size(right - left, height),
            ));
        }
    }
}

fn directional_clusters(
    shaped: &gpui::WrappedLine,
    prefix: usize,
    rtl: bool,
) -> Vec<DirectionalCluster> {
    shaped_clusters(&shaped.text, shaped.runs(), shaped.width(), prefix, rtl)
}

pub(crate) fn shaped_clusters(
    text: &str,
    runs: &[gpui::ShapedRun],
    width: Pixels,
    prefix: usize,
    rtl: bool,
) -> Vec<DirectionalCluster> {
    let text = &text[prefix..];
    let boundaries = grapheme_boundaries(text);
    let mut glyphs: Vec<_> = runs
        .iter()
        .flat_map(|run| &run.glyphs)
        .filter_map(|glyph| {
            let offset = glyph
                .index
                .checked_sub(prefix)
                .filter(|&offset| offset < text.len())?;
            let index = boundaries.partition_point(|boundary| *boundary <= offset);
            Some((index - 1, glyph.position.x))
        })
        .collect();
    glyphs.sort_unstable();
    glyphs.dedup_by_key(|(index, _)| *index);
    if glyphs.is_empty() {
        return Vec::new();
    }
    let mut logical = glyphs.iter().map(|(index, _)| *index).collect::<Vec<_>>();
    logical.push(boundaries.len() - 1);
    glyphs.sort_by_key(|&(_, x)| x);
    let level = if rtl { Level::rtl() } else { Level::ltr() };
    let bidi = ParagraphBidiInfo::new(text, Some(level));
    let levels = bidi.reordered_levels(0..text.len());

    let mut clusters = Vec::new();
    for (visual, &(start, left)) in glyphs.iter().enumerate() {
        let next = glyphs.get(visual + 1);
        let right = next.map_or(width, |&(_, x)| x);
        let logical_index = logical.partition_point(|&index| index <= start);
        let end = logical[logical_index];
        let rtl = levels[boundaries[start]].is_rtl();
        let width = (right - left) / (end - start) as f32;
        for visual_index in 0..(end - start) {
            let logical_index = if rtl {
                end - visual_index - 1
            } else {
                start + visual_index
            };
            clusters.push(DirectionalCluster {
                range: boundaries[logical_index]..boundaries[logical_index + 1],
                left: left + width * visual_index as f32,
                right: if visual_index + 1 == end - start {
                    right
                } else {
                    left + width * (visual_index + 1) as f32
                },
                rtl,
            });
        }
    }
    clusters
}

fn soft_wrap_ranges(
    text: &str,
    clusters: &[DirectionalCluster],
    width: Pixels,
) -> Vec<Range<usize>> {
    let mut advances = vec![Pixels::ZERO; text.len() + 1];
    for cluster in clusters {
        advances[cluster.range.start] = cluster.right - cluster.left;
    }
    let boundaries = grapheme_boundaries(text);
    let mut ranges = Vec::new();
    let mut start = 0;
    while start + 1 < boundaries.len() {
        let mut used = Pixels::ZERO;
        let mut end = start;
        let mut break_before = start;
        let mut can_break = false;
        while end + 1 < boundaries.len() {
            let offset = boundaries[end];
            let grapheme = &text[offset..boundaries[end + 1]];
            let whitespace = matches!(grapheme, " " | "\t" | "\u{200b}");
            if can_break && !whitespace {
                break_before = end;
            }
            let advance = advances[offset];
            if !whitespace && end > start && used + advance > width {
                if break_before > start {
                    end = break_before;
                }
                break;
            }
            used += advance;
            end += 1;
            can_break = whitespace || matches!(grapheme, "-" | "‐");
        }
        ranges.push(boundaries[start]..boundaries[end]);
        start = end;
    }
    ranges
}

fn wrap_with_hanging_spaces(paragraph: &mut WrappedLine, width: Pixels) {
    if paragraph.wrap_boundaries().is_empty() || !paragraph.text.contains(' ') {
        return;
    }

    let mut breaks = paragraph.wrap_boundaries.clone();
    breaks.clear();
    let mut glyphs = paragraph
        .runs()
        .iter()
        .enumerate()
        .flat_map(|(run_ix, run)| {
            run.glyphs
                .iter()
                .enumerate()
                .map(move |(glyph_ix, glyph)| (WrapBoundary { run_ix, glyph_ix }, glyph))
        })
        .peekable();
    let mut row = (
        WrapBoundary {
            run_ix: 0,
            glyph_ix: 0,
        },
        Pixels::ZERO,
    );
    let mut candidate = None;
    let mut has_text = false;
    let mut after_space = false;

    while let Some((boundary, glyph)) = glyphs.next() {
        let Some(character) = paragraph.text[glyph.index..].chars().next() else {
            continue;
        };
        if character == ' ' && has_text {
            after_space = true;
            continue;
        }
        if character != ' ' {
            if has_text && (after_space || !gpui_word_character(character)) {
                candidate = Some((boundary, glyph.position.x));
            }
            has_text = true;
        }
        let end = glyphs
            .peek()
            .map_or(paragraph.unwrapped_layout.width, |(_, next)| {
                next.position.x
            });
        if end - row.1 > width && boundary > row.0 {
            row = candidate.take().unwrap_or((boundary, glyph.position.x));
            breaks.push(row.0);
        }
        after_space = character == ' ';
    }

    if breaks != paragraph.wrap_boundaries {
        *paragraph.deref_mut() = Arc::new(WrappedLineLayout {
            unwrapped_layout: paragraph.unwrapped_layout.clone(),
            wrap_width: paragraph.wrap_width,
            wrap_boundaries: breaks,
        });
    }
}

fn gpui_word_character(character: char) -> bool {
    // Keep GPUI's line_wrapper.rs word boundaries when letting spaces hang past the line edge.
    character.is_ascii_alphanumeric()
        || matches!(character, '\u{00c0}'..='\u{024f}' | '\u{0400}'..='\u{04ff}')
        || "-_.'$%@#^~,=:⋯".contains(character)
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

fn extract_number(value: &str, allow_decimal: bool) -> String {
    let mut prepared = value
        .replacen(',', ".", 1)
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '.' | '+' | '-'))
        .collect::<String>();
    if !allow_decimal {
        prepared.retain(|c| c != '.');
    }
    prepared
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

fn replaces_number_with_draft(current: &str, range: &Range<usize>, inserted: &str) -> bool {
    if inserted.bytes().any(|byte| byte.is_ascii_digit()) {
        return false;
    }
    let parts = [&current[..range.start], inserted, &current[range.end..]];
    parts.iter().any(|part| !part.is_empty())
        && !parts
            .iter()
            .flat_map(|part| part.bytes())
            .any(|byte| byte.is_ascii_digit())
        && parse_number(current).is_some()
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
            let extracted = extract_number(inserted, allow_decimal);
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

// ---------------------------------------------------------------------------------------------
// Input state
// ---------------------------------------------------------------------------------------------

type ChangeHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type SubmitHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type CommitHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;

#[derive(Clone, Debug, Default)]
struct InputAccessibility {
    label: Option<SharedString>,
    description: Option<SharedString>,
    invalid: bool,
    combo_expanded: Option<bool>,
}

/// The configuration the builders push into [`TextInputState`] every time they render.
#[derive(Clone, Debug)]
struct InputConfig {
    accessibility: InputAccessibility,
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
    rtl: bool,
    multiline: bool,
    resize_vertical: bool,
    scrollbar_width: Pixels,
    /// Fixed number of rows (TextArea `rows`) — otherwise auto-grow.
    rows: Option<usize>,
    height: Option<Pixels>,
    min_rows: usize,
    max_rows: Option<usize>,
    padding_start: Pixels,
    padding_end: Pixels,
    padding_block: Pixels,
    clear_end_border: Pixels,
    /// Mask the value with bullets (`PasswordInput`, `PinInput` `mask`).
    password: bool,
    disabled: bool,
    read_only: bool,
    size: TextInputSize,
    clearable: bool,
    filter: TextInputFilter,
    edit_validator: Option<fn(&str) -> bool>,
    number: Option<NumberConfig>,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            accessibility: InputAccessibility::default(),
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
            rtl: false,
            multiline: false,
            resize_vertical: false,
            scrollbar_width: DEFAULT_SCROLLBAR_WIDTH,
            rows: None,
            height: None,
            min_rows: 1,
            max_rows: None,
            clear_end_border: px(1.0),
            padding_start: px(8.0),
            padding_end: px(8.0),
            padding_block: px(0.0),
            password: false,
            disabled: false,
            read_only: false,
            size: TextInputSize::M,
            clearable: false,
            filter: TextInputFilter::Text,
            edit_validator: None,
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
    history: EditHistory,
    marked_range: Option<Range<usize>>,
    selection_drag: Option<(SelectionUnit, Range<usize>)>,
    drag_position: Option<Point<Pixels>>,
    drag_task: Option<Task<()>>,
    scroll: Point<Pixels>,
    page_scroll: Option<PageScroll>,
    scroll_gesture: gpui::OngoingScroll,
    /// Caret x position kept while moving vertically through a multiline value.
    goal_x: Option<Pixels>,
    shape_cache: RefCell<Option<ShapedInput>>,
    overflow_shape_cache: RefCell<Option<ShapedInput>>,
    scrollbar: Option<Rc<ScrollbarState>>,
    last_layout: Option<Rc<TextLayout>>,
    last_bounds: Option<Bounds<Pixels>>,
    vertical_overflow: bool,
    previous_caret: Option<Point<Pixels>>,
    caret_affinity: Option<CaretAffinity>,
    password_revealed: bool,
    cursor_visible: bool,
    blink_task: Option<Task<()>>,
    blur_subscription: Option<Subscription>,
    config: InputConfig,
    on_change: Option<ChangeHandler>,
    on_submit: Option<SubmitHandler>,
    on_commit: Option<CommitHandler>,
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
            history: EditHistory::default(),
            marked_range: None,
            selection_drag: None,
            drag_position: None,
            drag_task: None,
            scroll: Point::default(),
            page_scroll: None,
            scroll_gesture: gpui::OngoingScroll::default(),
            goal_x: None,
            shape_cache: RefCell::default(),
            overflow_shape_cache: RefCell::default(),
            scrollbar: None,
            last_layout: None,
            last_bounds: None,
            vertical_overflow: false,
            previous_caret: None,
            caret_affinity: None,
            password_revealed: false,
            cursor_visible: true,
            blink_task: None,
            blur_subscription: None,
            config: InputConfig::default(),
            on_change: None,
            on_submit: None,
            on_commit: None,
        }
    }

    pub fn keyed(
        id: &str,
        initial: impl Into<String>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        let key = ElementId::Name(format!("{id}-editor").into());
        // Observe the holder so editor notifications don't invalidate the enclosing view.
        window
            .use_keyed_state(key, cx, |_, cx| cx.new(|cx| Self::new(cx, initial)))
            .read(cx)
            .clone()
    }

    /// A new empty state.
    pub fn empty(cx: &mut Context<Self>) -> Self {
        Self::new(cx, "")
    }

    /// The current value.
    pub fn value(&self) -> &str {
        &self.edit.text
    }

    pub(super) fn is_composing(&self) -> bool {
        self.marked_range.is_some()
    }

    pub(super) fn contains_editor_point(&self, position: Point<Pixels>) -> bool {
        self.last_bounds
            .is_some_and(|bounds| bounds.contains(&position))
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

    /// Replace the value programmatically and reset edit history. Does not run the change callback.
    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.stop_selection_drag();
        self.edit = EditBuffer::new(value);
        self.history = EditHistory::default();
        self.scroll = Point::default();
        self.page_scroll = None;
        self.previous_caret = None;
        self.marked_range = None;
        self.reset_caret_navigation();
        self.password_revealed = false;
        cx.notify();
    }

    /// Clear the value programmatically. Does not run the change callback.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set_value("", cx);
    }

    /// Select the whole value.
    pub fn select_all(&mut self, cx: &mut Context<Self>) {
        self.history.break_group();
        self.edit.select_all();
        self.reset_caret_navigation();
        cx.notify();
    }

    /// Set the selection to a byte range.
    pub fn set_selection(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        self.history.break_group();
        let start = clip_to_char_boundary(&self.edit.text, range.start);
        let end = clip_to_char_boundary(&self.edit.text, range.end).max(start);
        self.edit.selection = start..end;
        self.edit.reversed = false;
        self.reset_caret_navigation();
        cx.notify();
    }

    /// Set the caret to a byte offset.
    pub fn set_cursor(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.history.break_group();
        let offset = clip_to_char_boundary(&self.edit.text, offset);
        self.edit.move_to(offset);
        self.reset_caret_navigation();
        cx.notify();
    }

    /// Set the text input filter (used by [`crate::PinInput`] and [`crate::NumberInput`]).
    pub fn set_filter(&mut self, filter: TextInputFilter) {
        self.config.filter = filter;
    }

    /// Focus the field.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus_handle.focus(window, cx);
    }

    /// Drop focus from the field.
    pub fn blur(&self, window: &mut Window, cx: &mut App) {
        if self.focus_handle.is_focused(window) {
            window.blur(cx);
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
        self.reset_caret_navigation();
        cx.notify();
    }

    fn set_config(&mut self, config: InputConfig, cx: &mut Context<Self>) {
        if self.config.filter != config.filter {
            self.history = EditHistory::default();
        }
        if self.config.filter != config.filter || self.config.rtl != config.rtl {
            cx.notify();
        }
        if self.config.rtl != config.rtl {
            self.scroll.x = Pixels::ZERO;
            self.page_scroll = None;
            self.previous_caret = None;
            self.reset_caret_navigation();
        }
        self.config = config;
    }

    fn set_callbacks(
        &mut self,
        on_change: Option<ChangeHandler>,
        on_submit: Option<SubmitHandler>,
        on_commit: Option<CommitHandler>,
    ) {
        self.on_change = on_change;
        self.on_submit = on_submit;
        self.on_commit = on_commit;
    }

    // -- display mapping (masking) ------------------------------------------------------------

    fn masked(&self) -> bool {
        self.config.password && !self.password_revealed
    }

    fn display_text(&self) -> SharedString {
        if self.masked() {
            MASK_CHAR.repeat(self.edit.text.chars().count()).into()
        } else {
            SharedString::new(self.edit.text.as_str())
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

    fn commit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(handler) = self.on_commit.clone()
            && !self.edit.text.is_empty()
        {
            let value = std::mem::take(&mut self.edit.text);
            self.clear(cx);
            handler(&value, window, cx);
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
        kind: EditKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let start = range.start.min(self.edit.text.len());
        let end = range.end.min(self.edit.text.len()).max(start);
        let range = start..end;
        let removed = &self.edit.text[range.clone()];
        if removed == text && selected_range.is_none() && !self.edit.has_selection() {
            return false;
        }
        if self.config.number.is_some() && replaces_number_with_draft(&self.edit.text, &range, text)
        {
            self.set_cursor(self.edit.text.len(), cx);
            return false;
        }
        if let Some(validate) = self.config.edit_validator {
            let mut candidate = self.edit.text.clone();
            candidate.replace_range(range.clone(), text);
            if !validate(&candidate) {
                return false;
            }
        }
        let before = EditSelection::capture(&self.edit);
        let change = (removed != text).then(|| EditDelta {
            start,
            removed: removed.to_owned(),
            inserted: text.to_owned(),
        });
        self.stop_selection_drag();
        self.edit.replace_range(range, text);
        if let Some(selection) = selected_range {
            let end = selection.end.min(self.edit.text.len());
            self.edit.selection = clip_to_char_boundary(&self.edit.text, selection.start.min(end))
                ..clip_to_char_boundary(&self.edit.text, end);
            self.edit.reversed = false;
        }
        if let Some(change) = change {
            self.history
                .record(kind, before, EditSelection::capture(&self.edit), change);
        } else if kind == EditKind::Composition
            && self.history.group == Some(EditKind::Composition)
            && let Some(step) = self.history.undo.back_mut()
        {
            step.after = EditSelection::capture(&self.edit);
        }
        self.cursor_visible = true;
        self.reset_caret_navigation();
        self.emit_change_cx(window, cx);
        cx.notify();
        true
    }

    fn insert_text(
        &mut self,
        text: &str,
        range: Range<usize>,
        kind: EditKind,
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
        self.splice(&filtered, range, None, kind, window, cx)
    }

    fn delete(&mut self, direction: DeleteDirection, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() {
            return;
        }
        self.end_composition(cx);
        let range = self.edit.deletion_range(direction);
        if !range.is_empty() {
            self.splice("", range, None, EditKind::Delete(direction), window, cx);
        }
    }

    fn restore_edit(&mut self, redo: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() {
            cx.propagate();
            return;
        }
        self.end_composition(cx);
        self.stop_selection_drag();
        if self.history.restore(&mut self.edit, redo) {
            self.page_scroll = None;
            self.cursor_visible = true;
            self.previous_caret = None;
            self.reset_caret_navigation();
            self.emit_change_cx(window, cx);
            cx.notify();
        }
    }

    fn end_composition(&mut self, cx: &mut Context<Self>) {
        if self.marked_range.take().is_some() {
            self.history.break_group();
            cx.notify();
        }
    }

    fn reset_caret_navigation(&mut self) {
        self.goal_x = None;
        self.caret_affinity = None;
    }

    fn start_caret_navigation(&mut self) {
        self.history.break_group();
        self.reset_caret_navigation();
    }

    fn move_left(&mut self, cx: &mut Context<Self>) {
        self.start_caret_navigation();
        if self.config.rtl {
            self.edit.move_right();
        } else {
            self.edit.move_left();
        }
        cx.notify();
    }

    fn move_right(&mut self, cx: &mut Context<Self>) {
        self.start_caret_navigation();
        if self.config.rtl {
            self.edit.move_left();
        } else {
            self.edit.move_right();
        }
        cx.notify();
    }

    fn select_left(&mut self, cx: &mut Context<Self>) {
        self.start_caret_navigation();
        if self.config.rtl {
            self.edit.select_right();
        } else {
            self.edit.select_left();
        }
        cx.notify();
    }

    fn select_right(&mut self, cx: &mut Context<Self>) {
        self.start_caret_navigation();
        if self.config.rtl {
            self.edit.select_left();
        } else {
            self.edit.select_right();
        }
        cx.notify();
    }

    fn move_word_left(&mut self, cx: &mut Context<Self>) {
        self.start_caret_navigation();
        if self.config.rtl {
            self.edit.move_word_right();
        } else {
            self.edit.move_word_left();
        }
        cx.notify();
    }

    fn move_word_right(&mut self, cx: &mut Context<Self>) {
        self.start_caret_navigation();
        if self.config.rtl {
            self.edit.move_word_left();
        } else {
            self.edit.move_word_right();
        }
        cx.notify();
    }

    fn select_word_left(&mut self, cx: &mut Context<Self>) {
        self.start_caret_navigation();
        if self.config.rtl {
            self.edit.select_word_right();
        } else {
            self.edit.select_word_left();
        }
        cx.notify();
    }

    fn select_word_right(&mut self, cx: &mut Context<Self>) {
        self.start_caret_navigation();
        if self.config.rtl {
            self.edit.select_word_left();
        } else {
            self.edit.select_word_right();
        }
        cx.notify();
    }

    fn select_all_action(&mut self, cx: &mut Context<Self>) {
        self.start_caret_navigation();
        self.edit.select_all();
        cx.notify();
    }

    fn select_home(&mut self, cx: &mut Context<Self>) {
        let offset = self.visual_line_range(self.edit.cursor()).start;
        self.start_caret_navigation();
        self.caret_affinity = Some(CaretAffinity::Leading);
        self.edit.select_to(offset);
        cx.notify();
    }

    fn select_end(&mut self, cx: &mut Context<Self>) {
        let offset = self.visual_line_range(self.edit.cursor()).end;
        self.start_caret_navigation();
        self.caret_affinity = Some(CaretAffinity::Trailing);
        self.edit.select_to(offset);
        cx.notify();
    }

    fn visual_line_range(&self, offset: usize) -> Range<usize> {
        if !self.config.multiline {
            return 0..self.edit.text.len();
        }
        match self.last_layout.as_ref() {
            Some(layout) => {
                layout.visual_line_range(self.display_offset(offset), self.caret_affinity)
            }
            None => self.edit.line_start(offset)..self.edit.line_end(offset),
        }
    }

    fn home(&mut self, cx: &mut Context<Self>) {
        let offset = self.visual_line_range(self.edit.cursor()).start;
        self.start_caret_navigation();
        self.caret_affinity = Some(CaretAffinity::Leading);
        self.edit.move_to(offset);
        cx.notify();
    }

    fn end(&mut self, cx: &mut Context<Self>) {
        let offset = self.visual_line_range(self.edit.cursor()).end;
        self.start_caret_navigation();
        self.caret_affinity = Some(CaretAffinity::Trailing);
        self.edit.move_to(offset);
        cx.notify();
    }

    fn move_to_document_edge(&mut self, end: bool, select: bool, cx: &mut Context<Self>) {
        self.start_caret_navigation();
        self.apply_vertical_move(if end { self.edit.text.len() } else { 0 }, select, cx);
    }

    fn move_vertical(&mut self, down: bool, select: bool, cx: &mut Context<Self>) {
        if !self.config.multiline {
            return;
        }
        let Some(layout) = self.last_layout.as_ref() else {
            return;
        };
        let display_cursor = self.display_offset(self.edit.cursor());
        let current = layout.cursor_point_with_affinity(display_cursor, self.caret_affinity);
        let y = if down {
            current.y + layout.line_height
        } else {
            current.y - layout.line_height
        };
        if y < Pixels::ZERO || y >= layout.height() {
            self.move_to_document_edge(down, select, cx);
            return;
        }
        let goal_x = self.goal_x.unwrap_or(current.x);
        let (target, affinity) = layout.caret_for_point(point(goal_x, y));
        let offset = self.content_offset(target);
        self.history.break_group();
        self.goal_x = Some(goal_x);
        self.caret_affinity = affinity;
        self.apply_vertical_move(offset, select, cx);
    }

    fn apply_vertical_move(&mut self, offset: usize, select: bool, cx: &mut Context<Self>) {
        self.previous_caret = None;
        self.page_scroll = None;
        self.cursor_visible = true;
        if select {
            self.edit.select_to(offset);
        } else {
            self.edit.move_to(offset);
        }
        cx.notify();
    }

    fn text_area_max_scroll(&self) -> Option<Pixels> {
        let layout = self.last_layout.as_ref()?;
        let bounds = self.last_bounds?;
        Some(
            (layout.height() + self.config.padding_block * 2.0 - bounds.size.height)
                .max(Pixels::ZERO),
        )
    }

    fn scroll_text_area(&mut self, delta: Pixels, cx: &mut Context<Self>) -> bool {
        let Some(max_scroll) = self.text_area_max_scroll() else {
            return false;
        };
        let (current, _, paging) = self
            .page_scroll
            .map_or((self.scroll.y, 0.0, false), |scroll| {
                scroll.sample(Instant::now())
            });
        let current = current.clamp(Pixels::ZERO, max_scroll);
        let offset = (current + delta).clamp(Pixels::ZERO, max_scroll);
        if offset == current {
            return false;
        }
        if paging {
            // Chromium consumes wheel deltas while a keyboard page scroll is in flight.
            return true;
        }
        self.page_scroll = None;
        self.scroll.y = offset;
        cx.notify();
        true
    }

    fn scroll_text_area_page(&mut self, down: bool, cx: &mut Context<Self>) {
        let (Some(bounds), Some(max_scroll)) = (self.last_bounds, self.text_area_max_scroll())
        else {
            cx.propagate();
            return;
        };
        let height = bounds.size.height;
        let step = (height * 0.875).floor().max(height - px(40.0));
        let now = Instant::now();
        let pending_target = self
            .page_scroll
            .map_or(self.scroll.y, |scroll| scroll.target)
            .clamp(Pixels::ZERO, max_scroll);
        let target =
            (pending_target + if down { step } else { -step }).clamp(Pixels::ZERO, max_scroll);
        let (offset, velocity, running) = self
            .page_scroll
            .map_or((self.scroll.y, 0.0, false), |scroll| scroll.sample(now));
        if target == pending_target {
            if !running {
                cx.propagate();
            }
            return;
        }
        let offset = offset.clamp(Pixels::ZERO, max_scroll);
        self.page_scroll = PageScroll::new(offset, target, now, velocity);
        self.scroll.y = if self.page_scroll.is_some() {
            offset
        } else {
            target
        };
        cx.notify();
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.multiline {
            self.end_composition(cx);
            self.insert_text(
                "\n",
                self.edit.selection.clone(),
                EditKind::Paragraph,
                window,
                cx,
            );
        } else {
            self.emit_submit_cx(window, cx);
        }
    }

    fn submit_anyway(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.emit_submit_cx(window, cx);
    }

    fn copy(&self, cx: &mut App) {
        if !self.masked() && self.edit.has_selection() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.edit.selected_text().to_string(),
            ));
        }
    }

    fn cut(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() || self.masked() {
            return;
        }
        if self.edit.has_selection() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.edit.selected_text().to_string(),
            ));
            self.end_composition(cx);
            self.splice(
                "",
                self.edit.selection.clone(),
                None,
                EditKind::Atomic,
                window,
                cx,
            );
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
        self.end_composition(cx);
        self.insert_text(
            &text,
            self.edit.selection.clone(),
            EditKind::Atomic,
            window,
            cx,
        );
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
        let current = parse_number(&self.edit.text).unwrap_or(0.0);
        if let Some(next) = config.step_by(current, steps, shift) {
            self.set_number(next, window, cx);
        }
    }

    fn set_number(&mut self, value: f64, window: &mut Window, cx: &mut Context<Self>) {
        let formatted = format_number(value);
        if formatted != self.edit.text {
            self.set_value(formatted, cx);
            self.cursor_visible = true;
            self.emit_change_cx(window, cx);
        }
    }

    fn number_bound(&mut self, upper: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.editable()
            && let Some(bound) = self.config.number.and_then(|config| config.bound(upper))
        {
            self.set_number(bound, window, cx);
        }
    }

    /// Normalise the value on blur: numbers are clamped and formatted.
    fn commit_on_blur(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.end_composition(cx);
        self.history.break_group();
        if let Some(config) = self.config.number
            && config.snap_on_blur
            && self.editable()
            && let Some(value) = parse_number(&self.edit.text)
        {
            self.set_number(config.clamp(value, None), window, cx);
        }
        self.cursor_visible = true;
        self.commit(window, cx);
        cx.notify();
    }

    fn clear_value(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editable() {
            return;
        }
        self.stop_selection_drag();
        self.edit = EditBuffer::new("");
        self.history = EditHistory::default();
        self.marked_range = None;
        self.reset_caret_navigation();
        self.cursor_visible = true;
        self.emit_change_cx(window, cx);
        self.focus_handle.focus(window, cx);
        cx.notify();
    }

    // -- mouse interactions ------------------------------------------------------------------

    fn caret_for_window_point(&self, position: Point<Pixels>) -> (usize, Option<CaretAffinity>) {
        let (Some(layout), Some(bounds)) = (self.last_layout.as_ref(), self.last_bounds.as_ref())
        else {
            return (self.edit.cursor(), self.caret_affinity);
        };
        let local = point(
            position.x - (bounds.origin.x - self.scroll.x),
            position.y - (bounds.origin.y + self.config.padding_block - self.scroll.y),
        );
        let (offset, affinity) = layout.caret_for_point(local);
        (self.content_offset(offset), affinity)
    }

    fn focus_and_place_cursor(
        &mut self,
        position: Point<Pixels>,
        click_count: usize,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.config.disabled {
            return;
        }
        self.focus_handle.focus(window, cx);
        self.history.break_group();
        let (offset, affinity) = self.caret_for_window_point(position);
        let (unit, initial) = if extend {
            let anchor = if self.edit.reversed {
                self.edit.selection.end
            } else {
                self.edit.selection.start
            };
            self.edit.select_to(offset);
            (SelectionUnit::Character, anchor..anchor)
        } else {
            let unit = SelectionUnit::from_click_count(click_count);
            let initial = unit.range_at(&self.edit.text, offset);
            self.edit.selection = initial.clone();
            self.edit.reversed = false;
            (unit, initial)
        };
        self.selection_drag = Some((unit, initial));
        self.goal_x = None;
        self.caret_affinity = affinity;
        self.cursor_visible = true;
        cx.notify();
    }

    fn stop_selection_drag(&mut self) {
        self.selection_drag = None;
        self.drag_position = None;
        self.drag_task = None;
    }

    fn drag_selection(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        self.page_scroll = None;
        self.extend_selection_to(position, cx);
        let outside = self.last_bounds.is_some_and(|bounds| {
            if self.config.multiline {
                position.y < bounds.top() || position.y >= bounds.bottom()
            } else {
                position.x < bounds.left() || position.x >= bounds.right()
            }
        });
        self.drag_position = outside.then_some(position);
        if !outside {
            self.drag_task = None;
        } else if self.drag_task.is_none() {
            self.drag_task = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(40))
                        .await;
                    let moved = this.update(cx, |state, cx| {
                        let Some(position) = state.drag_position else {
                            return false;
                        };
                        let before = state.edit.cursor();
                        state.extend_selection_to(position, cx);
                        if before == state.edit.cursor() {
                            state.drag_task = None;
                            return false;
                        }
                        true
                    });
                    if !moved.unwrap_or(false) {
                        break;
                    }
                }
            }));
        }
    }

    fn extend_selection_to(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        self.history.break_group();
        let (offset, affinity) = self.caret_for_window_point(position);
        let Some((unit, initial)) = &self.selection_drag else {
            return;
        };
        let target = unit.range_at(&self.edit.text, offset);
        let (anchor, end) = selection_endpoints(initial, target);
        self.edit.move_to(anchor);
        self.edit.select_to(end);
        self.goal_x = None;
        self.caret_affinity = affinity;
        cx.notify();
    }

    // -- caret blink -------------------------------------------------------------------------

    fn sync_cursor_blink(&mut self, window: &Window, cx: &mut Context<Self>) {
        let show_caret = window.is_window_active()
            && self.focus_handle.is_focused(window)
            && !self.config.disabled
            && !self.edit.has_selection();
        if show_caret {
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
                                state.cursor_visible = !state.cursor_visible;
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
        let range = self.edit.byte_range(&range_utf16);
        actual_range.replace(self.edit.utf16_range(&range));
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
            range: self.edit.utf16_range(&self.edit.selection),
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
            .map(|range| self.edit.utf16_range(range))
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.end_composition(cx);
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
            Some(range) => self.edit.byte_range(&range),
            None => self
                .marked_range
                .clone()
                .unwrap_or_else(|| self.edit.selection.clone()),
        };
        let kind = if self.marked_range.is_some() {
            EditKind::Composition
        } else {
            EditKind::Typing
        };
        self.insert_text(new_text, range, kind, window, cx);
        self.end_composition(cx);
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
            Some(range) => self.edit.byte_range(&range),
            None => self
                .marked_range
                .clone()
                .unwrap_or_else(|| self.edit.selection.clone()),
        };
        if self.marked_range.is_none() {
            self.history.break_group();
        }
        let filtered = filter_insert(self.config.filter, &self.edit.text, &range, new_text);
        if filtered.is_empty() && !new_text.is_empty() {
            return;
        }
        let start = range.start;
        let selected_range = new_selected_range_utf16.map(|selection| {
            let selection = utf16_range_to_utf8(&filtered, &selection);
            start + selection.start..start + selection.end
        });
        if self.splice(
            &filtered,
            range,
            selected_range,
            EditKind::Composition,
            window,
            cx,
        ) {
            if filtered.is_empty() {
                self.end_composition(cx);
            } else {
                self.marked_range = Some(start..start + filtered.len());
            }
        }
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.last_layout.as_ref()?;
        let range = self.edit.byte_range(&range_utf16);
        let display = self.display_range(&range);
        let affinity = (display.is_empty() && self.edit.cursor() == range.start)
            .then_some(self.caret_affinity)
            .flatten();
        let start = layout.cursor_point_with_affinity(display.start, affinity);
        let end = layout.cursor_point_with_affinity(display.end, affinity);
        let origin = point(
            element_bounds.origin.x - self.scroll.x,
            element_bounds.origin.y + self.config.padding_block - self.scroll.y,
        );
        if layout.paragraphs.iter().any(|line| line.shape.prefix > 0)
            && let Some(mut selection) = layout
                .selection_quads(display, None)
                .into_iter()
                .reduce(|first, next| first.union(&next))
        {
            selection.origin += origin;
            return Some(selection);
        }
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
            bounds.origin.y + self.config.padding_block - self.scroll.y,
        );
        let local = point(position.x - origin.x, position.y - origin.y);
        let (display, _) = layout.caret_for_point(local);
        Some(self.edit.utf16_offset(self.content_offset(display)))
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

// ---------------------------------------------------------------------------------------------
// The text element: shaping, painting, IME input, mouse selection and scrolling
// ---------------------------------------------------------------------------------------------

fn text_runs(shape: &InputShape, marked: Option<Range<usize>>, len: usize) -> Vec<TextRun> {
    let mut font = gpui::font(shape.font_family.clone());
    font.weight = shape.font_weight;
    if shape.rtl && shape.multiline {
        static FALLBACKS: std::sync::OnceLock<gpui::FontFallbacks> = std::sync::OnceLock::new();
        font.fallbacks = Some(
            FALLBACKS
                .get_or_init(|| {
                    gpui::FontFallbacks::from_fonts(
                        ["Helvetica Neue", "Helvetica", "Arial"]
                            .map(str::to_owned)
                            .to_vec(),
                    )
                })
                .clone(),
        );
    }
    let base = TextRun {
        len,
        font,
        color: shape.color,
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
                        color: Some(shape.color),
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

fn marked_in(
    marked: Option<&Range<usize>>,
    segment: &Range<usize>,
    prefix: usize,
) -> Option<Range<usize>> {
    let marked = marked?;
    let start = marked.start.max(segment.start);
    let end = marked.end.min(segment.end);
    (start < end).then(|| start - segment.start + prefix..end - segment.start + prefix)
}

struct InputElement {
    state: Entity<TextInputState>,
    config: InputConfig,
}

#[derive(Clone, PartialEq)]
struct InputShape {
    text: SharedString,
    placeholder: bool,
    marked: Option<Range<usize>>,
    font_family: SharedString,
    font_size: Pixels,
    font_weight: FontWeight,
    line_height: Pixels,
    color: Hsla,
    rtl: bool,
    multiline: bool,
    viewport_width: Pixels,
}

struct ShapedInput {
    shape: InputShape,
    layout: Rc<TextLayout>,
}

fn matching_bytes(old: &[u8], new: &[u8], from_end: bool) -> usize {
    let limit = old.len().min(new.len());
    let mut matched = 0;
    while matched < limit {
        let len = (limit - matched).min(256);
        let block = |size: usize| {
            let start = if from_end {
                size - matched - len
            } else {
                matched
            };
            start..start + len
        };
        let a = &old[block(old.len())];
        let b = &new[block(new.len())];
        if a != b {
            let pairs = a.iter().zip(b);
            return matched
                + if from_end {
                    pairs.rev().take_while(|(x, y)| x == y).count()
                } else {
                    pairs.take_while(|(x, y)| x == y).count()
                };
        }
        matched += len;
    }
    matched
}

fn needs_directional_layout(text: &str) -> bool {
    !text.is_ascii()
        && text.chars().any(|character| {
            !character.is_ascii()
                && matches!(
                    bidi_class(character),
                    BidiClass::R
                        | BidiClass::AL
                        | BidiClass::AN
                        | BidiClass::RLE
                        | BidiClass::RLO
                        | BidiClass::RLI
                        | BidiClass::FSI
                )
        })
}

struct ReusableParagraphs<'a> {
    directional: bool,
    prefix: &'a [ParagraphLayout],
    changed: Range<usize>,
    suffix: &'a [ParagraphLayout],
}

impl ShapedInput {
    fn reusable_paragraphs(&self, next: &InputShape) -> Option<ReusableParagraphs<'_>> {
        let previous_text = &self.shape.text;
        let compatible_shape = InputShape {
            text: previous_text.clone(),
            marked: self.shape.marked.clone(),
            ..next.clone()
        };
        if self.shape != compatible_shape {
            return None;
        }

        let old = previous_text.as_bytes();
        let new = next.text.as_bytes();
        let old_mark = self.shape.marked.as_ref();
        let new_mark = next.marked.as_ref();
        let prefix_limit = old_mark
            .map_or(old.len(), |mark| mark.start)
            .min(new_mark.map_or(new.len(), |mark| mark.start));
        let shared_prefix = matching_bytes(&old[..prefix_limit], &new[..prefix_limit], false);
        let start = new[..shared_prefix]
            .iter()
            .rposition(|&byte| byte == b'\n')
            .map_or(0, |newline| newline + 1);
        let paragraphs = &self.layout.paragraphs;
        let prefix_count = paragraphs.partition_point(|paragraph| paragraph.start < start);
        let old_suffix = old_mark.map_or(start, |mark| start.max(mark.end.min(old.len())));
        let new_suffix = new_mark.map_or(start, |mark| start.max(mark.end.min(new.len())));
        let shared_suffix = matching_bytes(&old[old_suffix..], &new[new_suffix..], true);
        let suffix_start = new.len() - shared_suffix;
        let boundary = new[suffix_start..].iter().position(|&byte| byte == b'\n');
        let (end, suffix) = boundary
            .and_then(|newline| {
                let end = suffix_start + newline;
                let old_start = old.len() - (new.len() - end - 1);
                let index = paragraphs
                    .binary_search_by_key(&old_start, |paragraph| paragraph.start)
                    .ok()?;
                Some((end, &paragraphs[index..]))
            })
            .unwrap_or((new.len(), &[]));
        let directional = self.layout.paragraphs.first()?.shape.prefix != 0;
        let check = if directional {
            &next.text[..]
        } else {
            &next.text[start..end]
        };
        if directional != (next.rtl || needs_directional_layout(check)) {
            return None;
        }
        Some(ReusableParagraphs {
            directional,
            prefix: &paragraphs[..prefix_count],
            changed: start..end,
            suffix,
        })
    }
}

struct PrepaintState {
    layout: Rc<TextLayout>,
    origin: Point<Pixels>,
    clip: Bounds<Pixels>,
    selection: Vec<PaintQuad>,
    cursor: Option<PaintQuad>,
}

impl InputElement {
    fn shape(
        &self,
        window: &mut Window,
        cx: &App,
        width: Pixels,
        overflowing: bool,
    ) -> Rc<TextLayout> {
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
        let shape = InputShape {
            text,
            placeholder,
            marked,
            font_family: self.config.font_family.clone(),
            font_size: self.config.font_size,
            font_weight: self.config.font_weight,
            line_height: self.config.line_height,
            color,
            rtl: self.config.rtl,
            multiline: self.config.multiline,
            viewport_width: if self.config.rtl || self.config.multiline {
                width
            } else {
                Pixels::ZERO
            },
        };
        let mut cache = if overflowing {
            state.overflow_shape_cache.borrow_mut()
        } else {
            state.shape_cache.borrow_mut()
        };
        if let Some(cached) = cache.as_ref().filter(|cached| cached.shape == shape) {
            return cached.layout.clone();
        }
        let layout = Rc::new(Self::shape_text(window, &shape, cache.as_ref()));
        *cache = Some(ShapedInput {
            shape,
            layout: layout.clone(),
        });
        layout
    }

    fn shape_text(
        window: &mut Window,
        shape: &InputShape,
        previous: Option<&ShapedInput>,
    ) -> TextLayout {
        let InputShape {
            text,
            placeholder,
            marked,
            font_size,
            line_height,
            rtl,
            multiline,
            viewport_width,
            ..
        } = shape;
        let wrap_width = if *rtl && !*multiline {
            (*viewport_width - px(2.0)).max(Pixels::ZERO)
        } else {
            *viewport_width
        };
        let text_system = window.text_system();
        let mut lines = Vec::new();
        let retained = if *multiline {
            previous.and_then(|previous| previous.reusable_paragraphs(shape))
        } else {
            None
        };
        let changed = retained
            .as_ref()
            .map_or(0..text.len(), |reuse| reuse.changed.clone());
        let directional = retained.as_ref().map_or_else(
            || *rtl || needs_directional_layout(text),
            |reuse| reuse.directional,
        );
        let mut paragraph_start = changed.start;
        if directional {
            let mark = if *rtl { '\u{200f}' } else { '\u{200e}' };
            let prefix = mark.len_utf8();
            let shape_line = |text: &str, start: usize| {
                let marked_line = marked_in(marked.as_ref(), &(start..start + text.len()), prefix);
                let runs = text_runs(shape, marked_line, text.len() + prefix);
                text_system
                    .shape_text(
                        format!("{mark}{text}").into(),
                        *font_size,
                        &runs,
                        None,
                        None,
                    )
                    .ok()
                    .and_then(|mut lines| lines.pop())
            };
            for text in text[changed.clone()].split('\n') {
                if let Some(paragraph) = shape_line(text, paragraph_start) {
                    if *multiline && paragraph.width() > wrap_width {
                        let clusters = directional_clusters(&paragraph, prefix, *rtl);
                        for range in soft_wrap_ranges(text, &clusters, wrap_width) {
                            let start = paragraph_start + range.start;
                            if let Some(line) = shape_line(&text[range], start) {
                                lines.push((start, prefix, line));
                            }
                        }
                    } else {
                        lines.push((paragraph_start, prefix, paragraph));
                    }
                }
                paragraph_start += text.len() + 1;
            }
        } else {
            let tail = if changed.start == 0 && changed.end == text.len() {
                text.clone()
            } else {
                text[changed.clone()].to_owned().into()
            };
            let runs = text_runs(shape, marked_in(marked.as_ref(), &changed, 0), tail.len());
            let wrapped = text_system
                .shape_text(
                    tail,
                    *font_size,
                    &runs,
                    multiline.then_some(wrap_width),
                    None,
                )
                .unwrap_or_default();
            for mut paragraph in wrapped {
                if *multiline {
                    wrap_with_hanging_spaces(&mut paragraph, wrap_width);
                }
                let len = paragraph.text.len();
                lines.push((paragraph_start, 0, paragraph));
                paragraph_start += len + 1;
            }
        }
        if let Some(reuse) = retained {
            let mut layout = TextLayout {
                line_height: *line_height,
                width: *viewport_width,
                rtl_width: rtl.then_some(wrap_width),
                placeholder: *placeholder,
                ..TextLayout::default()
            };
            layout.extend_reused(reuse.prefix, 0);
            layout.extend_wrapped(lines);
            layout.extend_reused(reuse.suffix, changed.end + 1);
            return layout;
        }
        let width = if *multiline {
            *viewport_width
        } else {
            lines.first().map_or(px(0.0), |(_, _, line)| line.width())
        };
        let rtl_width = rtl.then(|| {
            if *multiline || *placeholder {
                wrap_width
            } else {
                wrap_width.max(width)
            }
        });
        TextLayout::from_wrapped(lines, *line_height, width, rtl_width, *placeholder)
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
        if let Some(height) = self.config.height {
            style.size.height = height.into();
            return (window.request_layout(style, [], cx), ());
        }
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
                        rows =
                            rows.max(element.shape(window, cx, width, false).total_visual_lines());
                    }
                    if let Some(max_rows) = config.max_rows {
                        rows = rows.min(max_rows.max(1));
                    }
                    size(
                        width,
                        config.line_height * rows.max(1) as f32 + config.padding_block * 2.0,
                    )
                },
            );
            return (layout_id, ());
        }
        style.size.height = if let Some(rows) = self.config.rows {
            self.config.line_height * rows.max(1) as f32 + self.config.padding_block * 2.0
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
        let visible_height = if self.config.multiline {
            bounds.size.height - self.config.padding_block * 2.0
        } else {
            self.config.line_height
        };
        let field = bounds;
        let mut bounds = bounds;
        let mut layout = self.shape(window, cx, bounds.size.width, false);
        let scrollbar_width = self.config.scrollbar_width;
        if self.config.multiline
            && !self.config.disabled
            && layout.height() > visible_height
            && scrollbar_width > Pixels::ZERO
            && bounds.size.width > scrollbar_width
        {
            if self.config.rtl {
                bounds.origin.x += scrollbar_width;
            }
            bounds.size.width -= scrollbar_width;
            layout = self.shape(window, cx, bounds.size.width, true);
        }
        let (
            content_cursor,
            display_selection,
            stored_scroll,
            mut page_scroll,
            focused,
            has_selection,
            cursor_visible,
            previous_caret,
            caret_affinity,
        ) = {
            let state = self.state.read(cx);
            (
                state.display_offset(state.edit.cursor()),
                state.display_range(&state.edit.selection),
                state.scroll,
                state.page_scroll,
                state.focus_handle.is_focused(window) && !state.config.disabled,
                state.edit.has_selection(),
                state.cursor_visible,
                state.previous_caret,
                state.caret_affinity,
            )
        };
        let cursor_point = layout.cursor_point_with_affinity(content_cursor, caret_affinity);
        let mut scroll_x = px(0.0);
        let mut scroll_y = px(0.0);
        if self.config.multiline {
            let max_scroll = (layout.height() - visible_height).max(px(0.0));
            if max_scroll == Pixels::ZERO || self.config.disabled {
                page_scroll = None;
            }
            let stored_y = stored_scroll.y.clamp(Pixels::ZERO, max_scroll);
            let mut caret_scroll = stored_y;
            if focused && previous_caret != Some(cursor_point) {
                if cursor_point.y < stored_y {
                    caret_scroll = cursor_point.y;
                } else if cursor_point.y + self.config.line_height > stored_y + visible_height {
                    caret_scroll = cursor_point.y + self.config.line_height - visible_height;
                }
            }
            scroll_y = caret_scroll;
            let adjustment = caret_scroll - stored_y;
            if let Some(mut animation) = page_scroll.take() {
                animation.translate(adjustment);
                let (offset, _, running) = animation.sample(Instant::now());
                scroll_y = offset;
                if running {
                    page_scroll = Some(animation);
                    window.request_animation_frame();
                }
            }
            scroll_y = scroll_y.clamp(px(0.0), max_scroll);
        } else {
            page_scroll = None;
            let max_scroll = if self.config.rtl && layout.placeholder {
                Pixels::ZERO
            } else {
                (layout.width - bounds.size.width + px(2.0)).max(Pixels::ZERO)
            };
            if self.config.rtl && previous_caret.is_none() {
                scroll_x = max_scroll;
            }
            if focused {
                if !self.config.rtl || previous_caret.is_some() {
                    scroll_x = stored_scroll.x.max(px(0.0));
                }
                if cursor_point.x < scroll_x {
                    scroll_x = cursor_point.x;
                } else if cursor_point.x > scroll_x + bounds.size.width - px(2.0) {
                    scroll_x = cursor_point.x - bounds.size.width + px(2.0);
                }
            }
            scroll_x = scroll_x.clamp(px(0.0), max_scroll);
        }
        let scroll = point(scroll_x, scroll_y);
        let origin = point(
            bounds.origin.x - scroll.x,
            bounds.origin.y + self.config.padding_block - scroll.y,
        );

        let viewport = window.content_mask().bounds;
        if focused
            && previous_caret != Some(cursor_point)
            && self.state.read(cx).selection_drag.is_none()
        {
            let mut target = field;
            if !self.config.multiline {
                target.origin.y -= (self.config.size.height() - field.size.height) / 2.;
                target.size.height = self.config.size.height();
            }
            if target.size.height > viewport.size.height {
                target.origin.y = origin.y + cursor_point.y;
                target.size.height = self.config.line_height;
            }
            if target.size.width > viewport.size.width {
                target.origin.x = origin.x + cursor_point.x;
                target.size.width = px(1.5);
            }
            window.request_autoscroll(target);
        }
        let visible = bounds.intersect(&viewport);
        let selection = layout
            .selection_quads(
                display_selection,
                Some(visible.top() - origin.y..visible.bottom() - origin.y),
            )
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
            let mut cursor_x = cursor_point.x + origin.x;
            if self.config.rtl && self.config.multiline {
                cursor_x = cursor_x.min(bounds.right() - px(1.5));
            }
            Some(fill(
                Bounds::new(
                    point(cursor_x, cursor_point.y + origin.y + px(1.0)),
                    size(px(1.5), self.config.line_height - px(2.0)),
                ),
                self.config.cursor_color,
            ))
        } else {
            None
        };

        let vertical_overflow = self.config.multiline && layout.height() > visible_height;
        let overflow_changed = self.state.update(cx, |state, _cx| {
            let changed = state.vertical_overflow != vertical_overflow;
            state.vertical_overflow = vertical_overflow;
            state.last_layout = Some(layout.clone());
            state.last_bounds = Some(bounds);
            state.previous_caret = focused.then_some(cursor_point);
            state.scroll = scroll;
            state.page_scroll = page_scroll;
            changed
        });
        if overflow_changed
            && self.config.clearable
            && !self.config.disabled
            && !self.config.read_only
        {
            let state = self.state.clone();
            window.defer(cx, move |_, cx| state.update(cx, |_, cx| cx.notify()));
        }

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
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.state.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(prepaint.clip, self.state.clone()),
            cx,
        );

        // Extend the selection while the left mouse button is held, including outside the field.
        let state = self.state.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _window, cx| {
            if phase != DispatchPhase::Bubble || !event.dragging() {
                return;
            }
            if state.read(cx).selection_drag.is_none() {
                return;
            }
            state.update(cx, |state, cx| state.drag_selection(event.position, cx));
        });
        let state = self.state.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _window, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            if state.read(cx).selection_drag.is_some() {
                state.update(cx, |state, _cx| state.stop_selection_drag());
            }
        });

        window.with_content_mask(
            Some(ContentMask {
                bounds: prepaint.clip,
            }),
            |window| {
                for quad in prepaint.selection.drain(..) {
                    window.paint_quad(quad);
                }
                let layout = &prepaint.layout;
                let overhang = self.config.font_size.max(layout.line_height) * 2.0;
                let clip = window.content_mask().bounds;
                let first = layout.first_paragraph_after(clip.top() - prepaint.origin.y - overhang);
                for paragraph in &layout.paragraphs[first..] {
                    let top = prepaint.origin.y + layout.line_height * paragraph.first_row as f32;
                    if top >= clip.bottom() + overhang {
                        break;
                    }
                    let origin = point(prepaint.origin.x, top);
                    let _ = paragraph.shape.shaped.paint(
                        origin,
                        prepaint.layout.line_height,
                        if prepaint.layout.rtl_width.is_some() {
                            TextAlign::Right
                        } else {
                            TextAlign::Left
                        },
                        prepaint.layout.rtl_width.map(|width| {
                            Bounds::new(origin, size(width, prepaint.layout.line_height))
                        }),
                        window,
                        cx,
                    );
                }
                if let Some(cursor) = prepaint.cursor.take() {
                    window.paint_quad(cursor);
                }
            },
        );
    }
}

impl Render for TextInputState {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_cursor_blink(window, cx);
        if self.blur_subscription.is_none() {
            let handle = self.focus_handle.clone();
            self.blur_subscription = Some(cx.on_blur(&handle, window, |state, window, cx| {
                state.stop_selection_drag();
                let editor = cx.weak_entity();
                window.defer(cx, move |window, cx| {
                    let _ = editor.update(cx, |state, cx| state.commit_on_blur(window, cx));
                });
            }));
        }

        let config = self.config.clone();
        let has_value = !self.edit.text.is_empty();
        let has_clear = config.clearable && has_value && !config.disabled && !config.read_only;
        let theme = cx.theme().clone();
        let entity = cx.entity();
        let padding_end = if config.multiline && has_clear {
            match config.size {
                TextInputSize::Xs | TextInputSize::S | TextInputSize::M => px(26.0),
                TextInputSize::L | TextInputSize::Xl => px(36.0),
            }
        } else {
            config.padding_end
        };

        let mut root = div()
            .id(ElementId::Name(config.id.clone()))
            .when(window.is_a11y_active(), |root| {
                let role = if config.password {
                    gpui::Role::PasswordInput
                } else if config.multiline {
                    gpui::Role::MultilineTextInput
                } else if config.number.is_some() {
                    gpui::Role::SpinButton
                } else if config.accessibility.combo_expanded.is_some() {
                    gpui::Role::EditableComboBox
                } else {
                    gpui::Role::TextInput
                };
                let value = if config.password {
                    MASK_CHAR.repeat(self.edit.text.chars().count()).into()
                } else {
                    self.display_text()
                };
                let name = config
                    .accessibility
                    .label
                    .clone()
                    .unwrap_or_else(|| config.placeholder.clone());
                let disabled = config.disabled;
                let read_only = config.read_only;
                let invalid = config.accessibility.invalid;
                let expanded = config.accessibility.combo_expanded;
                root.role(role)
                    .aria_value(value)
                    .when_some(config.number, |root, number| {
                        number.accessible_field(
                            root,
                            &entity,
                            parse_number(&self.edit.text),
                            self.editable(),
                        )
                    })
                    .when(!name.is_empty(), |root| root.aria_label(name))
                    .when(!config.placeholder.is_empty(), |root| {
                        root.aria_placeholder(config.placeholder.clone())
                    })
                    .when_some(config.accessibility.description.clone(), |root, text| {
                        root.aria_description(text)
                    })
                    .when_some(expanded, |root, open| root.aria_expanded(open))
                    .a11y_synthetic_children(move |tree| {
                        let node = tree.parent_node();
                        if disabled {
                            node.set_disabled();
                        }
                        if read_only {
                            node.set_read_only();
                        }
                        if invalid {
                            node.set_invalid(gpui::accesskit::Invalid::True);
                        }
                        if expanded.is_some() {
                            node.set_has_popup(gpui::accesskit::HasPopup::Listbox);
                        }
                    })
            })
            .key_context(if config.multiline {
                "TextInput TextArea"
            } else if config.number.is_some() {
                "TextInput NumberInput"
            } else {
                "TextInput"
            })
            .when(!config.disabled, |element| {
                element
                    .track_focus(&self.focus_handle.clone().tab_stop(true))
                    .cursor(CursorStyle::IBeam)
            })
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .pl(config.padding_start)
            .pr(padding_end)
            .when(config.rtl, |element| {
                element
                    .flex_row_reverse()
                    .pl(padding_end)
                    .pr(config.padding_start)
            })
            .when(!config.multiline, |element| element.h_full())
            .when(config.multiline, |element| element.relative().items_start())
            .when(config.multiline && !config.disabled, |element| {
                element.on_scroll(cx.listener(|state, event: &ScrollEvent, _, cx| {
                    let mut delta = event.delta.pixel_delta(state.config.line_height);
                    if event.delta.precise() {
                        state.scroll_gesture.filter(&mut delta, event.touch_phase);
                    }
                    if state.scroll_text_area(-delta.y, cx) {
                        cx.stop_propagation();
                    }
                }))
            });

        root = root.child(div().flex_1().min_w_0().child(InputElement {
            state: entity.clone(),
            config: config.clone(),
        }));

        if has_clear {
            let state = entity.clone();
            let id = format!("{}-clear", config.id);
            let handle =
                crate::styling::keyed_focus_handle(ElementId::Name(id.clone().into()), window, cx)
                    .0
                    .tab_stop(true);
            let button = div()
                .id(ElementId::Name(id.into()))
                .role(gpui::Role::Button)
                .aria_label("Clear")
                .track_focus(&handle)
                .flex()
                .size(config.size.action_side())
                .items_center()
                .justify_center()
                .rounded(config.size.action_radius(&theme))
                .cursor_pointer()
                .text_color(theme.color.text_hint)
                .hover(|element| element.text_color(theme.color.text_primary))
                .child(Icon::new(IconName::Xmark))
                .on_click(move |_, window, cx| {
                    state.update(cx, |state, cx| state.clear_value(window, cx));
                });
            let button = crate::styling::keyboard_focus_ring(
                button,
                &handle,
                theme.color.line_focus,
                px(0.0),
                window,
                cx,
            );
            let mut wrapper = div()
                .flex_shrink_0()
                .capture_any_mouse_down(prevent_action_focus);
            if config.multiline {
                let (end, top) = match config.size {
                    TextInputSize::Xs | TextInputSize::S | TextInputSize::M => (2.0, 1.0),
                    TextInputSize::L | TextInputSize::Xl => (3.0, 3.0),
                };
                let end = if self.vertical_overflow {
                    config.scrollbar_width
                } else {
                    px(end)
                } - config.clear_end_border;
                wrapper = wrapper
                    .absolute()
                    .top(px(top))
                    .when(config.rtl, |element| element.left(end))
                    .when(!config.rtl, |element| element.right(end));
            } else {
                let margin = config.size.clear_margin_end();
                wrapper = wrapper
                    .when(config.rtl, |element| element.ml(margin))
                    .when(!config.rtl, |element| element.mr(margin));
            }
            root = root.child(wrapper.child(button));
        }

        if config.multiline && !config.disabled {
            let metrics = entity.clone();
            let scroll_to = entity;
            let scrollbar = self.scrollbar.get_or_insert_with(Default::default).clone();
            root = root.child(vertical_scrollbar_for_layout(
                scrollbar,
                &theme,
                if config.rtl {
                    Direction::Rtl
                } else {
                    Direction::Ltr
                },
                if config.resize_vertical {
                    TEXT_AREA_RESIZE_GRIP_SIZE
                } else {
                    Pixels::ZERO
                },
                move |cx| {
                    let state = metrics.read(cx);
                    (
                        state.text_area_max_scroll().unwrap_or(Pixels::ZERO),
                        state.scroll.y,
                    )
                },
                move |position, cx| {
                    scroll_to.update(cx, |state, cx| {
                        if let Some(max) = state.text_area_max_scroll() {
                            state.scroll.y = position.clamp(Pixels::ZERO, max);
                            state.page_scroll = None;
                            cx.notify();
                        }
                    });
                },
            ));
        }

        if self.on_commit.is_some() {
            root = root.on_key_up(cx.listener(|state, event: &gpui::KeyUpEvent, window, cx| {
                if event.keystroke.key == "enter" && state.marked_range.is_none() {
                    state.commit(window, cx);
                }
            }));
        }

        root.on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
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
            .on_action(cx.listener(|state, _: &NumberHome, window, cx| {
                state.number_bound(false, window, cx);
            }))
            .on_action(cx.listener(|state, _: &NumberEnd, window, cx| {
                state.number_bound(true, window, cx);
            }))
            .on_action(cx.listener(Self::on_word_left))
            .on_action(cx.listener(Self::on_word_right))
            .on_action(cx.listener(Self::on_select_word_left))
            .on_action(cx.listener(Self::on_select_word_right))
            .on_action(cx.listener(Self::on_delete_word_backward))
            .on_action(cx.listener(Self::on_delete_word_forward))
            .on_action(cx.listener(Self::on_delete_line_backward))
            .on_action(cx.listener(Self::on_up))
            .on_action(cx.listener(Self::on_down))
            .on_action(cx.listener(Self::on_select_up))
            .on_action(cx.listener(Self::on_select_down))
            .on_action(cx.listener(|state, _: &DocumentStart, _, cx| {
                state.move_to_document_edge(false, false, cx);
            }))
            .on_action(cx.listener(|state, _: &DocumentEnd, _, cx| {
                state.move_to_document_edge(true, false, cx);
            }))
            .on_action(cx.listener(|state, _: &SelectDocumentStart, _, cx| {
                state.move_to_document_edge(false, true, cx);
            }))
            .on_action(cx.listener(|state, _: &SelectDocumentEnd, _, cx| {
                state.move_to_document_edge(true, true, cx);
            }))
            .on_action(cx.listener(|state, _: &PageUp, _, cx| {
                state.scroll_text_area_page(false, cx);
            }))
            .on_action(cx.listener(|state, _: &PageDown, _, cx| {
                state.scroll_text_area_page(true, cx);
            }))
            .on_action(cx.listener(Self::on_submit))
            .on_action(cx.listener(Self::on_submit_anyway))
            .on_action(cx.listener(Self::on_paste))
            .on_action(cx.listener(Self::on_cut))
            .on_action(cx.listener(Self::on_copy))
            .on_action(
                cx.listener(|state, _: &Undo, window, cx| state.restore_edit(false, window, cx)),
            )
            .on_action(
                cx.listener(|state, _: &Redo, window, cx| state.restore_edit(true, window, cx)),
            )
            .on_action(cx.listener(Self::on_show_character_palette))
    }
}

// Action handlers.
impl TextInputState {
    fn on_backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        self.delete(DeleteDirection::Backward, window, cx);
    }

    fn on_delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        self.delete(DeleteDirection::Forward, window, cx);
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
        self.delete(DeleteDirection::WordBackward, window, cx);
    }

    fn on_delete_word_forward(
        &mut self,
        _: &DeleteWordForward,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.delete(DeleteDirection::WordForward, window, cx);
    }

    fn on_delete_line_backward(
        &mut self,
        _: &DeleteLineBackward,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.editable() {
            return;
        }
        self.end_composition(cx);
        let cursor = self.edit.cursor();
        let range = if self.edit.has_selection() {
            self.edit.selection.clone()
        } else {
            self.visual_line_range(cursor).start..cursor
        };
        if !range.is_empty() {
            self.splice("", range, None, EditKind::Atomic, window, cx);
        }
    }

    fn on_up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.number.is_some() {
            self.step_by(1, false, window, cx);
        } else {
            self.move_vertical(false, false, cx);
        }
    }

    fn on_down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.number.is_some() {
            self.step_by(-1, false, window, cx);
        } else {
            self.move_vertical(true, false, cx);
        }
    }

    fn on_select_up(&mut self, _: &SelectUp, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.number.is_some() {
            self.step_by(1, true, window, cx);
        } else {
            self.move_vertical(false, true, cx);
        }
    }

    fn on_select_down(&mut self, _: &SelectDown, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.number.is_some() {
            self.step_by(-1, true, window, cx);
        } else {
            self.move_vertical(true, true, cx);
        }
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
        if self.config.disabled || event.button != MouseButton::Left || window.default_prevented() {
            return;
        }
        self.stop_selection_drag();
        self.focus_and_place_cursor(
            event.position,
            event.click_count,
            event.modifiers.shift,
            window,
            cx,
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Builders
// ---------------------------------------------------------------------------------------------

/// Overrides for Gravity's text control color and border variables.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextInputStyleOverrides {
    pub text: Option<Hsla>,
    pub label: Option<Hsla>,
    pub placeholder: Option<Hsla>,
    pub background: Option<Hsla>,
    pub border: Option<Hsla>,
    pub border_hover: Option<Hsla>,
    pub border_active: Option<Hsla>,
    pub border_width: Option<Pixels>,
    pub corners: Option<CornerRadii>,
    pub focus_outline: Option<Hsla>,
}

impl TextInputStyleOverrides {
    fn inherit(self, theme: Self) -> Self {
        Self {
            text: self.text.or(theme.text),
            label: self.label.or(theme.label),
            placeholder: self.placeholder.or(theme.placeholder),
            background: self.background.or(theme.background),
            border: self.border.or(theme.border),
            border_hover: self.border_hover.or(theme.border_hover),
            border_active: self.border_active.or(theme.border_active),
            border_width: self.border_width.or(theme.border_width),
            corners: self.corners.or(theme.corners),
            focus_outline: self.focus_outline.or(theme.focus_outline),
        }
    }
}

/// Shared visual + behavioural properties of the input family.
#[derive(Default)]
pub(crate) struct InputProps {
    accessibility: InputAccessibility,
    on_field_bounds: Option<FieldBoundsHandler>,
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
    error_inside: bool,
    error_message: Option<SharedString>,
    hint: Option<SharedString>,
    note: Option<AnyElement>,
    clearable: bool,
    password: bool,
    reveal_button: bool,
    copy_button: bool,
    copy_tooltip: bool,
    reveal_tooltip: bool,
    multiline: bool,
    monospace: bool,
    rows: Option<usize>,
    height: Option<Pixels>,
    resize_vertical: bool,
    min_rows: Option<usize>,
    max_rows: Option<usize>,
    start_content: Option<AnyElement>,
    end_content: Option<AnyElement>,
    on_change: Option<ChangeHandler>,
    on_submit: Option<SubmitHandler>,
    on_commit: Option<CommitHandler>,
    filter: TextInputFilter,
    edit_validator: Option<fn(&str) -> bool>,
    number: Option<NumberConfig>,
    style: Option<Box<TextInputStyleOverrides>>,
}

type FieldBoundsHandler = Box<dyn Fn(Bounds<Pixels>, &mut Window, &mut App)>;

#[derive(Default)]
struct TextAreaResize {
    height: Option<Pixels>,
    measured: Pixels,
    drag_offset: Option<Pixels>,
}

const TEXT_AREA_RESIZE_GRIP_SIZE: Pixels = px(12.0);

fn text_area_resize_grip(
    id: &SharedString,
    resize: Entity<TextAreaResize>,
    minimum: Pixels,
    rtl: bool,
    color: Hsla,
) -> impl IntoElement {
    let press = resize.clone();
    div()
        .id(ElementId::Name(format!("{id}-resize-grip").into()))
        .absolute()
        .bottom_0()
        .when_else(rtl, Styled::left_0, Styled::right_0)
        .size(TEXT_AREA_RESIZE_GRIP_SIZE)
        .cursor(CursorStyle::ResizeUpDown)
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            press.update(cx, |resize, cx| {
                resize.drag_offset = Some(resize.measured - event.position.y);
                cx.notify();
            });
            window.prevent_default();
            cx.stop_propagation();
        })
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, cx| {
                    let edge = if rtl { bounds.left() } else { bounds.right() };
                    let inward = if rtl { 1.0 } else { -1.0 };
                    let bottom = bounds.bottom();
                    let mut path = PathBuilder::stroke(px(1.0));
                    for length in [5.0, 8.0] {
                        path.move_to(point(edge + px(2.0 * inward), bottom - px(length)));
                        path.line_to(point(edge + px(length * inward), bottom - px(2.0)));
                    }
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                    if resize.read(cx).drag_offset.is_some() {
                        window.set_window_cursor_style(CursorStyle::ResizeUpDown);
                    }
                    let moving = resize.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                        if phase != DispatchPhase::Capture {
                            return;
                        }
                        let Some(offset) = moving.read(cx).drag_offset else {
                            return;
                        };
                        moving.update(cx, |resize, cx| {
                            if event.pressed_button != Some(MouseButton::Left) {
                                resize.drag_offset = None;
                                cx.notify();
                                return;
                            }
                            let height = (event.position.y + offset).max(minimum);
                            if resize.height != Some(height) {
                                resize.height = Some(height);
                                cx.notify();
                            }
                        });
                    });
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                        if phase == DispatchPhase::Capture
                            && event.button == MouseButton::Left
                            && resize.read(cx).drag_offset.is_some()
                        {
                            resize.update(cx, |resize, cx| {
                                resize.drag_offset = None;
                                cx.notify();
                            });
                        }
                    });
                },
            )
            .size_full(),
        )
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

    fn config(
        &self,
        theme: &Theme,
        rtl: bool,
        password_actions: bool,
        clear_end_border: Pixels,
        style: TextInputStyleOverrides,
    ) -> InputConfig {
        let metrics = self.size.text_metrics(theme);
        let default_text_color = if self.disabled {
            theme.color.text_hint.into()
        } else {
            theme.color.text_primary.into()
        };
        let text_color = style.text.unwrap_or(default_text_color);
        let border_width = style.border_width.unwrap_or(px(1.0));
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
        if self.start_content.is_some() && self.label.is_none() {
            padding_start = px(2.0);
        }
        if password_actions {
            padding_end = Pixels::ZERO;
        } else if self.end_content.is_some() || self.copy_button {
            padding_end = px(2.0);
        }
        InputConfig {
            accessibility: InputAccessibility {
                label: self
                    .accessibility
                    .label
                    .clone()
                    .or_else(|| self.label.clone()),
                description: self
                    .accessibility
                    .description
                    .clone()
                    .or_else(|| self.error_message.clone())
                    .or_else(|| self.hint.clone()),
                invalid: self.invalid,
                combo_expanded: self.accessibility.combo_expanded,
            },
            id: self.id.clone(),
            placeholder: self.placeholder.clone(),
            font_family: if self.monospace {
                theme.font_family(FontFamily::Mono)
            } else {
                theme.text_font_family(self.size.text_variant())
            },
            font_size: metrics.font_size,
            line_height: metrics.line_height,
            font_weight: metrics.font_weight,
            text_color,
            placeholder_color: style
                .placeholder
                .unwrap_or_else(|| theme.color.text_hint.into()),
            selection_color: theme.color.base_selection.into(),
            cursor_color: text_color,
            rtl,
            multiline: self.is_multiline(),
            resize_vertical: self.resize_vertical,
            scrollbar_width: theme.scrollbar_width,
            rows: self.rows,
            height: self
                .height
                .map(|height| (height - border_width * 2.0).max(Pixels::ZERO)),
            min_rows: self.min_rows.unwrap_or(1).max(1),
            max_rows: self.max_rows,
            padding_start,
            padding_end,
            clear_end_border,
            padding_block: if self.multiline {
                self.size.padding_block(theme)
            } else {
                px(0.0)
            },
            password: self.password,
            disabled: self.disabled,
            read_only: self.read_only,
            size: self.size,
            clearable: self.clearable,
            filter: self.filter,
            edit_validator: self.edit_validator,
            number: self.number,
        }
    }

    fn install(&self, config: InputConfig, cx: &mut App) {
        let state = self.state().clone();
        let on_change = self.on_change.clone();
        let on_submit = self.on_submit.clone();
        let on_commit = self.on_commit.clone();
        state.update(cx, |state, cx| {
            state.set_config(config, cx);
            state.set_callbacks(on_change, on_submit, on_commit);
        });
    }

    pub(crate) fn render(mut self, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = cx.theme().clone();
        let rtl = direction(cx).is_rtl();
        let state = self.state().clone();
        let show_copy = self.copy_button && !self.disabled && !state.read(cx).value().is_empty();
        let password_actions = show_copy || self.reveal_button;

        let size = self.size;
        let clear = self.view == TextInputView::Clear;
        let invalid = self.invalid;
        let multiline = self.is_multiline();
        let focused = !self.disabled && state.read(cx).is_focused(window);
        let local_style = self.style.as_deref().copied().unwrap_or_default();
        let theme_style = if multiline {
            theme.text_area
        } else {
            theme.text_input
        };
        let style = local_style.inherit(theme_style);
        let border_width = style.border_width.unwrap_or(px(1.0));
        let (mut corners, mut remove_left, mut remove_right) = if clear {
            (theme_style.corners.unwrap_or_default(), true, true)
        } else if let Some(corners) = theme_style.corners {
            self.pin.corners_for_radius(corners)
        } else {
            self.pin.corners(size, &theme)
        };
        if !clear && let Some(custom_corners) = local_style.corners {
            corners = custom_corners;
            if remove_left {
                corners.top_left = Pixels::ZERO;
                corners.bottom_left = Pixels::ZERO;
            }
            if remove_right {
                corners.top_right = Pixels::ZERO;
                corners.bottom_right = Pixels::ZERO;
            }
        }
        let resize = self.resize_vertical.then(|| {
            let id = ElementId::Name(format!("{}-resize-state", self.id).into());
            window.use_keyed_state(id, cx, |_, _| TextAreaResize::default())
        });
        self.height = resize
            .as_ref()
            .and_then(|resize| resize.read(cx).height)
            .or(self.height);
        let config = self.config(
            &theme,
            rtl,
            password_actions,
            if remove_right {
                Pixels::ZERO
            } else {
                border_width
            },
            style,
        );
        self.install(config, cx);
        if rtl {
            if local_style.corners.is_some() || self.pin != TextInputPin::RoundRound {
                std::mem::swap(&mut corners.top_left, &mut corners.top_right);
                std::mem::swap(&mut corners.bottom_left, &mut corners.bottom_right);
            }
            std::mem::swap(&mut remove_left, &mut remove_right);
        }
        let colors = &theme.color;
        let transparent = Hsla::transparent_black();
        let border_color = if invalid {
            if clear {
                transparent
            } else {
                colors.line_danger.into()
            }
        } else if focused {
            style.border_active.unwrap_or_else(|| {
                if clear {
                    transparent
                } else {
                    colors.line_generic_active.into()
                }
            })
        } else if let Some(border) = style.border {
            border
        } else if self.disabled || clear {
            transparent
        } else {
            colors.line_generic.into()
        };
        let background = if let Some(background) = style.background {
            background
        } else if self.disabled {
            colors.base_generic_accent_disabled.into()
        } else {
            transparent
        };
        let custom_shape = style.corners.is_some() && !remove_left && !remove_right;
        let hover_color =
            (!focused && !invalid && (style.border_hover.is_some() || !self.disabled && !clear))
                .then(|| {
                    style
                        .border_hover
                        .unwrap_or_else(|| colors.line_generic_hover.into())
                });
        let hover_state = custom_shape.then(|| {
            let id = ElementId::Name(format!("{}-surface-hover", self.id).into());
            window.use_keyed_state(id, cx, |_, _| false)
        });
        let mut content = div()
            .relative()
            .flex()
            .flex_row()
            .when(rtl, |element| element.flex_row_reverse())
            .items_center()
            .w_full()
            .border(border_width)
            .border_color(if custom_shape {
                transparent
            } else {
                border_color
            })
            .bg(if custom_shape {
                transparent
            } else {
                background
            })
            .corners(corners)
            .when_some(hover_color.filter(|_| !custom_shape), |element, hover| {
                element.hover(move |style| style.border_color(hover))
            })
            .when(remove_left, |element| element.border_l_0())
            .when(remove_right, |element| element.border_r_0());
        if let Some(hover) = &hover_state {
            let border = hover_color
                .filter(|_| *hover.read(cx))
                .unwrap_or(border_color);
            content = content.child(
                RoundedFace {
                    background,
                    corners,
                    border: Some(border),
                }
                .element_with_border(border_width, 1.0),
            );
        }
        if multiline {
            content = content.min_h(size.height());
        } else {
            content = content.h(size.height());
        }
        if clear && invalid {
            content = content.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(-1.0))
                    .h(px(1.0))
                    .bg(colors.line_danger),
            );
        }

        let has_start = self.start_content.is_some();
        if let Some(start) = self.start_content.take() {
            content = content.child(
                focus_accessory(start, state.clone(), self.disabled)
                    .when(rtl, |element| element.pr(size.additional_content_padding()))
                    .when(!rtl, |element| {
                        element.pl(size.additional_content_padding())
                    }),
            );
        }
        if let Some(label) = self.label.take() {
            let label_color = style.label.unwrap_or_else(|| {
                if self.disabled {
                    colors.text_hint
                } else {
                    colors.text_primary
                }
                .into()
            });
            let padding = if has_start {
                match size {
                    TextInputSize::Xs | TextInputSize::S | TextInputSize::M => px(2.0),
                    TextInputSize::L | TextInputSize::Xl => px(3.0),
                }
            } else {
                size.label_padding_start()
            };
            content = content.child(
                focus_accessory(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_metrics(size.label_metrics(&theme), &theme)
                        .font_family(theme.text_font_family(size.text_variant()))
                        .text_color(label_color)
                        .pl(padding)
                        .pr(px(4.0))
                        .when(rtl, |element| element.pl(px(4.0)).pr(padding).text_right())
                        .child(label)
                        .into_any_element(),
                    state.clone(),
                    self.disabled,
                )
                .max_w(relative(0.5)),
            );
        }

        let state_wrapper = div()
            .flex_1()
            .min_w_0()
            .when(!multiline, |element| element.h_full())
            .child(state.clone());
        content = content.child(state_wrapper);
        if invalid
            && self.error_inside
            && let Some(message) = self.error_message.take()
        {
            let (icon_size, end_padding) = match size {
                TextInputSize::Xs | TextInputSize::S => (12.0, 5.0),
                TextInputSize::M => (16.0, 5.0),
                TextInputSize::L => (16.0, 9.0),
                TextInputSize::Xl => (16.0, 13.0),
            };
            let end_padding = if self.end_content.is_some() || password_actions {
                0.0
            } else {
                end_padding
            };
            content = content.child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .when(rtl, |element| element.pl(px(end_padding)))
                    .when(!rtl, |element| element.pr(px(end_padding)))
                    .child(
                        Popover::new(format!("{}-validation", self.id))
                            .placement(if rtl {
                                PopupPlacement::Left
                            } else {
                                PopupPlacement::Right
                            })
                            .arrow(true)
                            .max_width(px(300.0))
                            .trigger(div().text_color(colors.text_danger).child(
                                Icon::new(IconName::TriangleExclamation).size(px(icon_size)),
                            ))
                            .content(move |_, _| {
                                Alert::new("input-validation")
                                    .theme(AlertTheme::Clear)
                                    .message(message.clone())
                                    .into_any_element()
                            }),
                    ),
            );
        }
        if let Some(end) = self.end_content.take() {
            content = content.child(
                focus_accessory(end, state.clone(), self.disabled || self.number.is_some()).when(
                    !password_actions && !self.number.is_some_and(|number| number.has_controls),
                    |element| {
                        element
                            .when(rtl, |element| element.pl(size.additional_content_padding()))
                            .when(!rtl, |element| {
                                element.pr(size.additional_content_padding())
                            })
                    },
                ),
            );
        }

        if password_actions {
            let mut actions = div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .when(rtl, |row| row.flex_row_reverse().pl(px(2.0)))
                .when(!rtl, |row| row.pr(px(2.0)));
            if show_copy {
                actions = actions.child(
                    div()
                        .flex_shrink_0()
                        .when(rtl, |element| element.ml(px(4.0)))
                        .when(!rtl, |element| element.mr(px(4.0)))
                        .child(
                            ClipboardButton::new(
                                format!("{}-copy", self.id),
                                state.read(cx).value().to_owned(),
                            )
                            .automatic_feedback()
                            .has_tooltip(self.copy_tooltip)
                            .view(ButtonView::FlatSecondary)
                            .size(size.action_size()),
                        ),
                );
            }
            if self.reveal_button {
                let (icon, title) = if state.read(cx).masked() {
                    (IconName::Eye, "Show password")
                } else {
                    (IconName::EyeSlash, "Hide password")
                };
                let button = Button::icon(format!("{}-reveal", self.id), Icon::new(icon))
                    .accessibility_label(title)
                    .view(ButtonView::FlatSecondary)
                    .size(size.action_size())
                    .disabled(self.disabled)
                    .on_click(move |_, _, cx| {
                        state.update(cx, |state, cx| {
                            state.set_password_revealed(!state.password_revealed, cx);
                        });
                    });
                let button = if self.reveal_tooltip {
                    ActionTooltip::new(title)
                        .trigger(format!("{}-reveal-tooltip", self.id), button)
                        .into_any_element()
                } else {
                    button.into_any_element()
                };
                actions = actions.child(
                    div()
                        .flex_shrink_0()
                        .capture_any_mouse_down(prevent_action_focus)
                        .child(button),
                );
            }
            content = content.child(actions);
        }

        if let Some(resize) = &resize {
            content = content.child(text_area_resize_grip(
                &self.id,
                resize.clone(),
                size.height(),
                rtl,
                colors.text_hint.into(),
            ));
        }

        if focused
            && let Some(color) = style
                .focus_outline
                .or_else(|| invalid.then(|| colors.line_danger.into()))
        {
            let layout = Edges {
                top: border_width,
                bottom: border_width,
                left: if remove_left {
                    Pixels::ZERO
                } else {
                    border_width
                },
                right: if remove_right {
                    Pixels::ZERO
                } else {
                    border_width
                },
            };
            content = content.child(
                FocusOutline {
                    color,
                    width: px(2.0),
                    offset: px(-1.0),
                    style: ButtonBorderStyle::Solid,
                }
                .element(layout, corners, 1.0),
            );
        }

        let content = if let Some(hover) = hover_state {
            content
                .id(ElementId::Name(format!("{}-surface", self.id).into()))
                .on_hover(move |hovered, _, cx| {
                    hover.update(cx, |value, cx| {
                        *value = *hovered;
                        cx.notify();
                    });
                })
                .into_any_element()
        } else {
            content.into_any_element()
        };
        let field_bounds = self.on_field_bounds;
        let mut root = div().w_full().flex().flex_col().child(content).when(
            resize.is_some() || field_bounds.is_some(),
            |root| {
                root.on_children_prepainted(move |children, window, cx| {
                    let bounds = children[0];
                    if let Some(resize) = &resize {
                        resize.update(cx, |resize, _| resize.measured = bounds.size.height);
                    }
                    if let Some(handler) = &field_bounds {
                        handler(bounds, window, cx);
                    }
                })
            },
        );
        let rich_note = self.note.is_some();
        let note = self.note.or_else(|| {
            self.hint.map(|hint| {
                Text::new(hint)
                    .variant(TextVariant::Body1)
                    .color(TextColor::Secondary)
                    .into_any_element()
            })
        });
        if (invalid && self.error_message.is_some()) || note.is_some() {
            let mut additional = div()
                .flex()
                .flex_row()
                .when(rtl, |element| element.flex_row_reverse().text_right())
                .justify_between()
                .when(!rich_note, |element| element.gap(px(8.0)))
                .w_full();
            if invalid && let Some(message) = self.error_message {
                additional = additional.child(
                    div()
                        .mt(px(2.0))
                        .when(rich_note && rtl, |element| element.ml(px(8.0)))
                        .when(rich_note && !rtl, |element| element.mr(px(8.0)))
                        .child(
                            Text::new(message)
                                .variant(TextVariant::Body1)
                                .color(TextColor::Danger),
                        ),
                );
            }
            if let Some(note) = note {
                additional = additional.child(
                    div()
                        .mt(px(2.0))
                        .when(rtl, |element| element.mr(gpui::auto()))
                        .when(!rtl, |element| element.ml(gpui::auto()))
                        .when(rich_note, |element| {
                            element
                                .min_w_0()
                                .text_metrics(TextVariant::Body1.metrics(&theme), &theme)
                                .text_color(colors.text_primary)
                        })
                        .child(note),
                );
            }
            root = root.child(additional);
        }
        root.into_any_element()
    }
}

fn prevent_action_focus(event: &MouseDownEvent, window: &mut Window, _: &mut App) {
    if event.button == MouseButton::Left {
        window.prevent_default();
    }
}

fn focus_accessory(
    content: AnyElement,
    state: Entity<TextInputState>,
    disabled: bool,
) -> gpui::Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .when(!disabled, |element| {
            element.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !window.default_prevented() {
                    state.read(cx).focus_handle(cx).focus(window, cx);
                }
            })
        })
        .child(content)
}

macro_rules! input_builder_methods {
    () => {
        pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
            self.props.accessibility.label = Some(label.into());
            self
        }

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

        /// Override this control's colors and border without changing the active theme.
        pub fn style_overrides(mut self, style: TextInputStyleOverrides) -> Self {
            self.props.style = Some(Box::new(style));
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
            self.props.note = None;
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
    pub fn select_filter(self, active: Option<SharedString>) -> Self {
        self.combo_box(true, active)
    }

    pub(crate) fn accessible_name(&self) -> SharedString {
        self.props
            .accessibility
            .label
            .clone()
            .or_else(|| self.props.label.clone())
            .unwrap_or_else(|| self.props.placeholder.clone())
    }

    pub(crate) fn combo_box(mut self, expanded: bool, active: Option<SharedString>) -> Self {
        self.props.accessibility.combo_expanded = Some(expanded);
        self.props.accessibility.description = active;
        self
    }

    /// A text field with the given id (used for focus and element ids) and editing state.
    pub fn new(id: impl Into<SharedString>, state: Entity<TextInputState>) -> Self {
        Self {
            props: InputProps::new(id, state),
        }
    }

    /// Display the value as password bullets while masked.
    pub fn mask(mut self, masked: bool) -> Self {
        self.props.password = masked;
        self
    }

    pub fn note(mut self, note: impl IntoElement) -> Self {
        self.props.note = Some(note.into_any_element());
        self.props.hint = None;
        self
    }

    pub(super) fn on_field_bounds(
        mut self,
        handler: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.props.on_field_bounds = Some(Box::new(handler));
        self
    }

    /// Filter inserted text (used by [`crate::NumberInput`] and [`crate::PinInput`]).
    pub(crate) fn filter(mut self, filter: TextInputFilter) -> Self {
        self.props.filter = filter;
        self
    }

    /// Show the validation message in a popover inside the control (Gravity `errorPlacement="inside"`).
    pub fn error_inside(mut self, inside: bool) -> Self {
        self.props.error_inside = inside;
        self
    }

    pub(crate) fn validate_edit(mut self, validate: fn(&str) -> bool) -> Self {
        self.props.edit_validator = Some(validate);
        self
    }

    pub(crate) fn on_commit(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.props.on_commit = Some(Rc::new(handler));
        self
    }

    /// Numeric stepping/clamping behaviour (used by [`crate::NumberInput`]).
    pub(crate) fn number_config(mut self, config: NumberConfig) -> Self {
        self.props.number = Some(config);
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

    pub fn monospace(mut self, enabled: bool) -> Self {
        self.props.monospace = enabled;
        self
    }

    /// A fixed number of visible rows (disables auto-grow).
    pub fn rows(mut self, rows: usize) -> Self {
        self.props.rows = Some(rows.max(1));
        self
    }

    /// Set the control's visible height, including its border.
    pub fn height(mut self, height: Pixels) -> Self {
        self.props.height = Some(height);
        self
    }

    /// Enables a vertical resize grip, corresponding to CSS `resize: vertical`.
    pub fn resize_vertical(mut self, enabled: bool) -> Self {
        self.props.resize_vertical = enabled;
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

    pub fn note(mut self, note: impl IntoElement) -> Self {
        self.props.note = Some(note.into_any_element());
        self.props.hint = None;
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
        props.copy_button = true;
        Self { props }
    }

    /// Hide the reveal (eye) toggle (Gravity's `hideRevealButton`).
    pub fn hide_reveal_button(mut self) -> Self {
        self.props.reveal_button = false;
        self
    }

    /// Hide the copy action (Gravity `hideCopyButton`).
    pub fn hide_copy_button(mut self) -> Self {
        self.props.copy_button = false;
        self
    }

    /// Show action hints on hover (Gravity `showCopyTooltip` and `showRevealTooltip`).
    pub fn show_action_tooltips(mut self, copy: bool, reveal: bool) -> Self {
        self.props.copy_tooltip = copy;
        self.props.reveal_tooltip = reveal;
        self
    }
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn keyed_editors_retain_independent_values_across_renders(cx: &mut gpui::TestAppContext) {
        struct Form {
            fields: Vec<Entity<TextInputState>>,
        }
        impl Render for Form {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                self.fields = ["name", "notes"]
                    .map(|id| TextInputState::keyed(id, "initial", window, cx))
                    .into();
                div()
                    .child(TextInput::new("name", self.fields[0].clone()))
                    .child(TextArea::new("notes", self.fields[1].clone()))
            }
        }
        cx.update(|cx| {
            crate::init(cx);
            init(cx);
        });
        let (form, cx) = cx.add_window_view(|_, _| Form { fields: Vec::new() });
        let name = cx.update(|_, cx| form.read(cx).fields[0].clone());
        cx.update(|window, cx| {
            name.update(cx, |state, cx| state.set_value("edited", cx));
            window.refresh();
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            let fields = &form.read(cx).fields;
            assert_eq!(fields[0], name);
            assert_eq!(fields[0].read(cx).value(), "edited");
            assert_eq!(fields[1].read(cx).value(), "initial");
        });
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn editor_accessibility_tracks_edits_and_masks_revealed_passwords(
        cx: &mut gpui::TestAppContext,
    ) {
        struct Form {
            password: Entity<TextInputState>,
        }
        impl Render for Form {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let name = TextInputState::keyed("name", "", window, cx);
                let notes = TextInputState::keyed("notes", "first\nsecond", window, cx);
                div()
                    .flex()
                    .flex_col()
                    .child(
                        TextInput::new("name", name)
                            .accessibility_label("Your name")
                            .placeholder("Name")
                            .clearable(true)
                            .error("Required"),
                    )
                    .child(TextArea::new("notes", notes).label("Notes").read_only(true))
                    .child(PasswordInput::new("password", self.password.clone()).label("Password"))
            }
        }
        cx.update(crate::init);
        cx.update(init);
        let (form, cx) = cx.add_window_view(|_, cx| Form {
            password: cx.new(|cx| TextInputState::new(cx, "sample")),
        });
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("a b");
        for revealed in [false, true] {
            cx.update(|_, cx| {
                form.read(cx)
                    .password
                    .clone()
                    .update(cx, |state, cx| state.set_password_revealed(revealed, cx))
            });
            cx.run_until_parked();
            let tree = cx
                .update(|window, _| window.debug_a11y_tree_json())
                .unwrap();
            assert!(!tree.contains("sample"));
            for field in [
                "TextInput",
                "MultilineTextInput",
                "PasswordInput",
                "Your name",
                "Required",
                "Notes",
                "Clear",
                "••••••",
                r#""value": "ab""#,
                if revealed {
                    "Hide password"
                } else {
                    "Show password"
                },
            ] {
                assert!(tree.contains(field), "{field}: {tree}");
            }
        }
    }

    struct InputForm {
        rows: usize,
        scroll: gpui::ScrollHandle,
        name: Entity<TextInputState>,
        notes: Entity<TextInputState>,
    }

    impl Render for InputForm {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            crate::ScrollContainer::new("input-form")
                .height(px(110.0))
                .with_scroll_handle(self.scroll.clone())
                .child(div().h(px(200.0)).flex_shrink_0())
                .child(
                    div()
                        .flex_shrink_0()
                        .child(TextInput::new("name", self.name.clone())),
                )
                .child(div().h(px(200.0)).flex_shrink_0())
                .child(
                    div()
                        .flex_shrink_0()
                        .child(TextArea::new("notes", self.notes.clone()).rows(self.rows)),
                )
        }
    }

    #[gpui::test]
    fn reveal_form_inputs_and_preserve_manual_scroll(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            init(cx);
        });
        let scroll = gpui::ScrollHandle::new();
        let (form, cx) = cx.add_window_view(|_, cx| InputForm {
            rows: 4,
            scroll: scroll.clone(),
            name: cx.new(|cx| TextInputState::new(cx, "Name")),
            notes: cx.new(|cx| TextInputState::new(cx, "line\n".repeat(100))),
        });
        let tab = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
        };
        tab(cx);
        tab(cx);
        cx.update(|window, cx| assert!(form.read(cx).name.read(cx).is_focused(window)));
        assert!(scroll.offset().y < px(-100.0));
        tab(cx);
        cx.update(|window, cx| {
            let notes = form.read(cx).notes.read(cx);
            assert!(notes.is_focused(window));
            assert!(notes.scroll.y > Pixels::ZERO);
        });
        assert_eq!(scroll.offset().y, -scroll.max_offset().y);
        cx.update(|window, _| {
            scroll.set_offset(Point::default());
            window.refresh();
        });
        cx.run_until_parked();
        assert_eq!(scroll.offset().y, Pixels::ZERO);
        cx.simulate_keystrokes("cmd-up");
        cx.update(|_, cx| assert_eq!(form.read(cx).notes.read(cx).scroll.y, Pixels::ZERO));
        assert!(scroll.offset().y < px(-300.0));
    }

    #[gpui::test]
    fn reveal_form_caret_in_oversized_text_area(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            init(cx);
        });
        let scroll = gpui::ScrollHandle::new();
        let (form, cx) = cx.add_window_view(|_, cx| InputForm {
            rows: 30,
            scroll: scroll.clone(),
            name: cx.new(|cx| TextInputState::new(cx, "")),
            notes: cx.new(|cx| TextInputState::new(cx, "line\n".repeat(100))),
        });
        cx.update(|window, cx| {
            form.read(cx)
                .notes
                .read(cx)
                .focus_handle(cx)
                .focus(window, cx)
        });
        cx.run_until_parked();
        for key in ["cmd-up", "cmd-down", "cmd-up"] {
            cx.simulate_keystrokes(key);
            cx.update(|_, cx| {
                let notes = form.read(cx).notes.read(cx);
                let top = notes.last_bounds.unwrap().top()
                    + notes.config.padding_block
                    + notes.previous_caret.unwrap().y
                    - notes.scroll.y;
                assert!(top >= scroll.bounds().top());
                assert!(top + notes.config.line_height <= scroll.bounds().bottom());
            });
        }
    }

    #[gpui::test]
    #[ignore]
    fn typing_ime_queries(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let (input, cx) = cx.add_window_view(|_, cx| TextInputState::new(cx, ""));
        for (name, line) in [
            ("ascii", "A sample line of editable text.\n"),
            ("mixed", "A sample line of café text 🦀.\n"),
        ] {
            let text = line.repeat(10_000);
            let len = text.encode_utf16().count();
            cx.update(|window, cx| {
                input.update(cx, |state, cx| {
                    state.set_value(text, cx);
                    let mut timings = Vec::new();
                    for i in 1..=110 {
                        let start = Instant::now();
                        state.replace_text_in_range(None, "x", window, cx);
                        let caret = state.selected_text_range(true, window, cx).unwrap().range;
                        let mut actual = None;
                        let before = state.text_for_range(
                            caret.start - 1..caret.end,
                            &mut actual,
                            window,
                            cx,
                        );
                        if i > 10 {
                            timings.push(start.elapsed());
                        }
                        assert_eq!(caret, len + i..len + i);
                        assert_eq!(before.as_deref(), Some("x"));
                        assert_eq!(actual, Some(len + i - 1..len + i));
                    }
                    timings.sort_unstable();
                    eprintln!("IME {name} median {:?}, p95 {:?}", timings[49], timings[94]);
                })
            });
        }
    }

    #[gpui::test]
    #[ignore]
    fn typing_redraw(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            init(cx);
        });
        let (input, cx) = cx.add_window_view(|window, cx| {
            let mut state = TextInputState::new(cx, "");
            state.config.multiline = true;
            state.config.rows = Some(8);
            state.focus(window, cx);
            state
        });
        for (name, value) in [
            ("short", "hello".to_owned()),
            ("ascii", "A sample line of editable text.\n".repeat(10_000)),
            ("mixed", "A sample line of café text 🦀.\n".repeat(10_000)),
        ] {
            let len = value.len();
            cx.update(|_, cx| input.update(cx, |state, cx| state.set_value(value, cx)));
            cx.simulate_keystrokes("cmd-down");
            let mut timings = Vec::new();
            for i in 0..110 {
                let start = Instant::now();
                cx.simulate_keystrokes("x");
                let elapsed = start.elapsed();
                if i >= 10 {
                    timings.push(elapsed);
                }
                cx.update(|_, cx| {
                    let state = input.read(cx);
                    assert_eq!(state.value().len(), len + i + 1);
                    let last = state
                        .last_layout
                        .as_ref()
                        .unwrap()
                        .paragraphs
                        .last()
                        .unwrap();
                    assert_eq!(last.start + last.shape.len, state.value().len());
                });
            }
            timings.sort_unstable();
            eprintln!("{name} median {:?}, p95 {:?}", timings[49], timings[94]);
        }
    }

    #[gpui::test]
    fn text_area_ignores_vertical_drift_during_a_horizontal_swipe(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let (input, cx) = cx.add_window_view(|_, cx| {
            let mut state = TextInputState::new(cx, "line\n".repeat(40));
            state.config.multiline = true;
            state.config.rows = Some(4);
            state.edit.move_to(0);
            state
        });
        let (position, line_height) = cx.update(|_, cx| {
            let state = input.read(cx);
            (
                state.last_bounds.unwrap().center(),
                state.config.line_height,
            )
        });
        let scroll = |cx: &mut gpui::VisualTestContext, delta, touch_phase| {
            cx.simulate_event(ScrollEvent {
                position,
                delta,
                touch_phase,
                ..Default::default()
            });
            cx.update(|_, cx| input.read(cx).scroll.y)
        };
        for (x, y, phase) in [
            (-20., -1., gpui::TouchPhase::Started),
            (-3., -4., gpui::TouchPhase::Moved),
        ] {
            assert_eq!(
                scroll(cx, gpui::ScrollDelta::Pixels(point(px(x), px(y))), phase),
                px(0.)
            );
        }
        assert_eq!(
            scroll(
                cx,
                gpui::ScrollDelta::Pixels(point(px(-1.), px(-16.))),
                gpui::TouchPhase::Started
            ),
            px(16.)
        );
        assert_eq!(
            scroll(
                cx,
                gpui::ScrollDelta::Lines(point(0., -1.)),
                gpui::TouchPhase::Moved
            ),
            px(16.) + line_height
        );
    }

    #[gpui::test]
    fn pointer_edit_drag_by_word_and_paragraph(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            init(cx);
        });
        let (input, cx) = cx.add_window_view(|window, cx| {
            let mut state = TextInputState::new(cx, "one two three\nnext line\nlast");
            state.config.multiline = true;
            state.config.rows = Some(4);
            state.focus(window, cx);
            state
        });
        let [first, middle, third, next, last] = cx.update(|_, cx| {
            let state = input.read(cx);
            let bounds = state.last_bounds.unwrap();
            let layout = state.last_layout.as_ref().unwrap();
            [1, 5, 9, 15, 25].map(|offset| {
                bounds.origin
                    + layout.cursor_point_with_affinity(offset, None)
                    + point(px(0.), state.config.padding_block + px(4.))
            })
        });
        let press = |position, click_count| MouseDownEvent {
            position,
            click_count,
            button: MouseButton::Left,
            ..Default::default()
        };
        let selected = |cx: &mut gpui::VisualTestContext| {
            cx.update(|_, cx| input.read(cx).edit.selected_text().to_owned())
        };
        cx.simulate_event(press(middle, 2));
        assert_eq!(selected(cx), "two");
        cx.simulate_mouse_move(third, MouseButton::Left, Default::default());
        assert_eq!(selected(cx), "two three");
        cx.simulate_mouse_move(first, MouseButton::Left, Default::default());
        assert_eq!(selected(cx), "one two");
        cx.simulate_mouse_up(first, MouseButton::Left, Default::default());
        cx.simulate_event(press(next, 3));
        assert_eq!(selected(cx), "next line\n");
        cx.simulate_mouse_move(last, MouseButton::Left, Default::default());
        assert_eq!(selected(cx), "next line\nlast");
        cx.simulate_mouse_up(last, MouseButton::Left, Default::default());
    }

    #[gpui::test]
    fn pointer_edit_drag_scrolls_until_release(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            init(cx);
        });
        let (input, cx) = cx.add_window_view(|window, cx| {
            let mut state = TextInputState::new(cx, "line\n".repeat(100));
            state.config.multiline = true;
            state.config.rows = Some(4);
            state.focus(window, cx);
            state
        });
        cx.simulate_keystrokes("cmd-up");
        let bounds = cx.update(|_, cx| input.read(cx).last_bounds.unwrap());
        let start = point(bounds.left() + px(2.0), bounds.top() + px(8.0));
        let below = point(start.x, bounds.bottom() + px(18.0));
        cx.simulate_mouse_down(start, MouseButton::Left, Default::default());
        cx.simulate_mouse_move(below, MouseButton::Left, Default::default());
        let snapshot = |cx: &mut gpui::VisualTestContext| {
            cx.update(|_, cx| {
                let state = input.read(cx);
                (state.scroll.y, state.edit.selection.clone())
            })
        };
        let initial = snapshot(cx);
        assert!(initial.0 > Pixels::ZERO);
        for _ in 0..4 {
            cx.executor().advance_clock(Duration::from_millis(60));
            cx.run_until_parked();
        }
        let held = snapshot(cx);
        assert!(held.0 > initial.0);
        assert_eq!(held.1.start, initial.1.start);
        assert!(held.1.end > initial.1.end);
        cx.simulate_mouse_up(below, MouseButton::Left, Default::default());
        cx.executor().advance_clock(Duration::from_millis(200));
        cx.run_until_parked();
        assert_eq!(snapshot(cx), held);

        cx.simulate_mouse_down(start, MouseButton::Left, gpui::Modifiers::shift());
        let extended = snapshot(cx);
        assert_eq!(extended.1.start, held.1.start);
        assert!(extended.1.end < held.1.end);
        let above = point(start.x, bounds.top() - px(18.0));
        cx.simulate_mouse_move(above, MouseButton::Left, Default::default());
        let reverse = snapshot(cx);
        cx.executor().advance_clock(Duration::from_millis(60));
        cx.run_until_parked();
        assert!(snapshot(cx).0 < reverse.0);
        cx.simulate_mouse_move(start, MouseButton::Left, Default::default());
        let inside = snapshot(cx);
        cx.executor().advance_clock(Duration::from_millis(200));
        cx.run_until_parked();
        assert_eq!(snapshot(cx), inside);
        cx.simulate_mouse_up(start, MouseButton::Left, Default::default());
    }

    #[gpui::test]
    fn keyboard_edit_document_navigation(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            init(cx);
        });
        let (input, cx) = cx.add_window_view(|window, cx| {
            let mut state = TextInputState::new(cx, "first\n🦀\nlast");
            state.config.multiline = true;
            state.focus(window, cx);
            state
        });
        cx.simulate_keystrokes("cmd-up");
        cx.update(|_, cx| assert_eq!(input.read(cx).edit.cursor(), 0));
        cx.simulate_keystrokes("shift-cmd-down");
        cx.update(|_, cx| assert_eq!(input.read(cx).edit.selected_text(), "first\n🦀\nlast"));
        cx.simulate_keystrokes("cmd-down left shift-cmd-up");
        cx.update(|_, cx| {
            let edit = &input.read(cx).edit;
            assert_eq!(edit.selected_text(), "first\n🦀\nlas");
            assert_eq!(edit.cursor(), 0);
        });
    }

    #[gpui::test]
    fn keyboard_edit_reveals_document_edges(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            init(cx);
        });
        let (input, cx) = cx.add_window_view(|window, cx| {
            let mut state = TextInputState::new(cx, "line\n".repeat(200));
            state.config.rows = Some(4);
            state.config.multiline = true;
            state.focus(window, cx);
            state
        });
        cx.simulate_keystrokes("ctrl-home");
        cx.update(|_, cx| assert_eq!(input.read(cx).scroll.y, Pixels::ZERO));
        cx.simulate_keystrokes("ctrl-end");
        cx.update(|_, cx| {
            let state = input.read(cx);
            let max_scroll = state.text_area_max_scroll().unwrap();
            assert!(max_scroll > Pixels::ZERO);
            assert_eq!(state.scroll.y, max_scroll);
        });
        cx.simulate_keystrokes("cmd-up");
        cx.update(|_, cx| assert_eq!(input.read(cx).scroll.y, Pixels::ZERO));
    }

    #[gpui::test]
    fn keyboard_edit_outer_lines(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            init(cx);
        });
        let (input, cx) = cx.add_window_view(|window, cx| {
            let mut state = TextInputState::new(cx, "first\nlast");
            state.config.multiline = true;
            state.focus(window, cx);
            state
        });
        cx.simulate_keystrokes("left shift-down");
        cx.update(|_, cx| assert_eq!(input.read(cx).edit.selected_text(), "t"));
        cx.simulate_keystrokes("home left shift-up");
        cx.update(|_, cx| assert_eq!(input.read(cx).edit.selected_text(), "first"));
    }

    #[gpui::test]
    fn keyboard_edit_selection_and_undo(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            init(cx);
        });
        let (input, cx) = cx.add_window_view(|window, cx| {
            let state = TextInputState::new(cx, "before 🦀 after");
            state.focus(window, cx);
            state
        });
        cx.simulate_keystrokes("alt-left left shift-left cmd-backspace");
        cx.update(|_, cx| assert_eq!(input.read(cx).value(), "before  after"));
        cx.simulate_keystrokes("cmd-z");
        cx.update(|_, cx| {
            let state = input.read(cx);
            assert_eq!(state.value(), "before 🦀 after");
            assert_eq!(state.edit.selected_text(), "🦀");
        });
    }

    #[gpui::test]
    fn keyboard_edit_masked_end(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            init(cx);
        });
        let (input, cx) = cx.add_window_view(|window, cx| {
            let mut state = TextInputState::new(cx, "🦀🦀");
            state.config.password = true;
            state.focus(window, cx);
            state
        });
        cx.simulate_keystrokes("home shift-end");
        cx.update(|_, cx| assert_eq!(input.read(cx).edit.selection, 0..8));
    }

    #[gpui::test]
    fn keyboard_edit_line_and_word(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            crate::init(cx);
            init(cx);
        });
        let (input, cx) = cx.add_window_view(|window, cx| {
            let mut state = TextInputState::new(cx, "first\nnext two words");
            state.config.multiline = true;
            state.focus(window, cx);
            state
        });
        cx.simulate_keystrokes("alt-left cmd-backspace");
        cx.update(|_, cx| assert_eq!(input.read(cx).value(), "first\nwords"));
        cx.simulate_keystrokes("alt-delete");
        cx.update(|_, cx| assert_eq!(input.read(cx).value(), "first\n"));
    }

    fn buffer(text: &str) -> EditBuffer {
        EditBuffer::new(text)
    }

    fn record_edit(
        history: &mut EditHistory,
        edit: &mut EditBuffer,
        range: Range<usize>,
        inserted: &str,
        kind: EditKind,
    ) {
        let before = EditSelection::capture(edit);
        let change = EditDelta {
            start: range.start,
            removed: edit.text[range.clone()].to_owned(),
            inserted: inserted.to_owned(),
        };
        edit.replace_range(range, inserted);
        history.record(kind, before, EditSelection::capture(edit), change);
    }

    #[test]
    fn history_restores_backward_unicode_selection_and_replays_the_original_caret() {
        let mut history = EditHistory::default();
        let mut edit = buffer("a😀b");
        edit.selection = 1..5;
        edit.reversed = true;
        record_edit(&mut history, &mut edit, 1..5, "語", EditKind::Typing);
        record_edit(&mut history, &mut edit, 4..4, "文", EditKind::Typing);
        edit.move_to(0);
        assert!(history.restore(&mut edit, false));
        assert_eq!(edit.text, "a😀b");
        assert_eq!(edit.selection, 1..5);
        assert!(edit.reversed);
        assert!(history.restore(&mut edit, true));
        assert_eq!(edit.text, "a語文b");
        assert_eq!(edit.selection, 7..7);
    }

    #[test]
    fn history_separates_backward_deletion_and_discards_redo_after_an_edit() {
        let mut history = EditHistory::default();
        let mut edit = buffer("a");
        record_edit(&mut history, &mut edit, 1..1, "BCD", EditKind::Typing);
        let backspace = EditKind::Delete(DeleteDirection::Backward);
        record_edit(&mut history, &mut edit, 3..4, "", backspace);
        record_edit(&mut history, &mut edit, 2..3, "", backspace);
        record_edit(&mut history, &mut edit, 2..2, "Z", EditKind::Typing);
        assert!(history.restore(&mut edit, false));
        assert_eq!(edit.text, "aBCD");
        let restored = if cfg!(target_os = "macos") {
            2..4
        } else {
            4..4
        };
        assert_eq!(edit.selection, restored);
        assert!(history.restore(&mut edit, false));
        assert_eq!(edit.text, "a");
        record_edit(&mut history, &mut edit, 1..1, "X", EditKind::Typing);
        assert!(!history.restore(&mut edit, true));
    }

    #[test]
    fn history_keeps_ime_updates_in_one_step_and_omits_cancelled_input() {
        let mut history = EditHistory::default();
        let mut edit = buffer("a");
        record_edit(&mut history, &mut edit, 1..1, "n", EditKind::Composition);
        record_edit(&mut history, &mut edit, 1..2, "ni", EditKind::Composition);
        record_edit(&mut history, &mut edit, 1..3, "你", EditKind::Composition);
        history.break_group();
        record_edit(&mut history, &mut edit, 4..4, "h", EditKind::Composition);
        record_edit(&mut history, &mut edit, 4..5, "", EditKind::Composition);
        assert!(history.restore(&mut edit, false));
        assert_eq!(edit.text, "a");
        assert!(!history.restore(&mut edit, false));
        assert!(history.restore(&mut edit, true));
        assert_eq!(edit.text, "a你");
    }

    #[test]
    fn page_scroll_eases_over_150_milliseconds() {
        let start = Instant::now();
        let animation = PageScroll::new(px(0.0), px(50.0), start, 0.0).unwrap();
        let (early, _, running) = animation.sample(start + Duration::from_millis(30));
        assert!(running);
        assert!((px(3.0)..px(6.0)).contains(&early));
        let (middle, _, _) = animation.sample(start + Duration::from_millis(75));
        assert!((middle - px(25.0)).abs() < px(0.01));
        assert_eq!(
            animation.sample(start + Duration::from_millis(150)),
            (px(50.0), 0.0, false)
        );
    }

    #[test]
    fn page_scroll_carries_velocity_through_repeats_and_reversals() {
        let start = Instant::now();
        let first = PageScroll::new(px(0.0), px(50.0), start, 0.0).unwrap();
        let retarget = start + Duration::from_millis(75);
        let (offset, velocity, _) = first.sample(retarget);
        for target in [px(100.0), px(0.0)] {
            let next = PageScroll::new(offset, target, retarget, velocity).unwrap();
            let (initial, initial_velocity, running) = next.sample(retarget);
            assert!(running);
            assert_eq!(initial, offset);
            assert!((initial_velocity - velocity).abs() < 0.01);
            assert!(next.sample(retarget + Duration::from_millis(10)).0 > offset);
            assert_eq!(
                next.sample(retarget + Duration::from_millis(150)),
                (target, 0.0, false)
            );
        }
    }

    #[test]
    fn changed_region_handles_unequal_buffers_and_partial_blocks() {
        let old = "x".repeat(1025);
        for index in [0, 1, 255, 256, 257, 511, 512, 1024, 1025] {
            let mut new = old.clone();
            new.insert(index, '🦀');
            assert_eq!(matching_bytes(old.as_bytes(), new.as_bytes(), false), index);
            assert_eq!(
                matching_bytes(new.as_bytes(), old.as_bytes(), true),
                old.len() - index
            );
        }
    }

    #[test]
    fn multiline_shape_reuses_only_complete_unchanged_paragraphs() {
        let shape = InputShape {
            text: "first\nsecond\nthird".into(),
            placeholder: false,
            marked: None,
            font_family: "Inter".into(),
            font_size: px(13.0),
            font_weight: FontWeight::NORMAL,
            line_height: px(16.0),
            color: gpui::black(),
            rtl: false,
            multiline: true,
            viewport_width: px(100.0),
        };
        let lines = [(0, "first"), (6, "second"), (13, "third")].map(|(start, text)| {
            let mut line = WrappedLine::default();
            line.text = text.into();
            (start, 0, line)
        });
        let layout =
            TextLayout::from_wrapped(lines, shape.line_height, shape.viewport_width, None, false);
        let mut previous = ShapedInput {
            shape: shape.clone(),
            layout: Rc::new(layout),
        };
        let mut next = InputShape {
            text: "first\nsecond!\nthird".into(),
            ..shape
        };
        let reuse = previous.reusable_paragraphs(&next).unwrap();
        assert_eq!(reuse.changed, 6..13);
        assert_eq!(reuse.prefix.len(), 1);
        assert_eq!(reuse.suffix.len(), 1);
        assert!(Rc::ptr_eq(
            &reuse.suffix[0].shape,
            &previous.layout.paragraphs[2].shape
        ));
        let mut retained = TextLayout::from_wrapped([], px(16.0), px(100.0), None, false);
        retained.extend_reused(reuse.prefix, 0);
        let mut edited = WrappedLine::default();
        edited.text = "second!".into();
        retained.extend_wrapped([(6, 0, edited)]);
        retained.extend_reused(reuse.suffix, 14);
        assert_eq!(retained.visual_line_range(16, None), 14..19);
        assert_eq!(retained.paragraph_top(2), px(32.0));

        next.marked = Some(6..13);
        let composing = previous.reusable_paragraphs(&next).unwrap();
        assert_eq!(composing.changed, 6..13);
        assert_eq!(
            marked_in(next.marked.as_ref(), &composing.changed, 0),
            Some(0..7)
        );
        assert_eq!(composing.prefix.len(), 1);
        assert_eq!(composing.suffix.len(), 1);
        next.marked = None;
        next.viewport_width = px(80.0);
        assert!(previous.reusable_paragraphs(&next).is_none());
        next.viewport_width = previous.shape.viewport_width;
        next.text = "firstsecond\nthird".into();
        let joined = previous.reusable_paragraphs(&next).unwrap();
        assert!(joined.prefix.is_empty());
        assert_eq!(joined.changed, 0..11);
        assert_eq!(joined.suffix.len(), 1);

        next.text = "first\ncafé 🦀\nthird".into();
        assert!(previous.reusable_paragraphs(&next).is_some());
        next.text = "first\nשלום\nthird".into();
        assert!(previous.reusable_paragraphs(&next).is_none());

        next.text = previous.shape.text.clone();
        previous.shape.marked = Some(0..3);
        next.marked = Some(6..12);
        let moved_mark = previous.reusable_paragraphs(&next).unwrap();
        assert_eq!(moved_mark.changed, 0..12);
        assert!(moved_mark.prefix.is_empty());
        assert_eq!(moved_mark.suffix.len(), 1);
    }

    #[test]
    fn rtl_caret_resolves_the_line_at_a_soft_break() {
        let lines = [(0, "abc"), (3, "def"), (7, "ghi")].map(|(start, text)| {
            let mut line = gpui::WrappedLine::default();
            line.text = text.into();
            (start, 0, line)
        });
        let layout = TextLayout::from_wrapped(lines, px(16.0), px(26.0), Some(px(24.0)), false);
        assert_eq!(layout.locate(3, Some(CaretAffinity::Trailing)), (0, 0));
        assert_eq!(layout.locate(3, Some(CaretAffinity::Leading)), (1, 0));
        assert_eq!(layout.locate(3, None), (1, 0));
        assert_eq!(layout.locate(6, Some(CaretAffinity::Leading)), (1, 0));
    }

    #[test]
    fn caret_keeps_hard_breaks_and_empty_paragraphs() {
        let lines = [(0, ""), (1, "abc"), (5, ""), (6, "de"), (9, "")].map(|(start, text)| {
            let mut line = WrappedLine::default();
            line.text = text.into();
            (start, 0, line)
        });
        let layout = TextLayout::from_wrapped(lines, px(16.0), px(80.0), None, false);
        assert_eq!(layout.visual_line_range(0, None), 0..0);
        assert_eq!(layout.visual_line_range(4, None), 1..4);
        assert_eq!(layout.visual_line_range(5, None), 5..5);
        assert_eq!(layout.visual_line_range(8, None), 6..8);
        assert_eq!(layout.visual_line_range(9, None), 9..9);
    }

    #[test]
    fn visible_selection_keeps_partial_rows_and_skips_hidden_rows() {
        let lines = [(0, "abcdefghi"), (10, ""), (11, "end")].map(|(start, text)| {
            let mut line = WrappedLine::default();
            line.text = text.into();
            (start, 0, line)
        });
        let mut layout = TextLayout::from_wrapped(lines, px(16.0), px(80.0), None, false);
        Rc::make_mut(&mut layout.paragraphs[0].shape).visual = (0..3)
            .map(|line| VisualLine {
                start: line * 3,
                end: line * 3 + 3,
                width: px(20.0),
            })
            .collect();
        layout.paragraphs[1].first_row = 3;
        layout.paragraphs[2].first_row = 4;
        Rc::make_mut(&mut layout.paragraphs[2].shape).visual[0].width = px(20.0);
        layout.rows = 5;

        let all = layout.selection_quads(0..14, None);
        assert_eq!(all.len(), 5);
        assert_eq!(
            layout.selection_quads(0..14, Some(px(20.0)..px(48.0))),
            all[1..3]
        );
        let breaks = layout.selection_quads(9..11, None);
        assert_eq!(breaks.len(), 2);
        assert_eq!(
            layout.selection_quads(9..11, Some(px(32.0)..px(64.0))),
            breaks
        );
        assert!(
            layout
                .selection_quads(0..14, Some(px(65.0)..px(65.0)))
                .is_empty()
        );
    }

    #[test]
    fn rtl_inline_edges_exclude_the_shaping_mark_and_keep_soft_wrap_affinity() {
        let lines = [(0, "\u{200f}abc"), (3, "\u{200f}def")].map(|(start, text)| {
            let mut line = gpui::WrappedLine::default();
            line.text = text.into();
            (start, '\u{200f}'.len_utf8(), line)
        });
        let mut layout = TextLayout::from_wrapped(lines, px(16.0), px(80.0), Some(px(80.0)), false);
        let first = Rc::make_mut(&mut layout.paragraphs[0].shape);
        first.visual[0].width = px(30.0);
        first.directional_clusters = (0..3)
            .map(|index| DirectionalCluster {
                range: index..index + 1,
                left: px(index as f32 * 10.0),
                right: px((index + 1) as f32 * 10.0),
                rtl: false,
            })
            .collect();

        assert_eq!(layout.visual_line_range(0, None), 0..3);
        assert_eq!(
            layout.cursor_point_with_affinity(0, None),
            point(px(80.0), px(0.0))
        );
        assert_eq!(layout.caret_for_point(point(px(82.0), px(8.0))), (0, None));
        let (offset, affinity) = layout.caret_for_point(point(px(48.0), px(8.0)));
        assert_eq!((offset, affinity), (3, Some(CaretAffinity::LineEnd)));
        assert_eq!(
            layout.cursor_point_with_affinity(offset, affinity),
            point(px(50.0), px(0.0))
        );
        assert_eq!(layout.visual_line_range(3, None), 3..6);
    }

    #[test]
    fn ltr_caret_keeps_both_edges_of_a_wrap_boundary() {
        let mut shaped = gpui::WrappedLine::default();
        shaped.text = "abcdef".into();
        let mut layout =
            TextLayout::from_wrapped([(0, 0, shaped)], px(16.0), px(80.0), None, false);
        Rc::make_mut(&mut layout.paragraphs[0].shape).visual = vec![
            VisualLine {
                start: 0,
                end: 3,
                width: px(30.0),
            },
            VisualLine {
                start: 3,
                end: 6,
                width: px(26.0),
            },
        ];

        assert_eq!(
            layout.cursor_point_with_affinity(3, Some(CaretAffinity::LineEnd)),
            point(px(30.0), px(0.0)),
        );
        assert_eq!(
            layout.cursor_point_with_affinity(3, Some(CaretAffinity::Leading)),
            point(px(0.0), px(16.0)),
        );
        assert_eq!(
            layout.visual_line_range(3, Some(CaretAffinity::Leading)),
            3..6
        );
        assert_eq!(
            layout.visual_line_range(3, Some(CaretAffinity::Trailing)),
            0..3
        );
    }

    #[test]
    fn rtl_wrap_uses_logical_word_and_grapheme_boundaries() {
        let text = "اب جد مطناطا";
        let boundaries = grapheme_boundaries(text);
        let clusters = boundaries
            .windows(2)
            .map(|range| DirectionalCluster {
                range: range[0]..range[1],
                left: px(0.0),
                right: px(10.0),
                rtl: true,
            })
            .rev()
            .collect::<Vec<_>>();
        let ranges = soft_wrap_ranges(text, &clusters, px(35.0));
        assert_eq!(
            ranges
                .iter()
                .map(|range| &text[range.clone()])
                .collect::<Vec<_>>(),
            ["اب ", "جد ", "مطن", "اطا"]
        );
    }

    #[test]
    fn mixed_direction_keeps_both_caret_edges_and_splits_selection() {
        let clusters = [
            DirectionalCluster {
                range: 4..6,
                left: px(0.0),
                right: px(10.0),
                rtl: true,
            },
            DirectionalCluster {
                range: 2..3,
                left: px(10.0),
                right: px(20.0),
                rtl: false,
            },
            DirectionalCluster {
                range: 3..4,
                left: px(20.0),
                right: px(30.0),
                rtl: false,
            },
            DirectionalCluster {
                range: 0..2,
                left: px(30.0),
                right: px(40.0),
                rtl: true,
            },
        ];
        assert_eq!(
            clusters[1].closest_caret(px(11.0)),
            (2, CaretAffinity::Leading)
        );
        assert_eq!(
            clusters[3].closest_caret(px(31.0)),
            (2, CaretAffinity::Trailing)
        );
        assert_eq!(
            directional_caret(&clusters, 2, Some(CaretAffinity::Leading), true),
            Some(px(10.0))
        );
        assert_eq!(
            directional_caret(&clusters, 2, Some(CaretAffinity::Trailing), true),
            Some(px(30.0))
        );
        assert_eq!(directional_caret(&clusters, 2, None, true), Some(px(30.0)));
        assert_eq!(directional_caret(&clusters, 2, None, false), Some(px(10.0)));
        assert_eq!(
            directional_hit(&clusters, px(11.0), true),
            (4, CaretAffinity::Leading, px(10.0))
        );
        assert_eq!(
            directional_hit(&clusters, px(29.0), true),
            (2, CaretAffinity::Trailing, px(30.0))
        );

        let mut quads = Vec::new();
        directional_selection(&clusters, 0..3, Point::default(), px(16.0), &mut quads);
        assert_eq!(
            quads,
            [
                Bounds::new(point(px(10.0), px(0.0)), size(px(10.0), px(16.0))),
                Bounds::new(point(px(30.0), px(0.0)), size(px(10.0), px(16.0))),
            ]
        );
    }

    #[test]
    fn navigation_and_deletion_follow_shaped_graphemes() {
        for cluster in ["한", "क्ष", "👩🏽‍💻", "🇺🇸", "é", "\r\n"] {
            let text = format!("a{cluster}z");
            let end = 1 + cluster.len();
            assert_eq!(grapheme_boundaries(&text), vec![0, 1, end, end + 1]);
            let mut edit = buffer(&text);
            edit.move_to(1);
            edit.move_right();
            assert_eq!(edit.cursor(), end);
            edit.move_left();
            assert_eq!(edit.cursor(), 1);
            edit.replace_range(edit.deletion_range(DeleteDirection::Forward), "");
            assert_eq!(edit.text, "az");
        }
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
        assert!(edit.replace_range(edit.deletion_range(DeleteDirection::Backward), ""));
        assert_eq!(edit.text, "hello");
        assert!(!edit.replace_range(edit.deletion_range(DeleteDirection::Forward), ""));
        edit.move_to(0);
        assert!(edit.replace_range(edit.deletion_range(DeleteDirection::Forward), ""));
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
        assert!(edit.replace_range(edit.deletion_range(DeleteDirection::Backward), ""));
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
        assert_eq!(word_range_at("one\ntwo\nthree", 7), 4..7);
        assert_eq!(word_range_at("one\n\nthree", 4), 4..5);
        assert_eq!(word_range_at("one\n", 4), 4..4);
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
        assert_eq!(filter_insert(integer, "", &(0..0), "1.2"), "12");
        let decimal = TextInputFilter::Number {
            allow_decimal: true,
        };
        assert_eq!(filter_insert(decimal, "", &(0..0), "1.25"), "1.25");
        assert_eq!(filter_insert(decimal, "1.2", &(3..3), "3"), "3");
        assert_eq!(filter_insert(decimal, "", &(0..0), "-$123.45k"), "-123.45");
    }

    #[test]
    fn number_paste_and_partial_decimal() {
        let decimal = TextInputFilter::Number {
            allow_decimal: true,
        };
        assert_eq!(filter_insert(decimal, "1", &(1..1), ","), ".");
        assert_eq!(filter_insert(decimal, "", &(0..0), ".5"), ".5");
        assert_eq!(filter_insert(decimal, "", &(0..0), "1.2.3"), "");
    }

    #[test]
    fn numeric_drafts_do_not_replace_a_valid_number() {
        assert!(replaces_number_with_draft("27", &(0..2), "-"));
        assert!(replaces_number_with_draft("27", &(0..2), "."));
        assert!(replaces_number_with_draft("-1", &(1..2), ""));
        assert!(!replaces_number_with_draft("", &(0..0), "-"));
        assert!(!replaces_number_with_draft("27", &(0..2), ""));
        assert!(!replaces_number_with_draft("27", &(2..2), "."));
    }

    #[test]
    fn ime_offsets_follow_edits_across_multibyte_boundaries_and_history() {
        let original = format!("{}🦀{}", "a".repeat(511), "é日𝄞e\u{301}\n".repeat(140));
        let mut edit = buffer(&original);
        let mut history = EditHistory::default();
        let check = |edit: &EditBuffer| {
            let text = &edit.text;
            let units = text.encode_utf16().count();
            assert_eq!(edit.byte_offset(usize::MAX), text.len());
            assert_eq!(edit.utf16_offset(usize::MAX), units);
            for offset in (0..=units).rev() {
                assert_eq!(edit.byte_offset(offset), utf16_offset_to_utf8(text, offset));
            }
            for (byte, _) in text.char_indices() {
                let unit = utf8_offset_to_utf16(text, byte);
                assert_eq!(edit.utf16_range(&(byte..byte)), unit..unit);
                assert_eq!(edit.byte_range(&(unit..unit)), byte..byte);
            }
        };
        check(&edit);
        record_edit(
            &mut history,
            &mut edit,
            511..515,
            "水",
            EditKind::Composition,
        );
        check(&edit);
        assert!(history.restore(&mut edit, false));
        assert_eq!(edit.text, original);
        check(&edit);
        assert!(history.restore(&mut edit, true));
        check(&edit);
        record_edit(&mut history, &mut edit, 0..514, "", EditKind::Typing);
        check(&edit);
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
        assert_eq!(
            EditBuffer::new(&text).utf16_range(&(1..1 + family.len())),
            1..9
        );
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
