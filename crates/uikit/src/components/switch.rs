//! Gravity [`Switch`] — a controlled on/off toggle.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Switch/Switch.tsx` + `Switch.scss` and the shared
//! `ControlLabel.scss` layout (`s`, `m`, `l` sizes; checked, disabled and loading states).
//!
//! Deliberate deviations from the web component:
//! * controlled only — pass [`Switch::checked`] and handle [`Switch::on_change`];
//! * GPUI has no CSS transitions: the thumb is painted at its final (left/right) position instead
//!   of sliding over 0.15s. The loading spinner *is* animated with [`gpui::Animation`], like
//!   Gravity's `gspin` keyframes;
//! * the native `<input role="switch">` is not rendered: `Space` toggles while the track is
//!   focused, clicks anywhere on the label toggle, and the focus ring is painted by the
//!   component (it touches the track because GPUI box shadows cannot leave a 1px gap);
//! * loading uses Gravity's visuals (a 2px rotating ring inside the thumb) rather than blocking
//!   interaction: like the web component, `loading` does not disable the switch by itself.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Switch, SwitchSize};
//! # fn build() -> impl gpui::IntoElement {
//! Switch::new("notifications")
//!     .label("Enable notifications")
//!     .size(SwitchSize::M)
//!     .checked(true)
//!     .on_change(|checked, _window, _cx| println!("checked = {checked}"))
//! # }
//! ```

use std::{rc::Rc, time::Duration};

use gpui::{
    Animation, AnimationExt, App, Bounds, ElementId, Hsla, IntoElement, PathBuilder, Pixels,
    RenderOnce, SharedString, Styled, Window, canvas, div, point, prelude::*, px,
};

use crate::styling::{keyed_focus_handle, with_alpha};
use crate::theme::{ActiveTheme, spacing};
use crate::typography::{TextStyled as _, TextVariant};

type ChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// The size of a switch, mirroring Gravity's `SwitchSize` (`s | m | l`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SwitchSize {
    /// 28×16 track with a 12px thumb (`size_s`).
    S,
    /// 36×20 track with a 16px thumb. The default (`size_m`).
    #[default]
    M,
    /// 42×24 track with an 18px thumb (`size_l`).
    L,
}

impl SwitchSize {
    /// Every size, smallest first.
    pub const ALL: [SwitchSize; 3] = [Self::S, Self::M, Self::L];

    /// The Gravity CSS name (`"s"`, `"m"`, `"l"`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
        }
    }

    /// The track size (`.g-switch__indicator` width × height).
    pub fn track_size(self) -> (Pixels, Pixels) {
        match self {
            Self::S => (px(28.0), px(16.0)),
            Self::M => (px(36.0), px(20.0)),
            Self::L => (px(42.0), px(24.0)),
        }
    }

    /// The track corner radius (`border-radius`: 10px, 10px, 12px).
    pub fn radius(self) -> Pixels {
        match self {
            Self::S | Self::M => px(10.0),
            Self::L => px(12.0),
        }
    }

    /// The thumb size (`.g-switch__slider` width = height).
    pub fn thumb_size(self) -> Pixels {
        match self {
            Self::S => px(12.0),
            Self::M => px(16.0),
            Self::L => px(18.0),
        }
    }

    /// The thumb offset from the track edge (`inset-block-start` / `inset-inline-start`).
    pub fn thumb_inset(self) -> Pixels {
        match self {
            Self::S | Self::M => px(2.0),
            Self::L => px(3.0),
        }
    }

    /// The loading ring size (`.g-switch__slider::after` width = height).
    pub fn spinner_size(self) -> Pixels {
        match self {
            Self::S => px(8.0),
            Self::M => px(12.0),
            Self::L => px(14.0),
        }
    }

    /// The height of the whole control (`ControlLabel` line height at least 18px).
    pub fn control_height(self) -> Pixels {
        match self {
            Self::S => px(18.0),
            Self::M => px(20.0),
            Self::L => px(24.0),
        }
    }
}

