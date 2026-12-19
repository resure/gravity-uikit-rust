//! Gravity [`ClipboardButton`] — an icon button that copies text and confirms it.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/ClipboardButton/`:
//! `ClipboardButton.tsx` + `ClipboardButton.scss` (CSS block `.g-clipboard-button`) and the
//! `ClipboardIcon` companion (`Copy` / `CopyCheck` / `CopyXmark` per status). The button itself is
//! Gravity's [`Button`] with `view="flat"` and the clipboard icon as `Button.Icon`; the tooltip
//! flips from "Copy" to "Copied" while the status is `success`.
//!
//! Timed feedback uses Gravity's 1200 ms reset and the ActionTooltip. Existing callers can
//! keep supplying the status directly through [`ClipboardButton::status`].

use std::{fmt, rc::Rc, time::Duration};

use gpui::{
    App, ClickEvent, ElementId, FocusHandle, IntoElement, Pixels, RenderOnce, SharedString, Task,
    Window, prelude::*,
};

use crate::components::button::{Button, ButtonIcon, ButtonSize, ButtonView};
use crate::components::copy_to_clipboard::{
    CopyToClipboardState, CopyToClipboardStatus, DEFAULT_COPY_TIMEOUT_MS, copy_text,
};
use crate::components::tooltip::ActionTooltip;
use crate::icons::{Icon, IconName};

/// Where the clipboard icon sits relative to an optional visible label
/// (`iconPosition` in Gravity).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ClipboardIconPosition {
    /// Before the label (the default).
    #[default]
    Start,
    /// After the label.
    End,
}

/// Gravity's `ClipboardIcon`, with a glyph for each copy status.
#[derive(IntoElement)]
pub struct ClipboardIcon {
    status: CopyToClipboardStatus,
    size: Option<Pixels>,
}

impl ClipboardIcon {
    /// Uses the Gravity glyph corresponding to a `CopyToClipboardStatus`.
    pub fn new(status: CopyToClipboardStatus) -> Self {
        Self { status, size: None }
    }

    /// The size passed to Gravity's `Icon`.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = Some(size);
        self
    }

    /// The Gravity icon for the current status (`Copy` / `CopyCheck` / `CopyXmark`).
    pub fn icon_for(status: CopyToClipboardStatus) -> IconName {
        match status {
            CopyToClipboardStatus::Pending => IconName::Copy,
            CopyToClipboardStatus::Success => IconName::CopyCheck,
            CopyToClipboardStatus::Error => IconName::CopyXmark,
        }
    }
}

impl RenderOnce for ClipboardIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Icon::new(Self::icon_for(self.status)).when_some(self.size, Icon::size)
    }
}

#[derive(Clone, Copy, Debug)]
enum Feedback {
    Controlled(CopyToClipboardStatus),
    Timed(Duration),
}

#[derive(Default)]
struct TimedFeedback {
    copy: CopyToClipboardState,
    reset: Option<Task<()>>,
}

type OnCopyHandler = Rc<dyn Fn(&str, CopyToClipboardStatus, &mut Window, &mut App) + 'static>;

/// A Gravity icon button that copies `text` to the clipboard.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{ClipboardButton, CopyToClipboardStatus};
/// # fn build() -> impl gpui::IntoElement {
/// ClipboardButton::new("copy-token", "ghp_example")
///     .status(CopyToClipboardStatus::Pending)
///     .on_copy(|_text, _status, _window, _cx| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct ClipboardButton {
    id: SharedString,
    text: SharedString,
    feedback: Feedback,
    icon: Option<ButtonIcon>,
    size: ButtonSize,
    view: ButtonView,
    icon_position: ClipboardIconPosition,
    label: Option<SharedString>,
    has_tooltip: bool,
    tooltip_initial: SharedString,
    tooltip_success: SharedString,
    disabled: bool,
    on_copy: Option<OnCopyHandler>,
    focus_handle: Option<FocusHandle>,
}

