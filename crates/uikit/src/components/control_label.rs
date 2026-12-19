//! Gravity [`ControlLabel`] — the `<label>` wrapper that pairs a control (checkbox, radio,
//! switch…) with its text.
//!
//! Ported from `@gravity-ui/uikit`'s `ControlLabel` (`ControlLabel.tsx` + `ControlLabel.scss`,
//! v8.3.0): the four sizes, the disabled state, the 8px gap between control and text and the
//! baseline-aligned inline layout. CSS class block: `.g-control-label`.
//!
//! Labels align their control with the first line of text. In GPUI, use
//! [`ControlLabel::on_label_click`] to forward label activation to a custom control.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{ControlLabel, ControlLabelSize};
//! # fn build(control: impl gpui::IntoElement) -> impl gpui::IntoElement {
//! ControlLabel::new(control).child("Remember me").size(ControlLabelSize::M)
//! # }
//! ```

use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement,
    Pixels, RenderOnce, SharedString, StatefulInteractiveElement, Styled, TextAlign, Window, div,
    prelude::FluentBuilder, px,
};

use crate::theme::{ActiveTheme, Direction, TextMetrics, Theme, direction, spacing};
use crate::typography::TextStyled as _;

type LabelClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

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

#[derive(Default)]
pub(crate) struct LabelFocus(std::cell::Cell<bool>);

