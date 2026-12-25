//! Ein Prefab an Ort und Stelle öffnen: Bild, Baum und Werkzeuge gelten dann seinen Dingen, mitten in der Szene. Alle
//! Exemplare ändern sich mit, denn geschrieben wird in seine Datei.
mod frame;

pub use frame::{Frame, View};

use crate::{
    action::Action,
    asset::Asset,
    docs::{Docs, WorldMap},
    editor::{Cx, Editor},
    library,
    theme::{self, icons, widgets},
    toast::Tone,
};
use egui::{Margin, Rect, RichText, Stroke, StrokeKind, Ui, UiBuilder, vec2};
use glam::Vec3;
use skald_core::world::World;
use skald_edit::{Item, Kind, Project, Spot, ThingId, ThingKind, Value};

pub struct Inside {
    /// Vom Exemplar in der Szene bis zu dem, das offen ist
    pub path: Vec<ThingId>,
    /// Seine Datei, `prefabs/tower.toml`
    pub file: String,
    /// So beginnen die Namen seiner Dinge in der Welt: `tower/`
    pub names: String,
}
impl Inside {
    fn new(p: &Project, path: Vec<ThingId>) -> Option<Self> {
        let file = file_of(p, *path.last()?)?;
        let names = path.iter().filter_map(|t| p.info(*t)).filter(|i| !i.name.is_empty());
        let names = names.map(|i| i.name + "/").collect();
        Some(Self { path, file, names })
    }
    /// Steht alles auf dem Weg noch da, und stellt es noch dasselbe Prefab hin?
    fn holds(&self, p: &Project) -> bool {
        self.path.iter().all(|t| p.exists(*t))
            && self.path.last().and_then(|t| file_of(p, *t)).as_ref() == Some(&self.file)
    }
    /// Was für das Exemplar auf Stufe `k` gilt. Weiter außen darf es jemand anders sagen
    fn value(&self, p: &Project, k: usize, key: &str) -> Option<Value> {
        let chain = &self.path[1..=k];
        let outer = p.part_path(chain, key).filter(|_| k > 0).and_then(|w| p.get(self.path[0], &w));
        outer.or_else(|| if k == 0 { p.value(self.path[0], key) } else { p.part_value(chain, key) })
    }
    /// Wo es in der Welt steht
    fn frame(&self, p: &Project, w: Option<&World>) -> Frame {
        if let Some(at) = crate::edits::objects::seat(p, &self.path) {
            let on_ground = w.zip(at.soil).map_or(0.0, |(w, s)| w.ground(s.x as f32, s.y as f32));
            return Frame::new(Spot::new(at.pos, at.deg.to_array(), at.scale.x), on_ground);
        }
        (0..self.path.len()).fold(Frame::default(), |f, k| {
            let own = Spot::of(|key| self.value(p, k, key));
            let spot = f.spot.then(&own);
            let on_ground = self.value(p, k, "ground").is_some_and(|v| v == true);
            let at = spot.pos.as_vec3();
            // Wer selbst am Boden hängt, wird nicht auch noch mit dem Prefab gehoben, in dem er steht
            Frame::new(spot, w.filter(|_| on_ground).map_or(f.lift, |w| w.ground(at.x, at.z)))
        })
    }
}
fn file_of(p: &Project, t: ThingId) -> Option<String> {
    Some(format!("prefabs/{}.toml", p.get(t, "prefab")?.as_str()?))
}

impl Docs {
    /// Weg zum offenen Prefab, leer: Es geht um die Szene
    pub fn way_in(&self) -> &[ThingId] {
        self.inside.as_ref().map_or(&[], |i| &i.path)
    }
}
impl Editor {
    /// Zu welchem Text jedes Ding der Welt gehört, nach jedem Aufbau und jeder Änderung
    pub(crate) fn remap(&mut self, w: &World) {
        if self.docs.inside.as_ref().is_some_and(|i| !i.holds(&self.docs.p)) {
            self.docs.set_inside(None);
            self.select.clear();
        }
        self.docs.map = WorldMap::build(&self.docs.p, w, self.docs.way_in());
        self.map_objects(w);
        self.look.frame = self.docs.inside.as_ref().map(|i| i.frame(&self.docs.p, Some(w))).unwrap_or_default();
    }
}

