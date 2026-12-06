//! Gravity [`HelpMark`] — the circled question mark that explains a neighbouring control.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `HelpMark/` (`HelpMark.tsx` + `HelpMark.scss`): the
//! same four sizes (`s`/`m`/`l`/`xl` = 14/16/18/20 px), `text-hint` colour, 50 % corner radius
//! and `CircleQuestion` icon (Gravity's `ICON_SIZE_MAP`). The mark is a focusable button that
//! shows the theme focus ring, like the web component's `button-reset` base.
//!
//! Desktop help uses an anchored popover with an arrow. A mobile theme scope uses a bottom sheet.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, IntoElement, Pixels, RenderOnce, SharedString, Styled,
    Window, div, prelude::*, px,
};

use crate::components::popover::{Popover, PopoverTrigger};
use crate::components::popup::PopupPlacement;
use crate::components::sheet::Sheet;
use crate::icons::{Icon, IconName};
use crate::styling::{keyboard_focus_ring, keyed_focus_handle};
use crate::theme::{ActiveTheme, is_mobile, spacing};
use crate::typography::Text;

type ContentBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type TriggerHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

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

/// A small circled question mark that opens help on hover or keyboard activation.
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
    content: ContentBuilder,
    rich_content: bool,
    size: HelpMarkSize,
    icon_size: Option<Pixels>,
    placement: PopupPlacement,
    trigger_mode: PopoverTrigger,
    default_open: bool,
    mobile: Option<bool>,
    disabled: bool,
    on_click: Option<TriggerHandler>,
    on_open_change: Option<OpenChangeHandler>,
    popover_options: Option<Box<dyn FnOnce(Popover) -> Popover>>,
    sheet_options: Option<Box<dyn FnOnce(Sheet) -> Sheet>>,
}

impl HelpMark {
    /// A help mark with a stable `id` (used for its focus handle) and plain-text help.
    pub fn new(id: impl Into<SharedString>, content: impl Into<SharedString>) -> Self {
        let content = content.into();
        Self {
            id: id.into(),
            content: Rc::new(move |_, _| Text::new(content.clone()).into_any_element()),
            rich_content: false,
            size: HelpMarkSize::M,
            icon_size: None,
            placement: PopupPlacement::Bottom,
            trigger_mode: PopoverTrigger::All,
            default_open: false,
            mobile: None,
            disabled: false,
            on_click: None,
            on_open_change: None,
            popover_options: None,
            sheet_options: None,
        }
    }

    /// The mark size (Gravity `size`, default `m`).
    pub fn size(mut self, size: HelpMarkSize) -> Self {
        self.size = size;
        self
    }

    // Gravity's `--g-help-mark-size` overrides both the button and glyph.
    pub fn icon_size(mut self, size: impl Into<Pixels>) -> Self {
        self.icon_size = Some(size.into().max(px(0.0)));
        self
    }

    /// Replaces the help text with a builder for rich or interactive content.
    pub fn content(
        mut self,
        build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.content = Rc::new(build);
        self.rich_content = true;
        self
    }

