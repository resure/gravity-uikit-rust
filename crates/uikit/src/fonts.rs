//! Bundled Inter font faces.
//!
//! Gravity UI's font stack (`--g-font-family-sans`) starts with **Inter**, served in the browser
//! build from Google Fonts. Desktop applications cannot rely on a web font being installed, so
//! the library embeds the same family (Inter v4.1, SIL OFL 1.1 — see
//! `assets/fonts/LICENSE.txt`) and registers it with GPUI before the first window opens.
//!
//! Weights 400/500/600/700 and their italics are embedded because Gravity uses regular (400) for
//! body text and semibold (600) for headers, accents and button labels, while applications may
//! want medium/bold for their own content. The monospace stack falls back to the system font
//! (`Menlo` on macOS, `Consolas` on Windows, `Ubuntu Mono`/`DejaVu Sans Mono` on Linux), which
//! GPUI resolves through the platform font collection.

use std::borrow::Cow;

use gpui::App;

/// Inter Regular (400, upright).
static REGULAR: &[u8] = include_bytes!("../../../assets/fonts/Inter-Regular.ttf");
/// Inter Italic (400, italic).
static ITALIC: &[u8] = include_bytes!("../../../assets/fonts/Inter-Italic.ttf");
/// Inter Medium (500, upright).
static MEDIUM: &[u8] = include_bytes!("../../../assets/fonts/Inter-Medium.ttf");
/// Inter Medium Italic (500, italic).
static MEDIUM_ITALIC: &[u8] = include_bytes!("../../../assets/fonts/Inter-MediumItalic.ttf");
/// Inter SemiBold (600, upright).
static SEMI_BOLD: &[u8] = include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf");
/// Inter SemiBold Italic (600, italic).
static SEMI_BOLD_ITALIC: &[u8] = include_bytes!("../../../assets/fonts/Inter-SemiBoldItalic.ttf");
/// Inter Bold (700, upright).
static BOLD: &[u8] = include_bytes!("../../../assets/fonts/Inter-Bold.ttf");
/// Inter Bold Italic (700, italic).
static BOLD_ITALIC: &[u8] = include_bytes!("../../../assets/fonts/Inter-BoldItalic.ttf");

/// Every embedded font face.
static FACES: [&[u8]; 8] = [
    REGULAR,
    ITALIC,
    MEDIUM,
    MEDIUM_ITALIC,
    SEMI_BOLD,
    SEMI_BOLD_ITALIC,
    BOLD,
    BOLD_ITALIC,
];

/// Register the embedded Inter faces with GPUI's text system.
///
/// Called by [`crate::init`]. Registering twice is harmless.
pub fn load(cx: &mut App) {
    let fonts: Vec<Cow<'static, [u8]>> = FACES.iter().map(|face| Cow::Borrowed(*face)).collect();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("gravity-uikit: could not register the bundled Inter fonts: {error}");
    }
}