/// Dieses Prefab öffnen. `path`: vom Exemplar in der Szene bis zu ihm, leer führt zurück in die Szene
fn go(cx: &mut Cx, path: Vec<ThingId>, pick: Option<ThingId>) {
    let p = &cx.ed.docs.p;
    // Eine Zeile einer Liste hat keinen eigenen Eintrag, an dem ihr Ort stünde
    if path.iter().any(|t| p.get(*t, "rows").is_some()) {
        let t = "This prefab stands in rows. Put one copy by itself, then open that one";
        return cx.ed.toasts.add(Tone::Info, t);
    }
    let new = if path.is_empty() { None } else { Inside::new(p, path) };
    if let Some(i) = new.as_ref().filter(|i| p.root(&i.file).is_none()) {
        let t = format!("{} does not exist", i.file);
        return cx.ed.toasts.add(Tone::Bad, t);
    }
    cx.ed.docs.set_inside(new);
    cx.ed.parts = Default::default();
    cx.ed.select.hover = None;
    cx.ed.select.set(pick.map(Item::from));
    match &cx.live {
        Some(l) => cx.ed.remap(&l.game.world.borrow()),
        None => cx.ed.look.frame = cx.ed.docs.inside.as_ref().map(|i| i.frame(&cx.ed.docs.p, None)).unwrap_or_default(),
    }
}
/// Das ausgewählte Prefab, oder das Teil darin, das gerade offen ist
fn wanted(cx: &Cx) -> Option<(Vec<ThingId>, Option<ThingId>)> {
    let primary = cx.ed.select.primary()?;
    let (of, p) = (primary.thing, &cx.ed.docs.p);
    if let Some((all, i)) = p.object_at(primary).filter(|_| !cx.ed.play.on()) {
        let at = std::iter::successors(Some(i), |i| all.parent(*i)).find(|i| all.prefab(*i).is_some())?;
        return Some((cx.ed.docs.way_in().iter().copied().chain(all.way_to(at)).collect(), None));
    }
    let is = |t: &ThingId| p.info(*t).is_some_and(|i| i.kind == Kind::Thing(ThingKind::Prefab));
    if !is(&of) || cx.ed.play.on() {
        return None;
    }
    let chain = cx.ed.parts.chain(of);
    let deep = chain.iter().rposition(is).map_or(0, |k| k + 1);
    let path = cx.ed.docs.way_in().iter().copied().chain([of]).chain(chain[..deep].iter().copied()).collect();
    Some((path, chain.get(deep).copied()))
}
/// Doppelklick: hinein, oder von außerhalb eine Stufe heraus. Rückgabe: Es ist etwas geschehen
pub fn twice(cx: &mut Cx, on: Option<Item>) -> bool {
    match on {
        Some(i) if crate::edits::objects::is_object(&cx.ed.docs.p, i) => false,
        Some(i) => {
            let old = cx.ed.select.primary();
            if old != Some(i) {
                cx.ed.select.only(i);
            }
            let Some((path, _)) = wanted(cx) else { return false };
            go(cx, path, None);
            true
        }
        None => leave(cx),
    }
}
/// Aus der Bibliothek: ein Exemplar, das schon in der Szene steht
pub fn find(cx: &mut Cx, a: &Asset) {
    let all = library::uses(cx, a);
    let p = &cx.ed.docs.p;
    let Some(i) = all.into_iter().find(|i| p.get(i.thing, "prefab").is_some() && p.get(i.thing, "rows").is_none())
    else {
        return cx.ed.toasts.add(Tone::Info, "Drag it into the scene first: a prefab opens where a copy stands");
    };
    cx.ed.select.only(i);
    cx.ed.run("view.focus");
    twice(cx, Some(i));
}
/// Gleich wird dieses Ding ausgewählt. Gehört es nicht zum offenen Prefab, geht es zurück in die Szene: Sonst nähmen die
/// Werkzeuge seinen Ort für einen in den Achsen des Prefabs
pub fn make_way(cx: &mut Cx, t: ThingId) {
    let Some(open) = &cx.ed.docs.inside else { return };
    if cx.ed.docs.p.info(t).is_some_and(|i| i.file != open.file) {
        go(cx, vec![], None);
    }
}
/// Eine Stufe heraus. Rückgabe `false`: Es war nichts offen
pub fn leave(cx: &mut Cx) -> bool {
    let mut path = cx.ed.docs.way_in().to_vec();
    let last = path.pop();
    if last.is_some() {
        go(cx, path, last);
    }
    last.is_some()
}

