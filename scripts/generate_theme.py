#!/usr/bin/env python3
"""Generate the Rust theme token module from Gravity UI's generated theme CSS.

The bundled default and high-contrast CSS files in ``assets/gravity`` come from
``@gravity-ui/uikit`` v8.3.0. Together they contain:

* the ``.g-root`` block with typography, font-family and border-radius tokens;
* the colour tokens for the light, dark and high-contrast themes.

This script writes ``crates/uikit/src/theme/tokens.rs``.
"""

from __future__ import annotations

import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CSS = ROOT / "assets" / "gravity" / "theme-default.generated.css"
HC_CSS = CSS.with_name("theme-hc.generated.css")
OUT = ROOT / "crates" / "uikit" / "src" / "theme" / "tokens.rs"

BLOCK_RE = re.compile(r"(\.g-root[^{]*)\{([^}]*)\}", re.S)
DECL_RE = re.compile(r"(--g-[a-z0-9-]+)\s*:\s*([^;]+);")
VAR_RE = re.compile(r"var\((--g-[a-z0-9-]+)\)")
HEX_SHORT = re.compile(r"#([0-9a-fA-F]{3})$")
HEX_LONG = re.compile(r"#([0-9a-fA-F]{6})$")
RGB_RE = re.compile(
    r"rgba?\(\s*([0-9.]+)\s*[,\s]\s*([0-9.]+)\s*[,\s]\s*([0-9.]+)\s*(?:[,/]\s*([0-9.%]+)\s*)?\)"
)

RUST_KEYWORDS = {
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "try", "typeof", "unsized", "virtual", "yield",
}

TEXT_GROUPS = {
    "display": ["display-1", "display-2", "display-3", "display-4"],
    "header": ["header-1", "header-2"],
    "subheader": ["subheader-1", "subheader-2", "subheader-3"],
    "body": ["body-1", "body-2", "body-3", "body-short"],
    "caption": ["caption-1", "caption-2"],
    "code": ["code-1", "code-2", "code-3"],
    "code-inline": ["code-inline-1", "code-inline-2", "code-inline-3"],
}


def parse_blocks(css: str) -> dict[str, dict[str, str]]:
    return {
        match.group(1).strip(): dict(DECL_RE.findall(match.group(2)))
        for match in BLOCK_RE.finditer(css)
    }


def resolve(tokens: dict[str, str], value: str) -> str:
    """Resolve ``var(--token)`` chains inside a theme block."""
    seen = set()
    while True:
        value = value.strip()
        match = VAR_RE.fullmatch(value)
        if not match:
            return value
        var = match.group(1)
        if var in seen or var not in tokens:
            raise SystemExit(f"cannot resolve {value!r} ({var} missing or cyclic)")
        seen.add(var)
        value = tokens[var]


def parse_color(value: str) -> tuple[int, int, int, float]:
    """Parse a CSS colour into ``(r 0-255, g, b, alpha 0-1)``."""
    value = value.strip()
    if match := HEX_SHORT.match(value):
        h = match.group(1)
        return (int(h[0] * 2, 16), int(h[1] * 2, 16), int(h[2] * 2, 16), 1.0)
    if match := HEX_LONG.match(value):
        h = match.group(1)
        return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), 1.0)
    if match := RGB_RE.fullmatch(value):
        r, g, b = (int(round(float(match.group(i)))) for i in (1, 2, 3))
        alpha_raw = match.group(4)
        if alpha_raw is None:
            alpha = 1.0
        elif alpha_raw.endswith("%"):
            alpha = float(alpha_raw[:-1]) / 100.0
        else:
            alpha = float(alpha_raw)
        return (r, g, b, alpha)
    raise SystemExit(f"unsupported colour value: {value!r}")


def snake(name: str) -> str:
    """``--g-color-base-brand-hover`` -> ``base_brand_hover``."""
    name = name.removeprefix("--g-color-").replace("-", "_")
    return f"{name}_" if name in RUST_KEYWORDS else name


def f32(value: float) -> str:
    """Format a float as a valid, short Rust literal."""
    text = f"{value:.6f}".rstrip("0").rstrip(".")
    if "." not in text:
        text += ".0"
    return text


def rgba_literal(r: int, g: int, b: int, a: float) -> str:
    return f"Rgba {{ r: {f32(r / 255.0)}, g: {f32(g / 255.0)}, b: {f32(b / 255.0)}, a: {f32(a)} }}"


def px_literal(value: str) -> float:
    match = re.fullmatch(r"(-?[0-9.]+)px", value.strip())
    if not match:
        raise SystemExit(f"not a pixel value: {value!r}")
    return float(match.group(1))


def weight_literal(value: str) -> str:
    return {
        400: "FontWeight::NORMAL",
        500: "FontWeight::MEDIUM",
        600: "FontWeight::SEMIBOLD",
        700: "FontWeight::BOLD",
    }.get(int(value), f"FontWeight::new({f32(float(value))})")


def pascal(name: str) -> str:
    return "".join(part.title() for part in name.split("-"))


