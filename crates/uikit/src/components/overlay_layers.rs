use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    AnyElement, App, Bounds, Display, Element, ElementId, FocusHandle, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, Point, SharedString, Style,
    Styled, TextStyle, TextStyleRefinement, Window, div,
};

use gpui::{InteractiveElement as _, prelude::FluentBuilder as _};

use super::{AnchoredTabOrder, FocusGuards, OverlayScope};
use crate::components::layout::{LayoutSettings, capture_layout_scope, with_layout_scope};
use crate::components::list_virtualizer::{
    VirtualizationScope, capture_virtualization_scope, with_virtualization_scope,
};
use crate::theme::{ThemeScope, capture_theme_scope, with_theme_scope};

#[derive(Default)]
struct LayerGeometry {
    bounds: Option<Bounds<Pixels>>,
    portal_children: Vec<Bounds<Pixels>>,
    focus: Option<FocusHandle>,
    children: Vec<LayerArea>,
}

#[derive(Clone, Default)]
pub(crate) struct LayerArea(Rc<RefCell<LayerGeometry>>);

impl LayerArea {
    pub(crate) fn contains(&self, position: Point<Pixels>) -> bool {
        let geometry = self.0.borrow();
        geometry
            .bounds
            .is_some_and(|bounds| bounds.contains(&position))
            || geometry
                .portal_children
                .iter()
                .any(|bounds| bounds.contains(&position))
            || geometry
                .children
                .iter()
                .any(|child| child.contains(position))
    }

    pub(crate) fn contains_focus(&self, window: &Window, cx: &App) -> bool {
        window
            .focused(cx)
            .is_some_and(|focus| self.contains_handle(&focus, window))
    }

    pub(crate) fn contains_handle(&self, handle: &FocusHandle, window: &Window) -> bool {
        let geometry = self.0.borrow();
        geometry
            .focus
            .as_ref()
            .is_some_and(|root| root.contains(handle, window))
            || geometry
                .children
                .iter()
                .any(|child| child.contains_handle(handle, window))
    }

    pub(super) fn clear(&self) {
        *self.0.borrow_mut() = LayerGeometry::default();
    }
}

pub(crate) struct LayerFocus {
    pub handle: FocusHandle,
    pub guards: Option<Rc<FocusGuards>>,
    pub tab_order: Option<Rc<AnchoredTabOrder>>,
}

impl LayerFocus {
    fn stops(&self) -> Option<([&FocusHandle; 2], isize)> {
        if let Some(guards) = &self.guards {
            Some(([&guards.before, &guards.after], guards.tab_group))
        } else {
            self.tab_order
                .as_ref()
                .map(|order| ([&order.before_panel, &order.after_panel], order.group))
        }
    }
}

struct Layer {
    surface: AnyElement,
    source: Vec<ElementId>,
    bounds: Option<Bounds<Pixels>>,
    portal_children: Option<Rc<RefCell<Vec<Bounds<Pixels>>>>>,
    offset: Point<Pixels>,
    text: Option<TextStyleRefinement>,
    theme: Option<ThemeScope>,
    layout_scope: Option<LayoutSettings>,
    virtualization_scope: Option<Rc<VirtualizationScope>>,
    priority: usize,
    area: LayerArea,
    focus: Option<LayerFocus>,
    guards: Option<[AnyElement; 2]>,
    children: Vec<Layer>,
}

#[derive(Default)]
struct LayerCollection {
    deferred: Vec<Layer>,
    inline: Vec<LayerArea>,
}

thread_local! {
    static COLLECTING: RefCell<Option<LayerCollection>> = const { RefCell::new(None) };
    static INLINE_OWNER: RefCell<Option<LayerArea>> = const { RefCell::new(None) };
    static HIDDEN_OVERLAY: Cell<bool> = const { Cell::new(false) };
    static LAYER_ELEMENT_OFFSET: Cell<Point<Pixels>> = Cell::new(Point::default());
}

pub(crate) fn scroll_element_offset(window: &Window) -> Point<Pixels> {
    window.element_offset() - LAYER_ELEMENT_OFFSET.get()
}

