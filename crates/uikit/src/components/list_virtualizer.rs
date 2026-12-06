use std::{cell::RefCell, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, ParentElement, Pixels, RenderOnce, StyleRefinement, Styled, Window, div,
};

use super::{ListVirtualization, SelectVirtualization};

/// The row kind passed to a ListVirtualizer size estimate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VirtualRowKind {
    /// A List item or Select option.
    Item,
    /// A section title or empty separator.
    Section,
}

/// Data available when estimating a List item, Select option, or section.
pub struct VirtualRow<'a> {
    /// The kind of row.
    pub kind: VirtualRowKind,
    /// The item or option key, if this row is selectable.
    pub key: Option<&'a str>,
    /// The visible title, if the component has one.
    pub title: Option<&'a str>,
    /// The item description, if supplied.
    pub description: Option<&'a str>,
}

type Estimate = Rc<dyn Fn(VirtualRow<'_>) -> Option<Pixels>>;

#[derive(Clone)]
pub(crate) struct VirtualizationScope {
    pub minimum: usize,
    pub overscan: usize,
    pub measure: bool,
    estimate: Option<Estimate>,
}

impl Default for VirtualizationScope {
    fn default() -> Self {
        Self {
            minimum: 0,
            overscan: 5,
            measure: true,
            estimate: None,
        }
    }
}

impl VirtualizationScope {
    pub fn estimate(&self, row: VirtualRow<'_>) -> Option<Pixels> {
        self.estimate.as_ref()?(row)
            .filter(|height| f32::from(*height).is_finite() && *height > Pixels::ZERO)
    }

    pub fn estimates_rows(&self) -> bool {
        self.estimate.is_some()
    }

    pub fn list(&self) -> ListVirtualization {
        ListVirtualization {
            min_items_count: self.minimum,
            overscan: self.overscan,
        }
    }

    pub fn select(&self) -> SelectVirtualization {
        SelectVirtualization {
            min_items_count: self.minimum,
            overscan: self.overscan,
        }
    }
}

thread_local! {
    static SCOPE: RefCell<Option<Rc<VirtualizationScope>>> = const { RefCell::new(None) };
}

pub(crate) fn capture_virtualization_scope() -> Option<Rc<VirtualizationScope>> {
    SCOPE.with_borrow(Clone::clone)
}

pub(crate) fn with_virtualization_scope<T>(
    scope: Option<Rc<VirtualizationScope>>,
    render: impl FnOnce() -> T,
) -> T {
    struct ScopeGuard(Option<Rc<VirtualizationScope>>);

    impl Drop for ScopeGuard {
        fn drop(&mut self) {
            SCOPE.replace(self.0.take());
        }
    }

    let _guard = ScopeGuard(SCOPE.replace(scope));
    render()
}

/// Applies Gravity UI's ListVirtualizer defaults to descendant Lists and Selects, including Gravity overlays.
/// A List needs a maximum height to render only the visible window.
#[derive(IntoElement)]
pub struct ListVirtualizer {
    minimum: Option<usize>,
    overscan: Option<usize>,
    measure: Option<bool>,
    estimate: Option<Estimate>,
    surface: Div,
}

impl ListVirtualizer {
    /// Virtualize descendant Lists and Selects unless they override the settings.
    pub fn new() -> Self {
        Self {
            minimum: None,
            overscan: None,
            measure: None,
            estimate: None,
            surface: div(),
        }
    }

    /// Set the minimum number of rows to virtualize. List counts section headers.
    /// Select counts the unfiltered options.
    pub fn min_items_count(mut self, minimum: usize) -> Self {
        self.minimum = Some(minimum);
        self
    }

    /// Set the number of additional rows to render at each edge.
    pub fn overscan(mut self, overscan: usize) -> Self {
        self.overscan = Some(overscan);
        self
    }

    /// Supply initial row heights in pixels. Return None to use the component's estimate.
    /// A row with an explicit height keeps that value.
    pub fn estimate_item_size(
        mut self,
        estimate: impl Fn(VirtualRow<'_>) -> Option<Pixels> + 'static,
    ) -> Self {
        self.estimate = Some(Rc::new(estimate));
        self
    }

    /// Measure custom List item heights as they render. Select uses its option heights.
    pub fn measure(mut self, measure: bool) -> Self {
        self.measure = Some(measure);
        self
    }
}

impl Default for ListVirtualizer {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for ListVirtualizer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.surface.extend(elements);
    }
}

impl Styled for ListVirtualizer {
    fn style(&mut self) -> &mut StyleRefinement {
        self.surface.style()
    }
}

impl RenderOnce for ListVirtualizer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let outer = capture_virtualization_scope().unwrap_or_default();
        Boundary {
            scope: Rc::new(VirtualizationScope {
                minimum: self.minimum.unwrap_or(outer.minimum),
                overscan: self.overscan.unwrap_or(outer.overscan),
                measure: self.measure.unwrap_or(outer.measure),
                estimate: self.estimate.or_else(|| outer.estimate.clone()),
            }),
            surface: self.surface.into_any_element(),
        }
    }
}

struct Boundary {
    scope: Rc<VirtualizationScope>,
    surface: AnyElement,
}

impl IntoElement for Boundary {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Boundary {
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
        (
            with_virtualization_scope(Some(self.scope.clone()), || {
                self.surface.request_layout(window, cx)
            }),
            (),
        )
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
        with_virtualization_scope(Some(self.scope.clone()), || {
            self.surface.prepaint(window, cx)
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
        with_virtualization_scope(Some(self.scope.clone()), || self.surface.paint(window, cx));
    }
}
