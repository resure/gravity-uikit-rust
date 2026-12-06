use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

use gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, Global, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, ParentElement, Pixels, RenderOnce, SharedString, StyleRefinement,
    Styled, Window, div,
};

use super::{Breakpoint, LayoutBreakpoints, LayoutSpacing, Responsive, layout_breakpoints};
use crate::theme::spacing::X1;

#[derive(Default)]
struct LayoutScope(Option<LayoutSettings>);

#[derive(Clone, Copy, Default, PartialEq)]
struct ContainerSpacing {
    gutter: Option<LayoutSpacing>,
    row_gap: Option<LayoutSpacing>,
}

impl ContainerSpacing {
    fn with_override(self, other: Self) -> Self {
        Self {
            gutter: other.gutter.or(self.gutter),
            row_gap: other.row_gap.or(self.row_gap),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct LayoutSettings {
    pub breakpoints: LayoutBreakpoints,
    pub spacing_base: Pixels,
    container: ContainerSpacing,
    container_media: Responsive<ContainerSpacing>,
}

impl Default for LayoutSettings {
    fn default() -> Self {
        Self {
            breakpoints: LayoutBreakpoints::default(),
            spacing_base: X1,
            container: ContainerSpacing {
                gutter: Some(LayoutSpacing::units(3.0)),
                row_gap: None,
            },
            container_media: Responsive::default().at(
                Breakpoint::L,
                ContainerSpacing {
                    gutter: Some(LayoutSpacing::units(5.0)),
                    row_gap: None,
                },
            ),
        }
    }
}

impl LayoutSettings {
    fn container_at(&self, breakpoint: Breakpoint) -> ContainerSpacing {
        self.container.with_override(
            self.container_media
                .resolve(breakpoint)
                .copied()
                .unwrap_or_default(),
        )
    }
}

pub(super) fn container_spacing(
    cx: &App,
    breakpoint: Breakpoint,
) -> (Option<LayoutSpacing>, Option<LayoutSpacing>) {
    let spacing = capture_layout_scope(cx)
        .unwrap_or_default()
        .container_at(breakpoint);
    (spacing.gutter, spacing.row_gap)
}

impl Global for LayoutScope {}

pub(crate) fn capture_layout_scope(cx: &App) -> Option<LayoutSettings> {
    cx.try_global::<LayoutScope>()?.0
}

pub(crate) fn with_layout_scope<T>(
    scope: Option<LayoutSettings>,
    cx: &mut App,
    render: impl FnOnce(&mut App) -> T,
) -> T {
    let previous = capture_layout_scope(cx);
    if previous == scope {
        return render(cx);
    }
    cx.default_global::<LayoutScope>().0 = scope;
    let result = catch_unwind(AssertUnwindSafe(|| render(cx)));
    cx.global_mut::<LayoutScope>().0 = previous;
    result.unwrap_or_else(|error| resume_unwind(error))
}

/// Provides viewport breakpoints, spacing, and responsive Container defaults to a subtree.
#[derive(IntoElement)]
pub struct LayoutProvider {
    breakpoints: [Option<u16>; 7],
    spacing_base: Option<Pixels>,
    container: ContainerSpacing,
    container_media: Responsive<ContainerSpacing>,
    id: Option<ElementId>,
    surface: Div,
}

impl LayoutProvider {
    pub fn new() -> Self {
        Self {
            breakpoints: [None; 7],
            spacing_base: None,
            container: ContainerSpacing::default(),
            container_media: Responsive::default(),
            id: None,
            surface: div(),
        }
    }

    /// Replace the inherited breakpoint table.
    pub fn breakpoints(mut self, value: LayoutBreakpoints) -> Self {
        self.breakpoints = value.0.map(Some);
        self
    }

    /// Override one minimum viewport width and inherit the other thresholds.
    pub fn breakpoint(mut self, breakpoint: Breakpoint, minimum: u16) -> Self {
        self.breakpoints[breakpoint as usize] = Some(minimum);
        self
    }

    /// Override Gravity's spacing base for token-based layout values in this subtree.
    pub fn spacing_base(mut self, base: impl Into<Pixels>) -> Self {
        self.spacing_base = Some(base.into());
        self
    }

    /// Override the base gutter on responsive Containers.
    pub fn container_gutter(mut self, gutter: impl Into<LayoutSpacing>) -> Self {
        self.container.gutter = Some(gutter.into());
        self
    }

    /// Override the gutter on responsive Containers at a viewport breakpoint.
    pub fn container_gutter_at(
        mut self,
        breakpoint: Breakpoint,
        gutter: impl Into<LayoutSpacing>,
    ) -> Self {
        self.container_media.0[breakpoint as usize]
            .get_or_insert_default()
            .gutter = Some(gutter.into());
        self
    }

    /// Set the base gap between adjacent Rows in responsive Containers.
    pub fn container_row_gap(mut self, gap: impl Into<LayoutSpacing>) -> Self {
        self.container.row_gap = Some(gap.into());
        self
    }

    /// Override the gap between adjacent Rows in responsive Containers at a viewport breakpoint.
    pub fn container_row_gap_at(
        mut self,
        breakpoint: Breakpoint,
        gap: impl Into<LayoutSpacing>,
    ) -> Self {
        self.container_media.0[breakpoint as usize]
            .get_or_insert_default()
            .row_gap = Some(gap.into());
        self
    }

    /// Namespace descendant state and refresh cached views when the layout changes.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(ElementId::Name(id.into()));
        self
    }
}

impl Default for LayoutProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for LayoutProvider {
    fn style(&mut self) -> &mut StyleRefinement {
        self.surface.style()
    }
}

impl ParentElement for LayoutProvider {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.surface.extend(elements);
    }
}

impl RenderOnce for LayoutProvider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let inherited = capture_layout_scope(cx).unwrap_or_default();
        let breakpoints = layout_breakpoints(cx);
        let settings = LayoutSettings {
            breakpoints: LayoutBreakpoints(std::array::from_fn(|i| {
                self.breakpoints[i].unwrap_or(breakpoints.0[i])
            })),
            spacing_base: self.spacing_base.unwrap_or(inherited.spacing_base),
            container: inherited.container.with_override(self.container),
            container_media: Responsive(std::array::from_fn(|i| {
                match (inherited.container_media.0[i], self.container_media.0[i]) {
                    (Some(parent), Some(local)) => Some(parent.with_override(local)),
                    (parent, local) => local.or(parent),
                }
            })),
        };
        ProviderBoundary {
            id: self.id,
            settings,
            surface: self.surface.into_any_element(),
        }
    }
}

