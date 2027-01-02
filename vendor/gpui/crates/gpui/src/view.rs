use crate::{
    AnyElement, AnyEntity, AnyWeakEntity, App, AvailableSpace, Bounds, ContentMask, Context,
    Element, ElementId, Entity, EntityId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, PaintIndex, Pixels, PrepaintStateIndex, Render, RenderOnce, Size, Style,
    StyleRefinement, TextStyle, WeakEntity, size,
};
use crate::{Empty, Window};
use anyhow::Result;
use gpui_util::collections::FxHashSet;
use refineable::Refineable;
use std::mem;
use std::{
    any::{TypeId, type_name},
    fmt,
    ops::Range,
};

/// A dynamically-typed view handle that can be downcast to a specific `Entity<V>`.
///
/// This is the type-erased counterpart to [`ViewElement`]: it holds an entity plus
/// a function pointer to its render, and is itself a [`View`], so embedding it as an
/// element goes through the same [`ViewElement`] machinery as any other view.
#[derive(Clone, Debug)]
pub struct AnyView {
    entity: AnyEntity,
    render: fn(&AnyView, &mut Window, &mut App) -> AnyElement,
    view_type_name: &'static str,
}

impl<V: Render> From<Entity<V>> for AnyView {
    fn from(value: Entity<V>) -> Self {
        AnyView {
            entity: value.into_any(),
            render: any_view::render::<V>,
            view_type_name: type_name::<V>(),
        }
    }
}

impl AnyView {
    /// Embed this view as a cached [`ViewElement`] laid out at `style`.
    ///
    /// The rendered subtree is recycled from the previous frame unless
    /// [Context::notify] was called on the backing entity since it was rendered
    /// (or [Window::refresh] is called, which ignores caching).
    pub fn cached(self, style: StyleRefinement) -> ViewElement<AnyView> {
        self.into_element().cached(style)
    }

    /// Convert this to a weak handle.
    pub fn downgrade(&self) -> AnyWeakView {
        AnyWeakView {
            entity: self.entity.downgrade(),
            render: self.render,
            view_type_name: self.view_type_name,
        }
    }

    /// Convert this to a [Entity] of a specific type.
    /// If this handle does not contain a view of the specified type, returns itself in an `Err` variant.
    pub fn downcast<T: 'static>(self) -> Result<Entity<T>, Self> {
        match self.entity.downcast() {
            Ok(entity) => Ok(entity),
            Err(entity) => Err(Self {
                entity,
                render: self.render,
                view_type_name: self.view_type_name,
            }),
        }
    }

    /// Gets the [TypeId] of the underlying view.
    pub fn entity_type(&self) -> TypeId {
        self.entity.entity_type
    }

    /// The [`EntityId`] of this view.
    pub fn entity_id(&self) -> EntityId {
        self.entity.entity_id()
    }
}

impl PartialEq for AnyView {
    fn eq(&self, other: &Self) -> bool {
        self.entity == other.entity
    }
}

impl Eq for AnyView {}

/// `AnyView` is the type-erased [`View`]: its `render` is a function pointer rather
/// than a concrete type, but it participates in the reactive graph exactly like any
/// other view via [`ViewElement`].
impl View for AnyView {
    fn entity_id(&self) -> Option<EntityId> {
        Some(self.entity.entity_id())
    }

    #[cfg(not(gpui_hot_reload))]
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        (self.render)(&self, window, cx)
    }

    // The stored function pointer was captured from the original binary, so it must be looked up
    // in the jump table to reach the patched render.
    #[cfg(gpui_hot_reload)]
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        subsecond::HotFn::current(self.render).call((&self, window, cx))
    }
}

impl<V: 'static + Render> IntoElement for Entity<V> {
    type Element = ViewElement<Entity<V>>;

    fn into_element(self) -> Self::Element {
        ViewElement::with_type_name(self, type_name::<V>())
    }

    #[inline(never)]
    fn into_any_element(self) -> AnyElement {
        self.into_element().into_any()
    }
}

impl IntoElement for AnyView {
    type Element = ViewElement<AnyView>;

