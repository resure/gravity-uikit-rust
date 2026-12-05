//! Gravity [`ControlLabel`] — the `<label>` wrapper that pairs a control (checkbox, radio,
//! switch…) with its text.
//!
//! Ported from `@gravity-ui/uikit`'s `ControlLabel` (`ControlLabel.tsx` + `ControlLabel.scss`,
//! v8.3.0): the four sizes, the disabled state, the 8px gap between control and text and the
//! baseline-aligned inline layout. CSS class block: `.g-control-label`.
//!
//! Deviations from the web component:
//! * A browser `<label>` forwards clicks to its control; GPUI elements cannot be activated
//!   programmatically, so clicking the text does not toggle the wrapped control. Wire the same
//!   callback to both the control and (optionally) an outer clickable wrapper if needed.
//! * The hidden baseline spacer (`::after { content: '\00a0' }`) is not reproduced; the items are
//!   centred instead of baseline-aligned, which is visually identical for the 18px line height
//!   of the small/medium/large sizes.
//! * `title` has no GPUI equivalent and is not exposed.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{ControlLabel, ControlLabelSize};
//! # fn build(control: impl gpui::IntoElement) -> impl gpui::IntoElement {
//! ControlLabel::new(control).child("Remember me").size(ControlLabelSize::M)
//! # }
//! ```

use gpui::{
    AnyElement, App, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window, div,
    px,
};

use crate::theme::{ActiveTheme, Theme};

/// The size of a [`ControlLabel`], mirroring Gravity's `size` prop (`s`/`m`/`l`/`xl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ControlLabelSize {
    /// `s` — same typography as `m`.
    S,
    /// `m` — the default (`body-1`).
    #[default]
    M,
    /// `l` — same typography as `m`.
    L,
    /// `xl` — `body-2` text with a 25px line height.
    Xl,
}

impl ControlLabelSize {
    /// The Gravity CSS name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }
}

/// The typography of the label root `(font size, line height)`.
fn root_metrics(size: ControlLabelSize, theme: &Theme) -> (Pixels, Pixels) {
    match size {
        ControlLabelSize::S | ControlLabelSize::M | ControlLabelSize::L => (
            theme.typography.body_1.font_size,
            theme.typography.body_1.line_height,
        ),
        ControlLabelSize::Xl => (theme.typography.body_2.font_size, px(25.0)),
    }
}

/// A control + text pair.
#[derive(IntoElement)]
pub struct ControlLabel {
    control: Option<AnyElement>,
    children: Vec<AnyElement>,
    size: ControlLabelSize,
    disabled: bool,
}

impl ControlLabel {
    /// A label wrapping `control` (Gravity's `control` prop) with no text yet.
    pub fn new(control: impl IntoElement) -> Self {
        Self {
            control: Some(control.into_any_element()),
            children: Vec::new(),
            size: ControlLabelSize::M,
            disabled: false,
        }
    }

    /// The size of the label text (Gravity `size`).
    pub fn size(mut self, size: ControlLabelSize) -> Self {
        self.size = size;
        self
    }

    /// The disabled state: labels are muted and not clickable.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The text shown after the control (Gravity `children`).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.extend(std::iter::once(content.into_any_element()));
        self
    }
}

impl ParentElement for ControlLabel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ControlLabel {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (font_size, root_line_height) = root_metrics(self.size, theme);
        let text_metrics = match self.size {
            ControlLabelSize::Xl => theme.typography.body_2,
            _ => theme.typography.body_1,
        };

        let mut root = div()
            .flex()
            .flex_row()
            .items_center()
            .font_family(theme.font_sans)
            .text_size(font_size)
            .line_height(root_line_height)
            .font_weight(gpui::FontWeight::NORMAL)
            .text_color(theme.color.text_primary);

        if self.disabled {
            root = root.cursor_default();
        } else {
            root = root.cursor_pointer();
        }

        let indicator = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .children(self.control);

        let mut text = div()
            .ml(px(8.0))
            .flex_grow()
            .font_family(theme.font_sans)
            .text_size(text_metrics.font_size)
            .line_height(text_metrics.line_height)
            .font_weight(text_metrics.font_weight)
            .text_color(theme.color.text_primary)
            .children(self.children);
        if self.disabled {
            text = text.opacity(0.6);
        }

        root.child(indicator).child(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_names_match_gravity_classes() {
        assert_eq!(ControlLabelSize::S.name(), "s");
        assert_eq!(ControlLabelSize::M.name(), "m");
        assert_eq!(ControlLabelSize::L.name(), "l");
        assert_eq!(ControlLabelSize::Xl.name(), "xl");
    }

    #[test]
    fn xl_size_uses_body_2_typography() {
        let theme = Theme::light();
        let (font_size, line_height) = root_metrics(ControlLabelSize::Xl, &theme);
        assert_eq!(font_size, theme.typography.body_2.font_size);
        assert_eq!(line_height, px(25.0));
    }
}