impl ClipboardButton {
    /// The default "Copy" tooltip label (Gravity `startCopy` i18n string).
    pub const DEFAULT_TOOLTIP_TEXT: &'static str = "Copy";
    /// The default "Copied" tooltip label (Gravity `endCopy` i18n string).
    pub const DEFAULT_TOOLTIP_SUCCESS_TEXT: &'static str = "Copied";

    /// An icon-only button copying `text`.
    pub fn new(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            feedback: Feedback::Controlled(CopyToClipboardStatus::Pending),
            icon: None,
            size: ButtonSize::M,
            view: ButtonView::Flat,
            icon_position: ClipboardIconPosition::Start,
            label: None,
            has_tooltip: true,
            tooltip_initial: Self::DEFAULT_TOOLTIP_TEXT.into(),
            tooltip_success: Self::DEFAULT_TOOLTIP_SUCCESS_TEXT.into(),
            disabled: false,
            on_copy: None,
            focus_handle: None,
        }
    }

    /// The current copy status; drives the icon and the tooltip label.
    pub fn status(mut self, status: CopyToClipboardStatus) -> Self {
        self.feedback = Feedback::Controlled(status);
        self
    }

    /// Enables Gravity's automatic icon and tooltip feedback with its 1200 ms reset.
    pub fn automatic_feedback(self) -> Self {
        self.timeout(Duration::from_millis(DEFAULT_COPY_TIMEOUT_MS))
    }

    /// Enables automatic feedback and overrides Gravity's `timeout`.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.feedback = Feedback::Timed(timeout);
        self
    }

    /// Replaces the status glyph with a custom Gravity icon.
    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Button size (Gravity `size`, default `m`).
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Button view (Gravity `view`, default `flat`).
    pub fn view(mut self, view: ButtonView) -> Self {
        self.view = view;
        self
    }

    /// An optional visible label (Gravity's `children`).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Where the icon sits relative to the label.
    pub fn icon_position(mut self, position: ClipboardIconPosition) -> Self {
        self.icon_position = position;
        self
    }

    /// Whether to show the hover tooltip (Gravity `hasTooltip`, default `true`).
    pub fn has_tooltip(mut self, has_tooltip: bool) -> Self {
        self.has_tooltip = has_tooltip;
        self
    }

    /// The tooltip text before a successful copy (Gravity `tooltipInitialText`).
    pub fn tooltip_text(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip_initial = text.into();
        self
    }

    /// The tooltip text after a successful copy (Gravity `tooltipSuccessText`).
    pub fn tooltip_success_text(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip_success = text.into();
        self
    }

    /// Disabled state: no copying, hint-coloured content.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the copied text and the resulting status after the clipboard write.
    pub fn on_copy(
        mut self,
        handler: impl Fn(&str, CopyToClipboardStatus, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_copy = Some(Rc::new(handler));
        self
    }

    pub(crate) fn with_focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    /// The Gravity icon for the current status (`Copy` / `CopyCheck` / `CopyXmark`).
    pub fn icon_for(status: CopyToClipboardStatus) -> IconName {
        ClipboardIcon::icon_for(status)
    }
}

