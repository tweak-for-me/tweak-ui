use std::time::Duration;

use gpui_kit::{ScrollDelta, point, px};

use super::Run;

#[test]
fn another_notch_keeps_the_speed_then_picks_up_the_added_distance() {
    let mut run = Run::new(50.);
    let scroll = run.page.scroll.clone();
    let notch = run.immediate_y(-3.);
    run.smooth(120);
    run.wheel(-3.);
    run.frame(8);
    let first = scroll.offset().y;
    assert!(first / notch > 0.06);
    for gap in [0, 80] {
        scroll.set_offset(Default::default());
        run.wheel(-3.);
        let previous = if gap == 0 {
            first
        } else {
            run.frame(gap - 8);
            let before = scroll.offset().y;
            run.frame(8);
            scroll.offset().y - before
        };
        let at = scroll.offset().y;
        run.wheel(-3.);
        run.frame(8);
        let ratio = (scroll.offset().y - at) / previous;
        assert!((0.9..1.1).contains(&ratio), "gap {gap}, speed ratio {ratio}");
        run.frame(42);
        let response = (scroll.offset().y - at) / notch;
        assert!(response > 0.37, "gap {gap}, 50 ms response {response}");
        run.frame(150);
        assert_eq!(scroll.offset().y, notch * 2.);
        assert_eq!(run.frame(8), 0);
    }
}

#[test]
fn longer_travel_shortens_the_glide_without_losing_distance() {
    let mut run = Run::new(50.);
    let scroll = run.page.scroll.clone();
    let line = run.immediate_y(-1.);
    run.smooth(120);
    for (distance, duration) in [(90., 200), (300., 150), (480., 100), (720., 100)] {
        scroll.set_offset(Default::default());
        let target = px(-distance);
        run.wheel(-(target / line));
        run.frame(duration - 16);
        let before = scroll.offset().y;
        assert!(before > target && before < target * 0.9, "{distance}: {before:?}");
        run.frame(16);
        assert!((scroll.offset().y - target).abs() < px(0.01));
        assert_eq!(run.frame(8), 0);
    }
}

#[test]
fn notches_between_paints_follow_the_same_path_as_separate_frames() {
    let movement = |paint| {
        let mut run = Run::new(50.);
        run.smooth(120);
        for _ in 0..3 {
            run.wheel(-3.);
            if paint {
                run.frame(12);
            } else {
                run.cx.executor().advance_clock(Duration::from_millis(12));
            }
        }
        [0, 8, 50, 150].map(|ms| {
            run.frame(ms);
            run.page.scroll.offset().y
        })
    };
    for (batched, separate) in movement(false).into_iter().zip(movement(true)) {
        assert!((batched - separate).abs() < px(0.01), "{batched:?} vs {separate:?}");
    }
}

#[test]
fn a_late_frame_carries_the_previous_motion_without_aging_the_new_notch() {
    let mut run = Run::new(50.);
    let scroll = run.page.scroll.clone();
    let notch = run.immediate_y(-3.);
    run.smooth(120);
    run.wheel(-3.);
    run.frame(16);
    run.cx.executor().advance_clock(Duration::from_millis(194));
    run.wheel(-3.);
    run.frame(1);
    let moved = scroll.offset().y / notch;
    assert!((1.0..1.02).contains(&moved), "moved {moved} notches");
    run.frame(199);
    assert_eq!(scroll.offset().y, notch * 2.);
}

#[test]
fn a_reflow_before_reaching_the_edge_keeps_the_full_notch() {
    let mut run = Run::new(50.);
    let scroll = run.page.scroll.clone();
    let notch = run.immediate_y(-3.);
    let start = -scroll.max_offset().y - notch * 0.5;
    scroll.set_offset(point(px(0.), start));
    run.smooth(120);
    run.wheel(-3.);
    run.frame(16);
    scroll.adjust_for_reflow(point(px(0.), -notch));
    run.frame(184);
    assert_eq!(scroll.offset().y, start);
}

#[test]
fn a_sideways_notch_does_not_retime_the_vertical_glide() {
    let mut run = Run::new(50.);
    let scroll = run.page.scroll.clone();
    let target = run.immediate_y(-3.);
    run.smooth(120);
    run.wheel(-3.);
    run.frame(100);
    run.cx.executor().advance_clock(Duration::from_millis(15));
    run.send(ScrollDelta::Lines(point(-1., 0.)));
    run.frame(1);
    assert!(scroll.offset().x > px(-0.5), "{:?}", scroll.offset().x);
    run.frame(84);
    assert_eq!(scroll.offset().y, target);
    let x = scroll.offset().x;
    run.frame(115);
    assert!(scroll.offset().x < x && x < px(0.));
}
