//! Gravity [`HelpMark`] — the circled question mark that explains a neighbouring control.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `HelpMark/` (`HelpMark.tsx` + `HelpMark.scss`): the
//! same four sizes (`s`/`m`/`l`/`xl` = 14/16/18/20 px), `text-hint` colour, 50 % corner radius
//! and `CircleQuestion` icon (Gravity's `ICON_SIZE_MAP`). The mark is a focusable button that
//! shows the theme focus ring, like the web component's `button-reset` base.
//!
//! # Deviations from the web component
//!
//! * Gravity shows the explanation in a `Popover` (desktop) or a `Sheet` (mobile), with an
//!   arrow, arbitrary rich content and `popoverProps`/`sheetProps` pass-through. GitHub-style
//!   floating panels are not available in GPUI 0.2, so the content is shown with GPUI's native
//!   tooltip, styled by the ported [`Tooltip`] component. Consequences: hover-only (there is no
//!   click-to-pin state), no arrow, GPUI owns placement, the content is plain text and the
//!   `sheetProps` mobile variant has no equivalent.
//! * `onClick`/`aria-*` props have no GPUI equivalent; the tooltip is paint-only.

use gpui::{
    App, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Styled, Window, div, prelude::*,
    px,
};

use crate::components::tooltip::Tooltip;
use crate::icons::{Icon, IconName};
use crate::styling::keyed_focus_handle;
use crate::theme::ActiveTheme;

/// The size of a [`HelpMark`], mirroring Gravity's `size` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HelpMarkSize {
    /// 14×14 px (`g-help-mark_size_s`).
    S,
    /// 16×16 px (`g-help-mark_size_m`). The default.
    #[default]
    M,
    /// 18×18 px (`g-help-mark_size_l`).
    L,
    /// 20×20 px (`g-help-mark_size_xl`).
    Xl,
}

impl HelpMarkSize {
    /// All sizes, smallest first.
    pub const ALL: [Self; 4] = [Self::S, Self::M, Self::L, Self::Xl];

    /// The Gravity CSS modifier name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// The mark and icon size in pixels (Gravity `--_--size` / `ICON_SIZE_MAP`).
    pub fn size(self) -> Pixels {
        match self {
            Self::S => px(14.0),
            Self::M => px(16.0),
            Self::L => px(18.0),
            Self::Xl => px(20.0),
        }
    }
}

/// A small circled question mark that explains a neighbouring control on hover.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::HelpMark;
/// # fn build() -> impl gpui::IntoElement {
/// HelpMark::new("retention-help", "How long the data is kept, in days.")
/// # }
/// ```
#[derive(IntoElement)]
pub struct HelpMark {
    id: SharedString,
    content: SharedString,
    size: HelpMarkSize,
}

impl HelpMark {
    /// A help mark with a stable `id` (used for its focus handle) and the tooltip `content`.
    pub fn new(id: impl Into<SharedString>, content: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            content: content.into(),
            size: HelpMarkSize::M,
        }
    }

    /// The mark size (Gravity `size`, default `m`).
    pub fn size(mut self, size: HelpMarkSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for HelpMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focus_ring, text_color) = {
            let theme = cx.theme();
            let text_color: gpui::Hsla = theme.color.text_hint.into();
            (theme.shadows.focus_ring.clone(), text_color)
        };
        let size = self.size.size();
        let element_id = ElementId::Name(self.id.clone());
        let (focus_handle, _focused) = keyed_focus_handle(element_id.clone(), window, cx);
        let tooltip = Tooltip::new(self.content);

        // `g-help-mark`: inline-block, size×size, `color: text-hint`, 50 % radius, no chrome.
        div()
            .id(element_id)
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .w(size)
            .h(size)
            .rounded(size / 2.0)
            .text_color(text_color)
            .cursor_pointer()
            .track_focus(&focus_handle)
            .tooltip(move |window, cx| tooltip.clone().build(window, cx))
            .focus(move |style| style.shadow(focus_ring.clone()))
            .child(Icon::new(IconName::CircleQuestion).size(size))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_match_gravity_icon_size_map() {
        assert_eq!(HelpMarkSize::S.size(), px(14.0));
        assert_eq!(HelpMarkSize::M.size(), px(16.0));
        assert_eq!(HelpMarkSize::L.size(), px(18.0));
        assert_eq!(HelpMarkSize::Xl.size(), px(20.0));
        assert_eq!(HelpMarkSize::M.name(), "m");
        assert_eq!(HelpMarkSize::ALL.len(), 4);
    }
}
