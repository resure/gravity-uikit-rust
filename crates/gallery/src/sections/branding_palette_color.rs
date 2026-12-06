use std::sync::LazyLock;

use regex::Regex;

const CSS_COLOR_NAMES: &str = include_str!("branding_palette_css_names.txt");
const DECIMAL: &str = r"-?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)";
const RGB_CHANNEL: &str = r"-?[0-9]+|-?[0-9]+(?:\.[0-9]+)?%|none";
const ALPHA: &str = r"(?:[01]|[01]?\.[0-9]+)|[0-9]+(?:\.[0-9]+)?%";
const COMMA: &str = r"\s*,\s*";
const SPACE: &str = r"\s+";

#[derive(Clone, Copy, Debug)]
pub(super) struct PaletteColor {
    pub(super) channels: [f64; 3],
    pub(super) alpha: f64,
}

impl PaletteColor {
    pub(super) fn css(self) -> String {
        let [r, g, b] = self.channels.map(|channel| channel.round().abs());
        if self.alpha < 1.0 {
            let alpha = if self.alpha > 0.0 && self.alpha < 1e-6 {
                format!("{:e}", self.alpha)
            } else {
                self.alpha.abs().to_string()
            };
            format!("rgb({r} {g} {b} / {alpha})")
        } else {
            format!("rgb({r} {g} {b})")
        }
    }

    pub(super) fn hex(self) -> String {
        let [r, g, b] = self.channels.map(|channel| channel.round() as u8);
        if self.alpha < 1.0 {
            let a = (self.alpha * 255.0).round() as u8;
            format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
        } else {
            format!("#{r:02x}{g:02x}{b:02x}")
        }
    }

    pub(super) fn mix(self, base: Self, ratio: f64) -> Self {
        let mix = |start, end| start + ratio * (end - start);
        Self {
            channels: std::array::from_fn(|index| mix(self.channels[index], base.channels[index])),
            alpha: mix(self.alpha, base.alpha),
        }
    }

    pub(super) fn parse(value: &str) -> Option<Self> {
        if value == "transparent" {
            return Some(Self {
                channels: [0.0; 3],
                alpha: 0.0,
            });
        }
        let name = value.to_ascii_lowercase();
        if let Some(hex) = CSS_COLOR_NAMES
            .lines()
            .filter_map(|line| line.split_once(' '))
            .find_map(|(candidate, hex)| (candidate == name).then_some(hex))
        {
            return from_hex(hex);
        }
        if !value.contains('(') {
            return from_hex(value);
        }
        CSS_SYNTAXES.iter().find_map(|(pattern, space)| {
            let parts = pattern.captures(value)?;
            let components = [&parts[1], &parts[2], &parts[3]];
            let alpha = parts.get(4).map_or(1.0, |alpha| {
                absolute(
                    alpha.as_str(),
                    if matches!(space, ColorSpace::LegacyRgba) {
                        255.0
                    } else {
                        1.0
                    },
                )
            });
            Some(Self {
                channels: space
                    .rgb(components)
                    .map(|channel| channel.clamp(0.0, 255.0)),
                alpha: alpha.clamp(0.0, 1.0),
            })
        })
    }
}

fn from_hex(value: &str) -> Option<PaletteColor> {
    let hex = value.strip_prefix('#').unwrap_or(value);
    if !hex.bytes().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    let (stride, scale) = match hex.len() {
        3 | 4 => (1, 17.0),
        6 | 8 => (2, 1.0),
        _ => return None,
    };
    let channel = |index| {
        f64::from(u8::from_str_radix(&hex[index * stride..(index + 1) * stride], 16).unwrap())
            * scale
    };
    let alpha = if hex.len() == 4 * stride {
        (channel(3) / 255.0 * 100.0).round() / 100.0
    } else {
        1.0
    };
    Some(PaletteColor {
        channels: [channel(0), channel(1), channel(2)],
        alpha,
    })
}

enum ColorSpace {
    Rgb,
    LegacyRgba,
    Hsl,
    Lab,
    Lch,
    Oklab,
    Oklch,
}