/// A Gravity switch.
///
/// The switch is controlled: pass [`Switch::checked`] and handle [`Switch::on_change`].
#[derive(IntoElement)]
pub struct Switch {
    id: SharedString,
    size: SwitchSize,
    checked: bool,
    disabled: bool,
    loading: bool,
    label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
}

impl Switch {
    /// A switch with `id` (used for focus tracking and as the element id).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: SwitchSize::M,
            checked: false,
            disabled: false,
            loading: false,
            label: None,
            on_change: None,
        }
    }

    /// The switch size (`s`, `m` or `l`; Gravity's default is `m`).
    pub fn size(mut self, size: SwitchSize) -> Self {
        self.size = size;
        self
    }

    /// Whether the switch is on (brand track, thumb to the right).
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Disabled state: muted colours, label at 60% opacity, no focus and no callbacks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Loading state: Gravity's rotating ring is painted inside the thumb. Interaction stays
    /// enabled, exactly like the web component.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The label text next to the track (Gravity's `content`/`children`).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Called with the new checked value when the user toggles the switch. Not called while the
    /// switch is [`Switch::disabled`].
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Alias for [`Switch::on_change`], matching Gravity's `onUpdate` prop name.
    pub fn on_update(self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change(handler)
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            size,
            checked,
            disabled,
            loading,
            label,
            on_change,
        } = self;

        let element_id = ElementId::Name(id.clone());
        let (focus_handle, _) = keyed_focus_handle(element_id.clone(), window, cx);
        let focus_handle = focus_handle.tab_stop(true);
        let theme = cx.theme();
        let enabled = !disabled;
        let next = !checked;

        let (track_width, track_height) = size.track_size();
        let thumb_size = size.thumb_size();
        let inset = size.thumb_inset();
        let thumb_left = if checked { inset + thumb_size } else { inset };
        // `.g-switch_checked .g-switch__slider { transform: translateX(100%) }`.
        let track_color: Hsla = if disabled {
            if checked {
                with_alpha(theme.color.base_brand, 0.5)
            } else {
                theme.color.base_generic_accent_disabled.into()
            }
        } else if checked {
            theme.color.base_brand.into()
        } else {
            theme.color.base_generic_medium.into()
        };

        // `.g-switch__slider` — a white circle on the track.
        let mut thumb = div()
            .absolute()
            .top(inset)
            .left(thumb_left)
            .flex()
            .items_center()
            .justify_center()
            .w(thumb_size)
            .h(thumb_size)
            .rounded(px(100.0))
            .bg(theme.color.base_background);
        if loading {
            let ring_color: Hsla = if checked {
                theme.color.base_brand.into()
            } else {
                theme.color.base_generic_accent.into()
            };
            let ring_color = if disabled {
                with_alpha(ring_color, 0.5)
            } else {
                ring_color
            };
            thumb = thumb.child(
                loading_ring(
                    ElementId::Name(format!("{id}-spinner").into()),
                    size.spinner_size(),
                    ring_color,
                )
                .animated(),
            );
        }

        // `.g-switch__indicator` — the track.
        let mut track = div()
            .relative()
            .flex()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w(track_width)
            .h(track_height)
            .rounded(size.radius())
            .bg(track_color);
        track = track.child(thumb);
        if enabled {
            track = track
                .track_focus(&focus_handle)
                .focus(|style| style.shadow(theme.shadows.focus_ring.clone()));
            let handler = on_change.clone();
            track = track.on_key_down(move |event, window, cx| {
                if event.is_held || event.keystroke.modifiers.modified() {
                    return;
                }
                if event.keystroke.key == "space" {
                    cx.stop_propagation();
                    if let Some(handler) = &handler {
                        handler(next, window, cx);
                    }
                }
            });
            if !checked {
                let hover_color = theme.color.base_generic_medium_hover;
                track =
                    track.group_hover(format!("switch-{id}"), move |style| style.bg(hover_color));
            }
        }

        // The label row (`ControlLabel`).
        let mut root = div()
            .flex()
            .flex_row()
            .items_center()
            .h(size.control_height())
            .text_variant(TextVariant::Body1, theme)
            .text_color(theme.color.text_primary)
            .group(format!("switch-{id}"))
            .child(track);
        if let Some(label) = label {
            let mut text = div().ml(spacing::X2).child(label);
            if disabled {
                text = text.opacity(0.6);
            }
            root = root.child(text);
        }

        let mut root = root.id(element_id);
        if enabled {
            let handler = on_change.clone();
            let focus_for_click = focus_handle.clone();
            root = root.cursor_pointer().on_click(move |_, window, cx| {
                window.focus(&focus_for_click);
                if let Some(handler) = &handler {
                    handler(next, window, cx);
                }
            });
        } else {
            root = root.cursor_default();
        }
        root
    }
}

