//! The page's background, a view of its own: the theme's ground, or the image or video its stage names. A video
//! frame redraws only this view; the screen over it is a sibling.

use std::{
    mem,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::{
    AppContext, Bounds, Context, Corners, Hsla, IntoElement, Pixels, Render, RenderImage, Styled, Subscription, Task, Window, canvas, fill,
    px, size,
};
use tweak_theme::{MediaSource, accent_of};

use super::{
    GROUND, ground,
    picture::{self, Picture},
    video::{self, Cap, Playing, Surface},
};
use crate::{Current, Media, Picked, tokens};

/// A blur dragged on its slider or a window being resized settles before the file is read again.
const SETTLE: Duration = Duration::from_millis(120);

/// Emits `Picked` when media opens or fails, and clears the palette when artwork leaves.
pub struct Stage {
    /// The media the theme names, shown or being opened.
    media: Option<Media<Hsla>>,
    cap: Cap,
    drawn: Drawn,
    source: Option<MediaSource>,
    artwork: Option<Artwork>,
    background: Option<Artwork>,
    /// A new file is being opened: until its `Picked`, the stage shows the ground or the file before.
    opening: bool,
    _load: Option<Task<()>>,
    _pace: Option<Task<()>>,
    _watch: [Subscription; 3],
}

/// Asked only while the artwork stage is active. Return a fresh decode off-thread on resize or blur changes.
pub type Artwork = std::rc::Rc<dyn Fn() -> std::pin::Pin<Box<dyn Future<Output = Option<image::DynamicImage>>>>>;

enum Drawn {
    Nothing,
    Picture(Picture),
    Video(Playing),
}

impl Stage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let watch = [
            cx.observe_global_in::<Current>(window, |stage, window, cx| stage.sync(window, cx)),
            cx.observe_window_visibility(window, |stage, _, window, cx| stage.pace(window, cx)),
            cx.observe_window_bounds(window, |stage, window, cx| stage.refit(window, cx)),
        ];
        let mut stage = Self {
            media: None,
            cap: Cap::new(15),
            drawn: Drawn::Nothing,
            source: None,
            artwork: None,
            background: None,
            opening: false,
            _load: None,
            _pace: None,
            _watch: watch,
        };
        stage.sync(window, cx);
        stage
    }

    /// A new file is being opened; its `Picked` comes once it shows, or cannot.
    pub fn opening(&self) -> bool {
        self.opening
    }

    /// Supply the image stage without a path. A local file picked by the user takes precedence.
    pub fn set_background(&mut self, load: Option<Artwork>, window: &mut Window, cx: &mut Context<Self>) {
        if self.background.is_none() && load.is_none() {
            return;
        }
        self.background = load;
        self._load = None;
        self.opening = false;
        self.media = None;
        self.show(Drawn::Nothing, None, window, cx);
        self.sync(window, cx);
    }

    /// Replace the host selection. An inactive stage retains just the loader, not the image. The old picture and its
    /// accent stay until the new one shows or fails: clearing first flashes the base and the default accent.
    pub fn set_artwork(&mut self, artwork: Option<Artwork>, window: &mut Window, cx: &mut Context<Self>) {
        self.artwork = artwork;
        if let Some(media) = self.artwork_media() {
            self.opening = true;
            self.load(media, window, cx);
        }
    }

    /// Reopening a selection can retry a failed load without disturbing a visible picture or a pending request.
    pub fn retry_artwork(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.opening
            && self.source.is_none()
            && self.artwork.is_some()
            && let Some(media) = self.artwork_media()
        {
            self.load(media, window, cx);
        }
    }

    /// The theme's media while it names the artwork stage.
    fn artwork_media(&self) -> Option<Media<Hsla>> {
        self.media.clone().filter(|media| media.source == MediaSource::Artwork)
    }

    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let previous = self.media.take();
        self.media = tokens(cx).stage.media.clone();
        let Some(media) = self.media.clone() else {
            if previous.is_some() {
                self._load = None;
                self.opening = false;
                self.show(Drawn::Nothing, None, window, cx);
            }
            return;
        };
        self.cap.set(media.fps);
        let video = matches!(media.source, MediaSource::Video(_));
        if let Some(before) = previous.filter(|m| m.source == media.source && (video || m.blur == media.blur)) {
            if video && before.fps != media.fps {
                self._pace = None;
                self.pace(window, cx);
            }
            return;
        }
        // File changes can keep the old frame. A selection must never show another source's picture.
        if let Some(shown) = &self.source
            && *shown != media.source
            && (self.background.is_some() || *shown == MediaSource::Artwork || media.source == MediaSource::Artwork)
        {
            self.show(Drawn::Nothing, None, window, cx);
        }
        self.load(media, window, cx);
    }

    fn load(&mut self, media: Media<Hsla>, window: &mut Window, cx: &mut Context<Self>) {
        // A reload during an opening (a resize, a blur) still owes its `Picked`.
        let fresh = self.opening || self.source.as_ref() != Some(&media.source);
        self.opening = fresh;
        let blur = media.blur * window.scale_factor();
        let area = area(window);
        let cap = self.cap.clone();
        let device = video::device(window);
        let artwork = match &media.source {
            MediaSource::Image(path) if path.is_empty() => self.background.clone(),
            MediaSource::Artwork => self.artwork.clone(),
            _ => None,
        };
        self._load = Some(cx.spawn_in(window, async move |stage, cx| {
            if !fresh {
                cx.background_executor().timer(SETTLE).await;
            }
            let prepare = move |image| {
                let (picture, accent) = picture::make(image, blur, area, fresh);
                (Drawn::Picture(picture), accent)
            };
            let (drawn, accent) = match media.source.clone() {
                MediaSource::Video(path) => match cx.background_spawn(async move { video::open(Path::new(&*path), device, cap) }).await {
                    Ok((playing, thumbnail)) => (Drawn::Video(playing), accent_of(&thumbnail)),
                    Err(error) => (Drawn::Nothing, err(error)),
                },
                MediaSource::Image(path) if !path.is_empty() => {
                    cx.background_spawn(async move {
                        picture::open(Path::new(&*path)).map(prepare).unwrap_or_else(|error| (Drawn::Nothing, err(error)))
                    })
                    .await
                }
                MediaSource::Artwork | MediaSource::Image(_) => {
                    if let Some(load) = artwork
                        && let Some(image) = load().await
                    {
                        cx.background_spawn(async move { prepare(image) }).await
                    } else {
                        (Drawn::Nothing, None)
                    }
                }
            };
            stage
                .update_in(cx, |stage, window, cx| {
                    let shown = !matches!(drawn, Drawn::Nothing);
                    // A remake that failed keeps what it was to replace.
                    if fresh || shown {
                        stage.show(drawn, shown.then(|| media.source.clone()), window, cx);
                    }
                    if fresh {
                        stage.opening = false;
                        cx.emit(Picked { media: media.source, accent });
                    }
                })
                .ok();
        }));
    }

    fn show(&mut self, drawn: Drawn, source: Option<MediaSource>, window: &mut Window, cx: &mut Context<Self>) {
        // An image left in the atlas stays there until the window closes.
        if let Drawn::Picture(old) = mem::replace(&mut self.drawn, drawn) {
            let _ = window.drop_image(old.image);
        }
        if self.source == Some(MediaSource::Artwork) && source.is_none() {
            cx.emit(Picked { media: MediaSource::Artwork, accent: None });
        }
        self.source = source;
        self._pace = None;
        self.pace(window, cx);
        // The window may have grown while it was made.
        self.refit(window, cx);
        cx.notify();
    }

    /// Plays while the window is shown: a hidden one draws no frame.
    fn pace(&mut self, window: &Window, cx: &mut Context<Self>) {
        if !matches!(self.drawn, Drawn::Video(_)) || !window.is_visible() {
            self._pace = None;
            return;
        }
        if self._pace.is_some() {
            return;
        }
        self._pace = Some(cx.spawn(async move |stage, cx| {
            let mut last = Instant::now();
            loop {
                let now = Instant::now();
                let elapsed = now - last;
                last = now;
                let Ok(Some(wait)) = stage.update(cx, |stage, cx| stage.advance(elapsed, cx)) else { return };
                cx.background_executor().timer(wait).await;
            }
        }));
    }

    fn advance(&mut self, elapsed: Duration, cx: &mut Context<Self>) -> Option<Duration> {
        let (Drawn::Video(playing), Some(media)) = (&mut self.drawn, &self.media) else { return None };
        let interval = Duration::from_secs(1) / media.fps.max(1);
        if playing.advance(elapsed, interval) {
            cx.notify();
        }
        playing.wait(interval)
    }

    /// Makes the picture again for a window grown past it; a video being opened instead is left to open.
    fn refit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let (Drawn::Picture(picture), Some(media)) = (&self.drawn, &self.media)
            && self.source.as_ref() == Some(&media.source)
            && !picture.serves(area(window))
        {
            self.load(media.clone(), window, cx);
        }
    }
}

