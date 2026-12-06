use std::{cell::Cell, rc::Rc};

use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, DefiniteLength, Div, Element, ElementId,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels,
    StyleRefinement, Window, point,
};

pub(super) fn mirror_grid(
    grid: Div,
    style: &StyleRefinement,
    children: impl IntoIterator<Item = AnyElement>,
) -> AnyElement {
    let axis = Rc::new(Cell::new(Pixels::ZERO));
    let grid = grid.children(children.into_iter().map(|child| InlineMirror {
        child,
        axis: axis.clone(),
        insets: None,
    }));
    InlineMirror {
        child: grid.into_any_element(),
        axis,
        insets: Some(GridInsets {
            padding_left: style.padding.left,
            padding_right: style.padding.right,
            border_left: style.border_widths.left,
            border_right: style.border_widths.right,
        }),
    }
    .into_any_element()
}

struct GridInsets {
    padding_left: Option<DefiniteLength>,
    padding_right: Option<DefiniteLength>,
    border_left: Option<AbsoluteLength>,
    border_right: Option<AbsoluteLength>,
}

impl GridInsets {
    fn inline_sum(&self, bounds: Bounds<Pixels>, rem: Pixels) -> Pixels {
        let padding = |length: Option<DefiniteLength>| {
            length.map_or(Pixels::ZERO, |length| {
                length.to_pixels(bounds.size.width.into(), rem)
            })
        };
        let border = |length: Option<AbsoluteLength>| {
            length.map_or(Pixels::ZERO, |length| length.to_pixels(rem))
        };
        bounds.left() + bounds.right() + padding(self.padding_left) + border(self.border_left)
            - padding(self.padding_right)
            - border(self.border_right)
    }
}

struct InlineMirror {
    child: AnyElement,
    axis: Rc<Cell<Pixels>>,
    insets: Option<GridInsets>,
}

impl IntoElement for InlineMirror {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for InlineMirror {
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
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(insets) = &self.insets {
            self.axis.set(insets.inline_sum(bounds, window.rem_size()));
            self.child.prepaint(window, cx);
        } else {
            let offset = self.axis.get() - bounds.left() - bounds.right();
            window.with_element_offset(point(offset, Pixels::ZERO), |window| {
                self.child.prepaint(window, cx);
            });
        }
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
        self.child.paint(window, cx);
    }
}