struct LayerElementOffset(Point<Pixels>);

impl LayerElementOffset {
    fn enter(offset: Point<Pixels>) -> Self {
        Self(LAYER_ELEMENT_OFFSET.replace(offset))
    }
}

impl Drop for LayerElementOffset {
    fn drop(&mut self) {
        LAYER_ELEMENT_OFFSET.set(self.0);
    }
}

pub(crate) fn overlay_is_hidden() -> bool {
    HIDDEN_OVERLAY.get()
}

pub(crate) fn with_hidden_overlay<R>(hidden: bool, f: impl FnOnce() -> R) -> R {
    let _guard = hidden.then(HiddenOverlay::enter);
    f()
}

struct HiddenOverlay(bool);

impl HiddenOverlay {
    fn enter() -> Self {
        Self(HIDDEN_OVERLAY.replace(true))
    }
}

impl Drop for HiddenOverlay {
    fn drop(&mut self) {
        HIDDEN_OVERLAY.set(self.0);
    }
}

struct LayerScope(Option<LayerCollection>);

impl LayerScope {
    fn begin() -> Self {
        Self(COLLECTING.replace(Some(LayerCollection::default())))
    }
}

struct InlineOwner(Option<LayerArea>);

impl InlineOwner {
    fn enter(area: &LayerArea) -> Self {
        Self(INLINE_OWNER.replace(Some(area.clone())))
    }
}

impl Drop for InlineOwner {
    fn drop(&mut self) {
        INLINE_OWNER.replace(self.0.take());
    }
}

fn register_with_inline_owner(child: &LayerArea) -> bool {
    INLINE_OWNER.with_borrow(|owner| {
        let Some(owner) = owner else {
            return false;
        };
        owner.0.borrow_mut().children.push(child.clone());
        true
    })
}

pub(crate) struct InlineLayer {
    surface: AnyElement,
    area: LayerArea,
    tab_group: Option<isize>,
    guards: Option<[AnyElement; 2]>,
}

impl InlineLayer {
    pub(crate) fn prepaint(
        mut surface: AnyElement,
        bounds: Bounds<Pixels>,
        offset: Point<Pixels>,
        focus: Option<LayerFocus>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let clip = window.content_mask().bounds;
        let area = LayerArea(Rc::new(RefCell::new(LayerGeometry {
            bounds: bounds.intersects(&clip).then(|| bounds.intersect(&clip)),
            focus: focus.as_ref().map(|focus| focus.handle.clone()),
            ..LayerGeometry::default()
        })));
        if !register_with_inline_owner(&area) {
            COLLECTING.with_borrow_mut(|collecting| {
                if let Some(collecting) = collecting {
                    collecting.inline.push(area.clone());
                }
            });
        }
        {
            let _owner = InlineOwner::enter(&area);
            // Preserve the enclosing scroll offset while adding the panel's placement offset.
            let _offset = LayerElementOffset::enter(offset - scroll_element_offset(window));
            surface.prepaint_at(offset, window, cx);
        }
        let tab_group = focus
            .as_ref()
            .and_then(LayerFocus::stops)
            .map(|(_, group)| group);
        let guards = prepaint_guards(focus.as_ref(), window, cx);
        Self {
            surface,
            area,
            tab_group,
            guards,
        }
    }

    pub(crate) fn area(&self) -> LayerArea {
        self.area.clone()
    }

    pub(crate) fn paint(&mut self, window: &mut Window, cx: &mut App) {
        window.with_tab_group(self.tab_group, |window| {
            if let Some([before, _]) = self.guards.as_mut() {
                before.paint(window, cx);
            }
            self.surface.paint(window, cx);
            if let Some([_, after]) = self.guards.as_mut() {
                after.paint(window, cx);
            }
        });
    }
}

fn prepaint_guards(
    focus: Option<&LayerFocus>,
    window: &mut Window,
    cx: &mut App,
) -> Option<[AnyElement; 2]> {
    focus.and_then(LayerFocus::stops).map(|(stops, _)| {
        stops.map(|handle| {
            let mut guard = div().size_0().track_focus(handle).into_any_element();
            guard.prepaint_as_root(Point::default(), window.viewport_size().into(), window, cx);
            guard
        })
    })
}

