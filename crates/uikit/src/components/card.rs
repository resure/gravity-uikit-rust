//! Gravity [`Card`] — a surface for grouped content, an action surface or a selectable tile.
//!
//! Ported from `@gravity-ui/uikit`'s `Card` (`Card.tsx` + `Card.scss`, v8.3.0). It mirrors
//! Gravity's three card `type`s (`container`, `action`, `selection`), the container `view`s
//! (`outlined`, `filled`, `raised`, `clear`), the six container themes, the two sizes and the
//! selected/disabled/clickable states. CSS class block: `.g-card`.
//!
//! Deviations from the web component:
//! * Gravity has no `id` prop; the builder requires one because GPUI tracks keyboard focus by
//!   element id. It is only used for focus tracking and does not render anything.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{Card, CardType, CardView};
//! # fn build() -> impl gpui::IntoElement {
//! Card::new("product")
//!     .card_type(CardType::Selection)
//!     .view(CardView::Outlined)
//!     .selected(true)
//!     .child(gpui::div().p(gpui::px(16.0)).child("Content"))
//! # }
//! ```

use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, BoxShadow, ClickEvent, Edges, ElementId, Hsla, InteractiveElement,
    IntoElement, KeyboardButton, KeyboardClickEvent, ParentElement, Pixels, RenderOnce,
    SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window, canvas, div, point,
    px,
};

use crate::selectable_text::without_text_selection;
use crate::styling::{FocusReveal, StyledExt as _, keyboard_focus_ring, keyboard_focus_visible};
use crate::theme::{ActiveTheme, Theme};
use gpui_base::A11yDisabledExt;

/// The available interactions of a card, mirroring Gravity's `type` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardType {
    /// A plain surface; content decides the size (default). Theme and view apply.
    #[default]
    Container,
    /// A raised, clickable surface.
    Action,
    /// A selectable tile (`radio` semantics on the web).
    Selection,
}

impl CardType {
    /// The Gravity CSS name, e.g. `"selection"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Container => "container",
            Self::Action => "action",
            Self::Selection => "selection",
        }
    }
}

/// The visual treatment of a card, mirroring Gravity's `view` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardView {
    /// Transparent background and a 1px theme border (default for `container`/`selection`).
    #[default]
    Outlined,
    /// Theme background without a border (`container` only).
    Filled,
    /// Floating background with a size-dependent shadow (`container` only).
    Raised,
    /// No background and no border (`selection` only).
    Clear,
}

impl CardView {
    /// The Gravity CSS name, e.g. `"outlined"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Outlined => "outlined",
            Self::Filled => "filled",
            Self::Raised => "raised",
            Self::Clear => "clear",
        }
    }
}

/// The base colour of a container card, mirroring Gravity's `theme` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardTheme {
    /// Grey surface and generic border (default).
    #[default]
    Normal,
    /// Info tint.
    Info,
    /// Success tint.
    Success,
    /// Warning tint.
    Warning,
    /// Danger tint.
    Danger,
    /// Utility tint.
    Utility,
}

impl CardTheme {
    /// The Gravity CSS name, e.g. `"normal"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Utility => "utility",
        }
    }

    /// The pair of Gravity tokens the theme applies: `(border, background)`.
    fn colors(self, theme: &Theme) -> (Hsla, Hsla) {
        let c = &theme.color;
        match self {
            Self::Normal => (c.line_generic.into(), c.base_generic.into()),
            Self::Info => (c.line_info.into(), c.base_info_light.into()),
            Self::Success => (c.line_positive.into(), c.base_positive_light.into()),
            Self::Warning => (c.line_warning.into(), c.base_warning_light.into()),
            Self::Danger => (c.line_danger.into(), c.base_danger_light.into()),
            Self::Utility => (c.line_utility.into(), c.base_utility_light.into()),
        }
    }
}

/// The size of a card, mirroring Gravity's `size` prop. Size only changes the corner radius (and
/// the raised shadow of `l` cards).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardSize {
    /// 8px radius (default).
    #[default]
    M,
    /// 16px radius.
    L,
}

