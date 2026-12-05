//! Overlay and portal primitives shared by the overlay components.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Overlay/` (a full-size dimmed layer used by modals,
//! drawers and sheets) and `Portal/` (content that is torn out of the normal layout flow and
//! painted on top of everything else).
//!
//! # Portals in GPUI
//!
//! The web `Portal` appends its children to `document.body`, so they escape every scroll
//! container and stacking context. GPUI has no DOM, so the port models a portal as a
//! [`gpui::deferred`] + [`gpui::anchored`] layer:
//!
//! * [`gpui::deferred`] delays painting until after the whole element tree has been painted,
//!   which also escapes the clipping mask of a scroll container;
//! * [`gpui::anchored`] positions the layer in window coordinates.
//!
//! `window_layer` wraps those two elements and is the building block of [`crate::Modal`],
//! [`crate::Drawer`], [`crate::Sheet`] and [`crate::Toaster`]. The floating components
//! ([`crate::Popup`], [`crate::Popover`]) implement their own positioning element but use the
//! same deferred-painting mechanism.
//!
//! The list of layer priorities below decides the stacking order of all overlays in a window
//! (higher paints on top, mirroring the Gravity `z-index` scale).

use std::fmt;

use gpui::{
    AnyElement, App, Bounds, Deferred, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent,
    ParentElement, Pixels, RenderOnce, Styled, Window, anchored, deferred, div, point, prelude::*,
    px,
};

use crate::theme::ActiveTheme;

/// Stacking priority of deferred overlay layers (higher paints on top).
///
/// Mirrors the Gravity `z-index` values: popups are `1000`, modals `1000`, drawers `990`,
/// sheets `100000` and the toaster `100000`.
pub mod layer {
    /// Popups, popovers, tooltips: `z-index: 1000`.
    pub const POPUP: usize = 10;
    /// Modals: `z-index: 1000`.
    pub const MODAL: usize = 20;
    /// Drawers: `z-index: 990` (they sit below modals on the web).
    pub const DRAWER: usize = 25;
    /// Sheets: `z-index: 100000`.
    pub const SHEET: usize = 30;
    /// Toasts: `z-index: 100000`.
    pub const TOASTER: usize = 40;
}

/// The background of a Gravity [`Overlay`], mirroring the `background` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum OverlayBackground {
    /// `--g-color-base-background` at 80% opacity.
    #[default]
    Base,
    /// `--g-color-base-float` at 80% opacity.
    Float,
    /// `--g-color-sfx-veil` at full opacity — the modal/drawer/sheet backdrop.
    ///
    /// This variant is a desktop extension: Gravity's `Modal`/`Drawer` paint the veil
    /// themselves, while its standalone `Overlay` only supports `base` and `float`.
    Veil,
}

/// Gravity `Overlay` (`Overlay.tsx` + `Overlay.scss`): a full-size layer with a dimmed
/// background that centers its children.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Overlay, OverlayBackground, Text};
/// # fn build() -> impl gpui::IntoElement {
/// gpui::div()
///     .relative()
///     .size_full()
///     .child(Text::new("behind the overlay"))
///     .child(
///         Overlay::new(OverlayBackground::Base)
///             .visible(true)
///             .child(Text::new("inside")),
///     )
/// # }
/// ```
#[derive(IntoElement)]
pub struct Overlay {
    background: OverlayBackground,
    visible: bool,
    children: Vec<AnyElement>,
}

impl Overlay {
    /// An overlay with the given background style, hidden by default.
    pub fn new(background: OverlayBackground) -> Self {
        Self {
            background,
            visible: false,
            children: Vec::new(),
        }
    }

    /// Toggles the visibility (Gravity `visible`, CSS `._visible`).
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
}

impl ParentElement for Overlay {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl fmt::Debug for Overlay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Overlay")
            .field("background", &self.background)
            .field("visible", &self.visible)
            .field("children", &self.children.len())
            .finish()
    }
}

