//! Gravity `CopyToClipboard` status model and clipboard helpers.
//!
//! Ported from `@gravity-ui/uikit`'s `CopyToClipboard` (`CopyToClipboard.tsx`,
//! `copyText.ts`, `types.ts`, v8.3.0). The web component is a render-prop wrapper that adds a
//! click handler copying `text` and reports a transient `pending → success | error` status which
//! resets after `timeout` (1200ms in `ClipboardButton`).
//!
//! GPUI exposes the OS clipboard on [`gpui::App`] as
//! `App::write_to_clipboard(ClipboardItem::new_string(..))`. Unlike `navigator.clipboard` that
//! call is synchronous and infallible, so [`copy_text`] always reports
//! [`CopyToClipboardStatus::Success`]; [`CopyToClipboardStatus::Error`] is kept for API parity and
//! for apps with custom clipboard backends. [`CopyToClipboardState`] owns the same
//! "reset after timeout" state machine as the React component (with generation tokens so a stale
//! timer cannot clobber a newer copy) — the component itself stays stateless.
//!
//! Deviation from web: GPUI cannot clone a child element to attach its own click handler (Rust
//! elements are consumed and own their handlers), so there is no render-prop `CopyToClipboard`
//! element. Use [`copy_text`] / [`CopyToClipboardState`] from an `on_click` handler, or use
//! [`crate::ClipboardButton`] which composes them into a ready-made icon button.

use gpui::{App, ClipboardItem};

/// The transient state of a copy interaction (`CopyToClipboardStatus` in Gravity).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CopyToClipboardStatus {
    /// Nothing has been copied yet (Gravity's `INITIAL_STATUS`).
    #[default]
    Pending,
    /// The text was copied.
    Success,
    /// The copy failed. GPUI's native clipboard writer cannot fail, so this is only produced by
    /// apps using a custom backend or set explicitly.
    Error,
}

impl CopyToClipboardStatus {
    /// The Gravity CSS/status name, e.g. `"success"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Success => "success",
            Self::Error => "error",
        }
    }

    /// Whether a copy has completed successfully.
    pub const fn is_success(self) -> bool {
        matches!(self, Self::Success)
    }

    /// Whether a copy has failed.
    pub const fn is_error(self) -> bool {
        matches!(self, Self::Error)
    }

    /// Whether the status is still the initial `pending` one.
    pub const fn is_pending(self) -> bool {
        matches!(self, Self::Pending)
    }
}

/// The default feedback timeout of Gravity's `ClipboardButton` (`DEFAULT_TIMEOUT`, ms).
pub const DEFAULT_COPY_TIMEOUT_MS: u64 = 1200;

/// Copies `text` to the OS clipboard and reports the resulting status.
///
/// Equivalent to Gravity's `copyText()`: the GPUI clipboard backend is synchronous and has no
/// failure channel (see the module docs), so the result is always
/// [`CopyToClipboardStatus::Success`].
pub fn copy_text(cx: &mut App, text: impl AsRef<str>) -> CopyToClipboardStatus {
    cx.write_to_clipboard(ClipboardItem::new_string(text.as_ref().to_string()));
    CopyToClipboardStatus::Success
}

/// The reusable status/timeout state machine of Gravity's `CopyToClipboard`.
///
/// The component is stateless in this port, so an app that wants the web behaviour (show the
/// success icon for a moment, then go back to the copy icon) stores one of these in its state:
///
/// ```no_run
/// # use gpui::{App, Context};
/// # use gravity_uikit::{CopyToClipboardState, copy_text};
/// fn on_copy(state: &mut CopyToClipboardState, cx: &mut App) {
///     let generation = state.copy(cx, "text to copy");
///     // … schedule a timer, then:
///     state.reset_if(generation);
/// }
/// ```
#[derive(Clone, Debug, Default)]
pub struct CopyToClipboardState {
    status: CopyToClipboardStatus,
    generation: u64,
}

impl CopyToClipboardState {
    /// A fresh state in [`CopyToClipboardStatus::Pending`].
    pub fn new() -> Self {
        Self::default()
    }

    /// The current status.
    pub fn status(&self) -> CopyToClipboardStatus {
        self.status
    }

    /// The current generation token, bumped on every copy/reset.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Copies `text` and returns a generation token to pass to [`Self::reset_if`] later.
    pub fn copy(&mut self, cx: &mut App, text: impl AsRef<str>) -> u64 {
        self.status = copy_text(cx, text);
        self.generation += 1;
        self.generation
    }

    /// Sets the status explicitly (e.g. an app-managed copy backend failure) and returns the new
    /// generation token.
    pub fn set_status(&mut self, status: CopyToClipboardStatus) -> u64 {
        self.status = status;
        self.generation += 1;
        self.generation
    }

    /// Resets to [`CopyToClipboardStatus::Pending`] if `generation` is still the latest one.
    ///
    /// Returns whether the reset happened; a `false` means a newer copy won and the stale timer
    /// must be ignored (this mirrors the `textRef` guard of the React implementation).
    pub fn reset_if(&mut self, generation: u64) -> bool {
        if generation != self.generation || self.status.is_pending() {
            return false;
        }
        self.status = CopyToClipboardStatus::Pending;
        self.generation += 1;
        true
    }

    /// Resets to [`CopyToClipboardStatus::Pending`] unconditionally.
    pub fn reset(&mut self) {
        self.status = CopyToClipboardStatus::Pending;
        self.generation += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_have_names() {
        assert_eq!(CopyToClipboardStatus::Pending.name(), "pending");
        assert_eq!(CopyToClipboardStatus::Success.name(), "success");
        assert_eq!(CopyToClipboardStatus::Error.name(), "error");
        assert!(CopyToClipboardStatus::default().is_pending());
        assert_eq!(DEFAULT_COPY_TIMEOUT_MS, 1200);
    }

    #[test]
    fn stale_timers_do_not_reset_a_newer_copy() {
        let mut state = CopyToClipboardState::new();
        let first = state.set_status(CopyToClipboardStatus::Success);
        let second = state.set_status(CopyToClipboardStatus::Error);
        assert!(!state.reset_if(first), "stale generation must be ignored");
        assert_eq!(state.status(), CopyToClipboardStatus::Error);
        assert!(state.reset_if(second));
        assert_eq!(state.status(), CopyToClipboardStatus::Pending);
        // Resetting an already pending state is a no-op.
        assert!(!state.reset_if(state.generation()));
    }
}