impl LabelFocus {
    pub(crate) fn reveal(
        &self,
        row: Div,
        focus: Option<&gpui::FocusHandle>,
        window: &Window,
        cx: &App,
    ) -> Div {
        let focused =
            focus.is_some_and(|handle| crate::styling::keyboard_focus_visible(handle, window, cx));
        if self.0.replace(focused) || !focused {
            return row;
        }
        row.relative().child(
            gpui::canvas(
                |bounds, window, _| window.request_autoscroll(bounds),
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }
}

pub(crate) struct ControlLabelLayout {
    text_metrics: TextMetrics,
    pub(crate) indicator_top: Pixels,
    text_top: Pixels,
    direction: Direction,
}

impl ControlLabelLayout {
    pub(crate) fn new(
        size: ControlLabelSize,
        indicator_height: Pixels,
        theme: &Theme,
        direction: Direction,
    ) -> Self {
        let (text_metrics, baseline_height) = if size == ControlLabelSize::Xl {
            // Gravity centers its hidden indicator spacer on an effective 19px line for xl.
            (theme.typography.body_2, px(19.0))
        } else {
            (theme.typography.body_1, theme.typography.body_1.line_height)
        };
        let delta = (baseline_height - indicator_height) / 2.0;
        Self {
            text_metrics,
            indicator_top: delta.max(Pixels::ZERO),
            text_top: (-delta).max(Pixels::ZERO),
            direction,
        }
    }

    pub(crate) fn row(&self, theme: &Theme) -> Div {
        div()
            .flex()
            .flex_row()
            .when(self.direction.is_rtl(), |row| row.flex_row_reverse())
            .items_start()
            .min_w_0()
            .text_metrics(self.text_metrics, theme)
            .text_color(theme.color.text_primary)
    }

    pub(crate) fn text(&self, disabled: bool) -> Div {
        let label = div()
            .flex()
            .flex_col()
            .pt(self.text_top)
            .min_w_0()
            .flex_grow()
            .whitespace_normal();
        let label = if self.direction.is_rtl() {
            label.mr(spacing::X2).text_align(TextAlign::Right)
        } else {
            label.ml(spacing::X2)
        };
        if disabled { label.opacity(0.6) } else { label }
    }
}

/// A control + text pair.
#[derive(IntoElement)]
pub struct ControlLabel {
    control: AnyElement,
    children: Vec<AnyElement>,
    size: ControlLabelSize,
    disabled: bool,
    indicator_height: Option<Pixels>,
    on_label_click: Option<(SharedString, LabelClick)>,
}

impl ControlLabel {
    /// A label wrapping `control` (Gravity's `control` prop) with no text yet.
    pub fn new(control: impl IntoElement) -> Self {
        Self {
            control: control.into_any_element(),
            children: Vec::new(),
            size: ControlLabelSize::M,
            disabled: false,
            indicator_height: None,
            on_label_click: None,
        }
    }

    /// The size of the label text (Gravity `size`).
    pub fn size(mut self, size: ControlLabelSize) -> Self {
        self.size = size;
        self
    }

    /// Mutes the text and disables its label action.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The height of a custom indicator, used to align it with the first line.
    pub fn indicator_height(mut self, height: Pixels) -> Self {
        self.indicator_height = Some(height.max(Pixels::ZERO));
        self
    }

    /// A callback for clicks on the label text. Use the same action as the wrapped control.
    pub fn on_label_click(
        mut self,
        id: impl Into<SharedString>,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_label_click = Some((id.into(), Box::new(listener)));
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
        let indicator_height = self.indicator_height.unwrap_or_else(|| {
            if self.size == ControlLabelSize::Xl {
                px(24.0)
            } else {
                theme.typography.body_1.line_height
            }
        });
        let layout = ControlLabelLayout::new(self.size, indicator_height, theme, direction(cx));
        let indicator = div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .min_h(indicator_height)
            .mt(layout.indicator_top)
            .child(self.control);
        let mut row = layout.row(theme).child(indicator);
        if !self.children.is_empty() {
            let text = layout.text(self.disabled).children(self.children);
            if let Some((id, activate)) = self.on_label_click.filter(|_| !self.disabled) {
                row = row.child(
                    text.id(ElementId::Name(id))
                        .cursor_pointer()
                        .on_click(activate),
                );
            } else {
                row = row.child(text);
            }
        }
        row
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
    fn first_line_geometry_matches_gravity() {
        let theme = Theme::light();
        let (m, tall, xl) = (
            ControlLabelLayout::new(ControlLabelSize::M, px(14.0), &theme, Direction::Ltr),
            ControlLabelLayout::new(ControlLabelSize::L, px(24.0), &theme, Direction::Ltr),
            ControlLabelLayout::new(ControlLabelSize::Xl, px(24.0), &theme, Direction::Ltr),
        );
        assert_eq!(m.text_metrics, theme.typography.body_1);
        assert_eq!((m.indicator_top, m.text_top), (px(2.0), Pixels::ZERO));
        assert_eq!((tall.indicator_top, tall.text_top), (Pixels::ZERO, px(3.0)));
        assert_eq!(xl.text_metrics, theme.typography.body_2);
        assert_eq!((xl.indicator_top, xl.text_top), (Pixels::ZERO, px(2.5)));
    }
}

#[cfg(test)]
mod focus_tests {
    use super::*;
    use crate::{
        Checkbox, RadioGroup, RadioGroupDirection, RadioGroupOption, ScrollContainer, Switch,
    };
    use gpui::{Context, Render, ScrollHandle};

    struct Form(ScrollHandle);

    impl Render for Form {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            ScrollContainer::new("form")
                .height(px(60.))
                .with_scroll_handle(self.0.clone())
                .child(
                    div().flex_shrink_0().child(
                        RadioGroup::new("choices")
                            .direction(RadioGroupDirection::Vertical)
                            .default_value("First")
                            .options(
                                ["First", "Second", "Third", "Fourth", "Last"]
                                    .into_iter()
                                    .map(|label| RadioGroupOption::new(label, label))
                                    .collect(),
                            ),
                    ),
                )
                .child(div().h(px(100.)).flex_shrink_0())
                .child(Checkbox::new("check").label("Check"))
                .child(div().h(px(100.)).flex_shrink_0())
                .child(Switch::new("switch").label("Switch"))
        }
    }

    #[gpui::test]
    fn reveal_labeled_controls_when_keyboard_focus_moves(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let scroll = ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| Form(scroll.clone()));
        let tab = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, _| window.focus_next());
            cx.run_until_parked();
        };
        tab(cx);
        tab(cx);
        cx.simulate_keystrokes("up");
        let last_radio = scroll.offset().y;
        assert!(last_radio < Pixels::ZERO);
        cx.simulate_keystrokes("down");
        assert_eq!(scroll.offset().y, Pixels::ZERO);
        tab(cx);
        assert!(scroll.offset().y < last_radio);
        tab(cx);
        assert_eq!(scroll.offset().y, -scroll.max_offset().height);
        cx.update(|window, _| {
            scroll.set_offset(gpui::point(Pixels::ZERO, Pixels::ZERO));
            window.refresh();
        });
        cx.run_until_parked();
        assert_eq!(scroll.offset().y, Pixels::ZERO);
        cx.update(|window, _| window.focus_prev());
        cx.run_until_parked();
        assert!(scroll.offset().y < last_radio);
        assert!(scroll.offset().y > -scroll.max_offset().height);
    }
}