impl Drop for LayerScope {
    fn drop(&mut self) {
        COLLECTING.replace(self.0.take());
    }
}

pub(crate) fn defer_layer(
    surface: AnyElement,
    source: &GlobalElementId,
    bounds: Bounds<Pixels>,
    offset: Point<Pixels>,
    priority: usize,
    window: &mut Window,
    cx: &mut App,
) -> LayerArea {
    defer_focused_layer(surface, source, bounds, offset, priority, None, window, cx)
}

pub(crate) fn defer_focused_layer(
    surface: AnyElement,
    source: &GlobalElementId,
    bounds: Bounds<Pixels>,
    offset: Point<Pixels>,
    priority: usize,
    focus: Option<LayerFocus>,
    window: &mut Window,
    cx: &mut App,
) -> LayerArea {
    let area = LayerArea::default();
    Layer {
        surface,
        source: source.to_vec(),
        bounds: Some(bounds),
        portal_children: None,
        offset,
        text: None,
        theme: None,
        layout_scope: None,
        virtualization_scope: None,
        priority,
        area: area.clone(),
        focus,
        guards: None,
        children: Vec::new(),
    }
    .enqueue(window, cx);
    area
}

impl Layer {
    fn enqueue(mut self, window: &mut Window, cx: &mut App) {
        self.theme = capture_theme_scope(cx);
        self.layout_scope = capture_layout_scope(cx);
        self.virtualization_scope = capture_virtualization_scope();
        register_with_inline_owner(&self.area);
        let root = COLLECTING.with_borrow_mut(|collecting| {
            if let Some(collecting) = collecting {
                let children = &mut collecting.deferred;
                self.text = Some(inherited_text(window.text_style()));
                if let Some(index) = children
                    .iter()
                    .position(|child| child.source == self.source)
                {
                    children.remove(index);
                }
                children.push(self);
                None
            } else {
                Some(self)
            }
        });
        if let Some(root) = root {
            let priority = root.priority;
            let mut root = root.into_any_element();
            root.request_layout(window, cx);
            window.defer_draw(root, Point::default(), priority);
        }
    }

    fn prepaint_tree(&mut self, parent_depth: usize, window: &mut Window, cx: &mut App) {
        let Self {
            surface,
            source,
            bounds,
            portal_children,
            offset,
            text,
            theme,
            layout_scope,
            virtualization_scope,
            area,
            focus,
            guards,
            children,
            ..
        } = self;
        with_namespace(&source[parent_depth..], window, |window| {
            let pass = LayerScope::begin();
            window.with_text_style(text.clone(), |window| {
                with_theme_scope(theme.clone(), cx, |cx| {
                    with_layout_scope(*layout_scope, cx, |cx| {
                        with_virtualization_scope(virtualization_scope.clone(), || {
                            let _offset = LayerElementOffset::enter(*offset);
                            surface.prepaint_at(*offset, window, cx);
                        });
                    });
                });
            });
            let LayerCollection {
                deferred: mut pending,
                inline,
            } = COLLECTING.take().unwrap();
            drop(pass);

            // GPUI permits one deferred pass, so child layers prepaint after their parent's clip unwinds.
            pending.sort_by_key(|child| child.priority);
            for child in &mut pending {
                child.prepaint_tree(source.len(), window, cx);
            }
            *area.0.borrow_mut() = LayerGeometry {
                bounds: *bounds,
                portal_children: portal_children.as_ref().map_or_else(Vec::new, |children| {
                    std::mem::take(&mut *children.borrow_mut())
                }),
                focus: focus.as_ref().map(|focus| focus.handle.clone()),
                children: pending
                    .iter()
                    .map(|child| child.area.clone())
                    .chain(inline)
                    .collect(),
            };
            *children = pending;

            *guards = prepaint_guards(focus.as_ref(), window, cx);
        });
    }