impl ColorSpace {
    fn rgb(&self, [first, second, third]: [&str; 3]) -> [f64; 3] {
        let components = [first, second, third];
        let value = |component: &str, maximum| {
            absolute(if component == "none" { "0" } else { component }, maximum)
        };
        let angle = |component: &str| value(component.trim_end_matches("deg"), 1.0);
        let signed = |component: &str, limit: f64| {
            if let Some(percent) = component.strip_suffix('%') {
                let position = (number(percent) / 100.0 + 1.0) * 0.5;
                -limit + position * (2.0 * limit)
            } else {
                value(component, limit)
            }
        };
        let rgb = match self {
            Self::Rgb => components.map(|channel| value(channel, 255.0)),
            Self::LegacyRgba => return components.map(|channel| absolute(channel, 255.0)),
            Self::Hsl => hsl_to_rgb(
                angle(first),
                value(second, 100.0) * 0.01,
                value(third, 100.0) * 0.01,
            ),
            Self::Lab => lab_to_rgb([
                value(first, 100.0),
                signed(second, 125.0),
                signed(third, 125.0),
            ]),
            Self::Lch => lab_to_rgb(polar_lab(
                absolute(first, 100.0),
                value(second, 150.0),
                angle(third),
            )),
            Self::Oklab => {
                oklab_to_rgb([value(first, 1.0), signed(second, 0.4), signed(third, 0.4)])
            }
            Self::Oklch => oklab_to_rgb(polar_lab(
                value(first, 1.0),
                value(second, 0.4),
                angle(third),
            )),
        };
        rgb.map(f64::round)
    }
}

fn number(value: &str) -> f64 {
    value.parse().unwrap_or(f64::NAN)
}

fn absolute(value: &str, maximum: f64) -> f64 {
    value.strip_suffix('%').map_or_else(
        || number(value),
        |percent| number(percent) / 100.0 * maximum,
    )
}

fn syntax(name: &str, channels: [&str; 3], delimiter: &str, opacity: &str) -> Regex {
    let channels = channels
        .map(|channel| format!("({channel})"))
        .join(delimiter);
    Regex::new(&format!(r"^{name}\(\s*{channels}{opacity}\)$")).unwrap()
}

static CSS_SYNTAXES: LazyLock<[(Regex, ColorSpace); 10]> = LazyLock::new(|| {
    let opacity = format!(r"\s*(?:/\s*({ALPHA}))?");
    let angle = format!(r"(?:{DECIMAL}(?:deg)?)|none");
    let percent = format!(r"(?:{DECIMAL}%)|none");
    let component = format!(r"(?:{DECIMAL}%?)|none");
    let hsl = [&angle, &percent, &percent].map(String::as_str);
    [
        (
            syntax("rgba?", [RGB_CHANNEL; 3], SPACE, &opacity),
            ColorSpace::Rgb,
        ),
        (
            syntax("rgb", [RGB_CHANNEL; 3], COMMA, r"\s*"),
            ColorSpace::Rgb,
        ),
        (
            syntax(
                "rgba",
                [RGB_CHANNEL; 3],
                COMMA,
                &format!(r"{COMMA}({component})\s*"),
            ),
            ColorSpace::LegacyRgba,
        ),
        (syntax("hsla?", hsl, SPACE, &opacity), ColorSpace::Hsl),
        (syntax("hsl?", hsl, COMMA, r"\s*"), ColorSpace::Hsl),
        (
            Regex::new(r"^hsla\(\s*(-?[0-9]+(?:\.[0-9]+)?),\s*(-?[0-9]+(?:\.[0-9]+)?)%\s*,\s*(-?[0-9]+(?:\.[0-9]+)?)%\s*,\s*([01]|[01]?\.[0-9]+)\)$").unwrap(),
            ColorSpace::Hsl,
        ),
        (
            syntax("lab", [&component; 3], SPACE, &opacity),
            ColorSpace::Lab,
        ),
        (
            syntax("lch", [&component, &component, &angle], SPACE, &opacity),
            ColorSpace::Lch,
        ),
        (
            syntax("oklab", [&component; 3], SPACE, &opacity),
            ColorSpace::Oklab,
        ),
        (
            syntax("oklch", [&component, &component, &angle], SPACE, &opacity),
            ColorSpace::Oklch,
        ),
    ]
});

fn hsl_to_rgb(hue: f64, saturation: f64, lightness: f64) -> [f64; 3] {
    if saturation == 0.0 {
        return [lightness * 255.0; 3];
    }
    let high = if lightness < 0.5 {
        lightness * (1.0 + saturation)
    } else {
        lightness + saturation - lightness * saturation
    };
    let low = 2.0 * lightness - high;
    let hue = hue / 360.0;
    [hue + 1.0 / 3.0, hue, hue - 1.0 / 3.0].map(|mut channel| {
        if channel < 0.0 {
            channel += 1.0;
        }
        if channel > 1.0 {
            channel -= 1.0;
        }
        let value = if channel * 6.0 < 1.0 {
            low + (high - low) * 6.0 * channel
        } else if channel * 2.0 < 1.0 {
            high
        } else if channel * 3.0 < 2.0 {
            low + (high - low) * (2.0 / 3.0 - channel) * 6.0
        } else {
            low
        };
        value * 255.0
    })
}

