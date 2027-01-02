use std::rc::Rc;

use gpui_kit::{
    AccessibleAction, App, ElementId, FocusHandle, IntoElement, RenderOnce, Role as Aria, SharedString, Stateful, Window, base::StyledExt,
    div, prelude::*,
};

use crate::{
    Role, Text, tokens,
    widgets::{
        Handler, Press, Reach, Size, Variant,
        button::{glyph, icon, pressable},
        control::{DISABLED, id_of},
        forward::{bare, element},
        text::styled,
    },
    words::words,
};

const SIDE: f32 = 30.;
const GLYPH: f32 = 14.;
const VALUE: f32 = 44.;

/// A number between a button that takes a step from it and one that adds it: for a controller, or where nothing is typed.
/// Each button is a stop, so a D-pad walks them; Up and Down step it from either.
#[derive(IntoElement)]
pub struct Stepper {
    name: SharedString,
    value: f64,
    range: (f64, f64),
    step: f64,
    label: Option<Rc<dyn Fn(f64) -> SharedString>>,
    reach: Option<(Reach, [FocusHandle; 2])>,
    disabled: bool,
    on_change: Handler<f64>,
    root: Stateful<gpui_kit::Div>,
}

/// `value` in `range`, moved by `step`; `on_change` gets the next one.
pub fn stepper(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    value: f64,
    range: (f64, f64),
    step: f64,
    on_change: impl Fn(f64, &mut Window, &mut App) + 'static,
) -> Stepper {
    let root = div().id(id).role(Aria::SpinButton);
    Stepper { name: name.into(), value, range, step, label: None, reach: None, disabled: false, on_change: Rc::new(on_change), root }
}

impl Stepper {
    /// Register minus and plus with the screen. The arrows then move between controls.
    pub fn reach(mut self, reach: &Reach, stops: [FocusHandle; 2]) -> Self {
        self.reach = Some((reach.clone(), stops));
        self
    }

    /// The value's words, with its unit; else the number, to the places of its step.
    pub fn label<S: Into<SharedString>>(mut self, label: impl Fn(f64) -> S + 'static) -> Self {
        self.label = Some(Rc::new(move |value| label(value).into()));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

element!(Stepper, root, stateful);

/// Ignore the tail of an `f32` step without rounding small steps to zero.
fn places(mut value: f64) -> usize {
    let epsilon = if value == f64::from(value as f32) { f64::from(f32::EPSILON) } else { f64::EPSILON * 8. };
    for digits in 0..6 {
        if (value - value.round()).abs() <= value.abs() * epsilon {
            return digits;
        }
        value *= 10.;
    }
    6
}

/// `value` `by` steps on, inside `range`, with no more places than it or its step has: sums of a tenth drift.
fn stepped(value: f64, by: f64, step: f64, range: (f64, f64)) -> f64 {
    let scale = 10f64.powi(places(step).max(places(range.0)) as i32);
    (((value + by * step) * scale).round() / scale).clamp(range.0, range.1)
}

impl RenderOnce for Stepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { name, value, range, step, label, reach, disabled, on_change, root } = self;
        let (mut root, style) = bare(root);
        let shown = match label {
            Some(label) => label(value),
            None => window.with_global_id(id_of(&mut root), |id, window| {
                let precision = places(step).max(places(value));
                window.with_element_state(id, |last: Option<(f64, usize, SharedString)>, _| {
                    let text = match last {
                        Some((old, digits, text)) if old == value && digits == precision => text,
                        _ => format!("{value:.precision$}").into(),
                    };
                    (text.clone(), (value, precision, text))
                })
            }),
        };
        let (t, words) = (tokens(cx), words(cx));
        let ink = t.color.text_2;
        let by = move |by: f64, window: &mut Window, cx: &mut App| {
            let next = stepped(value, by, step, range);
            if next != value {
                on_change(next, window, cx);
            }
        };
        let by = Rc::new(by);
        let side = |id: &'static str, name: SharedString, path: &'static str, way: f64| {
            let by = by.clone();
            let end = stepped(value, way, step, range) == value;
            let face = pressable(id, name, Variant::Outline, Role::Neutral, Size::Sm, cx).size(t.px(SIDE)).px_0();
            face.child(icon(path, GLYPH, ink))
                .when_some(reach.as_ref().filter(|_| !disabled), |face, (reach, stops)| {
                    let stop = &stops[usize::from(way > 0.)];
                    reach.stop(face.track_focus(stop), stop)
                })
                // At an end it keeps the focus: a D-pad's user is on it.
                .when(end && !disabled, |face| face.opacity(DISABLED).aria_disabled(true))
                .on_press_unless(disabled, move |_, window, cx| by(way, window, cx))
        };
        let value_text = styled(div(), Text::Field, t).min_w(t.px(VALUE)).text_center().text_color(t.color.text_1).child(shown.clone());
        let (keys, up, down) = (by.clone(), by.clone(), by.clone());
        root.flex()
            .flex_none()
            .items_center()
            .gap(t.u(2.))
            .aria_label(name)
            .aria_disabled(disabled)
            .aria_description(shown)
            .aria_numeric_value(value)
            .aria_min_numeric_value(range.0)
            .aria_max_numeric_value(range.1)
            .child(side("less", words.decrease, glyph::MINUS, -1.))
            .child(value_text.when(disabled, |text| text.opacity(DISABLED)))
            .child(side("more", words.increase, glyph::PLUS, 1.))
            .when(!disabled && reach.is_none(), |root| {
                root.on_key_down(move |event, window, cx| {
                    let way = match event.keystroke.key.as_str() {
                        "down" => -1.,
                        "up" => 1.,
                        _ => return,
                    };
                    keys(way, window, cx);
                    cx.stop_propagation();
                })
            })
            .when(!disabled, |root| {
                root.on_a11y_action(AccessibleAction::Increment, move |_, window, cx| up(1., window, cx))
                    .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| down(-1., window, cx))
            })
            .refine_style(&style)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::testing::{press, sample};

