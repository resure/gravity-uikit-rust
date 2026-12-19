use std::{
    collections::HashMap,
    fs,
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
    sync::LazyLock,
};

use super::{Gallery, theme_control};
use gpui::{
    Context, Entity, FontWeight, Hsla, IntoElement, PathPromptOptions, Pixels, Rgba, Styled, Task,
    Window, prelude::*, px,
};
use gravity_uikit::theme::ACCENT_WEIGHTS;
use gravity_uikit::{
    ActiveTheme, Button, ButtonBorderStyle, ButtonSize, ButtonView, Dialog, DialogMaxWidth,
    IconName, MODAL_MARGIN, TOASTER_WIDTH, Text, TextArea, TextInputState, TextVariant, Theme,
    ThemeMode, Tooltip, h_flex,
    styling::CornerRadii,
    theme::{FontFamily, ViewportLength, spacing},
    v_flex,
};
use regex::Regex;
use serde_json::Value;

const MODES: [ThemeMode; 4] = [
    ThemeMode::Light,
    ThemeMode::Dark,
    ThemeMode::LightHighContrast,
    ThemeMode::DarkHighContrast,
];

const DEFAULT_CSS: &str = include_str!("../../../assets/gravity/theme-default.generated.css");
const HIGH_CONTRAST_CSS: &str = include_str!("../../../assets/gravity/theme-hc.generated.css");

type Declarations = HashMap<String, String>;
type Rules = HashMap<Option<ThemeMode>, Declarations>;

static COMMENTS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)/\*.*?\*/").unwrap());
static BLOCKS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|[;}])\s*(?P<selector>\.g-root(?:_theme_(?:light|dark)(?:-hc)?)?)\s*\{(?P<body>[^{}]*)").unwrap()
});
static BUILTIN: LazyLock<Rules> = LazyLock::new(|| {
    let mut rules = css_rules(DEFAULT_CSS);
    rules.extend(css_rules(HIGH_CONTRAST_CSS));
    let mut weights = ACCENT_WEIGHTS;
    let common = rules.entry(None).or_default();
    let defaults = Theme::light();
    common.extend(
        [
            ("--g-spacing-base", spacing::X1),
            ("--g-scrollbar-width", defaults.scrollbar_width),
            ("--g-popup-border-radius", defaults.popup.border_radius),
            ("--g-popup-border-width", defaults.popup.border_width),
            ("--g-modal-margin", defaults.modal.margin),
            ("--g-modal-border-radius", defaults.modal.border_radius),
            ("--g-toaster-width", TOASTER_WIDTH),
            ("--g-toaster-item-padding", defaults.toaster.item_padding),
            ("--g-toaster-item-gap", defaults.toaster.item_gap),
        ]
        .map(|(key, value)| (key.into(), format!("{}px", f32::from(value)))),
    );
    common.extend([
        (
            "--g-popup-background-color".into(),
            "var(--g-color-base-float)".into(),
        ),
        (
            "--g-popup-border-color".into(),
            "var(--g-color-line-generic-solid)".into(),
        ),
    ]);
    common.extend(weights.all_mut().map(|(group, weight)| {
        (
            format!("--g-text-{group}-accent-font-weight"),
            weight.0.to_string(),
        )
    }));
    rules
});

pub(super) struct ImportedTheme([Theme; 4]);

impl ImportedTheme {
    pub(super) fn parse(source: &str, installed_fonts: &[String]) -> Result<Self, String> {
        let source = source.trim_matches(|ch: char| ch.is_whitespace() || ch == '\u{feff}');
        let rules = if source.starts_with('{') {
            json_rules(source)?
        } else {
            css_rules(source)
        };
        let mut themes = MODES.map(Theme::mode);
        let mut applied = false;
        for theme in &mut themes {
            let overrides = for_mode(&rules, theme.mode);
            let mut declarations = for_mode(&BUILTIN, theme.mode);
            declarations.extend(overrides.clone());
            applied |= apply_colors(theme, &overrides, &declarations)?;
            applied |= apply_fonts(theme, &overrides, &declarations, installed_fonts)?;
            applied |= apply_layout(theme, &overrides, &declarations)?;
        }
        if !applied {
            return Err("No supported Gravity theme tokens were found.".to_owned());
        }
        Ok(Self(themes))
    }

    pub(super) fn theme(&self, mode: ThemeMode) -> Theme {
        let index = MODES.iter().position(|entry| *entry == mode).unwrap();
        self.0[index].clone()
    }
}

const SANS_TOKEN: &str = "--g-font-family-sans";
const MONO_TOKEN: &str = "--g-font-family-monospace";

fn apply_fonts(
    theme: &mut Theme,
    overrides: &Declarations,
    declarations: &Declarations,
    installed_fonts: &[String],
) -> Result<bool, String> {
    let mut applied = false;
    for (key, family) in [
        (SANS_TOKEN, FontFamily::Sans),
        (MONO_TOKEN, FontFamily::Mono),
    ] {
        if !overrides.contains_key(key) {
            continue;
        }
        let stack = resolve_declaration(key, declarations)
            .ok_or_else(|| format!("Invalid font reference for {key}."))?;
        if let Some(name) = first_installed_font(stack, installed_fonts) {
            theme.set_font_family(family, name.to_owned());
        }
        applied = true;
    }
    for variant in [
        TextVariant::Body1,
        TextVariant::Caption1,
        TextVariant::Subheader1,
        TextVariant::Header1,
        TextVariant::Display1,
        TextVariant::Code1,
    ] {
        let group = variant.font_group();
        let key = format!("--g-text-{group}-font-family");
        if !overrides.contains_key(&key) {
            continue;
        }
        let (source, stack) = resolve_token(&key, declarations)
            .ok_or_else(|| format!("Invalid font reference for {key}."))?;
        match source {
            SANS_TOKEN | MONO_TOKEN => {
                let family = if source == SANS_TOKEN {
                    FontFamily::Sans
                } else {
                    FontFamily::Mono
                };
                for (name, text) in theme.typography.all_mut() {
                    if text_group(name) == group {
                        text.font_family = family;
                    }
                }
            }
            _ => {
                if let Some(name) = first_installed_font(stack, installed_fonts) {
                    theme.set_text_font_family(variant, name.to_owned());
                }
            }
        };
        applied = true;
    }
    Ok(applied)
}

fn first_installed_font<'a>(stack: &str, installed_fonts: &'a [String]) -> Option<&'a str> {
    let installed = |name: &str| {
        installed_fonts
            .iter()
            .find(|font| font.eq_ignore_ascii_case(name))
            .map(String::as_str)
    };
    stack.split(',').find_map(|name| {
        let name = name.trim().trim_matches(['\'', '"']);
        let alternatives: &[&str] = match name.to_ascii_lowercase().as_str() {
            "sans-serif" => &["Arial", "Liberation Sans", "DejaVu Sans", "Inter"],
            "system-ui" | "ui-sans-serif" => &["Segoe UI", "Helvetica Neue", "Inter"],
            "serif" | "ui-serif" => &["Times New Roman", "Liberation Serif", "DejaVu Serif"],
            "monospace" | "ui-monospace" => &["Menlo", "Consolas", "DejaVu Sans Mono"],
            _ => return installed(name),
        };
        alternatives.iter().find_map(|name| installed(name))
    })
}

fn text_group(variant: &str) -> &str {
    variant.split_once('-').unwrap().0
}

