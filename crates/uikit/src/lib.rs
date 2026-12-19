//! # Gravity UI for GPUI
//!
//! A Rust desktop component library that mirrors the look, feel and behaviour of
//! [Gravity UI](https://gravity-ui.com) (`@gravity-ui/uikit` v8.3.0) as closely as GPUI allows.
//!
//! ## Quick start
//!
//! ```no_run
//! use gpui::{App, TaskExt, Bounds, WindowBounds, WindowOptions, prelude::*};
//! use gravity_uikit::{Button, ButtonView, ThemeMode, Text, prelude::*};
//!
//! struct App1;
//!
//! impl gpui::Render for App1 {
//!     fn render(
//!         &mut self,
//!         _window: &mut gpui::Window,
//!         _cx: &mut gpui::Context<App1>,
//!     ) -> impl gpui::IntoElement {
//!         gpui::div()
//!             .p_4()
//!             .child(Text::new("Hello, Gravity"))
//!             .child(Button::new("action").label("Action").view(ButtonView::Action))
//!     }
//! }
//!
//! let application = gpui_platform::application().with_assets(gravity_uikit::Assets);
//! application.run(|cx: &mut App| {
//!     gravity_uikit::init(cx);
//!     let bounds = Bounds::centered(None, gpui::size(gpui::px(900.0), gpui::px(600.0)), cx);
//!     cx.open_window(
//!         WindowOptions {
//!             window_bounds: Some(WindowBounds::Windowed(bounds)),
//!             ..Default::default()
//!         },
//!         |_window, cx| cx.new(|_cx| App1),
//!     )
//!     .detach_and_log_err(cx);
//!     cx.activate(true);
//! });
//! ```
//!
//! ## Design parity
//!
//! Colours, typography, radii and spacing are generated 1:1 from Gravity's design tokens
//! (see [`theme`] and `scripts/generate_theme.py`). Components follow the original SCSS for
//! sizes, paddings, states and interactions. Icons are the complete `@gravity-ui/icons` set and
//! the UI font is the same Inter family the web components use.

pub mod assets;
pub mod components;
pub mod fonts;
pub mod icons;
mod selectable_text;
pub mod styling;
pub mod theme;
pub mod typography;

pub use assets::Assets;
pub use components::*;
pub use icons::{Icon, IconName};
pub use styling::{RoundCorners, StyledExt, h_flex, v_flex};
pub use theme::{ActiveTheme, Direction, Theme, ThemeMode, ThemeProvider};
pub use typography::{Text, TextColor, TextStyled, TextVariant, TextWhiteSpace, TextWordBreak};

/// Library version, mirroring the Gravity UI release the port tracks.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The Gravity UI version these components are ported from.
pub const GRAVITY_UI_VERSION: &str = "8.3.0";

/// Install the library: registers the bundled Inter font faces and sets the default (light)
/// Gravity theme.
///
/// Call this once inside `Application::run`, before opening windows. To follow the OS
/// appearance, pass the mode you want or use [`theme::follow_system_appearance`] from the
/// window-creation callback.
pub fn init(cx: &mut gpui::App) {
    init_with_mode(cx, ThemeMode::Light);
}

/// Like [`init`], with an explicit initial theme mode.
pub fn init_with_mode(cx: &mut gpui::App, mode: ThemeMode) {
    fonts::load(cx);
    if cx.try_global::<Theme>().is_none() {
        Theme::init(cx, mode);
    }
}

/// Commonly used imports.
///
/// ```no_run
/// use gravity_uikit::prelude::*;
/// ```
pub mod prelude {
    pub use gpui::prelude::*;
    pub use gpui::{px, size};

    pub use crate::icons::{Icon, IconName};
    pub use crate::styling::{RoundCorners as _, StyledExt as _, h_flex, v_flex};
    pub use crate::theme::ActiveTheme as _;
    pub use crate::theme::{Direction, Theme, ThemeMode, ThemeProvider};
    pub use crate::typography::{
        Text, TextColor, TextStyled as _, TextVariant, TextWhiteSpace, TextWordBreak,
    };
    pub use crate::{
        Breakpoint, Col, Container, Flex, Grid, GridAreas, GridAutoFlow, GridItemAlignment,
        GridTrack, GridTrackBreadth, GridTrackMax, LayoutBox, LayoutBreakpoints, LayoutProvider,
        LayoutSpacing, Responsive, Row,
    };
    pub use crate::{
        Button, ButtonPin, ButtonSize, ButtonView, ButtonWidth, ScrollAxes, ScrollContainer,
    };
}