/// The rotating loading ring painted inside a switch thumb (`gspin` keyframes, 1s linear loop).
#[derive(IntoElement)]
struct LoadingRing {
    id: ElementId,
    size: Pixels,
    color: Hsla,
    progress: f32,
}

fn loading_ring(id: ElementId, size: Pixels, color: Hsla) -> LoadingRing {
    LoadingRing {
        id,
        size,
        color,
        progress: 0.0,
    }
}

impl LoadingRing {
    fn animated(self) -> impl IntoElement {
        let id = self.id.clone();
        self.with_animation(
            id,
            Animation::new(Duration::from_millis(1000)).repeat(),
            |this, delta| LoadingRing {
                progress: delta,
                ..this
            },
        )
    }
}

impl RenderOnce for LoadingRing {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            id: _,
            size,
            color,
            progress,
        } = self;
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| paint_ring(bounds, color, progress, window),
        )
        .w(size)
        .h(size)
    }
}

/// Paints a 2px circular stroke with a quarter gap at the top, rotated by `progress`.
fn paint_ring(bounds: Bounds<Pixels>, color: Hsla, progress: f32, window: &mut Window) {
    let size = f32::from(bounds.size.width.min(bounds.size.height));
    let center = bounds.center();
    let radius = (size - 2.0) / 2.0;
    let gap = std::f32::consts::FRAC_PI_2;
    let start = progress * std::f32::consts::TAU - gap / 2.0;
    let sweep = std::f32::consts::TAU - gap;
    let steps = 32;
    let mut path = PathBuilder::stroke(px(2.0));
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let angle = start + sweep * t;
        let point = point(
            center.x + px(radius * angle.cos()),
            center.y + px(radius * angle.sin()),
        );
        if step == 0 {
            path.move_to(point);
        } else {
            path.line_to(point);
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_match_the_scss() {
        for (size, name, track, radius, thumb, inset, ring, height) in [
            (SwitchSize::S, "s", (28.0, 16.0), 10.0, 12.0, 2.0, 8.0, 18.0),
            (
                SwitchSize::M,
                "m",
                (36.0, 20.0),
                10.0,
                16.0,
                2.0,
                12.0,
                20.0,
            ),
            (
                SwitchSize::L,
                "l",
                (42.0, 24.0),
                12.0,
                18.0,
                3.0,
                14.0,
                24.0,
            ),
        ] {
            assert_eq!(size.name(), name);
            assert_eq!(size.track_size(), (px(track.0), px(track.1)));
            assert_eq!(size.radius(), px(radius));
            assert_eq!(size.thumb_size(), px(thumb));
            assert_eq!(size.thumb_inset(), px(inset));
            assert_eq!(size.spinner_size(), px(ring));
            assert_eq!(size.control_height(), px(height));
        }
        assert_eq!(SwitchSize::default(), SwitchSize::M);
    }

    #[test]
    fn checked_thumb_sits_at_the_far_edge() {
        for size in SwitchSize::ALL {
            let (track, track_height) = size.track_size();
            let thumb = size.thumb_size();
            let inset = size.thumb_inset();
            // The thumb is `inset` from each edge and is vertically centred:
            // `inset + thumb + inset == track height`.
            assert_eq!(inset + thumb + inset, track_height);
            // Checked, `.g-switch_checked .g-switch__slider { transform: translateX(100%) }`
            // moves the thumb right by its own width, so its far edge lands exactly `inset`
            // from the track's right edge: inset + thumb (start) + thumb (translate) ==
            // track width - inset.
            assert_eq!(inset + thumb + thumb, track - inset);
        }
    }
}
