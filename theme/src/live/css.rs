//! A number as the CSS that computes it.

use std::ops::{Add, Div, Mul};

use crate::{
    calc::{Lch, Num, hex},
    color::{FLARE, LUMINANCE, Oklch, Rgba},
};

/// Leaked, to be as `Copy` as a number is: a test writes the file once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Css {
    text: &'static str,
    /// Known already, so folded and not written as a sum.
    value: Option<f32>,
    /// The property whose `l`, `c` and `h` the text means.
    of: Option<&'static str>,
    /// Reads as one operand without parentheses.
    atom: bool,
}

impl Css {
    pub fn var(name: &str) -> Self {
        Self::atom(format!("var({name})"), None)
    }

    fn atom(text: String, of: Option<&'static str>) -> Self {
        Self { text: text.leak(), value: None, of, atom: true }
    }

    fn call(self, text: impl Fn(&str) -> String) -> Self {
        Self::atom(text(self.text), self.of)
    }

    fn operand(self) -> String {
        if self.atom { self.text.into() } else { format!("({})", self.text) }
    }

    /// Where a value stands, not an operand.
    fn whole(self) -> String {
        if self.atom { self.text.into() } else { format!("calc({})", self.text) }
    }

    fn binary(self, sign: char, other: Self, fold: impl Fn(f32, f32) -> f32) -> Self {
        if let (Some(a), Some(b)) = (self.value, other.value) {
            return fold(a, b).into();
        }
        assert!(self.of.is_none() || other.of.is_none() || self.of == other.of, "{self:?} and {other:?} read two colors");
        // A sum's first operand needs no parentheses, nor does a product's in a sum.
        let left = if sign == '+' || !self.text.contains(" + ") { self.text.into() } else { self.operand() };
        let text = format!("{left} {sign} {}", if sign == '+' { other.text.into() } else { other.operand() });
        Self { text: text.leak(), value: None, of: self.of.or(other.of), atom: false }
    }
}

impl From<f32> for Css {
    fn from(value: f32) -> Self {
        let text = ((value * 1e5).round() / 1e5).to_string();
        Self { text: text.leak(), value: Some(value), of: None, atom: true }
    }
}

impl Add for Css {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        match (self.value, other.value) {
            (Some(0.), _) => other,
            (_, Some(0.)) => self,
            _ => self.binary('+', other, |a, b| a + b),
        }
    }
}

impl Mul for Css {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        match (self.value, other.value) {
            (Some(1.), _) => other,
            (_, Some(1.)) => self,
            _ => self.binary('*', other, |a, b| a * b),
        }
    }
}

impl Add<f32> for Css {
    type Output = Self;
    fn add(self, other: f32) -> Self {
        self + Self::from(other)
    }
}

impl Mul<f32> for Css {
    type Output = Self;
    fn mul(self, other: f32) -> Self {
        self * Self::from(other)
    }
}

impl Div<f32> for Css {
    type Output = Self;
    fn div(self, other: f32) -> Self {
        self.binary('/', other.into(), |a, b| a / b)
    }
}

impl Num for Css {
    type Color = &'static str;

    fn min(self, most: f32) -> Self {
        self.value.map(|v| v.min(most).into()).unwrap_or_else(|| self.call(|text| format!("min({text}, {most})")))
    }

    fn max(self, least: f32) -> Self {
        self.value.map(|v| v.max(least).into()).unwrap_or_else(|| self.call(|text| format!("max({text}, {least})")))
    }

    fn step(self) -> Self {
        self.value.map(|v| v.step().into()).unwrap_or_else(|| {
            let steep = self.operand();
            self.call(|_| format!("clamp(0, {steep} * 100000, 1)"))
        })
    }

    fn is_zero(self) -> bool {
        self.value == Some(0.)
    }

    fn paint(color: Lch<Self>) -> &'static str {
        let Lch { l, c, h, a } = color;
        if let [Some(l), Some(c), Some(h), Some(a)] = [l, c, h, a].map(|part| part.value) {
            return hex(Rgba::from(Oklch { l, c, h, a })).leak();
        }
        let of = [l, c, h, a].iter().find_map(|part| part.of);
        let solid = a.value == Some(1.);
        if let (Some(of), "l", "c", "h", true) = (of, l.text, c.text, h.text, solid) {
            return format!("var({of})").leak();
        }
        let from = of.map(|of| format!("from var({of}) ")).unwrap_or_default();
        let alpha = if solid { String::new() } else { format!(" / {}", a.whole()) };
        format!("oklch({from}{} {} {}{alpha})", l.whole(), c.whole(), h.whole()).leak()
    }

    /// `Oklch::ink`: white up to the luminance where both contrast alike, so steep that no hex color falls between.
    fn ink(color: Lch<Self>) -> &'static str {
        let even = ((1. + FLARE) * FLARE).sqrt() - FLARE;
        let [kr, kg, kb] = LUMINANCE;
        let white = format!("clamp(0, ({even} - ({kr} * r + {kg} * g + {kb} * b)) * 1000000000, 1)");
        format!("color(from {} srgb-linear {white} {white} {white})", Self::paint(color)).leak()
    }

    fn named(_: Lch<Self>, name: &'static str) -> Lch<Self> {
        let [l, c, h] = ["l", "c", "h"].map(|part| Self::atom(part.into(), Some(name)));
        Lch { l, c, h, a: 1f32.into() }
    }

    fn px(self) -> String {
        self.value.map(Num::px).unwrap_or_else(|| self.whole())
    }

    fn css(color: &'static str) -> String {
        color.into()
    }

    fn faded(_: &'static str, name: &str, alpha: f32) -> String {
        format!("oklch(from var({name}) l c h / {alpha})")
    }
}