/// The window's size in device px.
fn area(window: &Window) -> (f32, f32) {
    let (size, scale) = (window.viewport_size(), window.scale_factor());
    (size.width.as_f32() * scale, size.height.as_f32() * scale)
}

fn err<T>(error: String) -> Option<T> {
    eprintln!("stage media not shown: {error}");
    None
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = tokens(cx).stage.clone();
        let dim = self.media.as_ref().map(|media| media.dim);
        let drawn = match (&dim, &mut self.drawn) {
            (None, _) => Draw::Ground,
            (Some(_), Drawn::Picture(picture)) => Draw::Picture(picture.image.clone(), picture.size),
            (Some(_), Drawn::Video(playing)) => {
                playing.current().map_or(Draw::Base, |(held, size)| Draw::Surface(video::surface(held), *size))
            }
            (Some(_), Drawn::Nothing) => Draw::Base,
        };
        canvas(
            |_, _, _| (),
            move |bounds: Bounds<Pixels>, _, window, _| {
                if let Draw::Ground = drawn {
                    return ground::paint(GROUND.into(), &look, bounds, window);
                }
                ground::release(GROUND.into(), window);
                match drawn {
                    Draw::Ground => {}
                    Draw::Base => return window.paint_quad(fill(bounds, look.base)),
                    Draw::Picture(image, size) => {
                        if window.paint_image(bounds, cover(bounds, size), Corners::default(), image, 0, false).is_err() {
                            window.paint_quad(fill(bounds, look.base));
                        }
                    }
                    Draw::Surface(surface, size) => video::paint(window, cover(bounds, size), surface),
                }
                if let Some(dim) = dim.filter(|dim| dim.a > 0.) {
                    window.paint_quad(fill(bounds, dim));
                }
                if look.media.as_ref().is_some_and(|m| m.source == MediaSource::Artwork) {
                    let stop = |a, at| gpui_kit::linear_color_stop(Hsla { a, ..look.base }, at);
                    window.paint_quad(fill(bounds, gpui_kit::linear_gradient(90., stop(0.72, 0.16), stop(0., 0.8))));
                    window.paint_quad(fill(bounds, gpui_kit::linear_gradient(180., stop(0., 0.24), stop(0.62, 0.78))));
                }
            },
        )
        .size_full()
    }
}

