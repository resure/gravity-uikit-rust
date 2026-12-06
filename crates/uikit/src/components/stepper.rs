//! Gravity [`Stepper`] — a horizontal sequence of steps with separators.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 (`Stepper/Stepper.tsx`,
//! `Stepper/StepperItem.tsx`, `Stepper/StepperSeparator.tsx`, `Stepper/Stepper.scss`,
//! `Stepper/types.ts` and `Stepper/context.ts`).
//!
//! Layout comes straight from `Stepper.scss`: a flex row of `<li>`s with an 8px gap
//! (`--g-stepper-gap`), every item is an outlined button (`view="outlined"`) with the selected
//! step's border switched to `--g-color-line-brand`, and the separator is a secondary
//! chevron pointing in the inline direction. The default step marker is one of Gravity's status
//! icons — `CircleDashed` for idle, `CircleExclamation` for error and `CircleCheck` for success —
//! tinted with the corresponding text token; a custom 16px icon can be supplied instead.
//!
//! # Deviations from the web component
//!
//! * `Stepper.Item` is data ([`StepperItem`]) handed to [`Stepper`] so the component can resolve
//!   the selected step and separators; the web API nests them as children.
//! * The selected step overrides the border colour of the Gravity outlined button.
//!   Steps inherit the button's disabled appearance, keyboard focus and press motion.
//! * There is no mobile layout and no `aria-current`/`aria-label` plumbing.
//! * The step marker is an icon in v8.3.0 (the older "numbered step" design is not in the source
//!   this port tracks); use [`StepperItem::icon`] for custom iconography.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    Styled, Window, div, prelude::FluentBuilder, px,
};

use crate::components::button::{Button, ButtonSize};
use crate::components::tooltip::Tooltip;
use crate::icons::{Icon, IconName};
use crate::theme::{ActiveTheme, Theme, control_heights, direction, spacing};

/// Size of a [`Stepper`], mirroring Gravity's `size` prop (`s`/`m`/`l`).
///
/// The sizes map to Gravity's control heights 24px/28px/36px and the Button paddings/radii of the
/// corresponding size (`StepperItem.tsx` renders a `Button size={size}`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepperSize {
    /// `s` — 24px items. The default.
    #[default]
    S,
    /// `m` — 28px items.
    M,
    /// `l` — 36px items.
    L,
}

impl StepperSize {
    /// All sizes, in Gravity's order.
    pub const ALL: [StepperSize; 3] = [Self::S, Self::M, Self::L];

    /// The Gravity CSS name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
        }
    }

    fn button_size(self) -> ButtonSize {
        match self {
            Self::S => ButtonSize::S,
            Self::M => ButtonSize::M,
            Self::L => ButtonSize::L,
        }
    }

    /// Height of one step (`$height-*`).
    pub fn height(self) -> Pixels {
        match self {
            Self::S => control_heights::S,
            Self::M => control_heights::M,
            Self::L => control_heights::L,
        }
    }

    /// Inner horizontal padding (Button `--_--padding`).
    pub fn padding(self) -> Pixels {
        match self {
            Self::S => px(8.0),
            Self::M => px(12.0),
            Self::L => px(16.0),
        }
    }

    /// Corner radius (Button size radius).
    pub fn radius(self, theme: &Theme) -> Pixels {
        match self {
            Self::S => theme.radius.s,
            Self::M => theme.radius.m,
            Self::L => theme.radius.l,
        }
    }

    /// Gap between the status icon and the label (Button `--_--icon-offset`).
    pub fn icon_offset(self) -> Pixels {
        match self {
            Self::S => px(4.0),
            Self::M | Self::L => px(8.0),
        }
    }
}

/// Visual state of a step, mirroring Gravity's `view` prop of `Stepper.Item`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepperView {
    /// Neutral step — `CircleDashed` in `--g-color-text-secondary`. The default.
    #[default]
    Idle,
    /// Error step — `CircleExclamation` in `--g-color-text-danger` (`g-stepper__item-icon_view_error`).
    Error,
    /// Completed step — `CircleCheck` in `--g-color-text-positive`
    /// (`g-stepper__item-icon_view_success`).
    Success,
}

