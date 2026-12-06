//! The stack's lifecycle, without a window: at most `LIMIT` shown, the newest first, the rest waiting their turn; a key
//! shown or waiting is replaced in place; a toast's time runs only while it is shown, then it leaves for `LEAVE`.

use std::{collections::VecDeque, mem, time::Instant};

use gpui_kit::SharedString;

use super::EdgeToast;
use crate::motion::LEAVE;

pub(super) const LIMIT: usize = 3;

pub(super) struct Shown {
    pub id: u64,
    key: SharedString,
    pub toast: EdgeToast,
    pub ends: Instant,
    /// Leaving: when its exit ends.
    pub gone: Option<Instant>,
}

impl Shown {
    /// How much of its time is left, 0 to 1.
    pub fn left(&self, now: Instant) -> f32 {
        let total = self.toast.timeout.as_secs_f32().max(f32::MIN_POSITIVE);
        (self.ends.saturating_duration_since(now).as_secs_f32() / total).min(1.)
    }
}

#[derive(Default)]
pub(super) struct Stack {
    pub shown: Vec<Shown>,
    waiting: VecDeque<(SharedString, EdgeToast)>,
    next: u64,
}

impl Stack {
    /// The toast it replaced, if any.
    pub fn push(&mut self, key: SharedString, toast: EdgeToast, now: Instant) -> Option<EdgeToast> {
        if let Some(shown) = self.shown.iter_mut().find(|shown| shown.key == key && shown.gone.is_none()) {
            shown.ends = now + toast.timeout;
            return Some(mem::replace(&mut shown.toast, toast));
        }
        if let Some((_, waiting)) = self.waiting.iter_mut().find(|(waiting, _)| *waiting == key) {
            return Some(mem::replace(waiting, toast));
        }
        self.waiting.push_back((key, toast));
        self.admit(now);
        None
    }

    /// One shown leaves; one waiting goes at once, and comes back.
    pub fn dismiss(&mut self, key: &str, now: Instant) -> Option<EdgeToast> {
        if let Some(at) = self.waiting.iter().position(|(waiting, _)| waiting == key) {
            return self.waiting.remove(at).map(|(_, toast)| toast);
        }
        if let Some(shown) = self.shown.iter_mut().find(|shown| shown.key == key && shown.gone.is_none()) {
            shown.gone = Some(now + LEAVE);
        }
        None
    }

    /// Those whose time ran out leave, those that left go and come back, the waiting take their places.
    pub fn advance(&mut self, now: Instant) -> Vec<EdgeToast> {
        for shown in &mut self.shown {
            if shown.gone.is_none() && shown.ends <= now {
                shown.gone = Some(now + LEAVE);
            }
        }
        let gone = self.shown.extract_if(.., |shown| shown.gone.is_some_and(|gone| gone <= now)).map(|shown| shown.toast).collect();
        self.admit(now);
        gone
    }

    /// Every toast, at once.
    pub fn clear(&mut self) -> Vec<EdgeToast> {
        let shown = self.shown.drain(..).map(|shown| shown.toast);
        shown.chain(self.waiting.drain(..).map(|(_, toast)| toast)).collect()
    }

    /// When the next one leaves or goes.
    pub fn deadline(&self) -> Option<Instant> {
        self.shown.iter().map(|shown| shown.gone.unwrap_or(shown.ends)).min()
    }

    pub fn is_empty(&self) -> bool {
        self.shown.is_empty() && self.waiting.is_empty()
    }

    pub fn toasts(&self) -> impl Iterator<Item = &EdgeToast> {
        self.shown.iter().map(|shown| &shown.toast).chain(self.waiting.iter().map(|(_, toast)| toast))
    }

    fn admit(&mut self, now: Instant) {
        while self.shown.len() < LIMIT {
            let Some((key, toast)) = self.waiting.pop_front() else { break };
            self.shown.insert(0, Shown { id: self.next, key, ends: now + toast.timeout, toast, gone: None });
            self.next += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::widgets::edge_toast;

    const TTL: Duration = Duration::from_secs(5);

    fn titles(stack: &Stack) -> Vec<&str> {
        stack.shown.iter().map(|shown| &*shown.toast.title).collect()
    }

    fn push(stack: &mut Stack, key: &'static str, now: Instant) -> Option<EdgeToast> {
        stack.push(key.into(), edge_toast(key).timeout(TTL), now)
    }

    #[test]
    fn the_newest_shows_first_and_a_fourth_waits_for_a_place() {
        let (mut stack, now) = (Stack::default(), Instant::now());
        for key in ["a", "b", "c", "d"] {
            push(&mut stack, key, now);
        }
        assert_eq!(titles(&stack), ["c", "b", "a"]);
        stack.advance(now + TTL);
        assert_eq!(titles(&stack), ["c", "b", "a"], "leaving, they still hold their places");
        stack.advance(now + TTL + LEAVE);
        assert_eq!(titles(&stack), ["d"]);
    }

    #[test]
    fn a_waiting_toasts_time_starts_once_it_shows() {
        let (mut stack, now) = (Stack::default(), Instant::now());
        for key in ["a", "b", "c", "d"] {
            push(&mut stack, key, now);
        }
        stack.advance(now + TTL);
        let shows = now + TTL + LEAVE;
        stack.advance(shows);
        assert_eq!(stack.shown[0].ends, shows + TTL);
    }

    #[test]
    fn a_key_shown_is_replaced_in_place_with_its_time_anew() {
        let (mut stack, now) = (Stack::default(), Instant::now());
        for key in ["a", "b", "c"] {
            push(&mut stack, key, now);
        }
        let later = now + Duration::from_secs(2);
        let id = stack.shown[1].id;
        let old = stack.push("b".into(), edge_toast("b2").timeout(TTL), later);
        assert_eq!(old.map(|old| old.title), Some("b".into()));
        assert_eq!(titles(&stack), ["c", "b2", "a"]);
        assert_eq!((stack.shown[1].id, stack.shown[1].ends), (id, later + TTL));
    }

    #[test]
    fn a_key_waiting_is_replaced_in_its_turn() {
        let (mut stack, now) = (Stack::default(), Instant::now());
        for key in ["a", "b", "c", "d", "e"] {
            push(&mut stack, key, now);
        }
        stack.push("d".into(), edge_toast("d2").timeout(TTL), now);
        stack.advance(now + TTL);
        stack.advance(now + TTL + LEAVE);
        assert_eq!(titles(&stack), ["e", "d2"]);
    }

    #[test]
    fn a_dismissed_toast_leaves_then_goes() {
        let (mut stack, now) = (Stack::default(), Instant::now());
        push(&mut stack, "a", now);
        stack.dismiss("a", now);
        assert_eq!(stack.deadline(), Some(now + LEAVE));
        assert!(stack.push("a".into(), edge_toast("a2").timeout(TTL), now).is_none(), "a leaving one is not replaced");
        let gone = stack.advance(now + LEAVE);
        assert_eq!(gone.len(), 1);
        assert_eq!(titles(&stack), ["a2"]);
    }

    #[test]
    fn the_deadline_is_the_first_end() {
        let (mut stack, now) = (Stack::default(), Instant::now());
        push(&mut stack, "a", now);
        push(&mut stack, "b", now + Duration::from_secs(1));
        assert_eq!(stack.deadline(), Some(now + TTL));
        assert!(Stack::default().deadline().is_none());
    }
}