fn apply_colors(
    theme: &mut Theme,
    overrides: &Declarations,
    declarations: &Declarations,
) -> Result<bool, String> {
    let supported = theme.color.all();
    let has_palette = supported
        .iter()
        .any(|(key, _)| overrides.contains_key(*key));
    let popup_colors = [
        ("--g-popup-background-color", &mut theme.popup.background),
        ("--g-popup-border-color", &mut theme.popup.border_color),
    ];
    let mut component_colors = Vec::from(
        [
            ("--g-button-background-color", &mut theme.button.background),
            (
                "--g-button-background-color-hover",
                &mut theme.button.background_hover,
            ),
            ("--g-button-text-color", &mut theme.button.text),
            ("--g-button-text-color-hover", &mut theme.button.text_hover),
            ("--g-button-border-color", &mut theme.button.border_color),
            (
                "--g-button-focus-outline-color",
                &mut theme.button.focus_color,
            ),
        ]
        .map(|(key, slot)| (key.to_owned(), slot)),
    );
    for (prefix, style) in [
        ("--g-text-input", &mut theme.text_input),
        ("--g-text-area", &mut theme.text_area),
    ] {
        component_colors.extend(
            [
                ("text-color", &mut style.text),
                ("placeholder-color", &mut style.placeholder),
                ("background-color", &mut style.background),
                ("border-color", &mut style.border),
                ("border-color-hover", &mut style.border_hover),
                ("border-color-active", &mut style.border_active),
                ("focus-outline-color", &mut style.focus_outline),
            ]
            .map(|(suffix, slot)| (format!("{prefix}-{suffix}"), slot)),
        );
        if prefix == "--g-text-input" {
            component_colors.push(("--g-text-input-label-color".into(), &mut style.label));
        }
    }
    if !has_palette
        && !popup_colors
            .iter()
            .any(|(key, _)| overrides.contains_key(*key))
        && !component_colors
            .iter()
            .any(|(key, _)| overrides.contains_key(key))
    {
        return Ok(false);
    }
    let defaults: HashMap<_, _> = supported.into_iter().collect();
    let resolver = TokenResolver {
        declarations,
        color_defaults: Some(&defaults),
    };
    let color_for = |key| {
        match resolver.resolve(key, 128) {
            Ok(TokenValue::Css(source, value)) => parse_color(value).ok_or(source),
            Ok(TokenValue::DefaultColor(value)) => Ok(value),
            Err(TokenError::Missing(source) | TokenError::Invalid(source)) => Err(source),
        }
        .map_err(|source| format!("Invalid color or reference for {source}."))
    };
    if has_palette {
        for ((key, _), (_, color)) in supported.into_iter().zip(theme.color.all_mut()) {
            *color = color_for(key)?;
        }
        theme.shadows = gravity_uikit::theme::Shadows::new(&theme.color);
    }
    for (key, slot) in popup_colors {
        if overrides.contains_key(key) {
            *slot = Some(color_for(key)?);
        }
    }
    for (key, slot) in &mut component_colors {
        if overrides.contains_key(key) {
            **slot = Some(color_for(key)?.into());
        }
    }
    Ok(true)
}

fn apply_layout(
    theme: &mut Theme,
    overrides: &Declarations,
    declarations: &Declarations,
) -> Result<bool, String> {
    let mut applied = false;
    let lengths = TokenResolver {
        declarations,
        color_defaults: None,
    };
    for (key, slot) in [
        ("--g-scrollbar-width", &mut theme.scrollbar_width),
        ("--g-popup-border-radius", &mut theme.popup.border_radius),
        ("--g-popup-border-width", &mut theme.popup.border_width),
        ("--g-modal-margin", &mut theme.modal.margin),
        ("--g-modal-border-radius", &mut theme.modal.border_radius),
        ("--g-toaster-item-padding", &mut theme.toaster.item_padding),
        ("--g-toaster-item-gap", &mut theme.toaster.item_gap),
    ] {
        applied |= assign_token(
            key,
            slot,
            |value| lengths.length(value)?.pixels(),
            overrides,
            declarations,
        )?;
    }
    for (key, slot) in [
        ("--g-modal-width", &mut theme.modal.width),
        ("--g-modal-min-width", &mut theme.modal.min_width),
        ("--g-modal-max-width", &mut theme.modal.max_width),
        ("--g-modal-height", &mut theme.modal.height),
        ("--g-modal-min-height", &mut theme.modal.min_height),
        ("--g-modal-max-height", &mut theme.modal.max_height),
        ("--g-toaster-width", &mut theme.toaster.width),
    ] {
        applied |= assign_token(
            key,
            slot,
            |value| lengths.length(value)?.viewport_length().map(Some),
            overrides,
            declarations,
        )?;
    }
    for (key, slot) in [
        ("--g-help-mark-size", &mut theme.help_mark_size),
        ("--g-button-height", &mut theme.button.height),
        ("--g-button-padding", &mut theme.button.padding),
        ("--g-button-font-size", &mut theme.button.font_size),
        ("--g-button-icon-offset", &mut theme.button.icon_offset),
        ("--g-button-border-width", &mut theme.button.border_width),
        (
            "--g-button-focus-outline-width",
            &mut theme.button.focus_width,
        ),
    ] {
        applied |= assign_token(
            key,
            slot,
            |value| lengths.length(value)?.pixels().map(Some),
            overrides,
            declarations,
        )?;
    }
    applied |= assign_token(
        "--g-button-focus-outline-offset",
        &mut theme.button.focus_offset,
        |value| lengths.length(value)?.signed_pixels().map(Some),
        overrides,
        declarations,
    )?;
    for (key, slot) in [
        ("--g-button-border-style", &mut theme.button.border_style),
        (
            "--g-button-focus-outline-style",
            &mut theme.button.focus_style,
        ),
    ] {
        applied |= assign_token(
            key,
            slot,
            |value| {
                Some(Some(match value {
                    "none" | "hidden" => ButtonBorderStyle::None,
                    "solid" => ButtonBorderStyle::Solid,
                    "dotted" => ButtonBorderStyle::Dotted,
                    "dashed" => ButtonBorderStyle::Dashed,
                    _ => return None,
                }))
            },
            overrides,
            declarations,
        )?;
    }
    applied |= assign_token(
        "--g-button-border-radius",
        &mut theme.button.corners,
        |value| lengths.corners(value).map(Some),
        overrides,
        declarations,
    )?;
    for (prefix, style) in [
        ("--g-text-input", &mut theme.text_input),
        ("--g-text-area", &mut theme.text_area),
    ] {
        applied |= assign_token(
            &format!("{prefix}-border-width"),
            &mut style.border_width,
            |value| lengths.length(value)?.pixels().map(Some),
            overrides,
            declarations,
        )?;
        applied |= assign_token(
            &format!("{prefix}-border-radius"),
            &mut style.corners,
            |value| lengths.corners(value).map(Some),
            overrides,
            declarations,
        )?;
    }
    let radius = &mut theme.radius;
    for (name, slot) in [
        ("xs", &mut radius.xs),
        ("s", &mut radius.s),
        ("m", &mut radius.m),
        ("l", &mut radius.l),
        ("xl", &mut radius.xl),
    ] {
        applied |= assign_token(
            &format!("--g-border-radius-{name}"),
            slot,
            |value| lengths.length(value)?.pixels(),
            overrides,
            declarations,
        )?;
    }
    for (name, text) in theme.typography.all_mut() {
        let group = text_group(name);
        applied |= assign_token(
            &format!("--g-text-{name}-font-size"),
            &mut text.font_size,
            |value| {
                lengths
                    .length(value)?
                    .pixels()
                    .filter(|size| *size > Pixels::ZERO)
            },
            overrides,
            declarations,
        )?;
        let font_size = text.font_size;
        applied |= assign_token(
            &format!("--g-text-{name}-line-height"),
            &mut text.line_height,
            |value| {
                let length = lengths.length(value)?;
                let height = match length {
                    Length::Number(value) => font_size * value,
                    Length::Dimension(_) => length.pixels()?,
                };
                (height > Pixels::ZERO && f32::from(height).is_finite()).then_some(height)
            },
            overrides,
            declarations,
        )?;
        applied |= assign_token(
            &format!("--g-text-{group}-font-weight"),
            &mut text.font_weight,
            parse_weight,
            overrides,
            declarations,
        )?;
    }
    for (group, weight) in theme.accent_weights.all_mut() {
        applied |= assign_token(
            &format!("--g-text-{group}-accent-font-weight"),
            weight,
            parse_weight,
            overrides,
            declarations,
        )?;
    }
    Ok(applied)
}

