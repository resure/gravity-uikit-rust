//! Overlay and portal primitives shared by the overlay components.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Overlay/` (a full-size dimmed layer used by modals,
//! drawers and sheets) and `Portal/` (content that is torn out of the normal layout flow and
//! painted on top of everything else).
//!
//! `window_layer` mounts overlays in window coordinates and preserves ordinary clipping inside
//! each panel. Nested surfaces are drawn over their owning layer in the same GPUI deferred pass.

use std::{
    fmt,
    rc::{Rc, Weak},
    sync::atomic::{AtomicIsize, Ordering},
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, Global, Hsla, IntoElement, KeyDownEvent,
    Keystroke, ParentElement, Pixels, RenderOnce, SharedString, Styled, Subscription, Window, div,
    point, prelude::*, px,
};

use crate::theme::ActiveTheme;

#[path = "overlay_layers.rs"]
mod layers;

pub(crate) use layers::{
    InlineLayer, LayerArea, LayerFocus, defer_focused_layer, defer_layer, overlay_is_hidden,
    scroll_element_offset, window_layer, with_hidden_overlay,
};

#[path = "overlay_tab_order.rs"]
mod tab_order;

pub(crate) use tab_order::{AnchoredTabOrder, on_anchored_tab};

#[path = "overlay_motion.rs"]
mod motion;

pub(crate) use motion::{
    FloatingMotion, MotionFrame, OverlayEasing, OverlayMotion, TransitionHandler, overlay_progress,
};
pub use motion::{
    MotionPreference, OverlayTransition, prefers_reduced_motion, set_motion_preference,
};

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
    pub const DRAWER: usize = 15;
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
    id: Option<SharedString>,
    background: OverlayBackground,
    visible: bool,
    children: Vec<AnyElement>,
}

impl Overlay {
    /// An overlay with the given background style, hidden by default.
    pub fn new(background: OverlayBackground) -> Self {
        Self {
            id: None,
            background,
            visible: false,
            children: Vec::new(),
        }
    }

    /// Give the overlay a stable identity for Gravity's 100 ms fade.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let progress = if let Some(id) = &self.id {
            let motion =
                window.use_keyed_state(ElementId::NamedInteger(id.clone(), 0), cx, |_, _| {
                    OverlayMotion::settled(self.visible)
                });
            let animate = !overlay_is_hidden();
            let frame = motion.update(cx, |motion, _| {
                motion.frame(
                    self.visible,
                    animate,
                    Instant::now(),
                    Duration::from_millis(100),
                    OverlayEasing::Linear,
                )
            });
            if frame.moving {
                window.request_animation_frame();
            }
            frame.progress
        } else if self.visible {
            1.0
        } else {
            0.0
        };

        let theme = cx.theme();
        let background = match self.background {
            OverlayBackground::Base => {
                let mut color = Hsla::from(theme.color.base_background);
                color.a *= 0.8;
                color
            }
            OverlayBackground::Float => {
                let mut color = Hsla::from(theme.color.base_float);
                color.a *= 0.8;
                color
            }
            OverlayBackground::Veil => theme.color.sfx_veil.into(),
        };

        let visible = self.visible || progress > 0.0;
        let overlay = div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .when(visible, |overlay| overlay.occlude().opacity(progress))
            .when(!visible, Styled::hidden)
            .child(div().absolute().inset_0().bg(background))
            .child(div().children(self.children));
        if let Some(id) = self.id {
            overlay.id(id).into_any_element()
        } else {
            overlay.into_any_element()
        }
    }
}

/// Paint content outside its parent's layout and clip, while retaining its scoped theme.
#[derive(IntoElement)]
pub struct Portal {
    id: SharedString,
    container: Option<Bounds<Pixels>>,
    disabled: bool,
    children: Vec<AnyElement>,
}