def main() -> None:
    blocks = parse_blocks(CSS.read_text())
    root = blocks[".g-root"]
    light_raw = blocks[".g-root_theme_light"]
    dark_raw = blocks[".g-root_theme_dark"]
    hc_blocks = parse_blocks(HC_CSS.read_text())

    # ---- colours -------------------------------------------------------------------------
    light = {token: resolve(light_raw, value) for token, value in light_raw.items()}
    dark = {token: resolve(dark_raw, value) for token, value in dark_raw.items()}
    # Dark-only tokens fall back to the light value and vice versa.
    for token, value in light_raw.items():
        dark.setdefault(token, resolve(light_raw, value))
    for token, value in dark_raw.items():
        light.setdefault(token, resolve(dark_raw, value))

    tokens = sorted(set(light) | set(dark))
    colors = [
        (snake(token), token, parse_color(light[token]), parse_color(dark[token]))
        for token in tokens
    ]

    # ---- radius / typography -------------------------------------------------------------
    radius = {size: px_literal(root[f"--g-border-radius-{size}"]) for size in ("xs", "s", "m", "l", "xl")}
    font_family_sans = root["--g-font-family-sans"].split(",")[0].strip().strip("'\"")
    font_family_mono = root["--g-font-family-monospace"].split(",")[0].strip().strip("'\"")

    variants = []
    for group, names in TEXT_GROUPS.items():
        for name in names:
            family = "Mono" if group in ("code", "code-inline") else "Sans"
            variants.append(
                {
                    "field": name.replace("-", "_"),
                    "name": name,
                    "family": family,
                    "size": px_literal(root[f"--g-text-{name}-font-size"]),
                    "line": px_literal(root[f"--g-text-{name}-line-height"]),
                    "weight": weight_literal(
                        root[f"--g-text-{(group.replace('code-inline', 'code'))}-font-weight"]
                    ),
                }
            )

    # Accent weights are declared in `styles/themes/common/typography.scss` (all 600) rather
    # than in the generated CSS, so they are spelled out here.
    accent = {
        group: "FontWeight::SEMIBOLD"
        for group in ("display", "header", "subheader", "body", "caption", "code")
    }


    def indent(items, prefix="            "):
        return "".join(f"{prefix}{item}\n" for item in items)

    fields = indent([f"pub {field}: Rgba," for field, _, _, _ in colors], "    ")
    light_values = indent(
        [f"{field}: {rgba_literal(*light_rgba)}," for field, _, light_rgba, _ in colors]
    )
    dark_values = indent(
        [f"{field}: {rgba_literal(*dark_rgba)}," for field, _, _, dark_rgba in colors]
    )
    hc_methods = ""
    for mode, regular in (("light", light_raw), ("dark", dark_raw)):
        raw = regular | hc_blocks[f".g-root_theme_{mode}-hc"]
        overrides = []
        for token, value in raw.items():
            rgba = parse_color(resolve(raw, value))
            if token not in regular or rgba != parse_color(resolve(regular, regular[token])):
                overrides.append(f"{snake(token)}: {rgba_literal(*rgba)},")
        hc_methods += (
            f"    pub fn {mode}_high_contrast() -> Self {{\n"
            f"        Self {{\n{indent(overrides)}"
            f"            ..Self::{mode}()\n"
            "        }\n"
            "    }\n\n"
        )
    all_pairs = indent([f'("{token}", self.{field}),' for field, token, _, _ in colors])
    all_slots = indent([f'("{field}", &mut self.{field}),' for field, _, _, _ in colors])

    text_fields = indent([f"pub {variant['field']}: TextMetrics," for variant in variants], "    ")
    text_values = ""
    for variant in variants:
        text_values += (
            f"            {variant['field']}: TextMetrics {{\n"
            f"                font_family: FontFamily::{variant['family']},\n"
            f"                font_size: px({f32(variant['size'])}),\n"
            f"                line_height: px({f32(variant['line'])}),\n"
            f"                font_weight: {variant['weight']},\n"
            f"            }},\n"
        )
    text_all = indent([f'("{variant["name"]}", self.{variant["field"]}),' for variant in variants])
    text_slots = indent([f'("{variant["name"]}", &mut self.{variant["field"]}),' for variant in variants])
    accent_fields = indent(
        [f"pub {group}: FontWeight," for group in ("display", "header", "subheader", "body", "caption", "code")],
        "    ",
    )
    accent_values = indent([f"{group}: {accent[group]}," for group in accent], "")
    accent_slots = indent([f'("{group}", &mut self.{group}),' for group in accent])

    source = f'''// @generated by `scripts/generate_theme.py` from the bundled Gravity theme CSS.
//
// Design tokens of Gravity UI v8 for GPUI. Field names are the
// Gravity CSS custom-property names without their `--g-color-` prefix and with dashes turned
// into underscores, so `--g-color-base-brand-hover` becomes [`Colors::base_brand_hover`].

#![allow(clippy::unreadable_literal)]

use gpui::{{FontWeight, Pixels, Rgba, px}};

/// Colour tokens for one Gravity theme variant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {{
{fields}}}

impl Colors {{
    /// Gravity UI's light theme (`.g-root_theme_light`).
    pub fn light() -> Self {{
        Self {{
{light_values}        }}
    }}

    /// Gravity UI's dark theme (`.g-root_theme_dark`).
    pub fn dark() -> Self {{
        Self {{
{dark_values}        }}
    }}

{hc_methods}    /// Every colour token as `(css-name, value)`, in alphabetical order.
    pub fn all(&self) -> [(&'static str, Rgba); {len(colors)}] {{
        [
{all_pairs}        ]
    }}

    /// Mutable access to every token slot as `(css-name-without-prefix, value)`, in the same
    /// order as [`Colors::all`]. Used for theme customization; prefer the named fields.
    pub fn all_mut(&mut self) -> [(&'static str, &mut Rgba); {len(colors)}] {{
        [
{all_slots}        ]
    }}

    /// Override one colour token by its Gravity CSS name (with or without the `--g-color-`
    /// prefix), e.g. `("color-base-brand", rgb(0xff0000))`. Returns `true` when the token
    /// exists.
    pub fn set(&mut self, name: &str, value: Rgba) -> bool {{
        let name = name
            .strip_prefix("--g-")
            .or_else(|| name.strip_prefix("g-"))
            .unwrap_or(name)
            .strip_prefix("color-")
            .unwrap_or(name)
            .replace('-', "_");
        for (candidate, slot) in self.all_mut() {{
            if candidate == name {{
                *slot = value;
                return true;
            }}
        }}
        false
    }}
}}

/// A text style from the Gravity typography scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextMetrics {{
    pub font_family: FontFamily,
    pub font_size: Pixels,
    pub line_height: Pixels,
    pub font_weight: FontWeight,
}}

/// Which Gravity font stack a text metric resolves to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontFamily {{
    Sans,
    Mono,
}}

/// The Gravity typography scale, mirrored from the `--g-text-*` tokens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Typography {{
{text_fields}}}

impl Typography {{
    pub fn new() -> Self {{
        Self {{
{text_values}        }}
    }}

    /// Every text variant as `(css-name, metrics)`, in Gravity order.
    pub fn all(&self) -> [(&'static str, TextMetrics); {len(variants)}] {{
        [
{text_all}        ]
    }}

    /// Mutable access to every text variant, in the same order as [`Typography::all`].
    pub fn all_mut(&mut self) -> [(&'static str, &mut TextMetrics); {len(variants)}] {{
        [
{text_slots}        ]
    }}
}}

impl Default for Typography {{
    fn default() -> Self {{
        Self::new()
    }}
}}

/// Border radii from the Gravity `--g-border-radius-*` tokens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radius {{
    pub xs: Pixels,
    pub s: Pixels,
    pub m: Pixels,
    pub l: Pixels,
    pub xl: Pixels,
}}

impl Radius {{
    pub fn new() -> Self {{
        Self {{
            xs: px({f32(radius["xs"])}),
            s: px({f32(radius["s"])}),
            m: px({f32(radius["m"])}),
            l: px({f32(radius["l"])}),
            xl: px({f32(radius["xl"])}),
        }}
    }}
}}

impl Default for Radius {{
    fn default() -> Self {{
        Self::new()
    }}
}}

/// The primary font stack of the theme (`--g-font-family-sans`).
pub const FONT_FAMILY_SANS: &str = "{font_family_sans}";
/// The monospace font stack of the theme (`--g-font-family-monospace`).
pub const FONT_FAMILY_MONO: &str = "{font_family_mono}";

/// Font weights Gravity uses for accented (bolder) text, per text group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccentWeights {{
{accent_fields}}}

impl AccentWeights {{
    /// Mutable access to the Gravity accent weight for each text group.
    pub fn all_mut(&mut self) -> [(&'static str, &mut FontWeight); {len(accent)}] {{
        [
{accent_slots}        ]
    }}
}}

/// Accent weights, keyed by text group.
pub const ACCENT_WEIGHTS: AccentWeights = AccentWeights {{
{accent_values}}};
'''
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(source)
    # Keep the generated file rustfmt-clean so `cargo fmt --check` and the generator stay in
    # sync (the CI verification runs the generator and expects no diff).
    rustfmt = shutil.which("rustfmt")
    if rustfmt:
        result = subprocess.run(
            [rustfmt, "--edition", "2024", str(OUT)],
            capture_output=True,
            text=True,
        )
        if result.returncode != 0:
            print(f"warning: rustfmt failed on {OUT}: {result.stderr.strip()}", file=sys.stderr)
    else:
        print("warning: rustfmt not found; the generated tokens are not formatted", file=sys.stderr)
    print(
        f"wrote {OUT.relative_to(ROOT)}: {len(colors)} colours, {len(variants)} text variants, "
        f"{len(source)} bytes"
    )


if __name__ == "__main__":
    sys.exit(main())