    fn paint_tree(&mut self, parent_depth: usize, window: &mut Window, cx: &mut App) {
        let Self {
            surface,
            source,
            text,
            theme,
            layout_scope,
            virtualization_scope,
            focus,
            guards,
            children,
            ..
        } = self;
        with_namespace(&source[parent_depth..], window, |window| {
            let group = focus
                .as_ref()
                .and_then(LayerFocus::stops)
                .map(|(_, group)| group);
            window.with_tab_group(group, |window| {
                if let Some([before, _]) = guards.as_mut() {
                    before.paint(window, cx);
                }
                window.with_text_style(text.clone(), |window| {
                    with_theme_scope(theme.clone(), cx, |cx| {
                        with_layout_scope(*layout_scope, cx, |cx| {
                            with_virtualization_scope(virtualization_scope.clone(), || {
                                surface.paint(window, cx);
                            });
                        });
                    });
                });
                for child in children {
                    child.paint_tree(source.len(), window, cx);
                }
                if let Some([_, after]) = guards.as_mut() {
                    after.paint(window, cx);
                }
            });
        });
    }
}

fn with_namespace<T>(
    path: &[ElementId],
    window: &mut Window,
    f: impl FnOnce(&mut Window) -> T,
) -> T {
    if let Some((id, rest)) = path.split_first() {
        window.with_element_namespace(id.clone(), |window| with_namespace(rest, window, f))
    } else {
        f(window)
    }
}

fn inherited_text(style: TextStyle) -> TextStyleRefinement {
    TextStyleRefinement {
        color: Some(style.color),
        font_family: Some(style.font_family),
        font_features: Some(style.font_features),
        font_fallbacks: style.font_fallbacks,
        font_size: Some(style.font_size),
        line_height: Some(style.line_height),
        font_weight: Some(style.font_weight),
        font_style: Some(style.font_style),
        background_color: style.background_color,
        underline: style.underline,
        strikethrough: style.strikethrough,
        white_space: Some(style.white_space),
        text_overflow: style.text_overflow,
        text_align: Some(style.text_align),
        line_clamp: style.line_clamp,
    }
}

impl IntoElement for Layer {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Layer {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (window.request_layout(Style::default(), [], cx), ())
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
        self.prepaint_tree(self.source.len(), window, cx);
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
        self.paint_tree(self.source.len(), window, cx);
    }
}

pub(crate) fn window_layer(
    id: impl Into<SharedString>,
    priority: usize,
    scope: Option<OverlayScope>,
    child: impl IntoElement,
) -> WindowLayer {
    WindowLayer {
        id: id.into(),
        priority,
        scope,
        children: vec![child.into_any_element()],
        container: None,
        portal_focus: None,
        portal_children: None,
        hidden: false,
    }
}

pub(super) fn portal_layer(
    id: SharedString,
    priority: usize,
    container: Bounds<Pixels>,
    focus: FocusHandle,
    children: Vec<AnyElement>,
) -> impl IntoElement {
    WindowLayer {
        id,
        priority,
        scope: None,
        children,
        container: Some(container),
        portal_focus: Some(focus),
        portal_children: Some(Rc::default()),
        hidden: false,
    }
}

pub(crate) struct WindowLayer {
    id: SharedString,
    priority: usize,
    scope: Option<OverlayScope>,
    children: Vec<AnyElement>,
    container: Option<Bounds<Pixels>>,
    portal_focus: Option<FocusHandle>,
    portal_children: Option<Rc<RefCell<Vec<Bounds<Pixels>>>>>,
    hidden: bool,
}