    fn into_element(self) -> Self::Element {
        let view_type_name = self.view_type_name;
        ViewElement::with_type_name(self, view_type_name)
    }
}

/// A weak, dynamically-typed view handle.
pub struct AnyWeakView {
    entity: AnyWeakEntity,
    render: fn(&AnyView, &mut Window, &mut App) -> AnyElement,
    view_type_name: &'static str,
}

impl AnyWeakView {
    /// Upgrade to a strong `AnyView` handle, if the view is still alive.
    pub fn upgrade(&self) -> Option<AnyView> {
        let entity = self.entity.upgrade()?;
        Some(AnyView {
            entity,
            render: self.render,
            view_type_name: self.view_type_name,
        })
    }
}

impl<V: 'static + Render> From<WeakEntity<V>> for AnyWeakView {
    fn from(view: WeakEntity<V>) -> Self {
        AnyWeakView {
            entity: view.into(),
            render: any_view::render::<V>,
            view_type_name: type_name::<V>(),
        }
    }
}

impl PartialEq for AnyWeakView {
    fn eq(&self, other: &Self) -> bool {
        self.entity == other.entity
    }
}

impl std::fmt::Debug for AnyWeakView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AnyWeakView")
            .field("entity_id", &self.entity.entity_id)
            .finish_non_exhaustive()
    }
}

mod any_view {
    use crate::{AnyElement, AnyView, App, IntoElement, Render, Window};

    pub(crate) fn render<V: 'static + Render>(
        view: &AnyView,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let view = view.clone().downcast::<V>().unwrap();
        // Record the view's Render type name so the accessibility debug dump can
        // attribute nodes to the view that produced them.
        #[cfg(debug_assertions)]
        window
            .a11y
            .view_type_names
            .insert(view.entity_id(), std::any::type_name::<V>());
        view.update(cx, |view, cx| view.render(window, cx).into_any_element())
    }
}

/// A renderable that participates in GPUI's reactive graph — the unifying model
/// behind [`Render`] and [`RenderOnce`].
///
/// When `entity_id()` returns `Some`, that id becomes the view's identity: it gets
/// a unique element-id space (so internal `use_state` / `.id(..)` never collide
/// across siblings) and `cx.notify()` on that entity re-renders only this view's
/// subtree. `None` behaves like a stateless component.
///
/// You rarely implement `View` directly. `Entity<T: Render>` and any `T: RenderOnce`
/// get a blanket impl below; implement it by hand only when a component needs both
/// parent-supplied props *and* a backing entity for identity.
pub trait View: 'static + Sized {
    /// This view's identity, if it has one. A view typically holds the backing
    /// entity as a field and returns its [`EntityId`] here.
    ///
    /// The id becomes this view's [`ElementId`], so two views keyed on the same
    /// entity must not be rendered at the same position in the element tree
    /// (e.g. as siblings under the same parent): their internal element state
    /// (`use_state`, scroll offsets, etc.) would silently collide. Nesting is
    /// fine — the id is scoped by the parent path.
    fn entity_id(&self) -> Option<EntityId>;

    /// Render this view into an element tree, consuming `self`.
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement;
}

/// A stateless component (`RenderOnce`) is a `View` with no identity.
impl<T: RenderOnce> View for T {
    fn entity_id(&self) -> Option<EntityId> {
        None
    }

    #[inline]
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        RenderOnce::render(self, window, cx)
    }
}

/// An entity that renders itself (`Render`) is a `View` keyed on its own id.
impl<T: Render> View for Entity<T> {
    fn entity_id(&self) -> Option<EntityId> {
        Some(Entity::entity_id(self))
    }

    #[inline]
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.update(cx, |this, cx| {
            Render::render(this, window, cx).into_any_element()
        })
    }
}

impl<T: Render> Entity<T> {
    /// Embed this entity as a cached [`ViewElement`] laid out at `style`.
    ///
    /// The rendered subtree is reused until the entity is notified (or the
    /// cached bounds / text style change). Caching requires a definite size:
    /// a cached view is laid out from `style` and is *not* measured from its
    /// contents. Use [`ViewElement::new`] (or `.child(entity)`) for the
    /// uncached case.
    #[track_caller]
    pub fn cached(self, style: StyleRefinement) -> ViewElement<Entity<T>> {
        ViewElement::with_type_name(self, type_name::<T>()).cached(style)
    }
}

