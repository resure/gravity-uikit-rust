//! The Gravity icon set and the [`Icon`] element.
//!
//! Every icon of `@gravity-ui/icons` (MIT, v2.23) is embedded as an SVG asset. Icons are
//! single-colour and use `currentColor`, so they take their colour from the element's text
//! colour — exactly like the React components.

use gpui::{Hsla, IntoElement, Pixels, RenderOnce, SharedString, Styled, Window, px, svg};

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
#[derive(Clone, Debug, PartialEq, IntoElement)]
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

impl RenderOnce for Icon {
    fn render(self, _window: &mut Window, _cx: &mut gpui::App) -> impl IntoElement {
        let path: SharedString = self.name.path().into();
        let svg = svg().path(path).size(self.size).flex_shrink_0();
        match self.color {
            Some(color) => svg.text_color(color),
            None => svg,
        }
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
