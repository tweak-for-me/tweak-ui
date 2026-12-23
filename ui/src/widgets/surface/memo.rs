use gpui_kit::{App, AppContext, Entity, EntityId, IntoElement, View, ViewElement, Window};

use super::Row;

/// A row kept as it was drawn, a view of its own: its hover, tips and animations draw it alone.
struct Memo<D> {
    view: Entity<()>,
    draw: D,
}

impl<E: IntoElement, D: FnOnce(&mut Window, &mut App) -> E + 'static> View for Memo<D> {
    fn entity_id(&self) -> Option<EntityId> {
        Some(self.view.entity_id())
    }

    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Read, or what is notified in the row would draw no frame.
        self.view.read(cx);
        (self.draw)(window, cx)
    }
}

impl Row {
    /// In `Rows::measured`, a row drawn again only when an entity it read, its place or `revision` changes: `revision`
    /// stands for all else it shows. Anywhere else a row like any other.
    pub fn memo(revision: u64, draw: impl FnOnce(&mut Window, &mut App) -> Row + 'static) -> Self {
        Self(Box::new(move |place, window, cx| {
            let width = place.width;
            let revision = gpui_kit::hash(&(revision, place.at == 0, place.at == place.last, place.inside));
            let draw = move |window: &mut Window, cx: &mut App| {
                let Row(body) = draw(window, cx);
                body(place, window, cx)
            };
            let Some(width) = width else { return draw(window, cx) };
            let view = window.with_global_id("memo".into(), |id, window| {
                window.with_element_state(id, |view: Option<Entity<()>>, _| {
                    let view = view.unwrap_or_else(|| cx.new(|_| ()));
                    (view.clone(), view)
                })
            });
            ViewElement::new(Memo { view, draw }).cached_tall(width, revision).into_any_element()
        }))
    }
}
