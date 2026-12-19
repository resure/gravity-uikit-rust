//! Gravity [`Radio`] — a radio button.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Radio/Radio.tsx` + `Radio.scss` and the shared
//! `ControlLabel.scss` layout (`m`, `l`, `xl` sizes; checked and disabled states).
//!
//! Use [`Radio::checked`] and [`Radio::on_change`] for controlled state, or
//! [`Radio::default_checked`] for local state. Selecting an
//! already checked option leaves it unchanged. The indicator follows Gravity's 100 ms background
//! and opacity transitions and its 200 ms disc scale. Space activates the focused radio, and
//! [`crate::RadioGroup`] moves focus between related options.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Radio, RadioSize};
//! # fn build() -> impl gpui::IntoElement {
//! Radio::new("plan-basic")
//!     .label("Basic")
//!     .size(RadioSize::M)
//!     .checked(true)
//!     .on_change(|checked, _window, _cx| println!("checked = {checked}"))
//! # }
//! ```

use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    App, ElementId, FocusHandle, Hsla, Pixels, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::components::control_label::{ControlLabelLayout, ControlLabelSize};
use crate::components::overlay::{OverlayEasing, OverlayMotion};
use crate::styling::{
    ColorMotion, FocusReveal, keyboard_focus_ring, keyed_focus_handle, pointer_focus,
};
use crate::theme::{ActiveTheme, direction};
use crate::typography::TextVariant;

type ChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// The size of a radio button, mirroring Gravity's `RadioSize` (`m | l | xl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RadioSize {
    /// 14×14 indicator with a 4px disc, body-1 label. The default (`size_m`).
    #[default]
    M,
    /// 18×18 indicator with a 6px disc, body-1 label (`size_l`).
    L,
    /// 24×24 indicator with an 8px disc, body-2 label (`size_xl`).
    Xl,
}

impl RadioSize {
    /// Every size, smallest first.
    pub const ALL: [RadioSize; 3] = [Self::M, Self::L, Self::Xl];

    /// The Gravity CSS name (`"m"`, `"l"`, `"xl"`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// The indicator circle size (`.g-radio_size_* .g-radio__indicator`).
    pub fn indicator_size(self) -> Pixels {
        match self {
            Self::M => px(14.0),
            Self::L => px(18.0),
            Self::Xl => px(24.0),
        }
    }

    /// The inner disc size: indicator minus twice the SCSS `$discMargin*Size`
    /// (`4, 6, 8` px).
    pub fn disc_size(self) -> Pixels {
        match self {
            Self::M => px(4.0),
            Self::L => px(6.0),
            Self::Xl => px(8.0),
        }
    }

    /// The height of the whole control (`ControlLabel`): 18px for `m`/`l`, 24px for `xl`.
    pub fn control_height(self) -> Pixels {
        match self {
            Self::M | Self::L => px(18.0),
            Self::Xl => px(24.0),
        }
    }

    /// The label typography: body-1 for `m`/`l`, body-2 for `xl` (`ControlLabel_size_xl`).
    pub fn text_variant(self) -> TextVariant {
        match self {
            Self::M | Self::L => TextVariant::Body1,
            Self::Xl => TextVariant::Body2,
        }
    }
}

/// A Gravity radio button.
///
/// Use [`crate::RadioGroup`] to manage mutually exclusive options.
#[derive(IntoElement)]
pub struct Radio {
    id: SharedString,
    size: RadioSize,
    checked: Option<bool>,
    default_checked: Option<bool>,
    disabled: bool,
    label: Option<SharedString>,
    tab_stop: bool,
    group_focus: Option<FocusHandle>,
    on_change: Option<ChangeHandler>,
}

impl Radio {
    /// A radio with `id` (used for focus tracking and as the element id).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: RadioSize::M,
            checked: None,
            default_checked: None,
            disabled: false,
            label: None,
            tab_stop: true,
            group_focus: None,
            on_change: None,
        }
    }

    /// The radio size (`m`, `l` or `xl`; Gravity's default is `m`).
    pub fn size(mut self, size: RadioSize) -> Self {
        self.size = size;
        self
    }

    /// Whether this radio is the selected one.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Starts locally managed selection, as in Gravity's `defaultChecked`.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = Some(checked);
        self
    }

    /// Disabled state: muted colours, label at 60% opacity, no focus and no callbacks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The label text next to the disc (Gravity's `content`/`children`).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Whether the radio participates in Tab navigation (default `true`).
    ///
    /// [`crate::RadioGroup`] turns this off for every option except the selected one, matching the
    /// single tab stop of a native radio group.
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    pub(super) fn group_focus(mut self, handle: Option<FocusHandle>) -> Self {
        self.group_focus = handle;
        self
    }

    /// Called with `true` when the user selects this radio. Not called on an already-checked radio
    /// and not called while the radio is [`Radio::disabled`].
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Alias for [`Radio::on_change`], matching Gravity's `onUpdate` prop name.
    pub fn on_update(self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change(handler)
    }
}

struct IndicatorMotion {
    focus_reveal: FocusReveal,
    background: ColorMotion,
    opacity: OverlayMotion,
    scale: OverlayMotion,
}

