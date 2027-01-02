use std::{rc::Rc, time::Duration};

use gpui_kit::{AnyElement, App, ImageSource, IntoElement, SharedString, Window};

use crate::{Role, widgets::Callback};

const TIMEOUT: Duration = Duration::from_secs(5);

pub(super) type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

#[derive(Clone)]
pub(super) struct Action {
    pub label: SharedString,
    pub glyph: Option<&'static str>,
    pub act: Callback,
}

/// A window notification with up to two actions.
#[derive(Clone)]
pub struct Toast {
    pub(super) title: Option<SharedString>,
    pub(super) description: Option<SharedString>,
    pub(super) glyph: Option<&'static str>,
    pub(super) role: Role,
    pub(super) timeout: Option<Duration>,
    pub(super) actions: Vec<Action>,
    /// How far over the window's bottom edge a bar stands.
    pub(super) bar: Option<f32>,
    pub(super) picture: Option<(SharedString, Option<ImageSource>)>,
    pub(super) body: Option<Draw>,
}

/// A toast with a title; `.description(..)` adds a line under it.
pub fn toast(title: impl Into<SharedString>) -> Toast {
    Toast { title: Some(title.into()), description: None, ..note("") }
}

/// A toast of a description alone.
pub fn note(description: impl Into<SharedString>) -> Toast {
    Toast {
        title: None,
        description: Some(description.into()),
        glyph: None,
        role: Role::Neutral,
        timeout: Some(TIMEOUT),
        actions: Vec::new(),
        bar: None,
        picture: None,
        body: None,
    }
}

impl Toast {
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An svg of the app's assets before the text, in place of its tone's.
    pub fn icon(mut self, path: &'static str) -> Self {
        self.glyph = Some(path);
        self
    }

    /// Its tone: its glyph's color, and a stock glyph for success, warning, danger and info.
    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    /// How long it stays, while the pointer and the focus are away; five seconds by default.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// It stays until it is dismissed.
    pub fn sticky(mut self) -> Self {
        self.timeout = None;
        self
    }

    /// A bar at the middle of the window's bottom edge, `above` px over it: what is tried until its user decides, whatever
    /// the look of the others. It stays, and takes the place of the bar before it. Escape is its first action's, whose
    /// button shows the key, unless something open around the focus closes by it.
    pub fn bar(mut self, above: f32) -> Self {
        self.bar = Some(above);
        self.sticky()
    }

    /// Before a bar's text.
    pub fn picture(mut self, name: impl Into<SharedString>, art: Option<ImageSource>) -> Self {
        self.picture = Some((name.into(), art));
        self
    }

    /// Between a bar's text and its actions, made anew whenever the window is drawn: a pick of what is tried.
    pub fn body<E: IntoElement>(mut self, draw: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self {
        self.body = Some(Rc::new(move |window, cx| draw(window, cx).into_any_element()));
        self
    }

    /// Dismiss, then run `act`. Of two actions the second is primary.
    pub fn action(mut self, label: impl Into<SharedString>, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.actions.push(Action { label: label.into(), glyph: None, act: Rc::new(act) });
        self
    }

    /// An action with a leading glyph on the card. The edge look keeps the label alone.
    pub fn action_with_icon(
        mut self,
        label: impl Into<SharedString>,
        path: &'static str,
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.actions.push(Action { label: label.into(), glyph: Some(path), act: Rc::new(act) });
        self
    }

    pub(super) fn words(&self) -> (SharedString, Option<SharedString>) {
        match (&self.title, &self.description) {
            (Some(title), detail) => (title.clone(), detail.clone()),
            (None, description) => (description.clone().unwrap_or_default(), None),
        }
    }

    pub(super) fn settled(mut self) -> Self {
        let clean = |s: SharedString| {
            let trimmed = s.trim_end();
            if trimmed.len() == s.len() && !s.contains("\r\n") { s } else { trimmed.replace("\r\n", "\n").into() }
        };
        // An explicit blank line still reserves the edge layout's detail slot.
        self.title = self.title.filter(|s| !s.is_empty()).map(clean);
        self.description = self.description.filter(|s| !s.is_empty()).map(clean);
        self
    }
}