impl CardSize {
    /// The Gravity CSS name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::M => "m",
            Self::L => "l",
        }
    }

    /// The border radius of the card (`--_--border-radius`, fixed 8px/16px in the SCSS).
    pub fn radius(self) -> Pixels {
        match self {
            Self::M => px(8.0),
            Self::L => px(16.0),
        }
    }

    /// The `view: raised` shadow of the size.
    fn raised_shadow(self, theme: &Theme) -> Vec<BoxShadow> {
        match self {
            Self::M => theme.shadows.float.clone(),
            Self::L => {
                let color: Hsla = theme.color.sfx_shadow_light.into();
                vec![
                    BoxShadow {
                        inset: false,
                        color,
                        offset: point(px(0.0), px(1.0)),
                        blur_radius: px(6.0),
                        spread_radius: px(0.0),
                    },
                    BoxShadow {
                        inset: false,
                        color,
                        offset: point(px(1.0), px(3.0)),
                        blur_radius: px(13.0),
                        spread_radius: px(0.0),
                    },
                ]
            }
        }
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A Gravity card.
///
/// Children are added with [`ParentElement::child`], mirroring Gravity's `children` prop. The
/// card itself has no padding: content decides its own size, exactly like the web component.
#[derive(IntoElement)]
pub struct Card {
    id: SharedString,
    children: Vec<AnyElement>,
    accessibility_label: Option<SharedString>,
    card_type: CardType,
    theme: Option<CardTheme>,
    view: Option<CardView>,
    size: CardSize,
    selected: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
}

impl Card {
    /// A container card with the given id (used for focus tracking).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            accessibility_label: None,
            card_type: CardType::Container,
            theme: None,
            view: None,
            size: CardSize::M,
            selected: false,
            disabled: false,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// The card interaction model (Gravity `type`).
    pub fn card_type(mut self, card_type: CardType) -> Self {
        self.card_type = card_type;
        self
    }

    /// The base colour (Gravity `theme`). Containers default to `normal`.
    pub fn theme(mut self, theme: CardTheme) -> Self {
        self.theme = Some(theme);
        self
    }

    /// The visual treatment (Gravity `view`). The default is `outlined`.
    pub fn view(mut self, view: CardView) -> Self {
        self.view = Some(view);
        self
    }

    /// The card size, which sets the corner radius.
    pub fn size(mut self, size: CardSize) -> Self {
        self.size = size;
        self
    }

    /// The selected state; only meaningful for [`CardType::Selection`].
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// The disabled state: no hover, no click, no selection ring.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The click handler. Only `action` and `selection` cards are clickable, exactly like Gravity
    /// (`onClick` is ignored for `container` cards). A focused card activates on Enter/Space keydown.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for Card {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            children,
            accessibility_label,
            card_type,
            theme: card_theme,
            view,
            size,
            selected,
            disabled,
            on_click,
            style,
        } = self;

        let enabled = !disabled;
        let is_action = card_type == CardType::Action;
        let is_selection = card_type == CardType::Selection;
        let clickable = enabled && (is_action || is_selection) && on_click.is_some();

        let element_id = ElementId::Name(id.clone());
        let focus = clickable.then(|| {
            window.use_keyed_state(element_id.clone(), cx, |_, cx| {
                (cx.focus_handle().tab_stop(true), FocusReveal::default())
            })
        });
        let focus_handle = focus.as_ref().map(|state| state.read(cx).0.clone());
        let theme = cx.theme();
        let colors = &theme.color;
        let checked = selected;
        let resolved_view = view.or_else(|| (!is_action).then_some(CardView::Outlined));
        let transparent = Hsla::transparent_black();
        let (theme_border, theme_background) = card_theme
            .or_else(|| (card_type == CardType::Container).then_some(CardTheme::Normal))
            .map_or((transparent, transparent), |theme_name| {
                theme_name.colors(theme)
            });
        let has_border = is_selection || resolved_view == Some(CardView::Outlined);
        let selected = is_selection && enabled && selected;
        let border = if is_selection {
            if selected || resolved_view == Some(CardView::Clear) {
                transparent
            } else {
                colors.line_generic.into()
            }
        } else {
            theme_border
        };

        let raised = card_type == CardType::Container && resolved_view == Some(CardView::Raised);
        let (background, shadow) = if is_action {
            (colors.base_float.into(), theme.shadows.float.clone())
        } else if raised {
            (colors.base_float.into(), size.raised_shadow(theme))
        } else if matches!(resolved_view, Some(CardView::Outlined | CardView::Clear)) {
            (transparent, Vec::new())
        } else {
            (theme_background, Vec::new())
        };

        let mut root = div()
            .id(element_id)
            .relative()
            .flex()
            .rounded(size.radius())
            .bg(background)
            .shadow(shadow)
            .children(children.into_iter().map(|child| {
                if is_action {
                    without_text_selection(child).into_any_element()
                } else {
                    child
                }
            }));

        if is_action {
            root = root.role(gpui::Role::Button);
        } else if is_selection {
            root = root.role(gpui::Role::RadioButton).aria_toggled(if checked {
                gpui::accesskit::Toggled::True
            } else {
                gpui::accesskit::Toggled::False
            });
        }
        if let Some(label) = accessibility_label {
            root = root.aria_label(label);
        }
        if has_border {
            root = root.border_1().border_color(border);
        }
        root = root.refine_style(&style);

        let rem = window.rem_size();
        let border = &root.style().border_widths;
        let border_widths = Edges {
            top: border.top.unwrap_or_default().to_pixels(rem),
            right: border.right.unwrap_or_default().to_pixels(rem),
            bottom: border.bottom.unwrap_or_default().to_pixels(rem),
            left: border.left.unwrap_or_default().to_pixels(rem),
        };

        if is_selection && (selected || clickable) {
            let group = format!("card-selection-{id}");
            let is_focused = focus_handle
                .as_ref()
                .is_some_and(|handle| keyboard_focus_visible(handle, window, cx));
            let root_style = root.style();
            let mut ring = cover_border_box(div(), &border_widths)
                .border_2()
                .border_color(transparent);
            ring.style().corner_radii = root_style.corner_radii.clone();
            let mut brand: Hsla = colors.line_brand.into();
            if selected {
                ring = ring.border_color(brand);
                if clickable && is_focused {
                    ring = ring
                        .group_hover(group.clone(), move |style| style.border_color(transparent));
                }
            } else if !is_focused {
                brand.a *= 0.5;
                ring = ring.group_hover(group.clone(), move |style| style.border_color(brand));
            }
            root = root.group(group).child(ring);
            if clickable && style.border_color.is_none() {
                root = root.hover(move |style| style.border_color(transparent));
            }
        }

        if let (Some(state), Some(handle), Some(handler)) = (focus, focus_handle, on_click) {
            root = state.read(cx).1.reveal(root, Some(&handle), window, cx);
            root = keyboard_focus_ring(
                root.track_focus(&handle),
                &handle,
                colors.line_focus,
                px(0.0),
                window,
                cx,
            );
            let pointer_handler = handler.clone();
            root = root.cursor_pointer().on_click(move |event, window, cx| {
                if matches!(event, ClickEvent::Mouse(_)) {
                    pointer_handler(event, window, cx);
                }
            });
            if handle.is_focused(window) {
                let bounds = Rc::new(Cell::new(Bounds::default()));
                let hitbox = bounds.clone();
                root = root
                    .child(cover_border_box(
                        canvas(move |bounds, _, _| hitbox.set(bounds), |_, _, _, _| {}),
                        &border_widths,
                    ))
                    .on_key_down(move |event, window, cx| {
                        if !handle.is_focused(window) || window.default_prevented() {
                            return;
                        }
                        let button = match event.keystroke.key.as_str() {
                            "enter" => KeyboardButton::Enter,
                            "space" => KeyboardButton::Space,
                            _ => return,
                        };
                        window.prevent_default();
                        cx.stop_propagation();
                        handler(
                            &ClickEvent::Keyboard(KeyboardClickEvent {
                                button,
                                bounds: bounds.get(),
                            }),
                            window,
                            cx,
                        );
                    });
            }
            if is_action && style.box_shadow.is_none() {
                let hover_shadow = theme.shadows.float_hover.clone();
                root = root.hover(move |style| style.shadow(hover_shadow.clone()));
            }
        } else if !enabled {
            root = root.cursor_default();
        }

        root.a11y_disabled(disabled && (is_action || is_selection))
    }
}

