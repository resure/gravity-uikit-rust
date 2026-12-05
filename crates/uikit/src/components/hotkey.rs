//! Gravity [`Hotkey`] — renders keyboard shortcuts as styled key groups.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `Hotkey/` (`Hotkey.tsx`, `Hotkey.scss`,
//! `definitions.ts`, `parse.ts`): shortcut strings such as `"mod+shift+s"` are parsed into key
//! groups, normalized per platform (`mod` is `Ctrl` on PC and `⌘` on Mac, `esc`/`escape`,
//! `return`/`enter`, arrow aliases, …), sorted modifier-first and rendered as `Ctrl + S` groups
//! separated by hard spaces.
//!
//! Visual tokens (`g-hotkey`): `padding: 1px 5px`, `border-radius: --g-border-radius-xs`,
//! `body-1` typography, `view_light` = `text-primary` on `base-generic`, `view_dark` =
//! `text-light-complementary` on `base-contrast-light-simple-hover`; the `+` separators use
//! `text-hint` / `text-light-hint`.
//!
//! # Deviations from the web component
//!
//! * Gravity detects the platform in the browser (`navigator.platform`); here
//!   [`HotkeyPlatform::current`] uses the compiled target OS, and the `platform` builder setter
//!   allows overriding it (the gallery shows both).
//! * The web component renders inline `<kbd>` elements with nested text runs; GPUI has no inline
//!   layout, so a row of small boxes is used. Their glyphs and the hard spaces between keys are
//!   identical to the web version.
//! * `title`/`aria-label` DOM props have no GPUI equivalent.

use gpui::{App, Hsla, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px};

use crate::theme::{ActiveTheme, Theme};
use crate::typography::{TextStyled, TextVariant};

/// The keyboard layout a [`Hotkey`] is rendered for (Gravity `platform`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HotkeyPlatform {
    /// Windows/Linux layout (`Ctrl`, `Alt`, `Shift`, …).
    Pc,
    /// macOS layout (`⌘`, `⌥`, `⇧`, `⌃`, …).
    Mac,
}

impl HotkeyPlatform {
    /// The platform of the running desktop: [`HotkeyPlatform::Mac`] on macOS, PC elsewhere.
    pub fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Mac
        } else {
            Self::Pc
        }
    }

    /// The Gravity CSS/name form, e.g. `"mac"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pc => "pc",
            Self::Mac => "mac",
        }
    }

    /// Normalizes one raw key name to its canonical id (`mod` → `ctrl`/`command`, `esc` →
    /// `escape`, `return` → `enter` on PC, …). Unknown keys are lower-cased and kept as-is.
    fn normalize(self, raw: &str) -> String {
        let raw = raw.to_lowercase();
        let normalized = match self {
            Self::Pc => match raw.as_str() {
                "arrowup" => "up",
                "arrowdown" => "down",
                "arrowleft" => "left",
                "arrowright" => "right",
                "esc" => "escape",
                "return" => "enter",
                "mod" => "ctrl",
                "control" => "ctrl",
                "opt" | "option" => "alt",
                "cmd" | "command" => "ctrl",
                _ => return raw,
            },
            Self::Mac => match raw.as_str() {
                "arrowup" => "up",
                "arrowdown" => "down",
                "arrowleft" => "left",
                "arrowright" => "right",
                "esc" => "escape",
                "enter" => "return",
                "mod" => "command",
                "ctrl" => "control",
                "alt" | "opt" => "option",
                "cmd" => "command",
                _ => return raw,
            },
        };
        normalized.to_string()
    }

    /// The Gravity display name of a canonical key id, if it has one.
    fn display_name(self, id: &str) -> Option<&'static str> {
        match self {
            Self::Pc => match id {
                "up" => Some("↑"),
                "down" => Some("↓"),
                "left" => Some("←"),
                "right" => Some("→"),
                "escape" => Some("Esc"),
                "plus" => Some("＋"),
                "minus" => Some("－"),
                "enter" => Some("Enter"),
                "ctrl" => Some("Ctrl"),
                "alt" => Some("Alt"),
                "shift" => Some("Shift"),
                "tab" => Some("Tab"),
                "backspace" => Some("Backspace"),
                _ => None,
            },
            Self::Mac => match id {
                "up" => Some("▲"),
                "down" => Some("▼"),
                "left" => Some("◀"),
                "right" => Some("▶"),
                "escape" => Some("esc"),
                "plus" => Some("＋"),
                "minus" => Some("－"),
                "return" => Some("⏎"),
                "command" => Some("⌘"),
                "option" => Some("⌥"),
                "control" => Some("⌃"),
                "shift" => Some("⇧"),
                "backspace" => Some("⌫"),
                "tab" => Some("⇥"),
                _ => None,
            },
        }
    }

    /// Gravity's modifier priority: modifiers are sorted high-to-low before regular keys
    /// (`ctrl` > `alt` > `shift` on PC, `control` > `option` > `shift` > `command` on Mac).
    fn priority(self, id: &str) -> u32 {
        match self {
            Self::Pc => match id {
                "ctrl" => 400,
                "alt" => 300,
                "shift" => 200,
                _ => 0,
            },
            Self::Mac => match id {
                "control" => 400,
                "option" => 300,
                "shift" => 200,
                "command" => 100,
                _ => 0,
            },
        }
    }
}