impl RenderOnce for Radio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            size,
            checked,
            default_checked,
            disabled,
            label,
            tab_stop,
            group_focus,
            on_change,
        } = self;

        let element_id = ElementId::Name(id.clone());
        let (checked, on_change) = match (checked, default_checked) {
            (None, Some(initial)) => {
                let state = window.use_keyed_state(element_id.clone(), cx, |_, _| initial);
                let value = *state.read(cx);
                let change: ChangeHandler = Rc::new(move |checked, window, cx| {
                    state.update(cx, |state, cx| {
                        *state = checked;
                        cx.notify();
                    });
                    if let Some(handler) = &on_change {
                        handler(checked, window, cx);
                    }
                });
                (value, Some(change))
            }
            _ => (checked.unwrap_or_default(), on_change),
        };
        let enabled = !disabled;
        let focus_handle = group_focus.or_else(|| {
            enabled.then(|| {
                keyed_focus_handle(element_id.clone(), window, cx)
                    .0
                    .tab_stop(tab_stop)
            })
        });
        let motion = window.use_keyed_state(element_id.clone(), cx, |_, _| IndicatorMotion {
            focus_reveal: FocusReveal::default(),
            background: ColorMotion::default(),
            opacity: OverlayMotion::settled(checked),
            scale: OverlayMotion::settled(checked),
        });
        let palette = &cx.theme().color;
        let target = if disabled {
            palette.base_generic_accent_disabled.into()
        } else if checked {
            palette.base_brand.into()
        } else {
            Hsla::transparent_black()
        };
        let (background, opacity, scale, moving) = motion.update(cx, |motion, _| {
            let now = Instant::now();
            let (background, changing_background) =
                motion
                    .background
                    .color(target, now, Duration::from_millis(100), true);
            let opacity = motion.opacity.progress(
                checked,
                true,
                now,
                Duration::from_millis(100),
                OverlayEasing::Ease,
            );
            let scale = motion.scale.progress(
                checked,
                true,
                now,
                Duration::from_millis(200),
                OverlayEasing::Ease,
            );
            (
                background,
                opacity,
                scale,
                changing_background
                    || motion.opacity.is_transitioning()
                    || motion.scale.is_transitioning(),
            )
        });
        if moving {
            window.request_animation_frame();
        }

        let theme = cx.theme();
        let mut indicator = div()
            .flex()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w(size.indicator_size())
            .h(size.indicator_size())
            .rounded(px(100.0))
            .bg(background);
        if enabled && !checked {
            indicator = indicator
                .border_1()
                .border_color(theme.color.line_generic_accent);
        }
        if opacity > 0.0 {
            let disc_color = if disabled {
                theme.color.text_hint
            } else {
                theme.color.text_brand_contrast
            };
            let disc_size = size.disc_size() * (0.1 + scale * 0.9);
            indicator = indicator.child(
                div()
                    .flex_shrink_0()
                    .w(disc_size)
                    .h(disc_size)
                    .rounded(px(100.0))
                    .bg(disc_color)
                    .opacity(opacity),
            );
        }
        if let Some(focus_handle) = focus_handle.as_ref() {
            indicator = keyboard_focus_ring(
                indicator.track_focus(focus_handle),
                focus_handle,
                theme.color.line_focus,
                px(1.0),
                window,
                cx,
            )
            .on_key_down(|event, window, cx| {
                if event.keystroke.key == "space" && !event.keystroke.modifiers.modified() {
                    window.prevent_default();
                    cx.stop_propagation();
                }
            });
            let handler = on_change.clone();
            if !checked {
                indicator = indicator.on_key_up(move |event, window, cx| {
                    if event.keystroke.key == "space" && !event.keystroke.modifiers.modified() {
                        window.prevent_default();
                        cx.stop_propagation();
                        if let Some(handler) = &handler {
                            handler(true, window, cx);
                        }
                    }
                });
            }
            if !checked {
                let hover_border = theme.color.line_generic_accent_hover;
                indicator = indicator.group_hover(format!("radio-{id}"), move |style| {
                    style.border_color(hover_border)
                });
            }
        }

        let label_size = match size {
            RadioSize::M => ControlLabelSize::M,
            RadioSize::L => ControlLabelSize::L,
            RadioSize::Xl => ControlLabelSize::Xl,
        };
        let layout =
            ControlLabelLayout::new(label_size, size.indicator_size(), theme, direction(cx));
        let mut root = layout
            .row(theme)
            .min_h(size.control_height())
            .group(format!("radio-{id}"))
            .child(indicator.mt(layout.indicator_top));
        if let Some(label) = label {
            root = root.child(layout.text(disabled).child(label));
        }

        let mut root = motion
            .read(cx)
            .focus_reveal
            .reveal(root, focus_handle.as_ref(), window, cx)
            .id(element_id);
        if let Some(focus_for_click) = focus_handle {
            let handler = on_change;
            root = root
                .cursor_pointer()
                .capture_any_mouse_down(|_, window, cx| pointer_focus(window, cx))
                .on_click(move |_, window, cx| {
                    window.focus(&focus_for_click, cx);
                    if checked {
                        return;
                    }
                    if let Some(handler) = &handler {
                        handler(true, window, cx);
                    }
                });
        } else {
            root = root.cursor_default();
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_match_the_scss() {
        for (size, name, indicator, disc, height, variant) in [
            (RadioSize::M, "m", 14.0, 4.0, 18.0, TextVariant::Body1),
            (RadioSize::L, "l", 18.0, 6.0, 18.0, TextVariant::Body1),
            (RadioSize::Xl, "xl", 24.0, 8.0, 24.0, TextVariant::Body2),
        ] {
            assert_eq!(size.name(), name);
            assert_eq!(size.indicator_size(), px(indicator));
            assert_eq!(size.disc_size(), px(disc));
            assert_eq!(size.control_height(), px(height));
            assert_eq!(size.text_variant(), variant);
            // `$discMargin*Size`: the disc is centred inside the indicator.
            assert_eq!(
                (size.indicator_size() - size.disc_size()) / 2.0,
                match size {
                    RadioSize::M => px(5.0),
                    RadioSize::L => px(6.0),
                    RadioSize::Xl => px(8.0),
                }
            );
        }
        assert_eq!(RadioSize::default(), RadioSize::M);
    }
}
