use std::{
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    rc::Rc,
};

use gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, Global, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, ParentElement, Pixels, RenderOnce, SharedString, StyleRefinement,
    Styled, Window, div,
};

use super::{Direction, Theme, ThemeMode};
use crate::typography::{TextStyled as _, TextVariant};

#[derive(Clone, PartialEq)]
pub(crate) struct ThemeScope {
    theme: Rc<Theme>,
    direction: Direction,
    mobile: bool,
}

#[derive(Default)]
struct ScopedTheme(Option<ThemeScope>);

impl Global for ScopedTheme {}

pub(super) fn scoped_theme(cx: &App) -> Option<&Rc<Theme>> {
    Some(&cx.try_global::<ScopedTheme>()?.0.as_ref()?.theme)
}

/// The direction from the nearest ThemeProvider. The default is left to right.
pub fn direction(cx: &App) -> Direction {
    cx.try_global::<ScopedTheme>()
        .and_then(|scope| scope.0.as_ref())
        .map_or(Direction::Ltr, |scope| scope.direction)
}

/// Whether the current theme scope uses Gravity's mobile component variants.
pub fn is_mobile(cx: &App) -> bool {
    cx.try_global::<ScopedTheme>()
        .and_then(|scope| scope.0.as_ref())
        .is_some_and(|scope| scope.mobile)
}

pub(crate) fn capture_theme_scope(cx: &App) -> Option<ThemeScope> {
    cx.try_global::<ScopedTheme>()?.0.clone()
}

pub(crate) fn with_theme_scope<T>(
    scope: Option<ThemeScope>,
    cx: &mut App,
    f: impl FnOnce(&mut App) -> T,
) -> T {
    if scope.is_none() && scoped_theme(cx).is_none() {
        return f(cx);
    }

    let previous = std::mem::replace(&mut cx.default_global::<ScopedTheme>().0, scope);
    let result = catch_unwind(AssertUnwindSafe(|| f(cx)));
    cx.global_mut::<ScopedTheme>().0 = previous;
    result.unwrap_or_else(|error| resume_unwind(error))
}

/// Draws children and their Gravity overlays using a scoped theme, direction, and mobile setting.
///
/// Mirrors Gravity UIKit 8.3.0's scoped ThemeProvider. The application global
/// remains the theme outside this subtree and in application callbacks.
#[derive(IntoElement)]
pub struct ThemeProvider {
    id: Option<ElementId>,
    theme: Rc<Theme>,
    direction: Option<Direction>,
    mobile: Option<bool>,
    surface: Div,
}

impl ThemeProvider {
    /// Use a custom theme value for this subtree.
    pub fn new(theme: Theme) -> Self {
        let surface = div()
            .bg(theme.color.base_background)
            .text_color(theme.color.text_primary)
            .text_variant(TextVariant::Body1, &theme);
        Self {
            id: None,
            theme: Rc::new(theme),
            direction: None,
            mobile: None,
            surface,
        }
    }

    /// Use one of Gravity's built-in appearances.
    pub fn mode(mode: ThemeMode) -> Self {
        Self::new(Theme::mode(mode))
    }

    /// Set inline direction for descendant components. Nested providers inherit it by default.
    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = Some(direction);
        self
    }

    /// Set the mobile component default for this subtree. Nested providers inherit it.
    pub fn mobile(mut self, mobile: bool) -> Self {
        self.mobile = Some(mobile);
        self
    }

    /// Namespace descendants and keep cached views current when the theme changes.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(ElementId::Name(id.into()));
        self
    }
}

impl Styled for ThemeProvider {
    fn style(&mut self) -> &mut StyleRefinement {
        self.surface.style()
    }
}

impl ParentElement for ThemeProvider {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.surface.extend(elements);
    }
}

impl RenderOnce for ThemeProvider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        ThemeBoundary {
            id: self.id,
            scope: ThemeScope {
                theme: self.theme,
                direction: self.direction.unwrap_or_else(|| direction(cx)),
                mobile: self.mobile.unwrap_or_else(|| is_mobile(cx)),
            },
            surface: self.surface.into_any_element(),
        }
    }
}

struct ThemeBoundary {
    id: Option<ElementId>,
    scope: ThemeScope,
    surface: AnyElement,
}

impl IntoElement for ThemeBoundary {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for ThemeBoundary {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        if let Some(id) = id {
            let scope = self.scope.clone();
            window.with_element_state(id, |previous: Option<ThemeScope>, window| {
                if previous.is_some_and(|previous| previous != scope) {
                    window.defer(cx, |window, _| window.refresh());
                }
                ((), scope)
            });
        }
        let layout = with_theme_scope(Some(self.scope.clone()), cx, |cx| {
            self.surface.request_layout(window, cx)
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        with_theme_scope(Some(self.scope.clone()), cx, |cx| {
            self.surface.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        with_theme_scope(Some(self.scope.clone()), cx, |cx| {
            self.surface.paint(window, cx);
        });
    }
}