/// The element type for [`View`] implementations. Wraps a `View` and hooks it
/// into layout, prepaint, and paint. Constructed via [`ViewElement::new`].
#[doc(hidden)]
pub struct ViewElement<V: View> {
    view: Option<V>,
    entity_id: Option<EntityId>,
    cached_style: Option<StyleRefinement>,
    tall: Option<Tall>,
    #[cfg(feature = "profiler")]
    view_type_name: &'static str,
    #[cfg(debug_assertions)]
    source: &'static core::panic::Location<'static>,
}

/// Fork: how a view cached as tall as its content is laid out.
struct Tall {
    key: TallKey,
    /// What its layout read and used.
    reads: FxHashSet<EntityId>,
    used: Range<PrepaintStateIndex>,
}

type TallKey = (Pixels, u64);

impl<V: View> ViewElement<V> {
    /// Wrap a [`View`] as an element.
    #[track_caller]
    pub fn new(view: V) -> Self {
        Self::with_type_name(view, type_name::<V>())
    }

    /// Wraps a view whose draw time profiling attributes to `view_type_name`,
    /// such as an entity's type rather than [`Entity`]'s.
    #[track_caller]
    #[cfg_attr(not(feature = "profiler"), expect(unused_variables))]
    pub(crate) fn with_type_name(view: V, view_type_name: &'static str) -> Self {
        let entity_id = view.entity_id();
        ViewElement {
            entity_id,
            cached_style: None,
            tall: None,
            #[cfg(feature = "profiler")]
            view_type_name,
            view: Some(view),
            #[cfg(debug_assertions)]
            source: core::panic::Location::caller(),
        }
    }

    /// Enable caching of this view's rendered subtree, laid out at `style`.
    /// The composer supplies the layout style because caching skips rendering
    /// the contents to measure them.
    ///
    /// Crate-private on purpose: caching is only sound for entity-backed views,
    /// where [`Context::notify`] is the contract that busts the cache. A stateless
    /// view has no such contract, so a frozen subtree could never be invalidated.
    /// Reach this through [`Entity::cached`] or [`AnyView::cached`], which are
    /// entity-backed by construction.
    pub(crate) fn cached(mut self, style: StyleRefinement) -> Self {
        self.cached_style = Some(style);
        self
    }

    /// Fork: caching for a view as tall as its content in the `width` it is given. `revision` stands for
    /// what it shows besides the entities it reads: another one draws it again. What only a measure callback reads does
    /// not, and its root takes no margin.
    pub fn cached_tall(mut self, width: Pixels, revision: u64) -> Self {
        self.tall = Some(Tall {
            key: (width, revision),
            reads: FxHashSet::default(),
            used: Range::default(),
        });
        self
    }
}

pub(crate) struct ViewElementState {
    pub(crate) prepaint_range: Range<PrepaintStateIndex>,
    pub(crate) paint_range: Range<PaintIndex>,
    /// Fork: where the prepaint it replayed last began in the frame before.
    replayed_from: PrepaintStateIndex,
    cache_key: ViewElementCacheKey,
    /// The entities the view accessed while it was last drawn, in any phase,
    /// restored when its prepaint is reused so the window stays subscribed.
    pub(crate) accessed_entities: FxHashSet<EntityId>,
    /// Fork: the frame its ranges index, once painted.
    pub(crate) frame: Option<u64>,
}

struct ViewElementCacheKey {
    bounds: Bounds<Pixels>,
    content_mask: ContentMask<Pixels>,
    text_style: TextStyle,
    opacity: f32,
    /// Fork: the outlines inside take it.
    deferred_priority: Option<crate::window::StackKey>,
    /// Fork: of a view as tall as its content.
    tall: Option<TallKey>,
    /// Fork: of the outlines, and whether it takes input.
    outlines: (f32, bool),
    /// Fork: [`crate::zoom`].
    zoom: f32,
}

#[cfg(not(gpui_hot_reload))]
#[inline]
fn render_view<V: View>(view: V, window: &mut Window, cx: &mut App) -> AnyElement {
    view.render(window, cx).into_any_element()
}

