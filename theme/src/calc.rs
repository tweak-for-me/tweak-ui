//! What the formulas compute in: `f32` for a renderer, or CSS text (`live`) that a page computes itself.

use std::{
    fmt::Debug,
    ops::{Add, Div, Mul},
};

use crate::color::{Oklch, Rgba};

pub trait Num:
    Copy
    + Debug
    + PartialEq
    + From<f32>
    + Add<Output = Self>
    + Add<f32, Output = Self>
    + Mul<Output = Self>
    + Mul<f32, Output = Self>
    + Div<f32, Output = Self>
{
    type Color: Copy + Debug + PartialEq;

    fn min(self, most: f32) -> Self;
    fn max(self, least: f32) -> Self;
    /// 1 above zero, else 0.
    fn step(self) -> Self;
    /// Zero for good: a page's variable may change.
    fn is_zero(self) -> bool;
    fn paint(color: Lch<Self>) -> Self::Color;
    /// Black or white, whichever reads better on `color`.
    fn ink(color: Lch<Self>) -> Self::Color;
    /// `color` read back from the page's property `name`, so what derives from it follows an app that sets the name.
    fn named(color: Lch<Self>, name: &'static str) -> Lch<Self>;

    fn px(self) -> String;
    fn css(color: Self::Color) -> String;
    /// `color`, the page's property `name`, at `alpha`.
    fn faded(color: Self::Color, name: &str, alpha: f32) -> String;
}

/// An OKLCH color in either.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lch<N> {
    pub l: N,
    pub c: N,
    /// Degrees.
    pub h: N,
    pub a: N,
}

impl<N: Num> Lch<N> {
    pub fn new(l: f32, c: f32, h: f32) -> Self {
        Oklch::new(l, c, h).into()
    }

    pub fn with_l(self, l: N) -> Self {
        Self { l, ..self }
    }

    pub fn with_a(self, a: N) -> Self {
        Self { a, ..self }
    }

    pub fn paint(self) -> N::Color {
        N::paint(self)
    }
}

impl<N: Num> From<Oklch> for Lch<N> {
    fn from(Oklch { l, c, h, a }: Oklch) -> Self {
        Self { l: l.into(), c: c.into(), h: h.into(), a: a.into() }
    }
}

impl From<Lch<f32>> for Oklch {
    fn from(Lch { l, c, h, a }: Lch<f32>) -> Self {
        Self { l, c, h, a }
    }
}

impl Num for f32 {
    type Color = Rgba;

    fn min(self, most: f32) -> f32 {
        f32::min(self, most)
    }

    fn max(self, least: f32) -> f32 {
        f32::max(self, least)
    }

    fn step(self) -> f32 {
        if self > 0. { 1. } else { 0. }
    }

    fn is_zero(self) -> bool {
        self == 0.
    }

    fn paint(color: Lch<f32>) -> Rgba {
        Oklch::from(color).into()
    }

    fn ink(color: Lch<f32>) -> Rgba {
        Oklch::from(color).ink().into()
    }

    fn named(color: Lch<f32>, _: &'static str) -> Lch<f32> {
        color
    }

    fn px(self) -> String {
        format!("{}px", num(self))
    }

    fn css(color: Rgba) -> String {
        hex(color)
    }

    fn faded(color: Rgba, _: &str, alpha: f32) -> String {
        hex(Rgba { a: alpha, ..color })
    }
}

/// At most 3 decimals, none trailing.
pub fn num(v: f32) -> String {
    ((v * 1000.).round() / 1000.).to_string()
}

pub fn hex(Rgba { r, g, b, a }: Rgba) -> String {
    let [r, g, b, a] = [r, g, b, a].map(|v| (v.clamp(0., 1.) * 255.).round() as u8);
    if a == 255 { format!("#{r:02x}{g:02x}{b:02x}") } else { format!("#{r:02x}{g:02x}{b:02x}{a:02x}") }
}