    #[test]
    fn steps_of_a_tenth_do_not_drift_and_stop_at_the_ends() {
        let mut value = 0.;
        for _ in 0..7 {
            value = stepped(value, 1., 0.1, (0., 0.65));
        }
        assert_eq!(value, 0.65);
        assert_eq!(stepped(0.2, 1., 0.1, (0., 1.)), 0.3);
        assert_eq!(stepped(5., -1., 10., (-2.5, 40.)), -2.5);
        assert_eq!((places(0.25), places(5.)), (2, 0));
    }

    #[test]
    fn a_small_step_moves_from_a_fractional_bound_without_showing_float_noise() {
        assert_eq!(stepped(0.00001, 1., 0.0001, (0.00001, 1.)), 0.00011);
        assert_eq!(stepped(0.2, 1., f64::from(0.1_f32), (0., 1.)), 0.3);
    }

    #[test]
    fn a_screen_can_reach_both_buttons_without_arrows_changing_the_value() {
        let reach = Reach::default();
        let told = Rc::new(RefCell::new(Vec::new()));
        let (mut cx, window, _) = sample(220., {
            let (reach, told) = (reach.clone(), told.clone());
            move |window, cx| {
                reach.clear();
                let stops = window.use_keyed_state("ends", cx, |_, cx| [cx.focus_handle(), cx.focus_handle()]);
                let told = told.clone();
                stepper("rate", "Rate", 1., (0., 2.), 0.5, move |value, _, _| told.borrow_mut().push(value))
                    .reach(&reach, stops.read(cx).clone())
                    .into_any_element()
            }
        });
        for side in [crate::widgets::Side::Top, crate::widgets::Side::Right] {
            assert!(cx.update_window(window, |_, window, cx| reach.go(side, window, cx)).unwrap());
            press(&mut cx, window, "up down enter");
        }
        assert_eq!(*told.borrow(), [0.5, 1.5]);
    }

    #[test]
    fn its_buttons_and_the_arrows_step_it_and_an_end_says_nothing() {
        let told = Rc::new(RefCell::new(Vec::new()));
        let (mut cx, window, _) = sample(200., {
            let told = told.clone();
            move |_, _| {
                let told = told.clone();
                stepper("s", "S", 1., (0., 1.), 0.5, move |value, _, _| told.borrow_mut().push(value)).into_any_element()
            }
        });
        press(&mut cx, window, "tab enter down tab enter up");
        assert_eq!(*told.borrow(), [0.5, 0.5], "the value drawn is at its end: plus and Up tell nothing");
    }
}
