use gpui_kit::{
    App, ClickEvent, Div, ElementId, ImageCacheError, ImageSource, IntoElement, RenderOnce, SharedString, Stateful, Window,
    component::text::{MarkdownExtensions, TextView},
    div,
    prelude::*,
    zoom,
};

use super::{forward::element, markdown, tip};

/// Selectable Markdown with literal HTML, no default image loader and no default link action.
#[derive(IntoElement)]
pub struct StrictMarkdown {
    root: Stateful<Div>,
    view: TextView,
}

/// `resolve` is the only source of pictures, including data URLs. Return `None` to show the alt text.
pub fn strict_markdown(
    id: impl Into<ElementId>,
    source: impl Into<SharedString>,
    resolve: impl Fn(&str) -> Option<ImageSource> + Send + Sync + 'static,
    cx: &App,
) -> StrictMarkdown {
    let scale = zoom();
    let view = markdown("document", source, cx)
        .markdown_extensions(MarkdownExtensions::default().raw_html(false))
        .image_source(move |uri| resolve(uri).unwrap_or_else(missing))
        .link_tooltip(move |url, _, cx| tip::address(url.clone(), scale, cx));
    StrictMarkdown { root: div().id(id), view }
}

// Base draws the original alt text for a failed source, including in a line of prose.
fn missing() -> ImageSource {
    ImageSource::from(|_: &mut Window, _: &mut App| Some(Err(ImageCacheError::Asset("No picture".into()))))
}

impl StrictMarkdown {
    /// Reports the destination without opening it. The caller decides which addresses are allowed.
    pub fn on_link_click(mut self, pressed: impl Fn(&SharedString, &ClickEvent, &mut Window, &mut App) + Send + Sync + 'static) -> Self {
        self.view = self.view.on_link_click(pressed);
        self
    }
}

element!(StrictMarkdown, root, stateful);

impl RenderOnce for StrictMarkdown {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.root.child(self.view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{click, draw, sample};
    use std::sync::{Arc, Mutex};

    #[test]
    fn html_cannot_request_an_image_and_every_markdown_picture_needs_permission() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let copy = seen.clone();
        let (mut cx, win, bounds) = sample(360., move |_, cx| {
            let seen = copy.clone();
            let source = "<img src=\"never.png\">\n\n![Logo](art.png)\n\ninline ![Other][ref]\n\n[ref]: data:image/png;base64,AAAA";
            strict_markdown(
                "read",
                source,
                move |url| {
                    seen.lock().unwrap().push(url.to_owned());
                    None
                },
                cx,
            )
            .into_any_element()
        });
        draw(&mut cx, win);
        let seen = seen.lock().unwrap();
        assert!(seen.iter().all(|url| url != "never.png"));
        assert!(seen.iter().any(|url| url == "art.png"));
        assert!(seen.iter().any(|url| url.starts_with("data:")));
        assert!(bounds.get().size.height > gpui_kit::px(40.));
    }

    #[test]
    fn a_link_press_reports_its_destination() {
        let picked = Arc::new(Mutex::new(None));
        let copy = picked.clone();
        let (mut cx, win, _) = sample(300., move |_, cx| {
            let picked = copy.clone();
            strict_markdown("read", "[Read more](guide.md)", |_| None, cx)
                .on_link_click(move |url, _, _, _| *picked.lock().unwrap() = Some(url.clone()))
                .into_any_element()
        });
        click(&mut cx, win, 12., 9.);
        assert_eq!(picked.lock().unwrap().as_deref(), Some("guide.md"));
    }
}