impl fmt::Debug for ClipboardButton {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClipboardButton")
            .field("id", &self.id)
            .field("text", &self.text)
            .field("feedback", &self.feedback)
            .field("size", &self.size)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for ClipboardButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            text,
            feedback,
            icon,
            size,
            view,
            icon_position,
            label,
            has_tooltip,
            tooltip_initial,
            tooltip_success,
            disabled,
            on_copy,
            focus_handle,
        } = self;

        let (status, timed) = match feedback {
            Feedback::Controlled(status) => (status, None),
            Feedback::Timed(timeout) => {
                let feedback = window.use_keyed_state(
                    ElementId::Name(format!("{id}-copy-feedback").into()),
                    cx,
                    |_, _| TimedFeedback::default(),
                );
                (feedback.read(cx).copy.status(), Some((feedback, timeout)))
            }
        };

        let icon = icon.unwrap_or_else(|| Self::icon_for(status).into());
        let mut button = Button::new(id.clone())
            .accessibility_label(tooltip_initial.clone())
            .view(view)
            .size(size)
            .disabled(disabled)
            .when_some(focus_handle, Button::with_focus_handle)
            .when_some(label, Button::label);
        button = match icon_position {
            ClipboardIconPosition::Start => button.start_icon(icon),
            ClipboardIconPosition::End => button.end_icon(icon),
        };

        if !disabled {
            let timed = timed.clone();
            button = button.on_click(move |_: &ClickEvent, window, cx| {
                let status = copy_text(cx, text.as_ref());
                if let Some((feedback, timeout)) = &timed {
                    let timeout = *timeout;
                    feedback.update(cx, |feedback, cx| {
                        let generation = feedback.copy.set_status(status);
                        feedback.reset = Some(cx.spawn_in(window, async move |feedback, cx| {
                            cx.background_executor().timer(timeout).await;
                            let _ = feedback.update(cx, |feedback, cx| {
                                if feedback.copy.reset_if(generation) {
                                    cx.notify();
                                }
                            });
                        }));
                        cx.notify();
                    });
                }
                if let Some(handler) = &on_copy {
                    handler(text.as_ref(), status, window, cx);
                }
            });
        }

        if !has_tooltip {
            return button.into_any_element();
        }
        let title = if status.is_success() {
            tooltip_success
        } else {
            tooltip_initial
        };
        let mut tooltip = ActionTooltip::new(title)
            .trigger(format!("{id}-copy-tooltip"), button)
            .disabled(disabled);
        if let Some((feedback, timeout)) = timed {
            let generation = feedback.read(cx).copy.generation();
            if generation > 0 {
                tooltip = tooltip.copy_feedback(generation, status.is_pending());
            }
            if !status.is_pending() {
                tooltip = tooltip.close_delay(timeout);
            }
        }
        tooltip.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_maps_to_gravity_icons() {
        assert_eq!(
            ClipboardButton::icon_for(CopyToClipboardStatus::Pending),
            IconName::Copy
        );
        assert_eq!(
            ClipboardButton::icon_for(CopyToClipboardStatus::Success),
            IconName::CopyCheck
        );
        assert_eq!(
            ClipboardButton::icon_for(CopyToClipboardStatus::Error),
            IconName::CopyXmark
        );
    }

    #[gpui::test]
    fn keyboard_copy_restarts_feedback_and_keeps_the_action_name(cx: &mut gpui::TestAppContext) {
        struct Toolbar;
        impl gpui::Render for Toolbar {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                gpui::div()
                    .child(
                        ClipboardButton::new("copy-link", "example.org")
                            .tooltip_text("Copy link")
                            .tooltip_success_text("Link copied")
                            .automatic_feedback(),
                    )
                    .child(ClipboardButton::new("copy", "other").has_tooltip(false))
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Toolbar);
        cx.simulate_accessibility_activation();
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        let tree = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, _| window.debug_a11y_tree_json())
                .unwrap()
        };
        assert!(tree(cx).contains(r#""label": "Copy""#));
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        for _ in 0..2 {
            cx.simulate_keystrokes("enter");
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse("enter").unwrap(),
            });
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(800));
            let feedback = tree(cx);
            assert!(feedback.contains(r#""label": "Link copied""#), "{feedback}");
            assert!(feedback.contains(r#""label": "Copy link""#));
            assert_eq!(
                cx.read(|cx| cx.read_from_clipboard().and_then(|item| item.text()))
                    .as_deref(),
                Some("example.org")
            );
        }
        cx.executor().advance_clock(Duration::from_millis(401));
        assert!(!tree(cx).contains(r#""role": "Tooltip""#));
    }

    #[test]
    fn constructor_defaults_match_gravity() {
        let button = ClipboardButton::new("copy", "text");
        assert_eq!(button.view, ButtonView::Flat);
        assert_eq!(button.size, ButtonSize::M);
        assert!(button.has_tooltip);
        assert_eq!(button.icon_position, ClipboardIconPosition::Start);
        assert_eq!(button.tooltip_initial.as_ref(), "Copy");
        assert_eq!(button.tooltip_success.as_ref(), "Copied");
    }
}