    /// Selects the preferred popover placement.
    pub fn placement(mut self, placement: PopupPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Selects how the user opens the help content.
    pub fn trigger_mode(mut self, trigger_mode: PopoverTrigger) -> Self {
        self.trigger_mode = trigger_mode;
        self
    }

    /// Starts with the help panel open.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Overrides the enclosing theme scope's mobile setting for the help sheet.
    pub fn mobile(mut self, mobile: bool) -> Self {
        self.mobile = Some(mobile);
        self
    }

    /// Disables the trigger and removes it from the tab order.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called when the trigger is clicked or activated by keyboard.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Reports popover and sheet visibility changes.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Configures the desktop popover, including its timing, placement, or arrow.
    pub fn popover(mut self, configure: impl FnOnce(Popover) -> Popover + 'static) -> Self {
        self.popover_options = Some(Box::new(configure));
        self
    }

    /// Configures the mobile sheet presentation. Use [`HelpMark::on_open_change`] for visibility.
    pub fn sheet(mut self, configure: impl FnOnce(Sheet) -> Sheet + 'static) -> Self {
        self.sheet_options = Some(Box::new(configure));
        self
    }
}

impl RenderOnce for HelpMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let focus_color = theme.color.line_focus;
        let text_color: gpui::Hsla = theme.color.text_hint.into();
        let size = self
            .icon_size
            .or(theme.help_mark_size)
            .unwrap_or_else(|| self.size.size())
            .max(Pixels::ZERO);
        let element_id = ElementId::Name(self.id.clone());
        let (focus_handle, _focused) = keyed_focus_handle(element_id.clone(), window, cx);
        let focus_handle = focus_handle.tab_stop(true);
        let mut trigger = div()
            .id(element_id)
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .w(size)
            .h(size)
            .rounded(size / 2.0)
            .text_color(text_color)
            .child(Icon::new(IconName::CircleQuestion).size(size));
        if !self.disabled {
            trigger = keyboard_focus_ring(
                trigger.cursor_pointer().track_focus(&focus_handle),
                &focus_handle,
                focus_color,
                px(0.0),
                window,
                cx,
            );
        }
        if self.mobile.unwrap_or_else(|| is_mobile(cx)) {
            let state = window.use_keyed_state(
                ElementId::Name(format!("{}-help-sheet-open", self.id).into()),
                cx,
                |_, _| self.default_open && !self.disabled,
            );
            if self.disabled && *state.read(cx) {
                state.update(cx, |open, _| *open = false);
            }
            let open = *state.read(cx);
            if !self.disabled {
                let opening = state.clone();
                let notify = self.on_open_change.clone();
                let on_click = self.on_click;
                trigger = trigger.on_click(move |event, window, cx| {
                    if let Some(on_click) = &on_click {
                        on_click(event, window, cx);
                    }
                    if !window.default_prevented() && !*opening.read(cx) {
                        opening.update(cx, |open, _| *open = true);
                        window.refresh();
                        if let Some(notify) = &notify {
                            notify(true, window, cx);
                        }
                    }
                });
            }
            let mut sheet =
                Sheet::new(format!("{}-help-sheet", self.id)).return_focus(focus_handle);
            if let Some(configure) = self.sheet_options {
                sheet = configure(sheet);
            }
            let notify = self.on_open_change;
            return div()
                .flex()
                .flex_shrink_0()
                .child(trigger)
                .child(
                    sheet
                        .open(open)
                        .on_close(move |window, cx| {
                            if *state.read(cx) {
                                state.update(cx, |open, _| *open = false);
                                window.refresh();
                                if let Some(notify) = &notify {
                                    notify(false, window, cx);
                                }
                            }
                        })
                        .child(HelpMarkSheetContent(self.content)),
                )
                .into_any_element();
        }
        if !self.disabled
            && let Some(on_click) = self.on_click
        {
            trigger = trigger.on_click(move |event, window, cx| on_click(event, window, cx));
        }
        let content = self.content;
        let mut popover = Popover::new(format!("{}-help", self.id))
            .trigger_mode(self.trigger_mode)
            .click_after_release()
            .placement(self.placement)
            .arrow(true)
            .default_open(self.default_open)
            .focus_on_activation(false)
            .tab_after_trigger(self.rich_content);
        if let Some(configure) = self.popover_options {
            popover = configure(popover);
        }
        if self.disabled {
            popover = popover.disabled(true);
        }
        if let Some(notify) = self.on_open_change {
            popover = popover.on_open_change(move |open, window, cx| notify(open, window, cx));
        }
        popover
            .trigger(trigger)
            .content(move |window, cx| {
                div()
                    .p(spacing::X3)
                    .child(content(window, cx))
                    .into_any_element()
            })
            .into_any_element()
    }
}

#[derive(IntoElement)]
struct HelpMarkSheetContent(ContentBuilder);

impl RenderOnce for HelpMarkSheetContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        div().pb(spacing::X2).child((self.0)(window, cx))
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