fn assign_token<T>(
    key: &str,
    slot: &mut T,
    parse: impl FnOnce(&str) -> Option<T>,
    overrides: &Declarations,
    declarations: &Declarations,
) -> Result<bool, String> {
    if !overrides.contains_key(key) {
        return Ok(false);
    }
    *slot = resolve_declaration(key, declarations)
        .and_then(parse)
        .ok_or_else(|| format!("Invalid value or reference for {key}."))?;
    Ok(true)
}

enum TokenValue<'a> {
    Css(&'a str, &'a str),
    DefaultColor(Rgba),
}

enum TokenError<'a> {
    Missing(&'a str),
    Invalid(&'a str),
}

struct TokenResolver<'a> {
    declarations: &'a Declarations,
    color_defaults: Option<&'a HashMap<&'static str, Rgba>>,
}

impl<'a> TokenResolver<'a> {
    fn corners(&self, value: &'a str) -> Option<CornerRadii> {
        let mut parser = LengthParser {
            rest: value,
            resolver: self,
            budget: &mut 4096,
        };
        let mut values = Vec::with_capacity(4);
        loop {
            values.push(parser.term(64, false)?.pixels()?);
            if parser.rest.trim().is_empty() {
                break;
            }
            if values.len() == 4 || parser.rest.len() == parser.rest.trim_start().len() {
                return None;
            }
        }
        let [top_left, top_right, bottom_right, bottom_left] = match values.as_slice() {
            [a] => [a, a, a, a],
            [a, b] => [a, b, a, b],
            [a, b, c] => [a, b, c, b],
            [a, b, c, d] => [a, b, c, d],
            _ => return None,
        };
        Some(CornerRadii {
            top_left: *top_left,
            top_right: *top_right,
            bottom_right: *bottom_right,
            bottom_left: *bottom_left,
        })
    }

    fn length(&self, value: &'a str) -> Option<Length> {
        LengthParser {
            rest: value,
            resolver: self,
            budget: &mut 4096,
        }
        .whole_value(64)
    }

    fn resolve(&self, key: &'a str, remaining: usize) -> Result<TokenValue<'a>, TokenError<'a>> {
        if let Some(value) = self.declarations.get(key) {
            return self.resolve_value(key, value, remaining);
        }
        self.color_defaults
            .and_then(|defaults| defaults.get(key).copied())
            .map(TokenValue::DefaultColor)
            .ok_or(TokenError::Missing(key))
    }

    fn resolve_value(
        &self,
        key: &'a str,
        value: &'a str,
        remaining: usize,
    ) -> Result<TokenValue<'a>, TokenError<'a>> {
        let Some(reference) = value.strip_prefix("var(") else {
            return Ok(TokenValue::Css(key, value));
        };
        let body = reference
            .strip_suffix(')')
            .ok_or(TokenError::Invalid(key))?;
        let (target, fallback) = body
            .split_once(',')
            .map_or((body, None), |(target, fallback)| {
                (target, Some(fallback.trim()))
            });
        let target = target.trim();
        if remaining == 0
            || !target.starts_with("--")
            || target.contains(['(', ')'])
            || target.chars().any(char::is_whitespace)
        {
            return Err(TokenError::Invalid(key));
        }
        match (self.resolve(target, remaining - 1), fallback) {
            (Err(TokenError::Missing(_)), Some(fallback)) => {
                self.resolve_value(key, fallback, remaining - 1)
            }
            (resolved, _) => resolved,
        }
    }
}

fn resolve_declaration<'a>(key: &'a str, declarations: &'a Declarations) -> Option<&'a str> {
    resolve_token(key, declarations).map(|(_, value)| value)
}

fn resolve_token<'a>(key: &'a str, declarations: &'a Declarations) -> Option<(&'a str, &'a str)> {
    let resolver = TokenResolver {
        declarations,
        color_defaults: None,
    };
    if let Ok(TokenValue::Css(source, value)) = resolver.resolve(key, 128) {
        Some((source, value))
    } else {
        None
    }
}

fn positive_number(value: &str) -> Option<f32> {
    let value = value.parse::<f32>().ok()?;
    (value.is_finite() && value >= 0.0).then_some(value)
}

enum Length {
    Dimension(ViewportLength),
    Number(f32),
}

impl Length {
    fn pixels(self) -> Option<Pixels> {
        self.signed_pixels()
            .filter(|pixels| *pixels >= Pixels::ZERO)
    }

    fn signed_pixels(self) -> Option<Pixels> {
        match self {
            Self::Dimension(length) if is_absolute(length) => Some(length.pixels),
            Self::Number(value) if value == 0.0 => Some(Pixels::ZERO),
            _ => None,
        }
    }

    fn viewport_length(self) -> Option<ViewportLength> {
        match self {
            Self::Dimension(length) if !is_absolute(length) || length.pixels >= Pixels::ZERO => {
                Some(length)
            }
            Self::Number(value) if value == 0.0 => Some(ViewportLength::default()),
            _ => None,
        }
    }

    fn combine(self, operator: char, right: Self) -> Option<Self> {
        use Length::{Dimension, Number};
        let number = match (operator, self, right) {
            ('+', Number(a), Number(b)) => a + b,
            ('-', Number(a), Number(b)) => a - b,
            ('*', Number(a), Number(b)) => a * b,
            ('/', Number(a), Number(b)) => a / b,
            ('/', Dimension(a), Dimension(b)) if is_absolute(a) && is_absolute(b) => {
                f32::from(a.pixels) / f32::from(b.pixels)
            }
            ('+', Dimension(a), Dimension(b)) => return Self::offset(a, b, 1.0),
            ('-', Dimension(a), Dimension(b)) => return Self::offset(a, b, -1.0),
            ('*', Dimension(length), Number(scale)) | ('*', Number(scale), Dimension(length)) => {
                return Self::offset(ViewportLength::default(), length, scale);
            }
            ('/', Dimension(length), Number(divisor)) => {
                return Self::offset(ViewportLength::default(), length, divisor.recip());
            }
            _ => return None,
        };
        number.is_finite().then_some(Number(number))
    }

    fn offset(base: ViewportLength, delta: ViewportLength, scale: f32) -> Option<Self> {
        let length = ViewportLength {
            pixels: base.pixels + delta.pixels * scale,
            available_fraction: base.available_fraction + delta.available_fraction * scale,
            viewport_width_fraction: base.viewport_width_fraction
                + delta.viewport_width_fraction * scale,
            viewport_height_fraction: base.viewport_height_fraction
                + delta.viewport_height_fraction * scale,
        };
        [
            f32::from(length.pixels),
            length.available_fraction,
            length.viewport_width_fraction,
            length.viewport_height_fraction,
        ]
        .into_iter()
        .all(f32::is_finite)
        .then_some(Self::Dimension(length))
    }
}