impl WindowLayer {
    pub(crate) fn hide(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    fn container_bounds(&self, window: &Window) -> Bounds<Pixels> {
        self.container
            .unwrap_or_else(|| super::viewport_bounds(window))
    }
}

impl IntoElement for WindowLayer {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for WindowLayer {
    type RequestLayoutState = (Option<AnyElement>, LayoutId);
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(ElementId::NamedInteger(
            self.id.clone(),
            u64::from(self.container.is_some()),
        ))
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let bounds = self.container_bounds(window);
        let mut surface = div()
            .w(bounds.size.width)
            .h(bounds.size.height)
            .children(std::mem::take(&mut self.children))
            .when_some(self.portal_focus.clone(), |surface, focus| {
                surface.track_focus(&focus)
            })
            .when_some(self.portal_children.clone(), |surface, geometry| {
                surface.on_children_prepainted(move |children, _, _| {
                    *geometry.borrow_mut() = children;
                })
            })
            .into_any_element();
        let layout = with_hidden_overlay(self.hidden, || surface.request_layout(window, cx));
        let mut style = Style::default();
        if self.container.is_some() {
            style.display = Display::None;
        }
        let placeholder = window.request_layout(style, [], cx);
        (placeholder, (Some(surface), layout))
    }

    fn prepaint(
        &mut self,
        source: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (surface, layout): &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.hidden {
            return;
        }
        let bounds = self.container_bounds(window);
        window.compute_layout(*layout, bounds.size.into(), cx);
        Layer {
            surface: surface.take().unwrap(),
            source: source.unwrap().to_vec(),
            bounds: self.container.is_none().then_some(bounds),
            portal_children: self.portal_children.clone(),
            offset: bounds.origin,
            text: None,
            theme: None,
            layout_scope: None,
            virtualization_scope: None,
            priority: self.priority,
            area: self
                .scope
                .as_ref()
                .map(|scope| scope.area.clone())
                .unwrap_or_default(),
            focus: self
                .scope
                .take()
                .map(|scope| LayerFocus {
                    handle: scope.surface,
                    guards: scope.guards,
                    tab_order: None,
                })
                .or_else(|| {
                    self.portal_focus.take().map(|handle| LayerFocus {
                        handle,
                        guards: None,
                        tab_order: None,
                    })
                }),
            guards: None,
            children: Vec::new(),
        }
        .enqueue(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px, size};

    #[test]
    fn hidden_overlay_scope_survives_nested_visible_layers() {
        assert!(!overlay_is_hidden());
        with_hidden_overlay(true, || {
            with_hidden_overlay(false, || assert!(overlay_is_hidden()));
            with_hidden_overlay(true, || assert!(overlay_is_hidden()));
            assert!(overlay_is_hidden());
        });
        assert!(!overlay_is_hidden());
    }

    #[test]
    fn nested_popup_extends_the_owners_hit_area_without_filling_the_gap() {
        let rect = |x| Bounds {
            origin: point(px(x), px(0.0)),
            size: size(px(15.0), px(15.0)),
        };
        let child = LayerArea(Rc::new(RefCell::new(LayerGeometry {
            bounds: Some(rect(30.0)),
            portal_children: Vec::new(),
            focus: None,
            children: Vec::new(),
        })));
        let parent = LayerArea(Rc::new(RefCell::new(LayerGeometry {
            bounds: Some(rect(0.0)),
            portal_children: Vec::new(),
            focus: None,
            children: vec![child],
        })));
        assert!(parent.contains(point(px(10.0), px(10.0))));
        assert!(parent.contains(point(px(40.0), px(10.0))));
        assert!(!parent.contains(point(px(20.0), px(10.0))));
    }

    #[test]
    fn portal_adds_only_its_child_bounds_to_the_owner_hit_area() {
        let child = LayerArea(Rc::new(RefCell::new(LayerGeometry {
            portal_children: vec![
                Bounds::new(point(px(10.0), px(10.0)), size(px(10.0), px(10.0))),
                Bounds::new(point(px(40.0), px(10.0)), size(px(10.0), px(10.0))),
            ],
            ..LayerGeometry::default()
        })));
        let parent = LayerArea(Rc::new(RefCell::new(LayerGeometry {
            children: vec![child],
            ..LayerGeometry::default()
        })));
        assert!(parent.contains(point(px(15.0), px(15.0))));
        assert!(parent.contains(point(px(45.0), px(15.0))));
        assert!(!parent.contains(point(px(30.0), px(15.0))));
        assert!(!parent.contains(point(px(0.0), px(0.0))));
    }
}