fn cover_border_box<T: Styled>(element: T, border: &Edges<Pixels>) -> T {
    element
        .absolute()
        .top(-border.top)
        .right(-border.right)
        .bottom(-border.bottom)
        .left(-border.left)
}

/// Convenience: a [`Card`] of the `container` type in the given size.
impl Card {
    /// A container card with the given size.
    pub fn container(id: impl Into<SharedString>, size: CardSize) -> Self {
        Self::new(id).card_type(CardType::Container).size(size)
    }

    /// An action card with the given click handler.
    pub fn action(
        id: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self::new(id).card_type(CardType::Action).on_click(on_click)
    }

    /// A selection card with the given selected state.
    pub fn selection(id: impl Into<SharedString>, selected: bool) -> Self {
        Self::new(id)
            .card_type(CardType::Selection)
            .selected(selected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_names_match_gravity_classes() {
        assert_eq!(CardType::Container.name(), "container");
        assert_eq!(CardType::Action.name(), "action");
        assert_eq!(CardView::Raised.name(), "raised");
        assert_eq!(CardTheme::Utility.name(), "utility");
        assert_eq!(CardSize::M.name(), "m");
        assert_eq!(CardSize::L.radius(), px(16.0));
    }

    #[gpui::test]
    fn keyboard_reveals_cards_and_skips_disabled_choices(cx: &mut gpui::TestAppContext) {
        struct Cards(gpui::ScrollHandle, Rc<Cell<usize>>);
        impl gpui::Render for Cards {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let first = self.1.clone();
                let last = self.1.clone();
                crate::ScrollContainer::new("cards")
                    .height(px(90.))
                    .with_scroll_handle(self.0.clone())
                    .child(
                        Card::action("add", move |_, _, _| first.set(first.get() + 1))
                            .accessibility_label("Add")
                            .h(px(70.))
                            .flex_shrink_0(),
                    )
                    .child(
                        Card::selection("current", true)
                            .disabled(true)
                            .accessibility_label("Current")
                            .h(px(70.))
                            .flex_shrink_0()
                            .on_click(|_, _, _| panic!("disabled")),
                    )
                    .child(
                        Card::selection("other", false)
                            .accessibility_label("Other")
                            .h(px(70.))
                            .flex_shrink_0()
                            .on_click(move |_, _, _| last.set(last.get() + 10)),
                    )
            }
        }
        cx.update(crate::init);
        let scroll = gpui::ScrollHandle::new();
        let activations = Rc::new(Cell::new(0));
        let (_, cx) = cx.add_window_view(|_, _| Cards(scroll.clone(), activations.clone()));
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert_eq!(
            tree.matches(r#""role": "RadioButton""#).count(),
            2,
            "{tree}"
        );
        assert_eq!(tree.matches(r#""Click""#).count(), 2, "{tree}");
        for prop in [
            r#""role": "Button""#,
            r#""label": "Add""#,
            r#""label": "Current""#,
            r#""toggled": "True""#,
            r#""toggled": "False""#,
        ] {
            assert!(tree.contains(prop), "{tree}");
        }
        for _ in 0..2 {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
            cx.simulate_keystrokes("enter");
            if activations.get() == 1 {
                break;
            }
        }
        assert_eq!(activations.get(), 1);
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        assert_eq!(scroll.offset().y, -px(120.));
        cx.simulate_keystrokes("space");
        assert_eq!(activations.get(), 11);
    }
}