/// Every view and component render passes through this hot-patchable boundary, so the
/// patched code for that render and everything it calls runs on the next frame.
#[cfg(gpui_hot_reload)]
fn render_view<V: View>(view: V, window: &mut Window, cx: &mut App) -> AnyElement {
    #[inline(never)]
    fn render_view_impl<V: View>(view: V, window: &mut Window, cx: &mut App) -> AnyElement {
        view.render(window, cx).into_any_element()
    }

    subsecond::HotFn::current(render_view_impl::<V>).call((view, window, cx))
}

impl<V: View> Element for ViewElement<V> {
    type RequestLayoutState = Option<AnyElement>;
    type PrepaintState = Option<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        self.entity_id.map(ElementId::View)
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        #[cfg(debug_assertions)]
        return Some(self.source);

        #[cfg(not(debug_assertions))]
        return None;
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        if let Some(entity_id) = self.entity_id {
            // Stateful path: create a reactive boundary.
            #[cfg(feature = "profiler")]
            let start = window.window_profiler.begin_view();
            let view = &mut self.view;
            let layout = request_layout_view(
                entity_id,
                self.cached_style.as_ref(),
                self.tall.as_mut().zip(id),
                window,
                cx,
                &mut |window, cx| render_view(view.take().unwrap(), window, cx),
            );
            #[cfg(feature = "profiler")]
            window.window_profiler.end_view(
                start,
                self.view_type_name,
                crate::profiler::ViewPhase::RequestLayout,
            );
            layout
        } else {
            // Stateless path: isolate subtree via type name (no entity identity).
            request_layout_component(type_name::<V>(), window, cx, &mut |window, cx| {
                render_view(self.view.take().unwrap(), window, cx)
            })
        }
    }

    fn prepaint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        element: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        if let Some(entity_id) = self.entity_id {
            // Stateful path.
            #[cfg(feature = "profiler")]
            let start = window.window_profiler.begin_view();
            let prepainted = prepaint_view(
                entity_id,
                global_id,
                bounds,
                element,
                self.tall.as_mut(),
                window,
                cx,
                &mut |window, cx| render_view(self.view.take().unwrap(), window, cx),
            );
            #[cfg(feature = "profiler")]
            window.window_profiler.end_view(
                start,
                self.view_type_name,
                crate::profiler::ViewPhase::Prepaint,
            );
            prepainted
        } else {
            // Stateless path: just prepaint the element.
            prepaint_component(type_name::<V>(), element, window, cx)
        }
    }

    fn paint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        element: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(entity_id) = self.entity_id {
            // Stateful path.
            #[cfg(feature = "profiler")]
            let start = window.window_profiler.begin_view();
            paint_view(
                entity_id,
                self.cached_style.is_some() || self.tall.is_some(),
                global_id,
                element,
                window,
                cx,
            );
            #[cfg(feature = "profiler")]
            window.window_profiler.end_view(
                start,
                self.view_type_name,
                crate::profiler::ViewPhase::Paint,
            );
        } else {
            // Stateless path: just paint the element.
            paint_component(std::any::type_name::<V>(), element, window, cx);
        }
    }
}

/// A view that renders nothing
pub struct EmptyView;

impl Render for EmptyView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

#[inline(never)]
fn request_layout_view(
    entity_id: EntityId,
    cached_style: Option<&StyleRefinement>,
    tall: Option<(&mut Tall, &GlobalElementId)>,
    window: &mut Window,
    cx: &mut App,
    render: &mut dyn FnMut(&mut Window, &mut App) -> AnyElement,
) -> (LayoutId, Option<AnyElement>) {
    window.with_rendered_view(entity_id, |window| {
        let caching_disabled = window.is_inspector_picking(cx);
        // Fork: at the size it had while what it drew holds, else at its content's.
        if let Some((tall, id)) = tall
            && !caching_disabled
        {
            if let Some(held) = window.held_size(entity_id, id, tall.key) {
                let mut style = Style::default();
                style.size = size(held.width.into(), held.height.into());
                style.flex_shrink = 0.;
                return (window.request_layout(style, None, cx), None);
            }
            let start = window.prepaint_index();
            let (laid_out, reads) = cx.detect_accessed_entities(|cx| {
                let mut element = render(window, cx);
                (element.request_layout(window, cx), Some(element))
            });
            (tall.reads, tall.used) = (reads, start..window.prepaint_index());
            return laid_out;
        }
        match cached_style {
            Some(style) if !caching_disabled => {
                let mut root_style = Style::default();
                root_style.refine(style);
                let layout_id = window.request_layout(root_style, None, cx);
                (layout_id, None)
            }
            _ => {
                let mut element = render(window, cx);
                let layout_id = element.request_layout(window, cx);
                (layout_id, Some(element))
            }
        }
    })
}

