use gpui::{Hsla, Rgba, hsla};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hsva {
    pub h: f32,
    pub s: f32,
    pub v: f32,
    pub a: f32,
}

impl Hsva {
    pub const BLACK: Self = Self {
        h: 0.0,
        s: 0.0,
        v: 0.0,
        a: 1.0,
    };

    pub fn parse(value: &str, with_alpha: bool) -> Option<Self> {
        let mut color = parse_hex(value, true)
            .map(Self::from_rgba)
            .or_else(|| Self::parse_function(value))?;
        if !with_alpha {
            color.a = 1.0;
        }
        Some(color)
    }

    fn parse_function(value: &str) -> Option<Self> {
        let (name, values) = value.trim().split_once('(')?;
        let alpha = name.ends_with(['a', 'A']);
        let mut parts = values.strip_suffix(')')?.split(',').map(str::trim);
        let first = parts.next()?;
        let second = parts.next()?;
        let third = parts.next()?;
        let a = if alpha {
            number(parts.next()?, 1.0)?
        } else {
            1.0
        };
        if parts.next().is_some() {
            return None;
        }
        match name.to_ascii_lowercase().as_str() {
            "rgb" | "rgba" => Some(Self::from_rgba(Rgba {
                r: number(first, 255.0)?,
                g: number(second, 255.0)?,
                b: number(third, 255.0)?,
                a,
            })),
            "hsv" | "hsva" => Some(Self {
                h: number(first.trim_end_matches("deg"), 360.0)?,
                s: number(second, 100.0)?,
                v: number(third, 100.0)?,
                a,
            }),
            "hsl" | "hsla" => {
                let h = number(first.trim_end_matches("deg"), 360.0)?;
                let s = number(second, 100.0)?;
                let l = number(third, 100.0)?;
                let v = l + s * l.min(1.0 - l);
                Some(Self {
                    h,
                    s: if v == 0.0 { 0.0 } else { 2.0 * (1.0 - l / v) },
                    v,
                    a,
                })
            }
            _ => None,
        }
    }

    pub fn from_rgba(Rgba { r, g, b, a }: Rgba) -> Self {
        let max = r.max(g).max(b);
        let delta = max - r.min(g).min(b);
        let h = if delta == 0.0 {
            0.0
        } else if max == r {
            ((g - b) / delta).rem_euclid(6.0)
        } else if max == g {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        };
        Self {
            h: h / 6.0,
            s: if max == 0.0 { 0.0 } else { delta / max },
            v: max,
            a,
        }
    }

    pub fn rgba(self) -> Rgba {
        self.hsla().into()
    }

    pub fn hsla(self) -> Hsla {
        let l = self.v * (1.0 - self.s * 0.5);
        let s = if l == 0.0 || l == 1.0 {
            0.0
        } else {
            (self.v - l) / l.min(1.0 - l)
        };
        hsla(self.h.rem_euclid(1.0), s, l, self.a)
    }

    pub fn hex(self, with_alpha: bool) -> String {
        let rgba = self.rgba();
        let mut text = format_hex(rgba);
        if with_alpha {
            text.push_str(&format!("{:02x}", (rgba.a * 255.0) as u8));
        }
        text
    }
}

fn number(value: &str, max: f32) -> Option<f32> {
    let result = if let Some(percent) = value.strip_suffix('%') {
        percent.parse::<f32>().ok()? / 100.0
    } else {
        value.parse::<f32>().ok()? / max
    };
    (0.0..=1.0).contains(&result).then_some(result)
}

pub(super) fn parse_hex(value: &str, with_alpha: bool) -> Option<Rgba> {
    let value = value.trim();
    let hex = value.strip_prefix('#').unwrap_or(value);
    if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let digits = match hex.len() {
        3 | 4 => 1,
        6 | 8 => 2,
        _ => return None,
    };
    let channels = hex.len() / digits;
    if !with_alpha && channels == 4 {
        return None;
    }
    let channel = |index| {
        let start = index * digits;
        f32::from(u8::from_str_radix(&hex[start..start + digits], 16).unwrap())
            / if digits == 1 { 15.0 } else { 255.0 }
    };
    Some(Rgba {
        r: channel(0),
        g: channel(1),
        b: channel(2),
        a: if channels == 4 { channel(3) } else { 1.0 },
    })
}

pub(super) fn byte(channel: f32) -> u8 {
    (channel.clamp(0.0, 1.0) * 255.0).round() as u8
}

pub(super) fn format_hex(Rgba { r, g, b, .. }: Rgba) -> String {
    format!("#{:02x}{:02x}{:02x}", byte(r), byte(g), byte(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_color_notations() {
        for (input, expected) in [
            ("#f0a8", "#ff00aa88"),
            ("640a1480", "#640a1480"),
            ("rgb(100,10,20)", "#640a14ff"),
            ("rgba(100,10,20,0.5)", "#640a147f"),
            ("hsl(120, 100%, 50%)", "#00ff00ff"),
            ("hsva(240, 100%, 100%, 25%)", "#0000ff3f"),
        ] {
            assert_eq!(Hsva::parse(input, true).unwrap().hex(true), expected);
        }
        assert_eq!(Hsva::parse("#0000", false).unwrap().hex(true), "#000000ff");
        for invalid in ["", "f你00", "#0!0", "rgba(NaN,0,0,1)", "rgb(256,0,0)"] {
            assert!(Hsva::parse(invalid, true).is_none());
        }
    }
}