enum Draw {
    Ground,
    Base,
    Picture(Arc<RenderImage>, (u32, u32)),
    Surface(Surface, (u32, u32)),
}

/// `size` scaled to cover `bounds`, centered.
fn cover(bounds: Bounds<Pixels>, (width, height): (u32, u32)) -> Bounds<Pixels> {
    let (width, height) = (width as f32, height as f32);
    let scale = (bounds.size.width.as_f32() / width).max(bounds.size.height.as_f32() / height);
    Bounds::centered_at(bounds.center(), size(px(width * scale), px(height * scale)))
}

#[cfg(test)]
mod tests {
    use gpui_kit::point;

    use super::*;

    #[test]
    fn a_supplied_image_follows_the_stage_without_ever_becoming_a_path() {
        use crate::{look, testing};
        let mut cx = testing::app();
        cx.update(|cx| look::open(cx, Some(r#"{"version":1,"stage":"image","dim":0.25}"#), None, |_, _| {}));
        let window = cx.add_window(Stage::new);
        let load: Artwork = std::rc::Rc::new(|| Box::pin(async { Some(image::DynamicImage::new_rgb8(32, 32)) }));
        window.update(&mut cx, |stage, window, cx| stage.set_background(Some(load), window, cx)).unwrap();
        cx.run_until_parked();
        window
            .update(&mut cx, |stage, _, cx| {
                assert!(matches!(stage.drawn, Drawn::Picture(_)));
                assert_eq!(stage.media.as_ref().unwrap().dim.a, 0.25);
                assert!(look::knobs(cx).media.is_none());
            })
            .unwrap();
        window
            .update(&mut cx, |stage, window, cx| {
                stage.set_background(None, window, cx);
                assert!(matches!(stage.drawn, Drawn::Nothing));
            })
            .unwrap();
        cx.update(|cx| look::pick(cx, "hud"));
        cx.run_until_parked();
        window.update(&mut cx, |stage, _, _| assert!(!stage.opening())).unwrap();
    }

    #[test]
    fn selections_change_auto_but_not_the_saved_look_or_a_fixed_accent() {
        use crate::{look, testing};
        use image::{DynamicImage, Rgb, RgbImage};
        use tweak_theme::{Accent, Oklch, Stage as Choice};

        let mut cx = testing::app();
        cx.update(|cx| look::open(cx, Some(r#"{"version":1,"stage":"artwork","accent":"auto"}"#), None, |_, _| {}));
        let window = cx.add_window(Stage::new);
        let select = |cx: &mut gpui_kit::TestAppContext, color: Option<[u8; 3]>| {
            let art = color.map(|rgb| -> Artwork {
                std::rc::Rc::new(move || Box::pin(async move { Some(DynamicImage::ImageRgb8(RgbImage::from_pixel(64, 64, Rgb(rgb)))) }))
            });
            window.update(cx, |stage, window, cx| stage.set_artwork(art, window, cx)).unwrap();
        };
        let pick = |cx: &mut gpui_kit::TestAppContext, color| {
            select(cx, color);
            cx.run_until_parked();
            cx.update(|cx| look::accent(cx))
        };
        let before = cx.update(|cx| look::json(cx));
        let red = pick(&mut cx, Some([240, 20, 20]));
        let pending: Artwork = std::rc::Rc::new(|| Box::pin(std::future::pending()));
        window.update(&mut cx, |stage, window, cx| stage.set_artwork(Some(pending), window, cx)).unwrap();
        cx.run_until_parked();
        assert_eq!(cx.update(|cx| look::accent(cx)), red);
        window.update(&mut cx, |stage, _, _| assert!(matches!(stage.drawn, Drawn::Picture(_)))).unwrap();
        let blue = pick(&mut cx, Some([20, 20, 240]));
        assert_ne!(red, blue);
        assert_eq!(pick(&mut cx, None), Accent::AUTO.color(None));
        assert_eq!(cx.update(|cx| look::json(cx)), before);
        let fixed = Oklch::from_hex(0x33cc88);
        cx.update(|cx| look::tweak(cx, |k| k.accent = Accent::Set(fixed)));
        assert_eq!(pick(&mut cx, Some([240, 20, 20])), fixed);
        cx.update(|cx| look::tweak(cx, |k| k.accent = Accent::AUTO));
        assert_eq!(cx.update(|cx| look::accent(cx)), red);
        cx.update(|cx| {
            look::tweak(cx, |k| {
                k.media = Some("missing.png".into());
                k.set_stage(Choice::Image);
            })
        });
        window.update(&mut cx, |stage, _, _| assert!(matches!(stage.drawn, Drawn::Nothing))).unwrap();
        select(&mut cx, Some([20, 20, 240]));
        cx.update(|cx| look::tweak(cx, |k| k.set_stage(Choice::Artwork)));
        cx.run_until_parked();
        assert_eq!(cx.update(|cx| look::accent(cx)), blue);
        cx.update(|cx| look::tweak(cx, |k| k.set_stage(Choice::Plain)));
        assert_eq!(pick(&mut cx, Some([20, 20, 240])), Accent::AUTO.color(None));
    }

    #[test]
    fn only_a_failed_selection_reloads_on_retry() {
        use crate::{look, testing};
        use std::{cell::Cell, rc::Rc};

        let mut cx = testing::app();
        cx.update(|cx| look::open(cx, Some(r#"{"version":1,"stage":"artwork"}"#), None, |_, _| {}));
        let window = cx.add_window(Stage::new);
        let attempts = Rc::new(Cell::new(0));
        let count = attempts.clone();
        let art: Artwork = Rc::new(move || {
            let n = count.get() + 1;
            count.set(n);
            Box::pin(async move { (n > 1).then(|| image::DynamicImage::new_rgb8(16, 16)) })
        });
        window.update(&mut cx, |stage, window, cx| stage.set_artwork(Some(art), window, cx)).unwrap();
        cx.run_until_parked();
        assert_eq!(attempts.get(), 1);
        for _ in 0..2 {
            window.update(&mut cx, |stage, window, cx| stage.retry_artwork(window, cx)).unwrap();
            cx.run_until_parked();
            assert_eq!(attempts.get(), 2);
        }
    }

    #[test]
    fn a_picture_covers_its_box_centred() {
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(340.), px(190.)));
        let wide = cover(bounds, (1920, 1080));
        assert_eq!((wide.center(), wide.size.width), (bounds.center(), px(340.)));
        assert!(wide.size.height >= px(190.));
        assert_eq!(cover(bounds, (100, 400)).size, size(px(340.), px(1360.)));
    }
}