impl Default for HotkeyPlatform {
    fn default() -> Self {
        Self::current()
    }
}

/// Fallback display name, matching Gravity's `capitalize` from `es-toolkit`: the first
/// character is upper-cased and the rest lower-cased (`"f4"` → `"F4"`, `"["` → `"["`).
fn capitalize(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
        None => String::new(),
    }
}

/// Parses a Gravity hotkey string into the displayed key groups.
///
/// Groups are separated by whitespace (`"mod+a mod+c"` → two groups); keys inside a group are
/// separated by `+`. Modifiers are moved to the front in Gravity's priority order, duplicates
/// (by normalized id) are dropped and every key is replaced by its display name.
///
/// ```
/// # use gravity_uikit::{HotkeyPlatform, parse_hotkeys};
/// let groups: Vec<Vec<String>> = parse_hotkeys("mod+shift+s", HotkeyPlatform::Pc)
///     .into_iter()
///     .map(|group| group.into_iter().map(|key| key.to_string()).collect())
///     .collect();
/// assert_eq!(groups, vec![vec!["Ctrl".to_string(), "Shift".to_string(), "S".to_string()]]);
/// ```
pub fn parse_hotkeys(value: &str, platform: HotkeyPlatform) -> Vec<Vec<SharedString>> {
    value
        .split_whitespace()
        .map(|group| {
            let mut keys: Vec<(String, u32)> = group
                .split('+')
                .filter(|key| !key.is_empty())
                .map(|raw| {
                    let id = platform.normalize(raw);
                    let priority = platform.priority(&id);
                    (id, priority)
                })
                .collect();
            // Stable sort: modifiers first (high priority), original order for the rest.
            keys.sort_by(|left, right| right.1.cmp(&left.1));
            let mut seen: Vec<String> = Vec::with_capacity(keys.len());
            keys.into_iter()
                .filter(|(id, _)| {
                    if seen.contains(id) {
                        false
                    } else {
                        seen.push(id.clone());
                        true
                    }
                })
                .map(|(id, _)| {
                    let display = platform
                        .display_name(&id)
                        .map(str::to_string)
                        .unwrap_or_else(|| capitalize(&id));
                    SharedString::from(display)
                })
                .collect::<Vec<_>>()
        })
        .filter(|group: &Vec<SharedString>| !group.is_empty())
        .collect()
}

/// The colour scheme of a [`Hotkey`] (Gravity `view`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HotkeyView {
    /// For light backgrounds: `text-primary` on `base-generic`. The default.
    #[default]
    Light,
    /// For dark backgrounds: `text-light-complementary` on `base-contrast-light-simple-hover`.
    Dark,
}

impl HotkeyView {
    /// The Gravity CSS modifier name, e.g. `"light"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// `(text colour, background colour, separator colour)` for this view.
    fn colors(self, theme: &Theme) -> (Hsla, Hsla, Hsla) {
        let color = &theme.color;
        match self {
            Self::Light => (
                color.text_primary.into(),
                color.base_generic.into(),
                color.text_hint.into(),
            ),
            Self::Dark => (
                color.text_light_complementary.into(),
                color.base_contrast_light_simple_hover.into(),
                color.text_light_hint.into(),
            ),
        }
    }
}

/// A keyboard shortcut rendered as key groups, e.g. `Ctrl + S`.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Hotkey, HotkeyView};
/// # fn build() -> impl gpui::IntoElement {
/// Hotkey::new("mod+shift+s").view(HotkeyView::Light)
/// # }
/// ```
#[derive(IntoElement)]
pub struct Hotkey {
    value: SharedString,
    view: HotkeyView,
    platform: HotkeyPlatform,
}

impl Hotkey {
    /// A hotkey for the current platform, rendered in the light view.
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            view: HotkeyView::Light,
            platform: HotkeyPlatform::current(),
        }
    }

    /// The colour scheme (Gravity `view`, default `light`).
    pub fn view(mut self, view: HotkeyView) -> Self {
        self.view = view;
        self
    }

    /// The platform layout to render (Gravity `platform`, default = current OS).
    pub fn platform(mut self, platform: HotkeyPlatform) -> Self {
        self.platform = platform;
        self
    }

    /// The parsed key groups, e.g. `[["Ctrl", "S"]]`. See [`parse_hotkeys`].
    pub fn parse(&self) -> Vec<Vec<SharedString>> {
        parse_hotkeys(&self.value, self.platform)
    }
}