impl Window {
    /// Fork: the size of a view cached as tall as its content, while what it drew last frame holds.
    fn held_size(
        &self,
        view: EntityId,
        id: &GlobalElementId,
        tall: TallKey,
    ) -> Option<Size<Pixels>> {
        let id = (id.clone(), TypeId::of::<ViewElementState>());
        let state = &self.rendered_frame.element_states.get(&id)?.inner;
        let state = state.downcast_ref::<Option<ViewElementState>>()?.as_ref()?;
        (state.cache_key.tall == Some(tall)
            && state.cache_key.text_style == self.text_style()
            && state.cache_key.zoom == crate::zoom()
            && !self.dirty_views.contains(&view)
            && !self.refreshing
            && state
                .frame
                .is_some_and(|frame| frame + 1 == self.frame_number)
            && !self.is_a11y_active()
            && !self.uncached)
            .then_some(state.cache_key.bounds.size)
    }
}

#[inline(never)]
fn request_layout_component(
    name: &'static str,
    window: &mut Window,
    cx: &mut App,
    render: &mut dyn FnMut(&mut Window, &mut App) -> AnyElement,
) -> (LayoutId, Option<AnyElement>) {
    window.with_id(ElementId::from(name), |window| {
        let mut element = render(window, cx);
        let layout_id = element.request_layout(window, cx);
        (layout_id, Some(element))
    })
}

