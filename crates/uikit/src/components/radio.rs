//! Gravity [`Radio`] — a controlled radio button.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Radio/Radio.tsx` + `Radio.scss` and the shared
//! `ControlLabel.scss` layout (`m`, `l`, `xl` sizes; checked and disabled states).
//!
//! Deliberate deviations from the web component:
//! * controlled only — pass [`Radio::checked`] and handle [`Radio::on_change`]. A click on an
//!   already-checked radio does not fire the callback, exactly like the native input behind
//!   Gravity's React component;
//! * GPUI has no CSS transitions: the 4–8px inner disc is painted at its final `scale(1)` instead
//!   of animating from `scale(0.1)`;
//! * the native `<input>` is not rendered: `Space` selects the radio while the indicator is
//!   focused, and the focus ring is painted by the component (it touches the circle because GPUI
//!   box shadows cannot leave a 1px gap);
//! * [`crate::RadioGroup`] implements the roving-tabindex/arrow-key behaviour of a native radio
//!   group; a standalone `Radio` is a single tab stop.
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

use std::rc::Rc;

use gpui::{
    App, ElementId, Hsla, Pixels, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::styling::keyed_focus_handle;
use crate::theme::{ActiveTheme, spacing};
use crate::typography::{TextStyled as _, TextVariant};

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
/// Standalone radios are controlled widgets; use [`crate::RadioGroup`] to manage a mutually
/// exclusive set with a single selected value.
#[derive(IntoElement)]
pub struct Radio {
    id: SharedString,
    size: RadioSize,
    checked: bool,
    disabled: bool,
    label: Option<SharedString>,
    tab_stop: bool,
    on_change: Option<ChangeHandler>,
}

impl Radio {
    /// A radio with `id` (used for focus tracking and as the element id).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: RadioSize::M,
            checked: false,
            disabled: false,
            label: None,
            tab_stop: true,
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
        self.checked = checked;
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

impl RenderOnce for Radio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            size,
            checked,
            disabled,
            label,
            tab_stop,
            on_change,
        } = self;

        let element_id = ElementId::Name(id.clone());
        let (focus_handle, _) = keyed_focus_handle(element_id.clone(), window, cx);
        let focus_handle = focus_handle.tab_stop(tab_stop);
        let theme = cx.theme();
        let enabled = !disabled;

        // `.g-radio__indicator` — a transparent circle with a 1px `line-generic-accent` border,
        // or a brand-filled circle with the contrasting disc when checked.
        let mut indicator = div()
            .flex()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w(size.indicator_size())
            .h(size.indicator_size())
            .rounded(px(100.0));
        if disabled {
            indicator = indicator.bg(theme.color.base_generic_accent_disabled);
        } else if checked {
            indicator = indicator.bg(theme.color.base_brand);
        } else {
            indicator = indicator
                .border_1()
                .border_color(theme.color.line_generic_accent);
        }
        if checked {
            let disc_color: Hsla = if disabled {
                theme.color.text_hint.into()
            } else {
                theme.color.text_brand_contrast.into()
            };
            indicator = indicator.child(
                div()
                    .flex_shrink_0()
                    .w(size.disc_size())
                    .h(size.disc_size())
                    .rounded(px(100.0))
                    .bg(disc_color),
            );
        }
        if enabled {
            indicator = indicator
                .track_focus(&focus_handle)
                .focus(|style| style.shadow(theme.shadows.focus_ring.clone()));
            let handler = on_change.clone();
            if !checked {
                indicator = indicator.on_key_down(move |event, window, cx| {
                    if event.is_held || event.keystroke.modifiers.modified() {
                        return;
                    }
                    if event.keystroke.key == "space" {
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

        // The label row (`ControlLabel`).
        let mut root = div()
            .flex()
            .flex_row()
            .items_center()
            .h(size.control_height())
            .text_variant(size.text_variant(), theme)
            .text_color(theme.color.text_primary)
            .group(format!("radio-{id}"))
            .child(indicator);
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
