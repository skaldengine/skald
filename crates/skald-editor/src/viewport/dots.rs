//! Punkte im Text, die man im Bild zieht: Enden eines Seils, Drehpunkt eines Gelenks, Räder, Lauf eines Flusses,
//! Ziel einer Lampe. Ziehen bewegt waagrecht, mit Umschalt senkrecht, mit V an Ecken. Alt verlängert einen Weg.
use super::{Proj, gizmo::step, surface};
use crate::{editor::Cx, pose, theme};
use egui::{Align2, FontId, Key, Painter, PointerButton, Pos2, Stroke, Ui};
use glam::{Affine3A, Quat, Vec3};
use skald_core::world::World;
use skald_edit::{Item, Kind, Project, ThingKind, Value, json};

/// Ein Punkt der Auswahl
#[derive(Clone, Debug)]
pub struct Dot {
    pub item: Item,
    /// `from`, `path.2`, `wheel.0.at`
    pub path: String,
    pub name: String,
    /// Seine Zahlen gelten in diesen Achsen
    pub axes: Affine3A,
    pub at: Vec3,
    /// Nur x und z, er liegt auf dem Boden
    flat: bool,
    /// Steht in einer Liste, die länger und kürzer werden darf
    list: bool,
}
const NEAR: f32 = 9.0;
/// Mehr als das wird zu einem Teppich aus Punkten
const MOST: usize = 160;

/// Achsen eines Dings oder Knochens, `None`: gibt es nicht. Leer ist die Welt
pub fn axes(w: &World, name: &str) -> Option<Affine3A> {
    let (p, q) = w.end_at(w.end(name).ok()?)?;
    Some(Affine3A::from_rotation_translation(q, p))
}
/// Wo etwas ohne eigenen Ort steht: ein Gelenk an seinem Drehpunkt, ein Wagen an seinem Kasten
pub fn middle(w: &World, p: &Project, i: Item, kind: ThingKind) -> Option<Vec3> {
    let word = |k: &str| p.get(i, k).and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
    let point = |k: &str| p.value(i, k).as_ref().and_then(pose::vec3).unwrap_or_default();
    match kind {
        ThingKind::Joint => Some(axes(w, &word("a"))?.transform_point3(point("at"))),
        ThingKind::Vehicle => Some(axes(w, &word("body"))?.translation.into()),
        ThingKind::Rope => {
            let end = |of: &str, at: &str| Some(axes(w, &word(of))?.transform_point3(point(at)));
            Some(end("a", "from")?.lerp(end("b", "to")?, 0.5))
        }
        ThingKind::Water => {
            let all = p.get(i, "path")?;
            let all = all.as_array()?;
            read(all.get(all.len() / 2)?)
        }
        _ => None,
    }
}
/// Drei Zahlen, auch wenn dahinter noch eine Breite steht
fn read(v: &Value) -> Option<Vec3> {
    let n = |i: usize| v[i].as_f64().map(|v| v as f32);
    Some(Vec3::new(n(0)?, n(1)?, n(2)?))
}