#[inline(never)]
fn prepaint_view(
    entity_id: EntityId,
    global_id: Option<&GlobalElementId>,
    bounds: Bounds<Pixels>,
    element: &mut Option<AnyElement>,
    tall: Option<&mut Tall>,
    window: &mut Window,
    cx: &mut App,
    render: &mut dyn FnMut(&mut Window, &mut App) -> AnyElement,
) -> Option<AnyElement> {
    window.set_view_id(entity_id);
    window.with_rendered_view(entity_id, |window| {
        // Fork: a view as tall as its content is drawn from what was laid out, and kept like any other.
        let tall = tall.filter(|_| !window.is_inspector_picking(cx));
        let mut laid_out = element.take();
        if tall.is_none()
            && let Some(mut element) = laid_out.take()
        {
            element.prepaint(window, cx);
            return Some(element);
        }

        window.with_element_state::<ViewElementState, _>(
            global_id.unwrap(),
            |element_state, window| {
                let content_mask = window.content_mask();
                let text_style = window.text_style();
                let opacity = window.element_opacity();

                // Opacity is compared by bits so that a NaN opacity still matches itself
                // and the view keeps using its cache.
                if laid_out.is_none()
                    && let Some(mut element_state) = element_state
                    && element_state.cache_key.bounds == bounds
                    && element_state.cache_key.content_mask == content_mask
                    && element_state.cache_key.text_style == text_style
                    && element_state.cache_key.opacity.to_bits() == opacity.to_bits()
                    && element_state.cache_key.deferred_priority == window.deferred_priority
                    && element_state.cache_key.outlines == (window.outlines, window.inert)
                    && element_state.cache_key.zoom == crate::zoom()
                    && !window.dirty_views.contains(&entity_id)
                    && !window.refreshing
                    && element_state.frame.is_some_and(|frame| frame + 1 == window.frame_number)
                    // Fork: assistive tech's nodes come from prepaint, which a reuse skips.
                    && !window.is_a11y_active()
                    && !window.uncached
                {
                    let prepaint_start = window.prepaint_index();
                    window.reuse_prepaint(element_state.prepaint_range.clone());
                    cx.entities
                        .extend_accessed(element_state.accessed_entities.iter().copied());
                    let prepaint_end = window.prepaint_index();
                    let replayed = mem::replace(
                        &mut element_state.prepaint_range,
                        prepaint_start..prepaint_end,
                    );
                    element_state.replayed_from = replayed.start;
                    // Fork: of the frame being built, so a retried prepaint cannot replay it.
                    element_state.frame = None;

                    return (None, element_state);
                }

                // Fork: no `refreshing` for the views inside; `frame` above already refuses
                // ranges a frame behind, so one painted last frame replays here too.
                let prepaint_start = window.prepaint_index();
                if laid_out.is_some()
                    && let Some(tall) = &tall
                {
                    window.use_layout_again(&tall.used);
                }
                let (element, mut accessed_entities) = cx.detect_accessed_entities(|cx| {
                    if let Some(mut element) = laid_out.take() {
                        element.prepaint(window, cx);
                        return element;
                    }
                    let mut element = render(window, cx);
                    element.layout_as_root(Size::<AvailableSpace>::from(bounds.size), window, cx);
                    element.prepaint_at(bounds.origin, window, cx);
                    element
                });

                let tall = tall.map(|tall| {
                    accessed_entities.extend(tall.reads.drain());
                    tall.key
                });

                let prepaint_end = window.prepaint_index();

                (
                    Some(element),
                    ViewElementState {
                        accessed_entities,
                        frame: None,
                        prepaint_range: prepaint_start..prepaint_end,
                        paint_range: PaintIndex::default()..PaintIndex::default(),
                        replayed_from: PrepaintStateIndex::default(),
                        cache_key: ViewElementCacheKey {
                            bounds,
                            content_mask,
                            text_style,
                            opacity,
                            deferred_priority: window.deferred_priority.clone(),
                            tall,
                            outlines: (window.outlines, window.inert),
                            zoom: crate::zoom(),
                        },
                    },
                )
            },
        )
    })
}

#[inline(never)]
fn prepaint_component(
    name: &'static str,
    element: &mut Option<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    window.with_id(ElementId::from(name), |window| {
        element.as_mut().unwrap().prepaint(window, cx);
    });
    Some(element.take().unwrap())
}

#[inline(never)]
fn paint_view(
    entity_id: EntityId,
    cached: bool,
    global_id: Option<&GlobalElementId>,
    element: &mut Option<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) {
    window.with_rendered_view(entity_id, |window| {
        let caching_disabled = window.is_inspector_picking(cx);
        if cached && !caching_disabled {
            window.with_element_state::<ViewElementState, _>(
                global_id.unwrap(),
                |element_state, window| {
                    let mut element_state = element_state.unwrap();

                    let paint_start = window.paint_index();
                    let opacity = window.element_opacity();

                    // Prepaint can only predict the opacity paint applies: an ancestor's
                    // hover or drag-over style depends on this frame's hit test, which
                    // isn't known until prepaint finishes. The key records what was
                    // actually painted, and output replayed under a different opacity is
                    // redrawn on the next frame.
                    if let Some(element) = element {
                        let refreshing = mem::replace(&mut window.refreshing, true);
                        let ((), accessed_entities) =
                            cx.detect_accessed_entities(|cx| element.paint(window, cx));
                        element_state.accessed_entities.extend(accessed_entities);
                        window.refreshing = refreshing;
                        element_state.cache_key.opacity = opacity;
                    } else {
                        window.reuse_paint(element_state.paint_range.clone());
                        window.carry_cached_views(
                            element_state.paint_range.clone(),
                            &paint_start,
                            (
                                &element_state.replayed_from,
                                &element_state.prepaint_range.start,
                            ),
                        );
                        if element_state.cache_key.opacity.to_bits() != opacity.to_bits() {
                            window.request_animation_frame();
                        }
                    }

                    let paint_end = window.paint_index();
                    element_state.paint_range = paint_start..paint_end;
                    element_state.frame = Some(window.frame_number);
                    window
                        .next_frame
                        .record_reads(entity_id, &element_state.accessed_entities);

                    ((), element_state)
                },
            )
        } else {
            element.as_mut().unwrap().paint(window, cx);
        }
    });
}