impl Portal {
    /// Mount content in the window's portal layer.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            container: None,
            disabled: false,
            children: Vec::new(),
        }
    }

    /// Use a container's measured window-space bounds instead of the default window viewport.
    pub fn container(mut self, bounds: Bounds<Pixels>) -> Self {
        self.container = Some(bounds);
        self
    }

    /// Keep the content in its normal layout (Gravity `disablePortal`).
    pub fn disable_portal(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for Portal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Portal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.disabled {
            div()
                .id(ElementId::NamedInteger(self.id, 1))
                .children(self.children)
                .into_any_element()
        } else {
            let focus = window
                .use_keyed_state(ElementId::NamedInteger(self.id.clone(), 1), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();
            layers::portal_layer(
                self.id,
                layer::POPUP,
                self.container.unwrap_or_else(|| viewport_bounds(window)),
                focus,
                self.children,
            )
            .into_any_element()
        }
    }
}

/// The bounds of the whole window, used to center modal surfaces.
pub(crate) fn viewport_bounds(window: &Window) -> Bounds<Pixels> {
    Bounds {
        origin: point(px(0.0), px(0.0)),
        size: window.viewport_size(),
    }
}

#[derive(Clone, Default)]
pub(crate) struct OverlayFocusOptions {
    pub trap: bool,
    pub initial: Option<FocusHandle>,
    pub return_to: OverlayFocusReturn,
}

#[derive(Clone, Default)]
pub(crate) enum OverlayFocusReturn {
    #[default]
    Previous,
    Target(FocusHandle),
    None,
}

impl OverlayFocusReturn {
    pub(super) fn restore_previous(enabled: bool) -> Self {
        if enabled { Self::Previous } else { Self::None }
    }

    pub(super) fn resolve(&self, previous: Option<FocusHandle>) -> Option<FocusHandle> {
        match self {
            Self::Previous => previous,
            Self::Target(target) => Some(target.clone()),
            Self::None => None,
        }
    }
}

#[derive(Clone)]
pub(crate) struct OverlayScope {
    pub surface: FocusHandle,
    pub area: LayerArea,
    pub guards: Option<Rc<FocusGuards>>,
}

struct OverlayFocusState {
    scope: OverlayScope,
    previous: Option<FocusHandle>,
    was_visible: bool,
    was_active: bool,
}

pub(crate) struct FocusGuards {
    pub before: FocusHandle,
    pub after: FocusHandle,
    pub tab_group: isize,
    surface: FocusHandle,
    _subscriptions: [Subscription; 2],
}

static NEXT_TAB_GROUP: AtomicIsize = AtomicIsize::new(isize::MAX / 2);

fn next_tab_group() -> isize {
    NEXT_TAB_GROUP.fetch_sub(1, Ordering::Relaxed)
}

impl FocusGuards {
    pub(super) fn new(surface: &FocusHandle, window: &mut Window, cx: &mut App) -> Rc<Self> {
        let before = cx.focus_handle().tab_stop(true).tab_index(isize::MIN);
        let after = cx.focus_handle().tab_stop(true).tab_index(isize::MAX);
        let subscriptions = [
            Self::wrap(&before, &after, surface, true, window, cx),
            Self::wrap(&after, &before, surface, false, window, cx),
        ];
        let guards = Rc::new(Self {
            before,
            after,
            tab_group: next_tab_group(),
            surface: surface.clone(),
            _subscriptions: subscriptions,
        });
        let live = &mut cx.default_global::<TabGuards>().0;
        live.retain(|entry| entry.strong_count() > 0);
        live.push(Rc::downgrade(&guards));
        guards
    }

    pub(super) fn has_focus(&self, window: &Window) -> bool {
        self.before.is_focused(window) || self.after.is_focused(window)
    }

