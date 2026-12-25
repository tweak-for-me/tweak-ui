use std::{sync::Arc, time::Duration};

use gpui_kit::{AnyView, App, AppContext, Context, Entity, Image, ImageFormat, IntoElement, Render, Window, div, prelude::*, rgb};
use tweak_ui::{
    Role,
    widgets::{
        EDGE_AREA, EdgeLook, EdgeToast, EdgeToasts, Press, Side, Size, Trail, Variant, button, edge_stack, edge_toast, edge_value, hint,
        segmented, well,
    },
};

use super::{page, row, section, view};

/// A 16:9 picture made here for a card's lead: a sky over hills.
const SCENE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 90"><rect width="160" height="90" fill="#33506b"/><circle cx="118" cy="30" r="12" fill="#e8c26a"/><path d="M0 70 40 45 75 65 110 40 160 68V90H0Z" fill="#4a6b3a"/></svg>"##;

struct Demo {
    toasts: Entity<EdgeToasts>,
    pushed: u32,
    scene: Arc<Image>,
    values: [(&'static str, bool); 4],
    speed: f32,
}

pub fn make(_: &mut Window, cx: &mut App) -> AnyView {
    let toasts = cx.new(|_| EdgeToasts::default());
    let scene = Arc::new(Image::from_bytes(ImageFormat::Svg, SCENE.as_bytes().to_vec()));
    view(cx, |_| Demo { toasts, pushed: 0, scene, values: ["Shield", "Ammo", "Night", "Doors"].map(|name| (name, false)), speed: 1. })
}

/// A toast with an action, and one that is only closable: both take the pointer over their card and wait under it.
fn handed() -> [EdgeToast; 2] {
    [
        edge_toast("Removed").detail("Three items").action("Undo", |_, _| {}),
        edge_toast("Saved a shot").detail("Stays while the pointer is on it").role(Role::Success).closable(),
    ]
}

fn switched(name: &'static str, on: bool) -> EdgeToast {
    let toast = edge_value(name, if on { "On" } else { "Off" });
    toast.role(if on { Role::Accent } else { Role::Neutral }).level(f32::from(on)).timeout(Duration::from_secs(2))
}

fn speed(speed: f32) -> EdgeToast {
    edge_value("Speed", format!("{speed}")).level((speed - 0.5) / 3.5).timeout(Duration::from_secs(2))
}

fn values() -> [EdgeToast; 6] {
    [
        switched("Shield", true),
        switched("Shield", false),
        speed(1.5),
        edge_value("Weather", "Storm"),
        edge_value("Doors", "Not applied").role(Role::Danger),
        edge_value("A control with a name too long for the pill", "A value too long for its half"),
    ]
}

/// A picture in the lead, a tone of any color, the danger role.
fn leads(scene: &Arc<Image>) -> [EdgeToast; 3] {
    [
        edge_toast("Saved a shot").detail("To the album").picture(scene.clone()).trail(Trail::Count("3 / 12".into())),
        edge_toast("Night falls").detail("A tint of any color").tint(rgb(0xb06bd6).into()),
        edge_toast("The game closed").detail("Its overlay went with it").role(Role::Danger),
    ]
}

fn samples() -> [EdgeToast; 6] {
    [
        edge_toast("Ready").detail("Press to open").icon("icons/info.svg").trail(Trail::Key("Alt+Z".into())),
        edge_toast("Moved").detail("To the gate").icon("icons/check.svg").trail(Trail::Labeled("Back".into(), "F9".into())),
        edge_toast("Found").detail("Chests, the gate").role(Role::Success).trail(Trail::Count("12 / 40".into())),
        edge_toast("Cannot show here").detail("Switch the game to borderless").role(Role::Warning),
        edge_toast("A title alone, too long for its line").role(Role::Info),
        edge_toast("Ready").look(EdgeLook::Pill).trail(Trail::Key("Alt+Z".into())),
    ]
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let push = |id: &'static str, label: &'static str, key: Option<&'static str>, cx: &mut Context<Self>| {
            button(id, label, Variant::Outline, Role::Neutral, Size::Md, cx).on_press(cx.listener(move |demo, _, _, cx| {
                demo.pushed += 1;
                let toast = edge_toast(format!("Toast {}", demo.pushed)).detail("It goes by itself").trail(Trail::Key("F1".into()));
                let key = key.map_or_else(|| demo.pushed.to_string(), str::to_owned);
                demo.toasts.update(cx, |toasts, cx| toasts.push(key, toast, cx));
            }))
        };
        let undo = |key: &'static str, toast: EdgeToast, cx: &mut Context<Self>| {
            button(key, if key == "undo" { "Push Removed, Undo" } else { "Push a closable" }, Variant::Outline, Role::Neutral, Size::Md, cx)
                .on_press(cx.listener(move |demo, _, _, cx| {
                    let toast = toast.clone();
                    demo.toasts.update(cx, |toasts, cx| toasts.push(key, toast, cx));
                }))
        };
        let switches = self.values.into_iter().enumerate().map(|(at, (name, _))| {
            button(name, name, Variant::Outline, Role::Neutral, Size::Md, cx).on_press(cx.listener(move |demo, _, _, cx| {
                demo.values[at].1 = !demo.values[at].1;
                let toast = switched(name, demo.values[at].1);
                demo.toasts.update(cx, |toasts, cx| toasts.push(name, toast, cx));
            }))
        });
        let steps = [("slower", "Speed -", -0.25), ("faster", "Speed +", 0.25)].map(|(id, label, by)| {
            button(id, label, Variant::Outline, Role::Neutral, Size::Md, cx).on_press(cx.listener(move |demo, _, _, cx| {
                demo.speed = (demo.speed + by).clamp(0.5, 4.);
                let toast = speed(demo.speed);
                demo.toasts.update(cx, |toasts, cx| toasts.push("speed", toast, cx));
            }))
        });
        let give = button("give", "Give", Variant::Outline, Role::Neutral, Size::Md, cx).on_press(cx.listener(|demo, _, _, cx| {
            let toast = edge_value("Give", "Done").sweep().timeout(Duration::from_secs(2));
            demo.toasts.update(cx, |toasts, cx| toasts.push("give", toast, cx));
        }));
        let pushes = row(cx).children(switches).children(steps).child(give);
        let [removed, closable] = handed();
        let now = self.toasts.read(cx).side();
        let picker = segmented("side", "Side", ["Left", "Right"], usize::from(now != Side::Left), {
            let toasts = self.toasts.clone();
            move |at, _, cx| toasts.update(cx, |toasts, cx| toasts.set_side(if at == 0 { Side::Left } else { Side::Right }, cx))
        });
        let area = well(cx).w(EDGE_AREA.width).h(EDGE_AREA.height).overflow_hidden().child(self.toasts.clone());
        page(cx)
            .child(
                section("LOOKS", cx)
                    .child(edge_stack(&samples(), now, cx).w(EDGE_AREA.width))
                    .child(hint(
                        "A card: a tone's stripe, a glyph or a picture, a title, a detail cut to a line, a key, a word and a key, or a count. A pill: a dot, the title and the key. The tone colors the stripe, the glyph and the bar; a role brings its stock glyph, or `tint` any color.",
                        cx,
                    )),
            )
            .child(
                section("PICTURE, TINT, DANGER", cx)
                    .child(div().id("leads").child(edge_stack(&leads(&self.scene), now, cx).w(EDGE_AREA.width)))
                    .child(hint("A 16:9 picture in the glyph's place; `tint` a tone of any color, with no stock glyph; danger's own.", cx)),
            )
            .child(
                section("VALUES", cx)
                    .child(div().id("values").child(edge_stack(&values(), now, cx).w(EDGE_AREA.width)))
                    .child(hint("What a control is at: the line shows the value, not the time. The neutral tone's dot is hollow: off.", cx)),
            )
            .child(
                section("STACK", cx)
                    .child(row(cx).child(push("new", "Push", None, cx)).child(push("same", "Push the same key", Some("same"), cx)).child(picker))
                    .child(row(cx).child(undo("undo", removed, cx)).child(undo("close", closable, cx)))
                    .child(pushes)
                    .child(area)
                    .child(hint(
                        "It slides in from its side, the newest on top; three show and the rest wait. The same key is replaced in place, its time anew. The bar drains while it shows. One with an action or a close takes the pointer over its card, waits while it is there and leaves when it is pressed; `action` is `Removed, Undo`, a key pushed again replaces it.",
                        cx,
                    )),
            )
    }
}