#[inline(never)]
fn paint_component(
    name: &'static str,
    element: &mut Option<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) {
    window.with_id(ElementId::Name(name.into()), |window| {
        element.as_mut().unwrap().paint(window, cx);
    });
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use crate::{
        AnyView, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, Modifiers,
        ParentElement as _, Render, StatefulInteractiveElement as _, StyleRefinement, Styled as _,
        TestAppContext, ViewElement, VisualTestContext, Window, div, point, px, size,
    };

    struct Leaf(Rc<Cell<usize>>);

    impl Render for Leaf {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.0.set(self.0.get() + 1);
            div().size_full()
        }
    }

    struct Holder(AnyView);

    impl Render for Holder {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(
                self.0
                    .clone()
                    .cached(StyleRefinement::default().size_full()),
            )
        }
    }

    // A test app draws a dirty window as each update ends: one frame per notify below.
    #[crate::test]
    fn a_cached_view_replays_inside_a_cached_parent_drawn_again(cx: &mut TestAppContext) {
        let renders = Rc::new(Cell::new(0));
        let leaf = cx.new(|_| Leaf(renders.clone()));
        let parent = cx.new(|_| Holder(leaf.into()));
        let root = {
            let parent = parent.clone();
            cx.open_window(size(px(100.), px(100.)), move |_, _| Holder(parent.into()))
        };
        assert_eq!(renders.get(), 1);

        parent.update(cx, |_, cx| cx.notify());
        assert_eq!(renders.get(), 1, "the leaf painted last frame replays");

        root.update(cx, |_, _, cx| cx.notify()).unwrap();
        parent.update(cx, |_, cx| cx.notify());
        assert_eq!(renders.get(), 1, "a parent that replays carries the leaf");
    }

    /// Adds to every list of the frame before the views after it.
    struct Boxes(usize);

    impl Render for Boxes {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size(px(10.)).children((0..self.0).map(|ix| {
                div()
                    .id(ix)
                    .size_full()
                    .bg(crate::red())
                    .cursor_pointer()
                    .on_click(|_, _, _| {})
                    .child("box")
            }))
        }
    }

    struct Counter {
        count: Entity<usize>,
        renders: usize,
    }

    impl Render for Counter {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.renders += 1;
            let count = self.count.clone();
            div()
                .id("counter")
                .size_full()
                .bg(crate::blue())
                .on_click(move |_, _, cx| count.update(cx, |count, _| *count += 1))
                .child(self.count.read(cx).to_string())
        }
    }

    struct Column(Vec<AnyView>);

    impl Render for Column {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let style = StyleRefinement::default().w_full().h(px(50.));
            div()
                .size_full()
                .children(self.0.iter().map(|view| view.clone().cached(style.clone())))
        }
    }

    #[crate::test]
    fn a_carried_view_replays_from_where_its_ancestor_put_it(cx: &mut TestAppContext) {
        let count = cx.new(|_| 0);
        let boxes = cx.new(|_| Boxes(1));
        let counter = cx.new(|_| Counter {
            count: count.clone(),
            renders: 0,
        });
        let parent = cx.new(|_| Holder(counter.clone().into()));
        let views = vec![boxes.clone().into(), parent.clone().into()];
        let window = cx.open_window(size(px(100.), px(100.)), |_, _| Column(views));
        let renders = |cx: &TestAppContext| counter.read_with(cx, |counter, _| counter.renders);
        let painted = |cx: &mut TestAppContext| {
            window
                .update(cx, |_, window, _| {
                    format!("{:?}", window.rendered_frame.scene.quads)
                })
                .unwrap()
        };

        let set_boxes = |count, cx: &mut TestAppContext| {
            boxes.update(cx, |boxes, cx| {
                boxes.0 = count;
                cx.notify();
            })
        };

        for boxes_before in [5, 2] {
            set_boxes(boxes_before, cx);
            parent.update(cx, |_, cx| cx.notify());
        }
        assert_eq!(renders(cx), 1);
        let carried = painted(cx);
        window.update(cx, |_, window, _| window.refresh()).unwrap();
        assert_eq!((renders(cx), painted(cx)), (2, carried));

        for boxes_before in [5, 2] {
            set_boxes(boxes_before, cx);
            parent.update(cx, |_, cx| cx.notify());
        }
        VisualTestContext::from_window(window.into(), cx)
            .simulate_click(point(px(50.), px(75.)), Modifiers::none());
        assert_eq!(count.read_with(cx, |count, _| *count), 1);

        // The counter alone reads it, and the last frame only replayed the counter.
        set_boxes(3, cx);
        let before = renders(cx);
        count.update(cx, |_, cx| cx.notify());
        assert_eq!(renders(cx), before + 1);
    }

    struct Lines {
        count: Entity<usize>,
        renders: usize,
        states: usize,
    }

    impl Render for Lines {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.renders += 1;
            window.use_keyed_state("state", cx, |_, _| self.states += 1);
            div()
                .w_full()
                .h(px(10. * *self.count.read(cx) as f32))
                .child("a line")
        }
    }

    struct Over(Entity<Lines>, f32, u64);

    impl Render for Over {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let lines = ViewElement::new(self.0.clone()).cached_tall(px(self.1), self.2);
            let under = div().h(px(10.)).debug_selector(|| "under".into());
            div().flex().flex_col().child(lines).child(under)
        }
    }

    #[crate::test]
    fn views_as_tall_as_their_content_side_by_side_note_each_line_once(cx: &mut TestAppContext) {
        struct Stack(Vec<Entity<Lines>>);

        impl Render for Stack {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let lines = self.0.iter();
                div().flex().flex_col().children(
                    lines.map(|lines| ViewElement::new(lines.clone()).cached_tall(px(50.), 0)),
                )
            }
        }

        let count = cx.new(|_| 1);
        let lines = (0..12).map(|_| {
            cx.new(|_| Lines {
                count: count.clone(),
                renders: 0,
                states: 0,
            })
        });
        let lines = lines.collect();
        let window = cx.open_window(size(px(100.), px(100.)), |_, _| Stack(lines));
        let noted = window
            .update(cx, |_, window, _| {
                window.text_system().last_frame_wrapped_line_count()
            })
            .unwrap();
        assert!(noted < 100, "{noted}");
    }

    #[crate::test]
    fn a_view_as_tall_as_its_content_replays_until_what_it_shows_changes(cx: &mut TestAppContext) {
        let count = cx.new(|_| 2);
        let lines = cx.new(|_| Lines {
            count: count.clone(),
            renders: 0,
            states: 0,
        });
        let window = cx.open_window(size(px(100.), px(100.)), |_, _| Over(lines.clone(), 50., 0));
        let check = |renders, top, cx: &mut TestAppContext| {
            window.update(cx, |_, _, cx| cx.notify()).unwrap();
            let drawn = lines.read_with(cx, |lines, _| (lines.renders, lines.states));
            assert_eq!(drawn, (renders, 1));
            let under = VisualTestContext::from_window(window.into(), cx).debug_bounds("under");
            assert_eq!(under.unwrap().top(), px(top));
        };
        check(1, 20., cx);
        count.update(cx, |count, cx| {
            *count = 3;
            cx.notify();
        });
        check(2, 30., cx);
        window.update(cx, |over, _, _| over.1 = 60.).unwrap();
        check(3, 30., cx);
        window.update(cx, |over, _, _| over.2 = 1).unwrap();
        check(4, 30., cx);
        check(4, 30., cx);
    }

    #[crate::test]
    fn uncached_views_render_in_every_frame(cx: &mut TestAppContext) {
        let renders = Rc::new(Cell::new(0));
        let leaf = cx.new(|_| Leaf(renders.clone()));
        let root = cx.open_window(size(px(100.), px(100.)), move |_, _| Holder(leaf.into()));
        root.update(cx, |_, window, _| window.cache_views(false))
            .unwrap();
        let before = renders.get();
        root.update(cx, |_, _, cx| cx.notify()).unwrap();
        assert_eq!(renders.get(), before + 1);
    }
}