fn is_absolute(length: ViewportLength) -> bool {
    length.available_fraction == 0.0
        && length.viewport_width_fraction == 0.0
        && length.viewport_height_fraction == 0.0
}

static LENGTH_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[+-]?(?:[0-9]*\.[0-9]+|[0-9]+)(?:[eE][+-]?[0-9]+)?").unwrap());

struct LengthParser<'a, 'r> {
    rest: &'a str,
    resolver: &'r TokenResolver<'a>,
    budget: &'r mut usize,
}

impl LengthParser<'_, '_> {
    fn whole_value(&mut self, depth: usize) -> Option<Length> {
        let value = self.term(depth, false)?;
        self.rest.trim().is_empty().then_some(value)
    }

    fn expression(&mut self, depth: usize, min_precedence: u8) -> Option<Length> {
        let mut left = self.term(depth, true)?;
        loop {
            let rest = self.rest.trim_start();
            let (operator, precedence) = match rest.chars().next() {
                Some(operator @ ('+' | '-')) => (operator, 1),
                Some(operator @ ('*' | '/')) => (operator, 2),
                _ => return Some(left),
            };
            if precedence < min_precedence {
                return Some(left);
            }
            let right = &rest[1..];
            if precedence == 1
                && (rest.len() == self.rest.len() || right.len() == right.trim_start().len())
            {
                return None;
            }
            self.rest = right;
            left = left.combine(operator, self.expression(depth, precedence + 1)?)?;
        }
    }

    fn term(&mut self, depth: usize, in_calc: bool) -> Option<Length> {
        let depth = depth.checked_sub(1)?;
        *self.budget = self.budget.checked_sub(1)?;
        self.rest = self.rest.trim_start();
        let group = if in_calc {
            self.rest.strip_prefix('(')
        } else {
            None
        };
        if let Some(body) = group.or_else(|| self.rest.strip_prefix("calc(")) {
            self.rest = body;
            let value = self.expression(depth, 1)?;
            self.rest = self.rest.trim_start().strip_prefix(')')?;
            return Some(value);
        }
        if self.rest.starts_with("var(") {
            let mut nesting = 1;
            let end = self.rest[4..].char_indices().find_map(|(index, ch)| {
                match ch {
                    '(' => nesting += 1,
                    ')' => nesting -= 1,
                    _ => {}
                }
                (nesting == 0).then_some(index + 5)
            })?;
            let (reference, following) = self.rest.split_at(end);
            self.rest = following;
            let TokenValue::Css(_, value) = self
                .resolver
                .resolve_value(reference, reference, 128)
                .ok()?
            else {
                return None;
            };
            return LengthParser {
                rest: value,
                resolver: self.resolver,
                budget: self.budget,
            }
            .whole_value(depth);
        }
        let number = LENGTH_NUMBER.find(self.rest)?.as_str();
        let value = number
            .parse::<f32>()
            .ok()
            .filter(|value| value.is_finite())?;
        self.rest = &self.rest[number.len()..];
        let suffix = self
            .rest
            .trim_start_matches(|ch: char| ch.is_ascii_alphabetic() || ch == '%');
        let unit = &self.rest[..self.rest.len() - suffix.len()];
        self.rest = suffix;
        let mut length = ViewportLength::default();
        match unit {
            "" => return Some(Length::Number(value)),
            "px" => length.pixels = px(value),
            "%" => length.available_fraction = value / 100.0,
            "vw" | "svw" | "lvw" | "dvw" => length.viewport_width_fraction = value / 100.0,
            "vh" | "svh" | "lvh" | "dvh" => length.viewport_height_fraction = value / 100.0,
            _ => return None,
        }
        Some(Length::Dimension(length))
    }
}

fn parse_weight(value: &str) -> Option<FontWeight> {
    match value {
        "normal" => Some(FontWeight::NORMAL),
        "bold" => Some(FontWeight::BOLD),
        _ => positive_number(value)
            .filter(|weight| (1.0..=1000.0).contains(weight))
            .map(FontWeight),
    }
}

