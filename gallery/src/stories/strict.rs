use gpui_kit::{AnyView, App, Context, IntoElement, Render, SharedString, Window, prelude::*};
use tweak_ui::{
    tokens,
    widgets::{hint, strict_markdown},
};

use super::{page, section, view};
use crate::art::art;

const NOTES: &str = r#"# Notes

[Read the guide](https://example.org/guide) or [open a local file](guide.md).

> A quote with `inline code`.

- A list with **emphasis**
- <b>Literal tags</b> and <img src="other.png">

| Name | State |
| ---- | ----- |
| Archive | Ready |

```
let name = "Weekend";
```

A refused image: ![Cover unavailable](missing.png)
"#;

struct Demo(SharedString);

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    view(cx, |_| Demo("Press a link to see its destination here.".into()))
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.weak_entity();
        let doc = strict_markdown("notes", NOTES, |_| None, cx).on_link_click(move |url, _, _, cx| {
            this.update(cx, |view, cx| {
                view.0 = url.clone();
                cx.notify();
            })
            .ok();
        });
        let cover = strict_markdown("art", "![Velvet Tides](local.svg)", |url| if url == "local.svg" { art(0) } else { None }, cx);
        page(cx)
            .w(tokens(cx).px(640.))
            .child(section("STRICT MARKDOWN", cx).child(hint(self.0.clone(), cx)).child(doc))
            .child(section("RESOLVED PICTURE", cx).child(cover.w(tokens(cx).px(100.))))
    }
}