impl RenderOnce for Overlay {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let background = match self.background {
            OverlayBackground::Base => {
                let mut color = Hsla::from(theme.color.base_background);
                color.a = 0.8;
                color
            }
            OverlayBackground::Float => {
                let mut color = Hsla::from(theme.color.base_float);
                color.a = 0.8;
                color
            }
            OverlayBackground::Veil => theme.color.sfx_veil.into(),
        };

        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .when(self.visible, |this| {
                this.child(div().absolute().inset_0().bg(background))
                    .children(self.children)
            })
    }
}

/// Wraps `child` into a deferred, window-filling layer that paints above the app.
///
/// This is the GPUI equivalent of Gravity's `Portal`: the returned element is positioned at
/// the window origin with the size of the current viewport and is painted after the regular
/// element tree (see [`gpui::deferred`]), so it is not clipped by scroll containers.
///
/// `priority` selects the stacking order; use the constants in [`layer`].
pub(crate) fn window_layer(
    window: &Window,
    priority: usize,
    child: impl IntoElement,
) -> Deferred {
    let viewport = window.viewport_size();
    deferred(
        anchored()
            .position(point(px(0.0), px(0.0)))
            .child(div().w(viewport.width).h(viewport.height).child(child)),
    )
    .with_priority(priority)
}

/// The bounds of the whole window, used to center modal surfaces.
pub(crate) fn viewport_bounds(window: &Window) -> Bounds<Pixels> {
    Bounds {
        origin: point(px(0.0), px(0.0)),
        size: window.viewport_size(),
    }
}

/// State kept in the window across frames to move focus into an overlay when it opens and to
/// restore it when the overlay closes.
#[derive(Clone)]
pub(crate) struct OverlayFocusState {
    /// Focus handle of the focusable surface of the overlay.
    pub focus_handle: FocusHandle,
    /// The focus that was active before the overlay opened.
    previous_focus: Option<FocusHandle>,
    /// Whether the overlay was open during the previous frame.
    was_open: bool,
}

/// Ensures the overlay surface owns focus while the overlay is open and returns its
/// [`FocusHandle`].
///
/// On the frame the overlay opens the previously focused handle is remembered and the overlay
/// surface receives focus; on the frame it closes focus is given back. The handlers are stored
/// in window keyed state under `id` so stateless [`RenderOnce`] components can use this.
///
/// The surface must call [`gpui::Styled::track_focus`] with the returned handle for the focus
/// to be observable, and be focusable (a [`gpui::KeyDownEvent`] listener on it handles Escape).
pub(crate) fn sync_overlay_focus(
    id: impl Into<ElementId>,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    let state = window.use_keyed_state(id, cx, |_, cx| OverlayFocusState {
        focus_handle: cx.focus_handle(),
        previous_focus: None,
        was_open: false,
    });
    let mut snapshot = state.read(cx).clone();
    let handle = snapshot.focus_handle.clone();

    if open && !snapshot.was_open {
        snapshot.previous_focus = window.focused(cx);
        snapshot.was_open = true;
        state.update(cx, |state, _| *state = snapshot);
        window.focus(&handle);
    } else if !open && snapshot.was_open {
        let previous = snapshot.previous_focus.take();
        snapshot.was_open = false;
        state.update(cx, |state, _| *state = snapshot);
        if let Some(previous) = previous {
            if !previous.is_focused(window) {
                window.focus(&previous);
            }
        }
    }

    handle
}

/// Whether `event` is the bare Escape keystroke that dismisses overlays.
pub(crate) fn is_escape(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    event.keystroke.key == "escape"
        && !modifiers.control
        && !modifiers.alt
        && !modifiers.shift
        && !modifiers.platform
        && !modifiers.function
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Keystroke;

    fn escape_event() -> KeyDownEvent {
        KeyDownEvent {
            keystroke: Keystroke {
                modifiers: Default::default(),
                key: "escape".to_string(),
                key_char: None,
            },
            is_held: false,
        }
    }

    #[test]
    fn escape_detection_is_strict() {
        let mut event = escape_event();
        assert!(is_escape(&event));

        event.keystroke.modifiers.shift = true;
        assert!(!is_escape(&event));

        event.keystroke.modifiers.shift = false;
        event.keystroke.key = "enter".to_string();
        assert!(!is_escape(&event));
    }

    #[test]
    fn overlay_background_defaults_to_base() {
        assert_eq!(OverlayBackground::default(), OverlayBackground::Base);
    }
}