/// Alle Punkte dieses Dings
pub fn of(w: &World, p: &Project, i: Item) -> Vec<Dot> {
    let Some(info) = p.info(i.thing) else { return vec![] };
    let word = |k: &str| p.get(i, k).and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
    let mut out = vec![];
    let mut put = |path: String, name: String, axes: Option<Affine3A>, own: Option<Vec3>, flat: bool, list: bool| {
        let (Some(axes), Some(own)) = (axes, own) else { return };
        let mut at = axes.transform_point3(own);
        if flat {
            at.y = w.ground(at.x, at.z) + 0.05;
        }
        out.push(Dot { item: i, path, name, axes, at, flat, list });
    };
    let world = Some(Affine3A::IDENTITY);
    let get = |k: &str| p.get(i, k).as_ref().and_then(pose::vec3);
    let list = |k: &str| p.get(i, k).and_then(|v| v.as_array().cloned()).unwrap_or_default();
    match info.kind {
        Kind::Thing(ThingKind::Rope) => {
            put("from".into(), "Start".into(), axes(w, &word("a")), get("from").or(Some(Vec3::ZERO)), false, false);
            put("to".into(), "End".into(), axes(w, &word("b")), get("to").or(Some(Vec3::ZERO)), false, false);
        }
        Kind::Thing(ThingKind::Joint) => {
            put("at".into(), "Pivot".into(), axes(w, &word("a")), get("at").or(Some(Vec3::ZERO)), false, false);
            put("to".into(), "Other end".into(), axes(w, &word("b")), get("to"), false, false);
        }
        Kind::Thing(ThingKind::Vehicle) => {
            for (k, v) in list("wheel").iter().enumerate() {
                let at = pose::vec3(&v["at"]).or(Some(Vec3::ZERO));
                put(format!("wheel.{k}.at"), format!("Wheel {}", k + 1), axes(w, &word("body")), at, false, false);
            }
        }
        Kind::Thing(ThingKind::Cloth) => {
            let own = pose::get(p, i).map(|x| x.matrix());
            for (k, v) in list("pin").iter().enumerate().filter(|(_, v)| v["edge"].as_str().is_none_or(str::is_empty)) {
                let at = pose::vec3(&v["at"]).or(Some(Vec3::ZERO));
                put(format!("pin.{k}.at"), format!("Fastening {}", k + 1), own, at, false, false);
            }
        }
        Kind::Thing(ThingKind::Water) => {
            for (k, v) in list("path").iter().enumerate() {
                put(format!("path.{k}"), format!("Point {}", k + 1), world, read(v), false, true);
            }
        }
        Kind::Thing(ThingKind::Scatter) => {
            for (key, name) in [("along", "Along"), ("path", "Path"), ("avoid", "Keep free")] {
                for (k, v) in list(key).iter().enumerate() {
                    let at = v[0].as_f64().zip(v[1].as_f64());
                    let at = at.map(|(x, z)| Vec3::new(x as f32, 0.0, z as f32));
                    put(format!("{key}.{k}"), format!("{name} {}", k + 1), world, at, true, true);
                }
            }
        }
        Kind::Thing(ThingKind::Light) if get("target").is_some() => {
            put("target".into(), "Points at".into(), world, get("target"), false, false)
        }
        Kind::Thing(ThingKind::Light | ThingKind::Decal)
            if info.key == "decal" || shines_one_way(&word("kind")) && !w.is_flat() =>
        {
            // Der Punkt sitzt an der Spitze der Richtung, gemessen ab dem Ding
            let from = p.value(i, "pos").as_ref().and_then(pose::vec3).map(Affine3A::from_translation);
            let name = if info.key == "decal" { "Thrown towards" } else { "Shines towards" };
            put("dir".into(), name.into(), from, p.value(i, "dir").as_ref().and_then(pose::vec3), false, false);
        }
        Kind::Table if info.key == "camera" => {
            put("pos".into(), "Camera".into(), world, get("pos"), false, false);
            put("target".into(), "Looks at".into(), world, get("target"), false, false);
        }
        _ => {}
    }
    out.truncate(MOST);
    out
}

/// Lampen, die nicht in alle Richtungen leuchten
fn shines_one_way(kind: &str) -> bool {
    matches!(kind, "spot" | "rect" | "disc" | "tube")
}

