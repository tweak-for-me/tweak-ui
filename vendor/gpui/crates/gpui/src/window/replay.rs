//! Fork: the views cached inside a replayed one.

use super::*;
use crate::view::ViewElementState;

impl PrepaintStateIndex {
    /// This index of a range that began at `from`, in its copy that begins at `to`.
    fn moved(&self, from: &Self, to: &Self) -> Self {
        Self {
            hitboxes_index: self.hitboxes_index - from.hitboxes_index + to.hitboxes_index,
            tooltips_index: self.tooltips_index - from.tooltips_index + to.tooltips_index,
            deferred_draws_index: self.deferred_draws_index - from.deferred_draws_index
                + to.deferred_draws_index,
            dispatch_tree_index: self.dispatch_tree_index - from.dispatch_tree_index
                + to.dispatch_tree_index,
            accessed_element_states_index: self.accessed_element_states_index
                - from.accessed_element_states_index
                + to.accessed_element_states_index,
            line_layout_index: self
                .line_layout_index
                .moved(&from.line_layout_index, &to.line_layout_index),
        }
    }
}

impl PaintIndex {
    /// As [`PrepaintStateIndex::moved`].
    fn moved(&self, from: &Self, to: &Self) -> Self {
        Self {
            scene_index: self.scene_index - from.scene_index + to.scene_index,
            #[cfg(any(test, feature = "test-support"))]
            debug_bounds_index: self.debug_bounds_index - from.debug_bounds_index
                + to.debug_bounds_index,
            mouse_listeners_index: self.mouse_listeners_index - from.mouse_listeners_index
                + to.mouse_listeners_index,
            input_handlers_index: self.input_handlers_index - from.input_handlers_index
                + to.input_handlers_index,
            cursor_styles_index: self.cursor_styles_index - from.cursor_styles_index
                + to.cursor_styles_index,
            window_control_hitboxes_index: self.window_control_hitboxes_index
                - from.window_control_hitboxes_index
                + to.window_control_hitboxes_index,
            accessed_element_states_index: self.accessed_element_states_index
                - from.accessed_element_states_index
                + to.accessed_element_states_index,
            tab_handle_index: self.tab_handle_index - from.tab_handle_index + to.tab_handle_index,
            line_layout_index: self
                .line_layout_index
                .moved(&from.line_layout_index, &to.line_layout_index),
            painted_images_index: self.painted_images_index - from.painted_images_index
                + to.painted_images_index,
        }
    }
}

impl Window {
    /// What `layout`, earlier in this frame, used counts as used from here on too: a view replays with its prepaint
    /// alone, and keeps by it the state and the lines its layout made.
    pub(crate) fn use_layout_again(&mut self, layout: &Range<PrepaintStateIndex>) {
        let states =
            layout.start.accessed_element_states_index..layout.end.accessed_element_states_index;
        self.next_frame
            .accessed_element_states
            .extend_from_within(states);
        self.text_system
            .use_layouts_again(&layout.start.line_layout_index);
    }

    /// A view replayed what it painted in the last frame, `painted`, as `prepaint` and `paint` (each: from, to) say.
    /// The views cached inside it moved with it: they can replay in the next frame, and what they read still redraws
    /// them.
    pub(crate) fn carry_cached_views(
        &mut self,
        painted: Range<PaintIndex>,
        paint_start: &PaintIndex,
        prepaint: (&PrepaintStateIndex, &PrepaintStateIndex),
    ) {
        let Frame {
            accessed_element_states,
            element_states,
            ..
        } = &mut self.rendered_frame;
        let inside =
            painted.start.accessed_element_states_index..painted.end.accessed_element_states_index;
        for key in &accessed_element_states[inside] {
            if key.1 != TypeId::of::<ViewElementState>() {
                continue;
            }
            let state = element_states
                .get_mut(key)
                .and_then(|state| state.inner.downcast_mut::<Option<ViewElementState>>())
                .and_then(Option::as_mut);
            if let (Some(state), Some(ElementId::View(view))) = (state, key.0.last())
                && state
                    .frame
                    .is_some_and(|frame| frame + 1 == self.frame_number)
            {
                let (from, to) = prepaint;
                let range = &state.prepaint_range;
                state.prepaint_range = range.start.moved(from, to)..range.end.moved(from, to);
                let (from, to) = (&painted.start, paint_start);
                let range = &state.paint_range;
                state.paint_range = range.start.moved(from, to)..range.end.moved(from, to);
                state.frame = Some(self.frame_number);
                self.next_frame
                    .record_reads(*view, &state.accessed_entities);
            }
        }
    }
}
