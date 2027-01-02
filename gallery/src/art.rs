//! Pictures for the samples: drawings of our own, so a story needs no file and no network.

use std::sync::{Arc, LazyLock};

use gpui_kit::{Image, ImageFormat, ImageSource};

const MOON: &str = r##"<rect width="300" height="400" fill="#102a26"/><circle cx="135" cy="125" r="62" fill="#b8f0c8"/><circle cx="165" cy="115" r="54" fill="#102a26"/><path d="M45 400C60 330 110 280 150 265C190 280 240 330 255 400z" fill="#e07b3c"/>"##;
const COMPASS: &str = r##"<rect width="300" height="400" fill="#2a0e14"/><circle cx="150" cy="200" r="78" fill="none" stroke="#d9a04a" stroke-width="14"/><path d="M150 70L172 200L150 330L128 200zM20 200L150 178L280 200L150 222z" fill="#a8403a"/>"##;
const CITY: &str = r##"<rect width="300" height="400" fill="#f5e52a"/><path d="M0 290L110 240L140 265L300 200V400H0z" fill="#16161a"/><path d="M40 90H190V104H40zM215 90H260V104H215zM40 120H130V134H40z" fill="#16161a"/><path d="M30 330H130V340H30zM170 310H260V320H170z" fill="#37c6e6"/>"##;
const TORCH: &str = r##"<rect width="300" height="400" fill="#14233f"/><path d="M150 60C215 150 205 220 150 235C95 220 85 150 150 60z" fill="#ff7a3c"/><circle cx="150" cy="180" r="24" fill="#ffe08a"/><path d="M118 235H182L200 400H100z" fill="#30507f"/>"##;
const FIELD: &str = r##"<rect width="300" height="400" fill="#8fd0ee"/><circle cx="220" cy="90" r="42" fill="#ffe07a"/><path d="M0 220Q150 150 300 230V400H0z" fill="#63a24c"/><path d="M60 400L95 250M150 400V245M240 400L205 250" stroke="#8a5a34" stroke-width="12"/>"##;

static ART: LazyLock<[Arc<Image>; 5]> = LazyLock::new(|| {
    [MOON, COMPASS, CITY, TORCH, FIELD].map(|drawn| {
        let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="300" height="400" viewBox="0 0 300 400">{drawn}</svg>"#);
        Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes()))
    })
});

/// Names for what is pictured, in no story's words.
pub const NAMES: [&str; 5] = ["Velvet Tides", "Ashfall Frontier", "Rust Mesa", "Hollow Lantern", "Summer Field"];

pub fn art(at: usize) -> Option<ImageSource> {
    Some(ART[at % ART.len()].clone().into())
}

pub fn name(at: usize) -> &'static str {
    NAMES[at % NAMES.len()]
}
