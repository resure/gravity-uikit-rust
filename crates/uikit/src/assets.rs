//! Embedded assets: the Gravity icon set.
//!
//! GPUI resolves `svg("…")` paths through the asset source installed with
//! `Application::new().with_assets(gravity_uikit::Assets)`. Everything is compiled into the
//! binary, so applications built with this library have no runtime asset dependencies.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

use crate::icons::ICON_FILES;

/// The asset source of the Gravity UI library.
///
/// ```no_run
/// # use gpui::Application;
/// let application = Application::new().with_assets(gravity_uikit::Assets);
/// # application.run(|_| {});
/// ```
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(name) = path.strip_prefix("icons/") {
            if let Some(name) = name.strip_suffix(".svg") {
                if let Ok(index) =
                    ICON_FILES.binary_search_by_key(&name, |(candidate, _)| candidate)
                {
                    return Ok(Some(Cow::Borrowed(ICON_FILES[index].1)));
                }
            }
        }
        Ok(None)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        if path == "icons" || path == "icons/" {
            Ok(ICON_FILES
                .iter()
                .map(|(name, _)| SharedString::from(format!("{name}.svg")))
                .collect())
        } else {
            Ok(Vec::new())
        }
    }
}