/// Ein Punkt, an dem gerade gezogen wird
struct Held {
    dot: Dot,
    /// Wo gegriffen wurde, gemessen am Punkt
    off: Vec3,
    /// Ein neuer Punkt hinter diesem, mit Alt gezogen
    new: bool,
}
#[derive(Default)]
pub struct Dots {
    held: Option<Held>,
}
impl Dots {
    pub fn busy(&self) -> bool {
        self.held.is_some()
    }
    /// Rückgabe: Die Maus gehört einem Punkt
    pub fn ui(&mut self, ui: &Ui, g: &Painter, cx: &mut Cx, p: &Proj, mouse: Option<Pos2>, free: bool) -> bool {
        let all = {
            let Some(l) = &cx.live else { return false };
            let (w, sel) = (l.game.world.borrow(), &cx.ed.select);
            let mine = sel.items().iter().rev().take(6).filter(|i| !sel.locked.contains(&i.thing));
            mine.flat_map(|i| of(&w, &cx.ed.docs.p, *i)).collect::<Vec<_>>()
        };
        if self.pull(ui, g, cx, p, mouse) {
            all.iter().for_each(|d| draw(g, p, d, false));
            return true;
        }
        let near = |d: &Dot| Some(p.at(d.at)?.distance(mouse?)).filter(|f| *f < NEAR);
        let over = all.iter().filter_map(|d| Some((near(d)?, d))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1);
        let over = over.filter(|_| free);
        all.iter().for_each(|d| draw(g, p, d, over.is_some_and(|o| (o.item, &o.path) == (d.item, &d.path))));
        let (Some(d), Some(m)) = (over, mouse) else { return false };
        let more = if d.list { "   Alt adds a point   Double click removes it" } else { "" };
        cx.ed.look.hint = Some(format!("{}: drag it   Shift up and down   V to a corner{more}", d.name));
        let (press, twice, alt) = ui.input(|i| {
            let b = PointerButton::Primary;
            (i.pointer.button_pressed(b), i.pointer.button_double_clicked(b), i.modifiers.alt)
        });
        if twice && d.list {
            cx.ed.edit("Remove a point", |q| q.unset(d.item, &d.path));
        } else if press {
            let off = d.at - plane(p, m, d.at, false).unwrap_or(d.at);
            cx.ed.docs.p.begin(&format!("Move {}", d.name.to_lowercase()));
            self.held = Some(Held { dot: d.clone(), off, new: alt && d.list });
            cx.ed.look.busy = true;
        }
        true
    }
    fn pull(&mut self, ui: &Ui, g: &Painter, cx: &mut Cx, p: &Proj, mouse: Option<Pos2>) -> bool {
        let Some(h) = &mut self.held else { return false };
        let (up, esc, mods, corner) =
            ui.input(|i| (!i.pointer.primary_down(), i.key_pressed(Key::Escape), i.modifiers, i.key_down(Key::V)));
        cx.ed.look.busy = true;
        ui.ctx().request_repaint();
        if esc || up {
            if esc {
                cx.ed.docs.p.cancel()
            } else {
                cx.ed.docs.p.commit()
            }
            self.held = None;
            return true;
        }
        let Some(m) = mouse else { return true };
        let from = h.dot.at;
        let Some(mut to) = plane(p, m, from, mods.shift).map(|q| if mods.shift { q } else { q + h.off }) else {
            return true;
        };
        if corner && let Some(v) = surface::vertex(cx, p, m, |_| true, 40.0) {
            to = v;
        } else if cx.ed.prefs.snap != mods.command {
            let s = cx.ed.prefs.snap_move;
            to = if mods.shift { to.with_y(step(to.y, s)) } else { Vec3::new(step(to.x, s), to.y, step(to.z, s)) };
        }
        // Ein Zittern der Hand ist noch kein Zug
        if ui.input(|i| i.pointer.press_origin()).is_some_and(|o| o.distance(m) < 3.0) {
            return true;
        }
        let (d, new) = (h.dot.clone(), h.new);
        let label = format!("{} {}", if new { "Add after" } else { "Move" }, d.name.to_lowercase());
        cx.ed.docs.p.cancel();
        cx.ed.docs.p.begin(&label);
        if let Err(e) = write(&mut cx.ed.docs.p, &d, to, new) {
            log::error!("{e:#}");
        }
        let by = to - from;
        super::drop::label(g, m + egui::vec2(20.0, 20.0), &format!("{:+.2}  {:+.2}  {:+.2} m", by.x, by.y, by.z));
        true
    }
}
/// Unter der Maus auf der waagrechten Ebene durch `at`, oder senkrecht darüber
fn plane(p: &Proj, m: Pos2, at: Vec3, up: bool) -> Option<Vec3> {
    let (o, d) = p.ray(m);
    let n = if up { (p.cam.pos - at).with_y(0.0).normalize_or(Vec3::Z) } else { Vec3::Y };
    let k = d.dot(n);
    let t = (at - o).dot(n) / k;
    // Fast entlang der Ebene liefe der Punkt bis an den Horizont
    (k.abs() > 0.02 && t > 0.0 && t < 3000.0).then(|| o + d * t).map(|q| if up { at.with_y(q.y) } else { q })
}
fn write(p: &mut Project, d: &Dot, to: Vec3, new: bool) -> anyhow::Result<()> {
    let own = pose::round(d.axes.inverse().transform_point3(to), 1000.0);
    let old = p.get(d.item, &d.path).unwrap_or(json!([0, 0, 0]));
    let mut v = old.as_array().cloned().unwrap_or_default();
    v.resize(v.len().max(if d.flat { 2 } else { 3 }), json!(0));
    if d.flat {
        (v[0], v[1]) = (own[0].clone(), own[2].clone());
    } else {
        (0..3).for_each(|k| v[k] = own[k].clone());
    }
    match d.path.rsplit_once('.').and_then(|(l, n)| Some((l, n.parse::<usize>().ok()?))).filter(|_| new) {
        Some((list, n)) => p.insert_item(d.item.thing, list, n + 1, Value::Array(v)),
        None => p.set(d.item, &d.path, Value::Array(v)),
    }
}
fn draw(g: &Painter, p: &Proj, d: &Dot, over: bool) {
    let Some(at) = p.at(d.at) else { return };
    let r = egui::Rect::from_center_size(at, egui::Vec2::splat(if over { 12.0 } else { 9.0 }));
    let fill = if over { theme::BRIGHT } else { theme::ACCENT };
    g.rect(r, 2.0, fill, Stroke::new(1.5, theme::WELL), egui::StrokeKind::Outside);
    if over {
        let job = g.layout_no_wrap(d.name.clone(), FontId::proportional(12.0), theme::BRIGHT);
        let b = Align2::LEFT_CENTER.anchor_size(at + egui::vec2(12.0, 0.0), job.size() + egui::vec2(10.0, 6.0));
        g.rect_filled(b, 4.0, theme::POPUP.gamma_multiply(0.92));
        g.galley(b.min + egui::vec2(5.0, 3.0), job, theme::BRIGHT);
    }
}
/// Achse eines Gelenks und seine zwei Richtungen quer dazu
pub fn across(axis: Vec3) -> (Vec3, Vec3) {
    let q = Quat::from_rotation_arc(Vec3::Y, axis.normalize_or(Vec3::Y));
    (q * Vec3::X, q * Vec3::Z)
}