pub const ACTIONS: &[Action] = &[
    Action::new("prefab.open", "Open the prefab in place", "P", |cx| {
        if let Some((path, pick)) = wanted(cx) {
            go(cx, path, pick);
        }
    })
    .icon(icons::PACKAGE)
    .menu("Edit")
    .when(|cx| wanted(cx).is_some())
    .gap(),
    Action::new("prefab.leave", "Back out of the prefab", "Shift+P", |cx| {
        leave(cx);
    })
    .icon(icons::ARROW_U_UP_LEFT)
    .menu("Edit")
    .when(|cx| cx.ed.docs.inside.is_some()),
];

/// Oben über dem Bild und über dem Baum: was offen ist, und der Weg zurück
pub fn crumbs(ui: &mut Ui, cx: &mut Cx) {
    let way = cx.ed.docs.way_in().to_vec();
    ui.spacing_mut().item_spacing.x = 4.0;
    if widgets::mini(ui, icons::ARROW_LEFT, "Back, also with Escape").clicked() {
        leave(cx);
    }
    let mut to = None;
    if ui.link(cx.ed.docs.scene.clone()).clicked() {
        to = Some(0);
    }
    for (k, t) in way.iter().enumerate() {
        ui.label(RichText::new(icons::CARET_RIGHT).size(10.0).color(theme::FAINT));
        let name = cx.ed.docs.name((*t).into());
        if k + 1 == way.len() {
            ui.label(theme::strong(format!("{}  {name}", icons::PACKAGE)).color(theme::BRIGHT));
        } else if ui.link(name).clicked() {
            to = Some(k + 1);
        }
    }
    if let Some(n) = to {
        go(cx, way[..n].to_vec(), way.get(n).copied());
    }
}
/// Rahmen und Zeile im Bild
pub fn banner(ui: &mut Ui, cx: &mut Cx, r: Rect) {
    let Some(i) = &cx.ed.docs.inside else { return };
    let p = &cx.ed.docs.p;
    let name = i.file.trim_start_matches("prefabs/").trim_end_matches(".toml").to_string();
    let n = p.instances(&name).len();
    // Was dieses Exemplar selbst anders sagt, verdeckt eine Änderung am Prefab
    let own = p.get(i.path[0], "set").and_then(|v| Some(v.as_object()?.len())).unwrap_or(0);
    ui.painter().rect_stroke(r.shrink(1.0), 0.0, Stroke::new(2.0, theme::LINK.gamma_multiply(0.8)), StrokeKind::Inside);
    // In der Mitte, so breit wie im letzten Bild
    let id = ui.make_persistent_id("inside");
    let wide = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(320.0);
    let at = Rect::from_min_size(r.center_top() + vec2(-wide * 0.5, 46.0), vec2(700.0, 32.0));
    ui.scope_builder(UiBuilder::new().max_rect(at), |ui| {
        let look = egui::Frame::new().fill(theme::PANEL.gamma_multiply(0.95)).stroke(Stroke::new(1.0, theme::LINE));
        let b = look.corner_radius(8).inner_margin(Margin::symmetric(8, 4)).show(ui, |ui| {
            ui.horizontal(|ui| {
                crumbs(ui, cx);
                ui.add_space(6.0);
                let text = if n > 1 { format!("changes all {n} copies") } else { "the only copy".into() };
                ui.label(RichText::new(text).size(11.5).color(theme::WEAK));
                if own > 0 {
                    let tip = "This copy says something else itself. There a change of the prefab does not show here";
                    let t = RichText::new(format!("{}  {own} changed here", icons::WARNING)).size(11.5);
                    ui.label(t.color(theme::WARN)).on_hover_text(tip);
                }
            });
        });
        ui.data_mut(|d| d.insert_temp(id, b.response.rect.width()));
        cx.ed.look.over.push(b.response.rect);
    });
}
/// Kommt etwas aus anderen Achsen herein, etwa aus der Zwischenablage: der Weg dorthin, wo es in der Welt gleich steht
pub fn between(from: &Frame, to: &Frame) -> Spot {
    if from == to {
        return Spot::default();
    }
    let up = |f: &Frame| {
        let mut s = f.spot;
        s.pos.y += f.lift as f64;
        s
    };
    up(to).inverse().then(&up(from))
}
/// Gehört eine Stelle zum offenen Prefab, zählt sie in dessen Achsen. Für das, was in der Welt geschieht
pub fn in_world(cx: &Cx, p: Vec3) -> Vec3 {
    cx.ed.look.frame.out(p)
}
