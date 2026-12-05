//! Gravity [`ClipboardButton`] — an icon button that copies text and confirms it.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/ClipboardButton/`:
//! `ClipboardButton.tsx` + `ClipboardButton.scss` (CSS block `.g-clipboard-button`) and the
//! `ClipboardIcon` companion (`Copy` / `CopyCheck` / `CopyXmark` per status). The button itself is
//! Gravity's [`Button`] with `view="flat"` and the clipboard icon as `Button.Icon`; the tooltip
//! flips from "Copy" to "Copied" while the status is `success`.
//!
//! The copy goes through [`crate::copy_text`] (GPUI's clipboard, see
//! [`crate::CopyToClipboardStatus`]). Deviations:
//!
//! * The web component owns the `pending → success → pending` timeout internally. Here the
//!   component is stateless/controlled: pass the current [`CopyToClipboardStatus`] and reset it
//!   from [`ClipboardButton::on_copy`] (the gallery demo shows the 1200ms reset through
//!   [`crate::CopyToClipboardState`]).
//! * The hover tooltip is built from GPUI's native tooltip infrastructure with Gravity tooltip
//!   tokens (`--g-color-base-float`, `--g-shadow-float`, 4px radius, 4×8px padding) instead of
//!   `ActionTooltip`; tooltip open/close delays are GPUI defaults.

use std::fmt;
use std::rc::Rc;

use gpui::{
    AnyView, App, ClickEvent, Context, IntoElement, Render, RenderOnce, SharedString, Window, div,
    prelude::*, px,
};

use crate::components::button::{Button, ButtonSize, ButtonView};
use crate::components::copy_to_clipboard::{CopyToClipboardStatus, copy_text};
use crate::icons::IconName;
use crate::theme::{ActiveTheme, spacing};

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

/// The tooltip body: a small Gravity-styled floating panel.
struct TooltipBody {
    text: SharedString,
}

impl Render for TooltipBody {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let metrics = theme.typography.body_1;
        div()
            .px(spacing::X2)
            .py(spacing::X1)
            .rounded(px(4.0))
            .bg(theme.color.base_float)
            .shadow(theme.shadows.float.clone())
            .font_family(theme.font_sans)
            .text_size(metrics.font_size)
            .line_height(metrics.line_height)
            .text_color(theme.color.text_primary)
            .child(self.text.clone())
    }
}

fn tooltip_builder(text: SharedString) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_window, cx| cx.new(|_| TooltipBody { text: text.clone() }).into()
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
    status: CopyToClipboardStatus,
    size: ButtonSize,
    view: ButtonView,
    icon_position: ClipboardIconPosition,
    label: Option<SharedString>,
    has_tooltip: bool,
    tooltip_initial: SharedString,
    tooltip_success: SharedString,
    disabled: bool,
    on_copy: Option<OnCopyHandler>,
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
            status: CopyToClipboardStatus::Pending,
            size: ButtonSize::M,
            view: ButtonView::Flat,
            icon_position: ClipboardIconPosition::Start,
            label: None,
            has_tooltip: true,
            tooltip_initial: Self::DEFAULT_TOOLTIP_TEXT.into(),
            tooltip_success: Self::DEFAULT_TOOLTIP_SUCCESS_TEXT.into(),
            disabled: false,
            on_copy: None,
        }
    }

    /// The current copy status; drives the icon and the tooltip label.
    pub fn status(mut self, status: CopyToClipboardStatus) -> Self {
        self.status = status;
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

    /// The Gravity icon for the current status (`Copy` / `CopyCheck` / `CopyXmark`).
    pub fn icon_for(status: CopyToClipboardStatus) -> IconName {
        match status {
            CopyToClipboardStatus::Pending => IconName::Copy,
            CopyToClipboardStatus::Success => IconName::CopyCheck,
            CopyToClipboardStatus::Error => IconName::CopyXmark,
        }
    }
}

impl fmt::Debug for ClipboardButton {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClipboardButton")
            .field("id", &self.id)
            .field("text", &self.text)
            .field("status", &self.status)
            .field("size", &self.size)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for ClipboardButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            text,
            status,
            size,
            view,
            icon_position,
            label,
            has_tooltip,
            tooltip_initial,
            tooltip_success,
            disabled,
            on_copy,
        } = self;

        // Gravity's `ClipboardButton.scss` only sets `pointer-events: none` on the icon so the
        // button's own mouse handlers are not shadowed; GPUI hit-testing already reports the
        // whole button, so there is nothing to do here.
        let icon = Self::icon_for(status);

        let mut button = Button::new(id)
            .view(view)
            .size(size)
            .disabled(disabled);

        if let Some(label) = label {
            button = button.label(label);
        }
        match icon_position {
            ClipboardIconPosition::Start => button = button.start_icon(icon),
            ClipboardIconPosition::End => button = button.end_icon(icon),
        }

        if has_tooltip {
            let tooltip_text = if status.is_success() {
                tooltip_success
            } else {
                tooltip_initial
            };
            button = button.tooltip(tooltip_builder(tooltip_text));
        }

        if !disabled {
            let text_for_click = text.clone();
            button = button.on_click(move |_event: &ClickEvent, window, cx| {
                let status = copy_text(cx, text_for_click.as_ref());
                if let Some(handler) = &on_copy {
                    handler(text_for_click.as_ref(), status, window, cx);
                }
            });
        }

        button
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
