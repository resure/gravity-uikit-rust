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
//! * Gravity paints the action/selection focus ring with an `::after` outline and the selection
//!   ring with a 2px `::before` border that overflows the card by 1px. GPUI cannot paint outside
//!   an element's bounds cheaply, so the selection ring is drawn as a 1px brand border plus a 1px
//!   brand box-shadow ring (visually 2px, but flush with the card edge).
//! * `type: action`/`selection` cards are keyboard focusable and activate on Enter/Space, wired
//!   through [`keyed_focus_handle`] exactly like [`crate::Button`].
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

use std::rc::Rc;

use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, ElementId, FocusHandle, Hsla, InteractiveElement,
    IntoElement, ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, Window, div, point, px,
};

use crate::styling::keyed_focus_handle;
use crate::theme::{ActiveTheme, Theme};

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
                        color,
                        offset: point(px(0.0), px(1.0)),
                        blur_radius: px(6.0),
                        spread_radius: px(0.0),
                    },
                    BoxShadow {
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
    card_type: CardType,
    theme: Option<CardTheme>,
    view: Option<CardView>,
    size: CardSize,
    selected: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl Card {
    /// A container card with the given id (used for focus tracking).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            card_type: CardType::Container,
            theme: None,
            view: None,
            size: CardSize::M,
            selected: false,
            disabled: false,
            on_click: None,
        }
    }

    /// The card interaction model (Gravity `type`).
    pub fn card_type(mut self, card_type: CardType) -> Self {
        self.card_type = card_type;
        self
    }

    /// The base colour; only meaningful for [`CardType::Container`] (Gravity `theme`).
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
    /// (`onClick` is ignored for `container` cards). Enter/Space activate a focused card.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// A 1px box-shadow ring inside/outside the border box, used for the 2px selection ring.
    fn ring_shadow(color: Hsla) -> BoxShadow {
        BoxShadow {
            color,
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(1.0),
        }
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
            card_type,
            theme: card_theme,
            view,
            size,
            selected,
            disabled,
            on_click,
        } = self;

        // Clone the theme so the `&mut App` focus-handle lookup below does not conflict with the
        // immutable theme borrow.
        let theme = cx.theme().clone();
        let theme = &theme;
        let colors = &theme.color;
        let enabled = !disabled;
        let is_action = card_type == CardType::Action;
        let is_selection = card_type == CardType::Selection;
        let clickable = enabled && (is_action || is_selection) && on_click.is_some();

        // Gravity defaults: `theme` only for containers, `view` only for containers and
        // selection cards (`outlined` in both cases; action cards ignore both).
        let resolved_theme = if card_type == CardType::Container {
            card_theme.unwrap_or_default()
        } else {
            CardTheme::Normal
        };
        let resolved_view = if is_selection {
            match view {
                Some(CardView::Clear) => CardView::Clear,
                _ => CardView::Outlined,
            }
        } else if card_type == CardType::Container {
            view.unwrap_or_default()
        } else {
            CardView::Filled
        };

        let (theme_border, theme_background) = resolved_theme.colors(theme);
        let transparent = Hsla::transparent_black();
        let mut background = transparent;
        let mut border = transparent;
        let mut has_border = false;
        let mut shadow = Vec::new();

        match card_type {
            CardType::Container => match resolved_view {
                CardView::Outlined => {
                    border = theme_border;
                    has_border = true;
                }
                CardView::Filled => background = theme_background,
                CardView::Clear => {}
                CardView::Raised => {
                    background = colors.base_float.into();
                    shadow = size.raised_shadow(theme);
                }
            },
            CardType::Action => {
                // `.g-card_type_action`: floating background + float shadow.
                background = colors.base_float.into();
                shadow = theme.shadows.float.clone();
            }
            CardType::Selection => {
                // `.g-card_type_selection`: generic 1px border unless the view is clear.
                has_border = true;
                border = if resolved_view == CardView::Clear {
                    transparent
                } else {
                    colors.line_generic.into()
                };
            }
        }

        // Selection ring: 2px brand for the selected card, translucent brand on hover.
        let selection_ring: Option<Hsla> = if is_selection && enabled {
            if selected {
                Some(colors.line_brand.into())
            } else {
                None
            }
        } else {
            None
        };
        let hover_ring: Option<Hsla> = if is_selection && clickable && !selected {
            let mut color: Hsla = colors.line_brand.into();
            color.a *= 0.5;
            Some(color)
        } else {
            None
        };
        if let Some(ring) = selection_ring {
            border = ring;
            has_border = true;
            shadow = vec![Card::ring_shadow(ring)];
        }

        let element_id = ElementId::Name(id.clone());
        let focus_handle: Option<FocusHandle> = if clickable {
            Some(keyed_focus_handle(element_id.clone(), window, cx).0)
        } else {
            None
        };

        let focus_shadow: Vec<BoxShadow> = {
            let mut focused = theme.shadows.focus_ring.clone();
            focused.extend(shadow.iter().cloned());
            focused
        };
        let action_hover_shadow = theme.shadows.float_hover.clone();

        let mut root = div()
            .id(element_id)
            .flex()
            .flex_row()
            .rounded(size.radius())
            .bg(background)
            .shadow(shadow)
            .children(children);

        if has_border {
            root = root.border_1().border_color(border);
        }

        if let Some(handle) = focus_handle.as_ref() {
            root = root.track_focus(handle);
        }
        root = root.focus(move |style| style.shadow(focus_shadow.clone()));

        if clickable {
            root = root.cursor_pointer();
            if let Some(handler) = on_click {
                root = root.on_click(move |event, window, cx| handler(event, window, cx));
            }
            if is_action {
                root = root.hover(move |style| style.shadow(action_hover_shadow.clone()));
            } else if let Some(ring) = hover_ring {
                root = root.hover(move |style| {
                    style
                        .border_color(ring)
                        .shadow(vec![Card::ring_shadow(ring)])
                });
            }
        } else if !enabled {
            root = root.cursor_default();
        }

        root
    }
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
        Self::new(id)
            .card_type(CardType::Action)
            .on_click(on_click)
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
}