impl StepperView {
    /// The Gravity CSS name, e.g. `"success"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Error => "error",
            Self::Success => "success",
        }
    }

    /// The default status icon (`StepperItem.tsx`).
    pub const fn icon(self) -> IconName {
        match self {
            Self::Idle => IconName::CircleDashed,
            Self::Error => IconName::CircleExclamation,
            Self::Success => IconName::CircleCheck,
        }
    }
}

type ClickHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;
type ItemClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// One step of a [`Stepper`], mirroring Gravity's `Stepper.Item`.
pub struct StepperItem {
    id: Option<SharedString>,
    title: SharedString,
    view: StepperView,
    icon: Option<IconName>,
    disabled: bool,
    tooltip: Option<SharedString>,
    on_click: Option<ItemClickHandler>,
}

impl StepperItem {
    /// A step with a text title. Without [`StepperItem::id`] the item's index is used as its key
    /// (the web `Stepper` passes `props.id || index` to every item).
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            title: title.into(),
            view: StepperView::Idle,
            icon: None,
            disabled: false,
            tooltip: None,
            on_click: None,
        }
    }

    /// The step key compared against [`Stepper::value`] (Gravity's `id`).
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The visual state of the step (Gravity's `view`; default [`StepperView::Idle`]).
    pub fn view(mut self, view: StepperView) -> Self {
        self.view = view;
        self
    }

    /// A custom 16px icon replacing the default status icon (Gravity's `icon` prop).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Disabled step: hint-coloured label and no activation (`g-stepper__item_disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// Called before the stepper's value callback when this item is activated.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl std::fmt::Debug for StepperItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StepperItem")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("view", &self.view)
            .field("icon", &self.icon)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

/// A Gravity stepper.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::prelude::*;
/// # use gravity_uikit::{Stepper, StepperItem, StepperView};
/// # fn build() -> impl gpui::IntoElement {
/// Stepper::new("checkout")
///     .value("details")
///     .item(StepperItem::new("Details").id("details"))
///     .item(StepperItem::new("Payment").id("payment").view(StepperView::Error))
///     .item(StepperItem::new("Done").id("done").view(StepperView::Success))
///     .on_change(|_, _, _| {})
/// # }
/// ```
#[derive(IntoElement)]
pub struct Stepper {
    id: SharedString,
    items: Vec<StepperItem>,
    value: Option<SharedString>,
    size: StepperSize,
    separator: Option<Rc<dyn Fn() -> AnyElement + 'static>>,
    disabled: bool,
    on_change: Option<ClickHandler>,
}

impl Stepper {
    /// A stepper with `id` (used for element and focus-handle ids).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            value: None,
            size: StepperSize::S,
            separator: None,
            disabled: false,
            on_change: None,
        }
    }

    /// Add one step.
    pub fn item(mut self, item: StepperItem) -> Self {
        self.items.push(item);
        self
    }

    /// Add several steps.
    pub fn items(mut self, items: impl IntoIterator<Item = StepperItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// The id of the currently selected step (Gravity's `value`).
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The size of the steps (default [`StepperSize::S`], like `Stepper.tsx`).
    pub fn size(mut self, size: StepperSize) -> Self {
        self.size = size;
        self
    }

    /// Replace the default directional chevron with a factory that builds a custom element
    /// (Gravity's `separator`). The factory is called once per gap because GPUI elements cannot be
    /// shared between children.
    pub fn separator(mut self, build: impl Fn() -> AnyElement + 'static) -> Self {
        self.separator = Some(Rc::new(build));
        self
    }

    /// Replace the default separator with a fixed text (convenience over [`Stepper::separator`]).
    pub fn separator_text(self, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        self.separator(move || div().child(text.clone()).into_any_element())
    }

    /// Replace the default separator with a Gravity icon (convenience over
    /// [`Stepper::separator`]).
    pub fn separator_icon(self, icon: IconName) -> Self {
        self.separator(move || Icon::new(icon).size_16().into_any_element())
    }

    /// Disable the whole stepper.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the step id when a step is activated (Gravity's `onUpdate(id)`).
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl std::fmt::Debug for Stepper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Stepper")
            .field("id", &self.id)
            .field("items", &self.items)
            .field("value", &self.value)
            .field("size", &self.size)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for Stepper {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            items,
            value,
            size,
            separator,
            disabled,
            on_change,
        } = self;

        let colors = &cx.theme().color;
        let item_count = items.len();
        let rtl = direction(cx).is_rtl();
        let default_separator = if rtl {
            IconName::ChevronLeft
        } else {
            IconName::ChevronRight
        };
        let mut row = div()
            .flex()
            .when(rtl, Styled::flex_row_reverse)
            .items_center()
            .gap(spacing::X2);

        for (index, item) in items.into_iter().enumerate() {
            let StepperItem {
                id: item_id,
                title,
                view,
                icon,
                disabled: item_disabled,
                tooltip,
                on_click,
            } = item;
            let key = item_id.unwrap_or_else(|| index.to_string().into());
            let item_disabled = disabled || item_disabled;
            let is_selected = value.as_ref() == Some(&key);
            let marker_color = match view {
                StepperView::Idle => colors.text_secondary,
                StepperView::Error => colors.text_danger,
                StepperView::Success => colors.text_positive,
            };
            let marker = Icon::new(icon.unwrap_or_else(|| view.icon()))
                .size_16()
                .color(marker_color);
            let title_tooltip = (tooltip.is_none() && !title.is_empty()).then(|| title.clone());
            let update = on_change.clone();
            let mut step = Button::icon(format!("{id}-step-{index}"), marker)
                .size(size.button_size())
                .outlined()
                .disabled(item_disabled)
                .max_width(px(180.0))
                .on_click(move |event, window, cx| {
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                    if let Some(handler) = &update {
                        handler(&key, window, cx);
                    }
                });
            if !title.is_empty() {
                step = step.label(title);
            }
            if !item_disabled {
                if is_selected {
                    step = step.border_color(colors.line_brand);
                }
                if let Some(text) = title_tooltip {
                    step = step
                        .tooltip(move |window, cx| Tooltip::new(text.clone()).build(window, cx));
                }
            }

            let step = if let Some(tooltip) = tooltip.filter(|_| !item_disabled) {
                Tooltip::new(tooltip)
                    .trigger(format!("{id}-step-{index}-tooltip"), step)
                    .into_any_element()
            } else {
                step.into_any_element()
            };
            let mut list_item = div()
                .flex()
                .when(rtl, Styled::flex_row_reverse)
                .items_center()
                .gap(spacing::X2)
                .child(step);
            if index + 1 < item_count {
                let separator = separator.as_ref().map_or_else(
                    || Icon::new(default_separator).size_16().into_any_element(),
                    |build| build(),
                );
                list_item = list_item.child(
                    div()
                        .flex()
                        .items_center()
                        .flex_shrink_0()
                        .text_color(colors.text_secondary)
                        .child(separator),
                );
            }
            row = row.child(list_item);
        }

        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_metrics_match_gravity_buttons() {
        assert_eq!(StepperSize::ALL.map(StepperSize::name), ["s", "m", "l"]);
        assert_eq!(StepperSize::S.height(), px(24.0));
        assert_eq!(StepperSize::M.height(), px(28.0));
        assert_eq!(StepperSize::L.height(), px(36.0));
        assert_eq!(StepperSize::S.padding(), px(8.0));
        assert_eq!(StepperSize::M.padding(), px(12.0));
        assert_eq!(StepperSize::L.padding(), px(16.0));
        let theme = Theme::light();
        assert_eq!(StepperSize::L.radius(&theme), theme.radius.l);
    }

    #[test]
    fn views_map_to_gravity_status_icons() {
        assert_eq!(StepperView::Idle.icon(), IconName::CircleDashed);
        assert_eq!(StepperView::Error.icon(), IconName::CircleExclamation);
        assert_eq!(StepperView::Success.icon(), IconName::CircleCheck);
        assert_eq!(StepperView::Success.name(), "success");
        assert_eq!(StepperSize::default(), StepperSize::S);
    }

    #[test]
    fn items_default_to_their_index_as_key() {
        let item = StepperItem::new("Step 1");
        assert!(item.id.is_none());
        assert_eq!(item.title, "Step 1");
        assert_eq!(item.view, StepperView::Idle);
    }
}
