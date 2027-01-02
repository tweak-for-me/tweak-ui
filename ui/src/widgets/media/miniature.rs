use std::{fmt::Write, sync::Arc};

use gpui_kit::{Image, ImageFormat, ImageSource};
use tweak_theme::{Pattern, Theme, hex};

/// A look's cover. Make once when the resolved look changes, then share it like any other `picture` source.
/// Only colors and geometry go into the drawing, never a media URL or a running effect.
pub fn miniature(theme: &Theme) -> ImageSource {
    Arc::new(Image::from_bytes(ImageFormat::Svg, drawing(theme).into_bytes())).into()
}

fn drawing(theme: &Theme) -> String {
    let (c, stage, materials) = (&theme.palette, &theme.stage, &theme.material);
    let (bright, dim, accent) = (hex(c.text_1), hex(c.text_3), hex(c.accent.base));
    let (bar, panel, edge) = (hex(materials.bar.fill), hex(materials.panel.fill), hex(c.stroke_2));
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="480" height="300" viewBox="0 0 160 100">
<rect width="160" height="100" fill="{}"/>"#,
        hex(stage.base)
    );
    for blob in &stage.blobs {
        let (x, y) = blob.at;
        let (w, h) = blob.radii;
        write!(svg, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{}"/>"#, x * 160., y * 100., w * 160., h * 100., hex(blob.color))
            .unwrap();
    }
    if let Some(pattern) = stage.pattern {
        let stroke = match pattern {
            Pattern::Grid { color, .. } => format!(r#"<path d="M0 8V0H8" stroke="{}" stroke-width=".8" fill="none"/>"#, hex(color)),
            Pattern::Dots { color, .. } => format!(r#"<circle cx="4" cy="4" r=".55" fill="{}"/>"#, hex(color)),
        };
        write!(svg, r##"<defs><pattern id="ground" patternUnits="userSpaceOnUse" width="8" height="8">{stroke}</pattern></defs><rect width="160" height="100" fill="url(#ground)"/>"##).unwrap();
    }
    if stage.effect.is_some() {
        for i in 0..48 {
            let (x, y) = ((i * 73) % 160, (i * i * 9 + i * 17) % 97);
            let r = if i % 4 == 0 { 0.75 } else { 0.4 };
            write!(svg, r#"<circle cx="{x}" cy="{y}" r="{r}" fill="{bright}" opacity=".7"/>"#).unwrap();
        }
    }
    write!(
        svg,
        r#"
<g fill="{bar}"><rect width="160" height="8"/><rect y="8" width="34" height="88"/></g>
<g stroke="{edge}" stroke-width=".6" fill="none"><path d="M0 8h160M34 8v88"/>
<rect x="62" y="2" width="38" height="4" rx="1"/><rect x="41" y="35" width="24" height="4" rx="1"/></g>
<rect y="20" width="34" height="7" fill="{accent}" opacity=".18"/>
<path d="M5 3h14v2H5zM41 24h52v7H41z" fill="{bright}"/>
<rect x="134" y="13" width="20" height="7" rx="2" fill="{accent}"/>
<g fill="{panel}" stroke="{edge}" stroke-width=".6">
<rect x="41" y="48" width="72" height="28" rx="2"/><rect x="117" y="48" width="37" height="28" rx="2"/>
<rect x="41" y="80" width="113" height="20" rx="2"/></g>
<path d="M121 53h22v5h-22zM45 84h28v2H45zM45 89h28v2H45z" fill="{dim}"/>
<g fill="{accent}"><rect x="140" y="83.5" width="9" height="3" rx="1"/><rect x="140" y="88.5" width="9" height="3" rx="1"/></g>"#
    )
    .unwrap();
    for (i, width) in [16, 12, 18, 13, 15, 10, 17].into_iter().enumerate() {
        let y = 22. + i as f32 * 7.5;
        let ink = if i == 0 { &accent } else { &dim };
        write!(svg, r#"<rect x="4" y="{y}" width="3" height="3" rx=".5" fill="{dim}"/><rect x="10" y="{}" width="{width}" height="2" fill="{ink}"/>"#, y + 0.5).unwrap();
    }
    write!(svg, r#"<rect y="96" width="160" height="4" fill="{bar}"/><path d="M0 96h160" stroke="{edge}" stroke-width=".6"/></svg>"#)
        .unwrap();
    svg
}

#[cfg(test)]
mod tests {
    use super::*;
    use tweak_theme::{Knobs, Overrides, Stage, resolve};

    #[test]
    fn a_look_draws_its_own_ground_but_never_loads_its_media() {
        let page = |stage| {
            let knobs = Knobs { stage, media: Some("private.jpg".into()), ..Knobs::default() };
            drawing(&resolve(&knobs, &Overrides::default(), None))
        };
        assert!(page(Stage::Grid).contains("<pattern"));
        assert!(page(Stage::Noisy).contains("<ellipse"));
        assert!(page(Stage::Snow).contains("<circle"));
        assert!(!page(Stage::Image).contains("private.jpg"));
        assert_eq!(page(Stage::Snow), page(Stage::Snow));
    }
}
