//! What a map's region outlines cost a frame: stroked, binned, copied for the GPU.
use gpui::{ContentMask, PaintedPath, PathBuilder, Pixels, Point, black, bounds, point, px, size};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::{Duration, Instant},
};

struct Counting;
static BYTES: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Relaxed);
        CALLS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        unsafe { System.dealloc(at, layout) }
    }
    unsafe fn realloc(&self, at: *mut u8, layout: Layout, new: usize) -> *mut u8 {
        BYTES.fetch_add(new.saturating_sub(layout.size()), Relaxed);
        CALLS.fetch_add(1, Relaxed);
        unsafe { System.realloc(at, layout, new) }
    }
}
#[global_allocator]
static ALLOC: Counting = Counting;

fn ring(corners: usize, center: (f32, f32), radius: f32) -> Vec<Point<Pixels>> {
    (0..corners)
        .map(|n| {
            let turn = n as f32 / corners as f32 * std::f32::consts::TAU;
            let reach = radius * (1. + 0.12 * (turn * 9.).sin());
            point(
                px(center.0 + reach * turn.cos()),
                px(center.1 + reach * turn.sin()),
            )
        })
        .collect()
}

fn main() {
    // (regions, corners, radius in view pixels): whole map in view, then zoomed in.
    for (regions, corners, radius) in [
        (12, 60, 90.),
        (12, 60, 600.),
        (40, 400, 90.),
        (40, 400, 600.),
        (12, 300, 90.),
        (12, 300, 2000.),
    ] {
        let rings: Vec<_> = (0..regions)
            .map(|n| {
                ring(
                    corners,
                    (100. + (n * 173 % 1000) as f32, 100. + (n * 97 % 600) as f32),
                    radius,
                )
            })
            .collect();
        let mask = ContentMask {
            bounds: bounds(point(px(0.), px(0.)), size(px(1200.), px(800.))),
        };
        let mut times = [Duration::ZERO; 3];
        let mut bytes = [0usize; 3];
        let (mut paints, mut curves, mut tiles) = (Vec::new(), Vec::new(), Vec::new());
        const FRAMES: u32 = 200;
        for _ in 0..FRAMES {
            let mut step = |at: usize, started: Instant, before: usize| {
                times[at] += started.elapsed();
                bytes[at] += BYTES.load(Relaxed) - before;
            };
            let (started, before) = (Instant::now(), BYTES.load(Relaxed));
            let paths: Vec<_> = rings
                .iter()
                .map(|ring| {
                    let mut builder = PathBuilder::stroke(px(2.));
                    builder.move_to(ring[0]);
                    ring[1..].iter().for_each(|corner| builder.line_to(*corner));
                    builder.close();
                    builder.build().unwrap()
                })
                .collect();
            step(0, started, before);
            let (started, before) = (Instant::now(), BYTES.load(Relaxed));
            let painted: Vec<_> = paths
                .into_iter()
                .map(|path| PaintedPath::new(path, 1., mask.clone(), black().into()))
                .collect();
            step(1, started, before);
            let (started, before) = (Instant::now(), BYTES.load(Relaxed));
            (paints.clear(), curves.clear(), tiles.clear());
            painted
                .iter()
                .for_each(|path| path.append_to(&mut paints, &mut curves, &mut tiles));
            step(2, started, before);
        }
        let ms = times.map(|t| t.as_secs_f64() * 1000. / f64::from(FRAMES));
        let kb = bytes.map(|b| b / FRAMES as usize / 1024);
        println!(
            "{regions} x {corners}, radius {radius}: stroke {:.3} ms {} KB, bin {:.3} ms {} KB, copy {:.3} ms {} KB; {} curves {} tiles",
            ms[0],
            kb[0],
            ms[1],
            kb[1],
            ms[2],
            kb[2],
            curves.len(),
            tiles.len()
        );
    }
}
