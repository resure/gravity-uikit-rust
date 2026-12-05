//! The Gravity icon set and the [`Icon`] element.
//!
//! Every icon of `@gravity-ui/icons` (MIT, v2.23) is embedded as an SVG asset. Icons are
//! single-colour and use `currentColor`, so they take their colour from the surrounding text
//! colour — exactly like the React components.
//!
//! GPUI's built-in `svg()` element only paints an SVG when the element itself has an explicit
//! text colour; it does not resolve `currentColor` from an ancestor `div`. [`Icon`] therefore
//! paints directly with [`Window::paint_svg`], resolving the inherited text colour from the
//! current text-style stack at paint time (and falling back to the theme's primary text colour).

use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId, IntoElement,
    LayoutId, Pixels, SharedString, Style, Window, px,
};

mod icons_generated {
    include!(concat!(env!("OUT_DIR"), "/icons_generated.rs"));
}

pub(crate) use icons_generated::ICON_FILES;
pub use icons_generated::IconName;

/// An icon from the Gravity UI icon set.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Icon, IconName};
/// # fn build() -> impl gpui::IntoElement {
/// Icon::new(IconName::ChevronDown)
/// # }
/// ```
///
/// The default size is 16×16 px, the size Gravity uses for body-size controls. Icons inherit
/// the surrounding text colour unless [`Icon::color`] is used.
#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    name: IconName,
    size: Pixels,
    color: Option<Hsla>,
}

impl Icon {
    /// An icon by name.
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            size: px(16.0),
            color: None,
        }
    }

    /// Sets the icon size; icons are square.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// 12×12 px — inline with `xs` controls.
    pub fn size_12(self) -> Self {
        self.size(px(12.0))
    }

    /// 14×14 px — inline with `s` controls.
    pub fn size_14(self) -> Self {
        self.size(px(14.0))
    }

    /// 16×16 px — the default.
    pub fn size_16(self) -> Self {
        self.size(px(16.0))
    }

    /// 20×20 px.
    pub fn size_20(self) -> Self {
        self.size(px(20.0))
    }

    /// 24×24 px.
    pub fn size_24(self) -> Self {
        self.size(px(24.0))
    }

    /// Overrides the inherited text colour.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// The icon name.
    pub fn name(&self) -> IconName {
        self.name
    }

    /// The icon size in pixels.
    pub fn icon_size(&self) -> Pixels {
        self.size
    }
}

impl From<IconName> for Icon {
    fn from(name: IconName) -> Self {
        Self::new(name)
    }
}

impl IntoElement for Icon {
    type Element = IconElement;

    fn into_element(self) -> Self::Element {
        IconElement {
            path: self.name.path().into(),
            size: self.size,
            color: self.color,
        }
    }
}

/// The painted SVG element behind [`Icon`].
///
/// It exists (instead of using GPUI's `svg()`) so the icon can inherit the surrounding text
/// colour, like a web `currentColor` SVG does.
pub struct IconElement {
    path: SharedString,
    size: Pixels,
    color: Option<Hsla>,
}

impl Element for IconElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = self.size.into();
        style.size.height = self.size.into();
        style.flex_shrink = 0.0;
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        use crate::theme::ActiveTheme as _;
        let color = self.color.unwrap_or_else(|| {
            let inherited = window.text_style().color;
            // `TextStyle` defaults to pure black when no ancestor set a colour; Gravity's primary
            // text colour is 85% black in the light theme (and near-white in the dark one), so a
            // pure black default means "nothing was inherited" and the theme fallback applies.
            if inherited == gpui::black() {
                cx.theme().color.text_primary.into()
            } else {
                inherited
            }
        });
        let _ = window.paint_svg(
            bounds,
            self.path.clone(),
            gpui::TransformationMatrix::default(),
            color,
            cx,
        );
    }
}

impl IntoElement for IconElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_set_is_complete_and_sorted() {
        assert!(IconName::ALL.len() > 800, "expected the full icon set");
        assert_eq!(IconName::ALL.len(), ICON_FILES.len());
        assert!(IconName::ALL.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn icon_names_round_trip() {
        for name in IconName::ALL {
            assert_eq!(IconName::from_name(name.name()), Some(name));
            assert_eq!(name.path(), format!("icons/{}.svg", name.name()).as_str());
        }
        assert_eq!(IconName::from_name("not-an-icon"), None);
    }
}