impl RenderOnce for Hotkey {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let groups = parse_hotkeys(&self.value, self.platform);
        if groups.is_empty() {
            return div().into_any_element();
        }

        let (text_color, background, separator_color) = self.view.colors(theme);
        let mut root = div()
            .flex()
            .flex_row()
            .items_center()
            .flex_shrink_0()
            .px(px(5.0))
            .py(px(1.0))
            .rounded(theme.radius.xs)
            .text_variant(TextVariant::Body1, theme)
            .text_color(text_color)
            .bg(background);

        let mut has_groups = false;
        for group in groups {
            if has_groups {
                // Gravity separates groups with a no-break space.
                root = root.child(div().child("\u{00a0}"));
            }
            has_groups = true;
            for (index, key) in group.into_iter().enumerate() {
                if index > 0 {
                    // Gravity wraps the `+` in narrow no-break spaces and tints it hint.
                    root = root.child(
                        div()
                            .text_color(separator_color)
                            .child("\u{202f}+\u{202f}"),
                    );
                }
                root = root.child(div().child(key));
            }
        }
        root.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(value: &str, platform: HotkeyPlatform) -> Vec<Vec<String>> {
        parse_hotkeys(value, platform)
            .into_iter()
            .map(|group| group.into_iter().map(|key| key.to_string()).collect())
            .collect()
    }

    fn strings(groups: Vec<Vec<&str>>) -> Vec<Vec<String>> {
        groups
            .into_iter()
            .map(|group| group.into_iter().map(str::to_string).collect())
            .collect()
    }

    #[test]
    fn parses_pc_shortcuts() {
        assert_eq!(
            parse("mod+a mod+c mod+v", HotkeyPlatform::Pc),
            strings(vec![
                vec!["Ctrl", "A"],
                vec!["Ctrl", "C"],
                vec!["Ctrl", "V"],
            ])
        );
        assert_eq!(
            parse("mod+alt+shift", HotkeyPlatform::Pc),
            strings(vec![vec!["Ctrl", "Alt", "Shift"]])
        );
        assert_eq!(
            parse("alt+tab", HotkeyPlatform::Pc),
            strings(vec![vec!["Alt", "Tab"]])
        );
        assert_eq!(
            parse("escape", HotkeyPlatform::Pc),
            strings(vec![vec!["Esc"]])
        );
        assert_eq!(
            parse("mod+plus mod+minus", HotkeyPlatform::Pc),
            strings(vec![vec!["Ctrl", "＋"], vec!["Ctrl", "－"]])
        );
        assert_eq!(
            parse("return", HotkeyPlatform::Pc),
            strings(vec![vec!["Enter"]])
        );
        assert_eq!(
            parse("alt+s+alt+s", HotkeyPlatform::Pc),
            strings(vec![vec!["Alt", "S"]])
        );
        assert_eq!(parse("foo", HotkeyPlatform::Pc), strings(vec![vec!["Foo"]]));
        assert!(parse("   ", HotkeyPlatform::Pc).is_empty());
    }

    #[test]
    fn parses_mac_shortcuts() {
        assert_eq!(
            parse("mod+a", HotkeyPlatform::Mac),
            strings(vec![vec!["⌘", "A"]])
        );
        assert_eq!(
            parse("mod+alt+shift", HotkeyPlatform::Mac),
            strings(vec![vec!["⌥", "⇧", "⌘"]])
        );
        assert_eq!(
            parse("mod+shift+s", HotkeyPlatform::Mac),
            strings(vec![vec!["⇧", "⌘", "S"]])
        );
        assert_eq!(
            parse("alt+tab", HotkeyPlatform::Mac),
            strings(vec![vec!["⌥", "⇥"]])
        );
        assert_eq!(
            parse("escape", HotkeyPlatform::Mac),
            strings(vec![vec!["esc"]])
        );
        assert_eq!(
            parse("enter", HotkeyPlatform::Mac),
            strings(vec![vec!["⏎"]])
        );
        assert_eq!(
            parse("control+space", HotkeyPlatform::Mac),
            strings(vec![vec!["⌃", "Space"]])
        );
        assert_eq!(
            parse("mod+up mod+right", HotkeyPlatform::Mac),
            strings(vec![vec!["⌘", "▲"], vec!["⌘", "▶"]])
        );
        assert_eq!(
            parse("command+option+control+shift", HotkeyPlatform::Mac),
            strings(vec![vec!["⌃", "⌥", "⇧", "⌘"]])
        );
    }

    #[test]
    fn view_names_match_gravity() {
        assert_eq!(HotkeyView::Light.name(), "light");
        assert_eq!(HotkeyView::Dark.name(), "dark");
        assert_eq!(HotkeyPlatform::Pc.name(), "pc");
        assert_eq!(HotkeyPlatform::Mac.name(), "mac");
    }
}
