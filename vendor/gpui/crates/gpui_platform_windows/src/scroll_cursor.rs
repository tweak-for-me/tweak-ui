//! Fork: the cursors of a scroll by the middle button, drawn for the monitor's scale. A dot with a chevron the way it
//! goes, and at its mark a chevron each way in a ring. White on a dark edge, to show on any page.

use std::{collections::HashMap, f32::consts::FRAC_1_SQRT_2, sync::Mutex};

use gpui::ScrollCursor;
use gpui_util::ResultExt;
use windows::Win32::{
    Foundation::POINT,
    Graphics::Gdi::*,
    UI::{HiDpi::*, WindowsAndMessaging::*},
};

use crate::SafeCursor;

// In pixels at 100%, from the hotspot in the middle.
const SIDE: f32 = 32.;
const DOT: f32 = 2.5;
const LINE: f32 = 2.;
const TIP: f32 = 8.5;
/// From a chevron's tip to its end, across and back along its way.
const ARM: (f32, f32) = (4., -3.7);
const RING: f32 = 12.;
const RING_LINE: f32 = 1.5;
const EDGE: f32 = 1.;
const EDGE_ALPHA: f32 = 0.8;
const DISC_ALPHA: f32 = 0.5;

pub(crate) fn load(way: ScrollCursor) -> Option<HCURSOR> {
    static DRAWN: Mutex<Option<HashMap<(ScrollCursor, u32), SafeCursor>>> = Mutex::new(None);
    let dpi = dpi_at_pointer();
    let mut drawn = DRAWN.lock().ok()?;
    let drawn = drawn.get_or_insert_default();
    if let Some(cursor) = drawn.get(&(way, dpi)) {
        return Some(**cursor);
    }
    let cursor = create(way, dpi as f32 / USER_DEFAULT_SCREEN_DPI as f32).log_err()?;
    drawn.insert((way, dpi), cursor.into());
    Some(cursor)
}

fn dpi_at_pointer() -> u32 {
    let (mut at, mut dpi, mut same) = (POINT::default(), USER_DEFAULT_SCREEN_DPI, 0);
    unsafe {
        GetCursorPos(&mut at).log_err();
        let monitor = MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same).log_err();
    }
    dpi
}

fn create(way: ScrollCursor, scale: f32) -> windows::core::Result<HCURSOR> {
    let (side, pixels) = draw(way, scale);
    // Read only where the color has no alpha; its rows are of whole words.
    let mask = vec![0xff_u8; side.div_ceil(16) * 2 * side];
    unsafe {
        let (width, height) = (side as i32, side as i32);
        let color = CreateBitmap(width, height, 1, 32, Some(pixels.as_ptr().cast()));
        let mask = CreateBitmap(width, height, 1, 1, Some(mask.as_ptr().cast()));
        let cursor = CreateIconIndirect(&ICONINFO {
            fIcon: false.into(),
            xHotspot: side as u32 / 2,
            yHotspot: side as u32 / 2,
            hbmMask: mask,
            hbmColor: color,
        });
        _ = DeleteObject(color.into());
        _ = DeleteObject(mask.into());
        cursor.map(|cursor| HCURSOR(cursor.0))
    }
}

/// The ways its chevrons point, and whether it rests.
fn chevrons(way: ScrollCursor) -> (&'static [(f32, f32)], bool) {
    const D: f32 = FRAC_1_SQRT_2;
    match way {
        ScrollCursor::UpDown => (&[(0., -1.), (0., 1.)], true),
        ScrollCursor::LeftRight => (&[(-1., 0.), (1., 0.)], true),
        ScrollCursor::All => (&[(0., -1.), (0., 1.), (-1., 0.), (1., 0.)], true),
        ScrollCursor::Up => (&[(0., -1.)], false),
        ScrollCursor::Down => (&[(0., 1.)], false),
        ScrollCursor::Left => (&[(-1., 0.)], false),
        ScrollCursor::Right => (&[(1., 0.)], false),
        ScrollCursor::UpLeft => (&[(-D, -D)], false),
        ScrollCursor::UpRight => (&[(D, -D)], false),
        ScrollCursor::DownLeft => (&[(-D, D)], false),
        ScrollCursor::DownRight => (&[(D, D)], false),
    }
}

/// Its side and its pixels, BGRA with a straight alpha.
fn draw(way: ScrollCursor, scale: f32) -> (usize, Vec<u8>) {
    let (ways, rests) = chevrons(way);
    // Four with whole arms would close into a square.
    let arm = if ways.len() > 2 { 0.6 } else { 1. };
    let arm = (ARM.0 * arm, ARM.1 * arm);
    let side = (SIDE * scale).round() as usize;
    let cover = |distance: f32| (0.5 - distance * scale).clamp(0., 1.);
    let at = |index: usize| (index as f32 + 0.5 - side as f32 / 2.) / scale;
    let mut pixels = Vec::with_capacity(side * side * 4);
    for index in 0..side * side {
        let (x, y) = (at(index % side), at(index / side));
        let away = x.hypot(y);
        let mut shape = away - DOT;
        for (dx, dy) in ways {
            let (across, along) = ((x * dy - y * dx).abs(), x * dx + y * dy - TIP);
            let share = (across * arm.0 + along * arm.1) / (arm.0 * arm.0 + arm.1 * arm.1);
            let share = share.clamp(0., 1.);
            let line = (across - arm.0 * share).hypot(along - arm.1 * share) - LINE / 2.;
            shape = shape.min(line);
        }
        let mut dark = 0.;
        if rests {
            shape = shape.min((away - RING).abs() - RING_LINE / 2.);
            dark = cover(away - RING) * DISC_ALPHA;
        }
        let white = cover(shape);
        let dark = (cover(shape - EDGE) * EDGE_ALPHA).max(dark) * (1. - white);
        let alpha = white + dark;
        let level = if alpha > 0. { white / alpha } else { 0. };
        let [level, alpha] = [level, alpha].map(|part| (part * 255.).round() as u8);
        pixels.extend([level, level, level, alpha]);
    }
    (side, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_points_its_way_at_any_scale() {
        for scale in [1., 1.5, 2.25] {
            let alpha = |way, x: f32, y: f32| {
                let (side, pixels) = draw(way, scale);
                let at = |along: f32| ((along + SIDE / 2.) * scale) as usize;
                pixels[(at(y) * side + at(x)) * 4 + 3]
            };
            assert_eq!(alpha(ScrollCursor::Up, 0., 0.), 255, "the dot");
            assert_eq!(alpha(ScrollCursor::Up, 0., 8.), 0);
            assert!(alpha(ScrollCursor::Up, 0., -8.) > 200);
            assert!(alpha(ScrollCursor::Right, 8., 0.) > 200);
            assert!(alpha(ScrollCursor::DownLeft, -6., 6.) > 200);
            assert!(alpha(ScrollCursor::UpDown, 8., 0.) > 100, "the disc");
            assert_eq!(alpha(ScrollCursor::UpDown, -15.5, -15.5), 0);
        }
    }

    #[test]
    fn windows_takes_what_is_drawn() {
        assert!(load(ScrollCursor::All).is_some_and(|cursor| !cursor.is_invalid()));
    }
}