    fn wrap(
        guard: &FocusHandle,
        other: &FocusHandle,
        surface: &FocusHandle,
        backwards: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Subscription {
        let boundary = guard.clone();
        let other = other.clone();
        let surface = surface.clone();
        window.on_focus_in(guard, cx, move |window, cx| {
            if !boundary.is_focused(window) {
                return;
            }
            Self::cycle(window, cx, &boundary, &other, &surface, backwards);
        })
    }

    fn cycle(
        window: &mut Window,
        cx: &mut App,
        boundary: &FocusHandle,
        other: &FocusHandle,
        surface: &FocusHandle,
        backwards: bool,
    ) {
        window.focus(other, cx);
        step_focus(window, cx, backwards);
        if other.is_focused(window) || boundary.is_focused(window) {
            window.focus(surface, cx);
        }
    }
}

#[derive(Default)]
struct TabGuards(Vec<Weak<FocusGuards>>);

impl Global for TabGuards {}

/// Advances Tab focus through anchored overlays and wraps inside a modal overlay.
/// Applications with their own Tab key handler can use this in place of GPUI's focus traversal.
pub fn traverse_focus(window: &mut Window, cx: &mut App, backwards: bool) {
    if tab_order::traverse(window, cx, backwards) {
        window.prevent_default();
    } else {
        step_modal_focus(window, cx, backwards);
    }
}

fn step_modal_focus(window: &mut Window, cx: &mut App, backwards: bool) {
    step_focus(window, cx, backwards);
    let Some(live) = cx.try_global::<TabGuards>() else {
        return;
    };
    for guards in live.0.iter().filter_map(Weak::upgrade) {
        let (boundary, other) = if backwards {
            (&guards.before, &guards.after)
        } else {
            (&guards.after, &guards.before)
        };
        if boundary.is_focused(window) {
            FocusGuards::cycle(window, cx, boundary, other, &guards.surface, backwards);
            break;
        }
    }
}

fn step_focus(window: &mut Window, cx: &mut App, backwards: bool) {
    if backwards {
        window.focus_prev(cx);
    } else {
        window.focus_next(cx);
    }
}

pub(crate) fn sync_overlay_focus(
    id: impl Into<ElementId>,
    open: bool,
    options: OverlayFocusOptions,
    window: &mut Window,
    cx: &mut App,
) -> OverlayScope {
    sync_overlay_focus_when(id, open, open, options, window, cx)
}

pub(super) fn sync_overlay_focus_when(
    id: impl Into<ElementId>,
    visible: bool,
    active: bool,
    options: OverlayFocusOptions,
    window: &mut Window,
    cx: &mut App,
) -> OverlayScope {
    let hidden = overlay_is_hidden();
    let visible = visible && !hidden;
    let active = active && !hidden;
    let state = window.use_keyed_state(id, cx, |_, cx| OverlayFocusState {
        scope: OverlayScope {
            surface: cx.focus_handle(),
            area: LayerArea::default(),
            guards: None,
        },
        previous: None,
        was_visible: false,
        was_active: false,
    });
    state.update(cx, |state, cx| {
        if active && options.trap && state.scope.guards.is_none() {
            state.scope.guards = Some(FocusGuards::new(&state.scope.surface, window, cx));
        }

        let mut scope = state.scope.clone();
        if !active || !options.trap {
            scope.guards = None;
        }

        if visible && !state.was_visible {
            state.previous = window.focused(cx);
        }
        if active && !state.was_active {
            let focused_inside = state.was_visible
                && (scope.surface.contains_focused(window, cx)
                    || scope.area.contains_focus(window, cx));
            if !focused_inside {
                window.focus(options.initial.as_ref().unwrap_or(&scope.surface), cx);
            }
        } else if !visible && state.was_visible {
            let previous = state.previous.take();
            let in_scope = scope.surface.contains_focused(window, cx)
                || scope.area.contains_focus(window, cx)
                || state
                    .scope
                    .guards
                    .as_ref()
                    .is_some_and(|guards| guards.has_focus(window));

            if in_scope {
                if let Some(target) = options.return_to.resolve(previous) {
                    window.focus(&target, cx);
                } else {
                    window.blur(cx);
                }
            }
            scope.area.clear();
        }
        if !active || !options.trap {
            state.scope.guards = None;
        }
        state.was_visible = visible;
        state.was_active = active;
        scope
    })
}

/// Whether `event` is the bare Escape keystroke that dismisses overlays.
pub(crate) fn is_escape(event: &KeyDownEvent) -> bool {
    is_escape_key(&event.keystroke)
}

pub(super) fn is_escape_key(keystroke: &Keystroke) -> bool {
    let modifiers = keystroke.modifiers;
    keystroke.key == "escape"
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
            prefer_character_input: false,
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
