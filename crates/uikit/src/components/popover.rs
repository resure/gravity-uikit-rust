//! Gravity [`Popover`] — a click-toggled popup attached to a trigger.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Popover/` (`Popover.tsx`), which composes `Popup` with
//! trigger interactions. This port keeps the same composition: [`Popover`] owns a small open
//! flag (or takes a controlled one), renders a trigger that is the popup anchor, and uses
//! [`crate::Popup`] for the floating panel itself.
//!
//! # Public API
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Button, Popover, Text};
//! # fn build() -> impl gpui::IntoElement {
//! Popover::new("user-card")
//!     .trigger(Button::new("open").label("Open"))
//!     .content(|_window, _cx| {
//!         gpui::div().p(gpui::px(10.0)).child(Text::new("Popover content")).into_any_element()
//!     })
//!     .arrow(true)
//!     .default_open(true)
//! # }
//! ```
//!
//! Interaction parity: clicking the trigger toggles the popover, a click outside or Escape
//! dismisses it, and the panel occludes clicks so interacting with its content does not close
//! it. The popover content is painted in a deferred window-level layer (like [`crate::Popup`]),
//! so it is not clipped by scroll containers.
//!
//! # Deviations from the web component
//!
//! * Hover opening (`trigger: 'all'`, `openDelay`/`closeDelay`/`rest`, safe polygons) is not
//!   implemented: GPUI popovers open on click. This avoids timers and accidental opens.
//! * The `modal` focus trap, focus guards and `initialFocus` ordering are omitted; the panel
//!   takes focus on open and restores it on close (see [`crate::Popup::focus_on_open`]).
//! * `keepMounted`/`container`/`disablePortal` have no GPUI equivalent (always deferred).
//! * ARIA props (`role`, `aria-label`, …) are omitted.

use std::{fmt, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, Entity, IntoElement, MouseButton, ParentElement, RenderOnce,
    SharedString, Window, div, prelude::*,
};

use crate::components::popup::{Popup, PopupPlacement};

#[derive(Default)]
struct PopoverState {
    open: bool,
}

type ContentBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>;

/// A click-toggled popup: trigger + content, ported from Gravity's `Popover`.
#[derive(IntoElement)]
pub struct Popover {
    id: SharedString,
    trigger: Option<AnyElement>,
    content: Option<ContentBuilder>,
    placement: PopupPlacement,
    offset: gpui::Point<gpui::Pixels>,
    arrow: bool,
    default_open: bool,
    disabled: bool,
    width: Option<gpui::Pixels>,
    max_width: Option<gpui::Pixels>,
}

impl fmt::Debug for Popover {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Popover")
            .field("id", &self.id)
            .field("placement", &self.placement)
            .field("arrow", &self.arrow)
            .field("default_open", &self.default_open)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Popover {
    /// A popover with the given `id` (used for the internal open state and element ids).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            content: None,
            placement: PopupPlacement::BottomStart,
            offset: gpui::Point::default(),
            arrow: false,
            default_open: false,
            disabled: false,
            width: None,
            max_width: None,
        }
    }

    /// The element that toggles the popover and anchors the floating panel.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// The popover content.
    pub fn content(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.content = Some(Rc::new(builder));
        self
    }

    /// A floating-ui placement (default [`PopupPlacement::BottomStart`]).
    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// An additional screen-space offset (the Gravity 4px gap is applied automatically).
    pub fn offset(mut self, offset: gpui::Point<gpui::Pixels>) -> Self {
        self.offset = offset;
        self
    }

    /// Render the popup arrow.
    pub fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = arrow;
        self
    }

    /// Start with the popover open (only applied on the first render).
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// A disabled popover never opens.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A fixed panel width.
    pub fn width(mut self, width: impl Into<gpui::Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// A maximum panel width.
    pub fn max_width(mut self, max_width: impl Into<gpui::Pixels>) -> Self {
        self.max_width = Some(max_width.into());
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            trigger,
            content,
            placement,
            offset,
            arrow,
            default_open,
            disabled,
            width,
            max_width,
        } = self;

        let default_open = default_open && !disabled;
        let state: Entity<PopoverState> = window.use_keyed_state(
            ElementId::Name(format!("{id}-popover-state").into()),
            cx,
            |_, _| PopoverState {
                open: default_open,
            },
        );
        let open = state.read(cx).open && !disabled;

        let mut trigger_container = div().flex().flex_shrink_0();
        if !disabled {
            let state = state.clone();
            trigger_container =
                trigger_container.on_mouse_down(MouseButton::Left, move |_, _window, cx| {
                    state.update(cx, |state, cx| {
                        state.open = !state.open;
                        cx.notify();
                    });
                });
        }
        if let Some(trigger) = trigger {
            trigger_container = trigger_container.child(trigger);
        }

        let dismiss_state = state.clone();
        let on_dismiss = move |_window: &mut Window, cx: &mut App| {
            dismiss_state.update(cx, |state, cx| {
                state.open = false;
                cx.notify();
            });
        };

        let mut popup = Popup::new(id.to_string())
            .open(open)
            .placement(placement)
            .offset(offset)
            .arrow(arrow)
            .trigger(trigger_container)
            .on_dismiss(on_dismiss)
            .focus_on_open(true);
        if let Some(width) = width {
            popup = popup.width(width);
        }
        if let Some(max_width) = max_width {
            popup = popup.max_width(max_width);
        }
        if let Some(content) = content {
            // The popup content is built lazily only while the popover is open.
            popup = popup.content(move |window, cx| content(window, cx));
        }
        popup
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;

    #[test]
    fn theme_has_popup_shadow_for_the_panel() {
        let theme = Theme::light();
        assert!(!theme.shadows.popup.is_empty());
    }
}