fn polar_lab(lightness: f64, chroma: f64, hue: f64) -> [f64; 3] {
    let hue = hue.to_radians();
    [lightness, hue.cos() * chroma, hue.sin() * chroma]
}

fn convert(matrix: [[f64; 3]; 3], [a, b, c]: [f64; 3]) -> [f64; 3] {
    matrix.map(|[x, y, z]| x * a + y * b + z * c)
}

fn xyz_to_rgb(xyz: [f64; 3]) -> [f64; 3] {
    const XYZ_TO_RGB: [[f64; 3]; 3] = [
        [3.2404541621141045, -1.5371385127977166, -0.498531409556016],
        [
            -0.9692660305051868,
            1.8760108454466942,
            0.041556017530349834,
        ],
        [
            0.055643430959114726,
            -0.2040259135167538,
            1.0572251882231791,
        ],
    ];
    convert(XYZ_TO_RGB, xyz).map(|component| {
        let magnitude = component.abs();
        let srgb = if magnitude <= 0.0031308 {
            magnitude * 12.92
        } else {
            1.055 * magnitude.powf(1.0 / 2.4) - 0.055
        };
        srgb.copysign(component) * 255.0
    })
}

fn lab_to_rgb([lightness, a, b]: [f64; 3]) -> [f64; 3] {
    const BRADFORD: [[f64; 3]; 3] = [
        [0.8951, 0.2664, -0.1614],
        [-0.7502, 1.7135, 0.0367],
        [0.0389, -0.0685, 1.0296],
    ];
    const INVERSE_BRADFORD: [[f64; 3]; 3] = [
        [
            0.9869929054667123,
            -0.14705425642099013,
            0.15996265166373125,
        ],
        [0.43230526972339456, 0.5183602715367776, 0.0492912282128556],
        [
            -0.008528664575177328,
            0.04004282165408487,
            0.9684866957875502,
        ],
    ];
    const WHITE_D50: [f64; 3] = [0.96422, 1.0, 0.82521];
    const WHITE_D65: [f64; 3] = [0.95047, 1.0, 1.08883];
    const EPSILON: f64 = 216.0 / 24389.0;
    const KAPPA: f64 = 24389.0 / 27.0;
    let y = (lightness + 16.0) / 116.0;
    let xz = |component: f64| {
        let cube = component * component * component;
        if cube > EPSILON {
            cube
        } else {
            (116.0 * component - 16.0) / KAPPA
        }
    };
    let xyz_d50 = [
        xz(0.002 * a + y) * WHITE_D50[0],
        if lightness > 8.0 {
            y.powi(3)
        } else {
            lightness / KAPPA
        },
        xz(y - 0.005 * b) * WHITE_D50[2],
    ];
    let lms = convert(BRADFORD, xyz_d50);
    let source_white = convert(BRADFORD, WHITE_D50);
    let destination_white = convert(BRADFORD, WHITE_D65);
    let adapted = std::array::from_fn(|channel| {
        lms[channel] * (destination_white[channel] / source_white[channel])
    });
    xyz_to_rgb(convert(INVERSE_BRADFORD, adapted))
}

fn oklab_to_rgb(lab: [f64; 3]) -> [f64; 3] {
    const OKLAB_TO_LMS: [[f64; 3]; 3] = [
        [1.0, 0.3963377773761749, 0.2158037573099136],
        [1.0, -0.1055613458156586, -0.0638541728258133],
        [1.0, -0.0894841775298119, -1.2914855480194092],
    ];
    const LMS_TO_XYZ: [[f64; 3]; 3] = [
        [1.2268798758459243, -0.5578149944602171, 0.2813910456659647],
        [-0.0405757452148008, 1.112286803280317, -0.0717110580655164],
        [-0.0763729366746601, -0.4214933324022432, 1.5869240198367816],
    ];
    let lms = convert(OKLAB_TO_LMS, lab).map(|component| component.powi(3));
    xyz_to_rgb(convert(LMS_TO_XYZ, lms))
}