struct ProviderBoundary {
    id: Option<ElementId>,
    settings: LayoutSettings,
    surface: AnyElement,
}

impl IntoElement for ProviderBoundary {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for ProviderBoundary {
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
            let layout = (
                self.settings,
                self.settings.breakpoints.at(window.viewport_size().width),
            );
            window.with_element_state(id, |previous: Option<_>, window| {
                if previous.is_some_and(|previous| previous != layout) {
                    window.defer(cx, |window, _| window.refresh());
                }
                ((), layout)
            });
        }
        let layout = with_layout_scope(Some(self.settings), cx, |cx| {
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
        with_layout_scope(Some(self.settings), cx, |cx| {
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
        with_layout_scope(Some(self.settings), cx, |cx| {
            self.surface.paint(window, cx);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_container_media_overrides_its_base_properties() {
        let base_gap = LayoutSpacing::units(1.0);
        let medium_gap = LayoutSpacing::units(2.0);
        let mut settings = LayoutSettings::default();
        settings.container.row_gap = Some(base_gap);
        settings.container_media = settings.container_media.at(
            Breakpoint::M,
            ContainerSpacing {
                row_gap: Some(medium_gap),
                ..Default::default()
            },
        );

        assert_eq!(
            settings.container_at(Breakpoint::M).row_gap,
            Some(medium_gap)
        );
        assert_eq!(settings.container_at(Breakpoint::L).row_gap, Some(base_gap));
        assert_eq!(
            settings.container_at(Breakpoint::L).gutter,
            Some(LayoutSpacing::units(5.0))
        );
    }
}