fn for_mode(rules: &Rules, mode: ThemeMode) -> Declarations {
    let regular = if mode.is_dark() {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    let mut declarations = Declarations::new();
    for key in [None, Some(regular), Some(mode)] {
        if let Some(block) = rules.get(&key) {
            declarations.extend(block.clone());
        }
    }
    declarations
}

fn mode_key(key: &str) -> Option<ThemeMode> {
    match key {
        "light" => Some(ThemeMode::Light),
        "dark" => Some(ThemeMode::Dark),
        "light-hc" => Some(ThemeMode::LightHighContrast),
        "dark-hc" => Some(ThemeMode::DarkHighContrast),
        _ => None,
    }
}

fn css_rules(source: &str) -> Rules {
    let source = COMMENTS.replace_all(source, "");
    let mut rules = Rules::new();
    for block in BLOCKS.captures_iter(&source) {
        let mode = block["selector"]
            .strip_prefix(".g-root_theme_")
            .and_then(mode_key);
        let rule = rules.entry(mode).or_default();
        for declaration in block["body"].split(';') {
            if let Some((key, value)) = declaration.split_once(':') {
                let key = key.trim();
                if key.starts_with("--") {
                    let value = value.trim().trim_end_matches("!important").trim_end();
                    rule.insert(key.to_owned(), value.to_owned());
                }
            }
        }
    }
    rules
}

fn json_rules(source: &str) -> Result<Rules, String> {
    let tokens: HashMap<String, Value> =
        serde_json::from_str(source).map_err(|error| format!("Invalid theme JSON. {error}"))?;
    let mut rules = Rules::new();
    for (key, token) in tokens {
        if !key.starts_with("--") {
            continue;
        }
        let mut insert = |mode, entry: &Value| {
            let color = if let Some(reference) = entry.get("ref").and_then(Value::as_str) {
                Some(format!("var({reference})"))
            } else {
                entry
                    .get("value")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
            };
            if let Some(color) = color {
                rules.entry(mode).or_default().insert(key.clone(), color);
            }
        };
        insert(None, &token);
        for name in ["light", "dark", "light-hc", "dark-hc"] {
            if let Some(entry) = token.get(name) {
                insert(mode_key(name), entry);
            }
        }
    }
    Ok(rules)
}

fn parse_color(value: &str) -> Option<Rgba> {
    if value.starts_with('#') {
        return Rgba::try_from(value).ok();
    }
    if value.eq_ignore_ascii_case("transparent") {
        return Some(Rgba::default());
    }
    let (function, rest) = value.split_once('(')?;
    let rgb = function.eq_ignore_ascii_case("rgb") || function.eq_ignore_ascii_case("rgba");
    let hsl = function.eq_ignore_ascii_case("hsl") || function.eq_ignore_ascii_case("hsla");
    if !rgb && !hsl {
        return None;
    }
    let body = rest.strip_suffix(')')?;
    let mut channels = body
        .split(|c: char| c == ',' || c == '/' || c.is_ascii_whitespace())
        .filter(|c| !c.is_empty());
    let channel = |value: &str, scale: f32| {
        let (value, scale) = value
            .strip_suffix('%')
            .map_or((value, scale), |value| (value, 100.0));
        let value = value.parse::<f32>().ok()?;
        value.is_finite().then(|| (value / scale).clamp(0.0, 1.0))
    };
    let first = channels.next()?;
    let second = channels.next()?;
    let third = channels.next()?;
    let a = match channels.next() {
        Some(alpha) => channel(alpha, 1.0)?,
        None => 1.0,
    };
    if channels.next().is_some() {
        return None;
    }
    if hsl {
        let (hue, scale) = [
            ("turn", 1.0),
            ("grad", 400.0),
            ("rad", std::f32::consts::TAU),
            ("deg", 360.0),
        ]
        .into_iter()
        .find_map(|(unit, scale)| first.strip_suffix(unit).map(|hue| (hue, scale)))
        .unwrap_or((first, 360.0));
        let hue = hue.parse::<f32>().ok().filter(|hue| hue.is_finite())?;
        return Some(
            Hsla {
                h: (hue / scale).rem_euclid(1.0),
                s: channel(second.strip_suffix('%')?, 100.0)?,
                l: channel(third.strip_suffix('%')?, 100.0)?,
                a,
            }
            .into(),
        );
    }
    Some(Rgba {
        r: channel(first, 255.0)?,
        g: channel(second, 255.0)?,
        b: channel(third, 255.0)?,
        a,
    })
}

fn saved_theme_path(bare: bool) -> Option<PathBuf> {
    if bare {
        return None;
    }
    let directory = std::env::var_os("GRAVITY_GALLERY_CONFIG_DIR")
        .filter(|directory| !directory.is_empty())
        .map(PathBuf::from)
        .or_else(|| dirs::config_dir().map(|directory| directory.join("gravity-uikit-gallery")))?;
    Some(directory.join("imported-theme"))
}

fn load_saved_theme(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(source) => Ok(Some(source)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn save_theme(path: &Path, source: &str) -> io::Result<()> {
    let directory = path.parent().unwrap();
    fs::create_dir_all(directory)?;
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    file.write_all(source.as_bytes())?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    Ok(())
}

fn clear_saved_theme(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

struct SavedTheme {
    source: String,
    theme: Result<ImportedTheme, String>,
}

pub(super) struct ThemeEditor {
    source: Entity<TextInputState>,
    saved: Result<Option<SavedTheme>, String>,
    storage_path: Option<PathBuf>,
    error: Option<String>,
    pub(super) open: bool,
    file_selection: Option<Task<()>>,
}

impl ThemeEditor {
    pub(super) fn new(bare: bool, cx: &mut Context<Gallery>) -> Self {
        let storage_path = saved_theme_path(bare);
        let saved = storage_path
            .as_deref()
            .map_or(Ok(None), load_saved_theme)
            .map_err(|error| format!("Could not load the saved theme. {error}"))
            .map(|source| {
                source.map(|source| SavedTheme {
                    theme: ImportedTheme::parse(&source, &cx.text_system().all_font_names()),
                    source,
                })
            });
        Self {
            source: cx.new(TextInputState::empty),
            saved,
            storage_path,
            error: None,
            open: false,
            file_selection: None,
        }
    }

    pub(super) fn preview(&self, builtin: &Theme) -> Theme {
        self.applied_theme()
            .map_or_else(|| builtin.clone(), |theme| theme.theme(builtin.mode))
    }

    fn applied_theme(&self) -> Option<&ImportedTheme> {
        self.saved.as_ref().ok()?.as_ref()?.theme.as_ref().ok()
    }

    fn has_saved_source(&self) -> bool {
        !matches!(self.saved, Ok(None))
    }

    fn open(&mut self, cx: &mut Context<Gallery>) {
        let (source, error) = match &self.saved {
            Ok(Some(saved)) => (saved.source.as_str(), saved.theme.as_ref().err().cloned()),
            Ok(None) => ("", None),
            Err(error) => ("", Some(error.clone())),
        };
        self.source
            .update(cx, |input, cx| input.set_value(source, cx));
        self.error = error;
        self.open = true;
        cx.notify();
    }

    fn apply(&mut self, cx: &mut Context<Gallery>) {
        let source = self.source.read(cx).value().to_owned();
        let result =
            ImportedTheme::parse(&source, &cx.text_system().all_font_names()).and_then(|theme| {
                if let Some(path) = &self.storage_path {
                    save_theme(path, &source)
                        .map_err(|error| format!("Could not save the imported theme. {error}"))?;
                }
                Ok(theme)
            });
        match result {
            Ok(theme) => {
                self.saved = Ok(Some(SavedTheme {
                    source,
                    theme: Ok(theme),
                }));
                self.close(cx);
            }
            Err(error) => {
                self.error = Some(error);
                cx.notify();
            }
        }
    }

    fn reset(&mut self, cx: &mut Context<Gallery>) {
        if let Some(path) = &self.storage_path
            && let Err(error) = clear_saved_theme(path)
        {
            self.error = Some(format!("Could not reset the saved theme. {error}"));
            cx.notify();
            return;
        }
        self.saved = Ok(None);
        self.close(cx);
    }

    fn close(&mut self, cx: &mut Context<Gallery>) {
        self.file_selection = None;
        self.open = false;
        cx.notify();
    }

    fn open_file(&mut self, cx: &mut Context<Gallery>) {
        if self.file_selection.is_some() {
            return;
        }
        let selection = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Open theme".into()),
        });
        self.file_selection = Some(cx.spawn(async move |gallery, cx| {
            let result = match selection.await {
                Ok(Ok(Some(paths))) => {
                    if let Some(path) = paths.into_iter().next() {
                        Some(
                            cx.background_executor()
                                .spawn(async move { read_export(&path) })
                                .await,
                        )
                    } else {
                        None
                    }
                }
                Ok(Err(error)) => Some(Err(format!("Could not open the theme picker. {error}"))),
                _ => None,
            };
            let _ = gallery.update(cx, |gallery, cx| {
                gallery.theme_editor.file_selection = None;
                if let Some(result) = result {
                    match result {
                        Ok(source) => {
                            gallery
                                .theme_editor
                                .source
                                .update(cx, |input, cx| input.set_value(source, cx));
                            gallery.theme_editor.error = None;
                        }
                        Err(error) => gallery.theme_editor.error = Some(error),
                    }
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
}

fn read_export(path: &Path) -> Result<String, String> {
    let extension = path.extension().and_then(|extension| extension.to_str());
    if !extension.is_some_and(|extension| {
        extension.eq_ignore_ascii_case("css") || extension.eq_ignore_ascii_case("json")
    }) {
        return Err("Choose a CSS or JSON theme export.".to_owned());
    }
    let mut source = std::fs::read_to_string(path)
        .map_err(|error| format!("Could not read the theme file. {error}"))?;
    if source.starts_with('\u{feff}') {
        source.drain(..'\u{feff}'.len_utf8());
    }
    Ok(source)
}

impl Gallery {
    pub(super) fn import_theme_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let imported = self.theme_editor.applied_theme().is_some();
        let label = if imported {
            "Edit imported theme"
        } else {
            "Import theme"
        };
        Button::icon(
            "gallery-import-theme",
            theme_control::toolbar_icon(IconName::Palette, cx.theme().mode),
        )
        .size(ButtonSize::M)
        .selected(imported)
        .view(if imported {
            ButtonView::FlatInfo
        } else {
            ButtonView::Flat
        })
        .accessibility_label(label)
        .tooltip(move |window, cx| Tooltip::new(label).build(window, cx))
        .on_click(cx.listener(|this, _, _, cx| this.theme_editor.open(cx)))
    }

    pub(super) fn theme_editor_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let close = cx.entity();
        let apply = cx.entity();
        let reset = cx.entity();
        let selecting_file = self.theme_editor.file_selection.is_some();
        let dialog_width =
            (window.viewport_size().width - MODAL_MARGIN * 2.0).min(DialogMaxWidth::M.width());
        let body_width = (dialog_width - px(64.0)).max(Pixels::ZERO);
        Dialog::new("gallery-theme-editor")
            .open(self.theme_editor.open)
            .caption(if self.theme_editor.has_saved_source() {
                "Edit theme"
            } else {
                "Import theme"
            })
            .close_button(true)
            .full_width(true)
            .max_width(DialogMaxWidth::M)
            .body_scrollable(true)
            .body(
                v_flex()
                    .w(body_width)
                    .gap(px(12.0))
                    .child(Text::new(
                        "Open or paste a Gravity theme export in CSS or JSON.",
                    ))
                    .child(
                        TextArea::new("theme-source", self.theme_editor.source.clone())
                            .rows(12)
                            .monospace(true)
                            .placeholder("Paste an exported theme here")
                            .on_change(cx.listener(|this, _, _, cx| {
                                if this.theme_editor.error.take().is_some() {
                                    cx.notify();
                                }
                            })),
                    ),
            )
            .footer(
                h_flex().child(
                    Button::new("open-theme-file")
                        .label("Open file…")
                        .size(ButtonSize::L)
                        .view(ButtonView::Flat)
                        .disabled(selecting_file)
                        .on_click(cx.listener(|this, _, _, cx| this.theme_editor.open_file(cx))),
                ),
            )
            .loading(selecting_file)
            .on_close(move |_, cx| close.update(cx, |this, cx| this.theme_editor.close(cx)))
            .apply_button("Apply", move |_, cx| {
                apply.update(cx, |this, cx| this.theme_editor.apply(cx))
            })
            .when_some(self.theme_editor.error.clone(), Dialog::apply_error)
            .when(self.theme_editor.has_saved_source(), |dialog| {
                dialog.render_buttons(move |apply, _| {
                    h_flex()
                        .gap(px(8.0))
                        .child(
                            Button::new("reset-imported-theme")
                                .label("Reset theme")
                                .view(ButtonView::Flat)
                                .disabled(selecting_file)
                                .on_click(move |_, _, cx| {
                                    reset.update(cx, |this, cx| this.theme_editor.reset(cx));
                                }),
                        )
                        .children(apply)
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{rgb, rgba};

    fn parse(source: &str) -> Result<ImportedTheme, String> {
        ImportedTheme::parse(source, &[])
    }

    #[test]
    fn font_stacks_skip_missing_faces_and_text_groups_follow_base_aliases() {
        let installed = [
            "Georgia",
            "Courier New",
            "Helvetica Neue",
            "Times New Roman",
        ]
        .map(str::to_owned);
        let imported = ImportedTheme::parse(
            r#".g-root {
                  --g-font-family-sans: 'A missing font', 'georgia', serif;
                  --g-font-family-monospace: 'Courier New', monospace;
                  --g-text-body-font-family: var(--g-font-family-monospace);
                  --g-text-header-font-family: 'Missing Header', 'Times New Roman', serif;
                  --g-text-code-font-family: var(--g-text-header-font-family);
              }
              .g-root_theme_dark { --g-font-family-sans: ui-sans-serif; }"#,
            &installed,
        )
        .unwrap();
        let light = imported.theme(ThemeMode::Light);
        let dark = imported.theme(ThemeMode::Dark);
        assert_eq!(light.font_family(FontFamily::Sans), "Georgia");
        assert_eq!(dark.font_family(FontFamily::Sans), "Helvetica Neue");
        assert_eq!(
            light.text_font_family(TextVariant::Header1),
            "Times New Roman"
        );
        assert_eq!(
            dark.text_font_family(TextVariant::Header2),
            "Times New Roman"
        );
        assert_eq!(
            light.text_font_family(TextVariant::CodeInline1),
            "Times New Roman"
        );
        assert_eq!(light.text_font_family(TextVariant::Body1), "Courier New");
        assert_eq!(
            light.font_family(light.typography.body_1.font_family),
            "Courier New"
        );
        assert_eq!(
            light.font_family(light.typography.header_1.font_family),
            "Georgia"
        );
    }

    #[test]
    fn saved_source_can_be_replaced_and_reset() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config").join("imported-theme");
        assert_eq!(load_saved_theme(&path).unwrap(), None);
        let light = ".g-root { --g-color-base-brand: #ff6600; }";
        save_theme(&path, light).unwrap();
        assert_eq!(load_saved_theme(&path).unwrap().as_deref(), Some(light));
        let modes = r##"{"--g-color-base-brand":{"dark":{"value":"#4455ee"}}}"##;
        save_theme(&path, modes).unwrap();
        assert_eq!(load_saved_theme(&path).unwrap().as_deref(), Some(modes));
        clear_saved_theme(&path).unwrap();
        clear_saved_theme(&path).unwrap();
        assert_eq!(load_saved_theme(&path).unwrap(), None);
    }

    #[test]
    fn css_overrides_and_aliases_follow_the_preview_mode() {
        let imported = parse(
            ".g-root { --g-color-private-brand-550-solid: #ecc; }
             .g-root_theme_light { --g-color-base-brand: var(--g-color-private-brand-550-solid); }
             .g-root_theme_dark { --g-color-base-brand: rgb(30 60 90 / 50%) !important; }
             .g-root_theme_dark-hc { --g-color-base-brand: #00ff00; }",
        )
        .unwrap();
        assert_eq!(
            imported.theme(ThemeMode::Light).color.base_brand,
            rgb(0xeecccc)
        );
        assert_eq!(imported.theme(ThemeMode::Dark).color.base_brand.a, 0.5);
        assert_eq!(
            imported.theme(ThemeMode::DarkHighContrast).color.base_brand,
            rgb(0x00ff00)
        );
    }

    #[test]
    fn json_references_resolve_before_rebuilding_shadows() {
        let imported = parse(
            r##"{
            "--g-color-sfx-shadow": {
                "light": {"ref": "--g-color-private-black-100", "value": "#fff"},
                "dark": {"value": "rgba(10, 20, 30, 0.5)"}
            },
            "--g-color-private-black-100": {"value": "#1234"},
            "--g-color-private-white-opaque-150": {
                "light": {"value": ""},
                "dark": {"value": "#def"}
            }
        }"##,
        )
        .unwrap();
        let light = imported.theme(ThemeMode::Light);
        assert_eq!(light.color.sfx_shadow, rgba(0x11223344));
        assert_eq!(light.shadows.float[0].color, light.color.sfx_shadow.into());
        assert_eq!(imported.theme(ThemeMode::Dark).color.sfx_shadow.a, 0.5);
        assert_eq!(
            imported
                .theme(ThemeMode::Dark)
                .color
                .private_white_opaque_150,
            rgb(0xddeeff)
        );
    }

    #[test]
    fn alias_cycles_and_unsupported_exports_are_errors() {
        assert!(parse(".g-root { --g-color-base-brand: var(--g-color-base-brand); }").is_err());
        assert!(
            parse(".g-root { --g-color-base-brand: var(--g-color-base-brand, #fff); }").is_err()
        );
        assert!(
            parse(".g-root { --brand: 12px; --g-color-base-brand: var(--brand, #fff); }").is_err()
        );
        assert!(parse(r#"{"--g-unsupported-token":{"value":"Inter"}}"#).is_err());
    }

    #[test]
    fn theme_references_use_nested_fallbacks_for_missing_tokens() {
        let imported = ImportedTheme::parse(
            ".g-root { --g-color-base-brand: var(--brand, var(--fallback-brand, rgb(12, 34, 56)));
                       --g-text-body-font-family: var(--body-face, Menlo, monospace);
                       --g-border-radius-m: var(--control-radius, 12px); }
             .g-root_theme_dark { --brand: #abc; }",
            &["Menlo".to_owned()],
        )
        .unwrap();
        let light = imported.theme(ThemeMode::Light);
        assert_eq!(light.color.base_brand, rgb(0x0c2238));
        assert_eq!(light.text_font_family(TextVariant::Body1), "Menlo");
        assert_eq!(light.radius.m, px(12.0));
        assert_eq!(
            imported.theme(ThemeMode::Dark).color.base_brand,
            rgb(0xaabbcc)
        );
    }

    #[test]
    fn layout_tokens_inherit_and_resolve_references_per_theme() {
        let imported = parse(
            ".g-root { --g-border-radius-m: 18px; --g-text-body-1-font-size: 18px;
                      --g-text-body-1-line-height: 1.5; --g-text-body-font-weight: 550;
                      --g-text-body-accent-font-weight: 850;
                      --g-text-code-font-weight: bold; }
             .g-root_theme_dark { --g-text-body-1-font-size: var(--g-text-header-1-font-size);
                                  --g-text-body-accent-font-weight: var(--g-text-header-accent-font-weight); }",
        )
        .unwrap();
        let light = imported.theme(ThemeMode::Light);
        let dark = imported.theme(ThemeMode::Dark);
        assert_eq!(light.radius.m, px(18.0));
        assert_eq!(light.typography.body_1.font_size, px(18.0));
        assert_eq!(light.typography.body_1.line_height, px(27.0));
        assert_eq!(light.typography.body_2.font_weight, FontWeight(550.0));
        assert_eq!(light.accent_weights.body, FontWeight(850.0));
        assert_eq!(dark.accent_weights.body, ACCENT_WEIGHTS.header);
        assert_eq!(light.typography.code_inline_1.font_weight, FontWeight::BOLD);
        assert_eq!(
            dark.typography.body_1.font_size,
            dark.typography.header_1.font_size
        );
        assert_eq!(
            dark.typography.body_1.line_height,
            dark.typography.header_1.font_size * 1.5
        );
        assert_eq!(light.color.base_brand, Theme::light().color.base_brand);
        assert!(parse(".g-root { --g-border-radius-m: -10px; }").is_err());
    }

    #[test]
    fn calculated_layout_tokens_resolve_units_and_theme_references() {
        let imported = parse(
            ".g-root {
                 --control-unit: calc(var(--g-spacing-base) * 2);
                 --g-scrollbar-width: calc(var(--control-unit) * 3);
                 --g-border-radius-m: calc(var(--control-unit) + 3px * 2);
                 --g-text-body-1-font-size: calc((var(--control-unit) + 24px) / 2);
                 --g-text-body-1-line-height: calc(var(--g-text-body-1-font-size) * 1.5);
                 --g-text-body-2-font-size: 16px;
                 --g-text-body-2-line-height: calc(var(--scale, calc(3 / 2)));
             }
             .g-root_theme_dark { --control-unit: 16px; --scale: 1.25; --g-scrollbar-width: 0; }",
        )
        .unwrap();
        let light = imported.theme(ThemeMode::Light);
        assert_eq!(light.scrollbar_width, px(24.0));
        assert_eq!(light.radius.m, px(14.0));
        assert_eq!(light.typography.body_1.font_size, px(16.0));
        assert_eq!(light.typography.body_1.line_height, px(24.0));
        assert_eq!(light.typography.body_2.line_height, px(24.0));
        let dark = imported.theme(ThemeMode::Dark);
        assert_eq!(dark.scrollbar_width, Pixels::ZERO);
        assert_eq!(dark.radius.m, px(22.0));
        assert_eq!(dark.typography.body_1.font_size, px(20.0));
        assert_eq!(dark.typography.body_1.line_height, px(30.0));
        assert_eq!(dark.typography.body_2.line_height, px(20.0));
    }

    #[test]
    fn invalid_calculated_layout_tokens_are_reported() {
        for value in [
            "calc(2px + 1)",
            "calc(6px+2px)",
            "calc(1px / 0)",
            "calc(3 * 2)",
            "calc(var(--g-border-radius-m) + 1px)",
        ] {
            let source = format!(".g-root {{ --g-border-radius-m: {value}; }}");
            assert!(parse(&source).is_err(), "{value}");
        }
    }

    #[test]
    fn button_theme_import_resolves_hover_colors_and_corner_shorthand() {
        let imported = parse(
            ".g-root {
                --g-button-background-color: #6543ab;
                --g-button-background-color-hover: var(--hover, #345678);
                --g-button-height: calc(12 * var(--g-spacing-base));
                --g-button-font-size: 18px;
                --g-button-icon-offset: 10px;
                --g-button-border-radius: calc(var(--g-spacing-base) * 5) 8px 2px;
                --g-button-border-width: calc(1.5 * 2px);
                --g-button-border-style: dotted;
                --g-button-border-color: var(--border, #bada55);
                --g-button-focus-outline-width: calc(var(--g-spacing-base) + 1px);
                --g-button-focus-outline-style: dashed;
                --g-button-focus-outline-offset: -2px;
             }
             .g-root_theme_dark { --hover: #fedcba; --g-button-border-style: dashed; }",
        )
        .unwrap();
        let light = imported.theme(ThemeMode::Light);
        assert_eq!(light.button.background, Some(rgb(0x6543ab).into()));
        assert_eq!(light.button.background_hover, Some(rgb(0x345678).into()));
        assert_eq!(light.button.height, Some(px(48.0)));
        assert_eq!(light.button.font_size, Some(px(18.0)));
        assert_eq!(light.button.icon_offset, Some(px(10.0)));
        assert_eq!(light.button.border_width, Some(px(3.0)));
        assert_eq!(light.button.border_style, Some(ButtonBorderStyle::Dotted));
        assert_eq!(light.button.border_color, Some(rgb(0xbada55).into()));
        assert_eq!(light.button.focus_width, Some(px(5.0)));
        assert_eq!(light.button.focus_style, Some(ButtonBorderStyle::Dashed));
        assert_eq!(light.button.focus_offset, Some(px(-2.0)));
        assert_eq!(
            light.button.corners,
            Some(CornerRadii {
                top_left: px(20.0),
                top_right: px(8.0),
                bottom_right: px(2.0),
                bottom_left: px(8.0),
            })
        );
        let dark = imported.theme(ThemeMode::Dark);
        assert_eq!(dark.button.background_hover, Some(rgb(0xfedcba).into()));
        assert_eq!(dark.button.border_style, Some(ButtonBorderStyle::Dashed));
        assert_eq!(light.color, Theme::light().color);
    }

    #[test]
    fn text_control_tokens_are_independent_and_accept_hsl_colors() {
        let imported = parse(
            ".g-root {
                --g-text-input-background-color: hsl(1turn 100% 50%);
                --g-text-input-label-color: var(--label, #abc);
                --g-text-input-border-radius: 20px 5px;
                --g-text-area-background-color: hsl(0, 0%, 0%);
                --g-text-area-border-width: calc(var(--g-spacing-base) / 2);
                --g-text-area-focus-outline-color: hsla(0, 100%, 50%, 50%);
             }
             .g-root_theme_dark { --label: #def; }",
        )
        .unwrap();
        let light = imported.theme(ThemeMode::Light);
        assert_eq!(light.text_input.background, Some(rgb(0xff0000).into()));
        assert_eq!(light.text_input.label, Some(rgb(0xaabbcc).into()));
        assert_eq!(light.text_input.corners.unwrap().top_right, px(5.0));
        assert_eq!(light.text_input.border_width, None);
        assert_eq!(light.text_area.background, Some(rgb(0).into()));
        assert_eq!(light.text_area.border_width, Some(px(2.0)));
        assert_eq!(light.text_area.focus_outline.unwrap().a, 0.5);
        assert_eq!(light.text_area.label, None);
        assert_eq!(
            imported.theme(ThemeMode::Dark).text_input.label,
            Some(rgb(0xddeeff).into())
        );
    }

    #[test]
    fn popup_tokens_are_scoped_and_support_theme_references() {
        let imported = parse(
            ".g-root {
                --g-popup-background-color: var(--popup-surface, #ffe9af);
                --g-popup-border-color: var(--g-color-text-danger);
                --g-popup-border-radius: calc(var(--g-spacing-base) * 3);
                --g-popup-border-width: 3px;
             }
             .g-root_theme_dark { --popup-surface: #334455; --g-popup-border-width: 0; }",
        )
        .unwrap();
        let light = imported.theme(ThemeMode::Light);
        assert_eq!(light.popup.background, Some(rgb(0xffe9af)));
        assert_eq!(light.popup.border_color, Some(rgb(0xe9033a)));
        assert_eq!(light.popup.border_radius, px(12.0));
        assert_eq!(light.popup.border_width, px(3.0));
        assert_eq!(light.color, Theme::light().color);
        let dark = imported.theme(ThemeMode::Dark);
        assert_eq!(dark.popup.background, Some(rgb(0x334455)));
        assert_eq!(dark.popup.border_width, Pixels::ZERO);
        assert!(parse(".g-root { --g-popup-border-width: -2px; }").is_err());
    }

    #[test]
    fn help_mark_size_accepts_theme_lengths_and_mode_overrides() {
        assert_eq!(Theme::light().help_mark_size, None);
        let imported = parse(
            ".g-root { --g-help-mark-size: calc(7 * var(--g-spacing-base)); }
             .g-root_theme_dark { --g-help-mark-size: var(--large-mark, 36px); }",
        )
        .unwrap();
        assert_eq!(
            imported.theme(ThemeMode::Light).help_mark_size,
            Some(px(28.0))
        );
        assert_eq!(
            imported.theme(ThemeMode::Dark).help_mark_size,
            Some(px(36.0))
        );
        assert!(parse(".g-root { --g-help-mark-size: -2px; }").is_err());
    }

    #[test]
    fn modal_bounds_resolve_pixel_calculations_and_mode_overrides() {
        let imported = parse(
            ".g-root {
                --g-modal-margin: calc(var(--g-spacing-base) * 8);
                --g-modal-border-radius: var(--g-popup-border-radius);
                --g-modal-width: 380px;
                --g-modal-min-width: 240px;
                --g-modal-max-width: 320px;
                --g-modal-height: 100px;
                --g-modal-min-height: 120px;
                --g-modal-max-height: 160px;
             }
             .g-root_theme_dark { --g-modal-width: 260px; }",
        )
        .unwrap();
        let light = imported.theme(ThemeMode::Light);
        assert_eq!(light.modal.margin, px(32.0));
        assert_eq!(light.modal.border_radius, light.popup.border_radius);
        assert_eq!(light.modal.width, Some(px(380.0).into()));
        assert_eq!(light.modal.min_width, Some(px(240.0).into()));
        assert_eq!(light.modal.max_width, Some(px(320.0).into()));
        assert_eq!(light.modal.height, Some(px(100.0).into()));
        assert_eq!(light.modal.min_height, Some(px(120.0).into()));
        assert_eq!(light.modal.max_height, Some(px(160.0).into()));
        assert_eq!(
            imported.theme(ThemeMode::Dark).modal.width,
            Some(px(260.0).into())
        );
    }

    #[test]
    fn modal_sizing_preserves_viewport_and_containing_axis_fractions() {
        let imported = parse(
            ".g-root {
                --g-modal-width: calc(50% + 10vw - var(--g-spacing-base) * 2);
                --g-modal-max-height: calc(100dvh - 48px);
             }",
        )
        .unwrap();
        let style = imported.theme(ThemeMode::Light).modal;
        assert_eq!(
            style.width,
            Some(ViewportLength {
                pixels: px(-8.0),
                available_fraction: 0.5,
                viewport_width_fraction: 0.1,
                ..ViewportLength::default()
            })
        );
        assert_eq!(
            style.max_height,
            Some(ViewportLength {
                pixels: px(-48.0),
                viewport_height_fraction: 1.0,
                ..ViewportLength::default()
            })
        );
        assert!(parse(".g-root { --g-popup-border-width: 10vw; }").is_err());
    }

    #[test]
    fn toaster_css_preserves_responsive_width_and_resolves_spacing() {
        let imported = parse(
            ".g-root {
                --g-toaster-width: calc(80% + 5vw - var(--g-spacing-base) * 2);
                --g-toaster-item-padding: calc(var(--g-spacing-base) * 6);
                --g-toaster-item-gap: var(--g-modal-border-radius);
             }
             .g-root_theme_dark { --g-toaster-item-gap: 0; }",
        )
        .unwrap();
        let light = imported.theme(ThemeMode::Light);
        assert_eq!(
            light.toaster.width,
            Some(ViewportLength {
                pixels: px(-8.0),
                available_fraction: 0.8,
                viewport_width_fraction: 0.05,
                ..ViewportLength::default()
            })
        );
        assert_eq!(light.toaster.item_padding, px(24.0));
        assert_eq!(light.toaster.item_gap, light.modal.border_radius);
        assert_eq!(
            imported.theme(ThemeMode::Dark).toaster.item_gap,
            Pixels::ZERO
        );
    }

    #[test]
    fn toaster_json_resolves_references_without_overriding_other_modes() {
        let imported = parse(
            r#"{
                "--snug-padding":{"value":"20px"},
                "--g-toaster-width":{"dark":{"value":"calc(100% - 24px)"}},
                "--g-toaster-item-padding":{"ref":"--snug-padding"},
                "--g-toaster-item-gap":{"value":"12px"}
            }"#,
        )
        .unwrap();
        let light = imported.theme(ThemeMode::Light);
        assert_eq!(light.toaster.width, None);
        assert_eq!(light.toaster.item_padding, px(20.0));
        assert_eq!(light.toaster.item_gap, px(12.0));
        let dark = imported.theme(ThemeMode::Dark);
        assert_eq!(
            dark.toaster.width,
            Some(ViewportLength {
                pixels: px(-24.0),
                available_fraction: 1.0,
                ..ViewportLength::default()
            })
        );
    }

    #[test]
    fn json_can_import_layout_without_changing_the_palette() {
        let imported = parse(
            r#"{"--g-border-radius-xs":{"value":"0"},"--g-text-display-1-font-size":{"value":"32px"},"--g-text-display-accent-font-weight":{"value":"700"}}"#,
        )
        .unwrap();
        let dark = imported.theme(ThemeMode::Dark);
        assert_eq!(dark.radius.xs, Pixels::ZERO);
        assert_eq!(dark.typography.display_1.font_size, px(32.0));
        assert_eq!(dark.accent_weights.display, FontWeight::BOLD);
        assert_eq!(dark.color, Theme::dark().color);
    }
}
