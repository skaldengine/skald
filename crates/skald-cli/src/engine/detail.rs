//! Welche Texturstufen gerade zu sehen sind. Aus der Entfernung reichen grobe, die feinen bleiben auf der Platte.
use glam::{Quat, Vec3};
use skald_core::{
    land::Country,
    world::{Entity, World},
};
use skald_render::{Camera, Field, LayerDesc, MaterialDesc, Reach, Resources, Shelf};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

/// Kleiner wird kein Satz geladen, das kostet fast nichts und reicht für die Ferne
pub const LEAST: u32 = 256;
/// Näher kommt die Kamera keiner Fläche
const NEAR: f32 = 0.25;
/// UV-Karten sind ungleichmäßig aufgefaltet: Reserve gegenüber dem Mittel
const UV_SPREAD: f32 = 1.6;
/// Mitgelieferte Texturen: Name, Meter je Kachel in der Nähe, Entfernung, ab der die große gilt, und deren Meter
const SNOW: [(&str, f32, f32, f32); 2] = [("snow_fresh", 1.2, 1.0, 0.0), ("snow_packed", 1.7, 1.0, 0.0)];
const MOSS: (&str, f32, f32, f32) = ("moss", 0.55, 11.0, 2.4);

/// Eine Lage eines Materials: Satz, Meter je Kachel, über UV statt Welt
struct Use {
    set: u32,
    metres: f32,
    uv: bool,
}
#[derive(Default)]
struct Look {
    uses: Vec<Use>,
    moss: bool,
}
/// Blicke, für die geschätzt wird
pub struct Gaze {
    pub pos: Vec3,
    /// Weitere Kameras auf einem geteilten Bildschirm
    more: Vec<Vec3>,
    /// Texturpunkte, die in einem Meter Abstand auf einen Meter gehören
    pub density: f32,
}
impl Gaze {
    /// `height`: Höhe des fertigen Bildes in Punkten, `sharp`: Schärfe aus den Einstellungen
    pub fn new(c: &Camera, height: u32, sharp: f32) -> Self {
        // Beim Hochskalieren liest der Renderer eine Spur schärfer als ein Punkt je Bildpunkt
        let density = height as f32 * 1.2 * sharp / (2.0 * (c.fov.to_radians() * 0.5).tan());
        Self { pos: c.pos, more: vec![], density }
    }
    /// Dazu die anderen Kameras der Welt
    pub fn all(self, w: &World) -> Self {
        Self { more: w.panes.more.iter().map(|m| m.0.pos).collect(), ..self }
    }
    pub fn and(mut self, eye: Option<Vec3>) -> Self {
        self.more.extend(eye);
        self
    }
    /// Die Kamera, die diesem Ort am nächsten ist
    fn near(&self, p: Vec3) -> Vec3 {
        let far = |a: &Vec3| a.distance_squared(p);
        self.more.iter().copied().fold(self.pos, |a, b| if far(&b) < far(&a) { b } else { a })
    }
}

/// Wie ein Netz steht
struct Stand {
    pos: Vec3,
    rot: Quat,
    scale: Vec3,
    /// Bewegt sich in sich, also zählt es im Ganzen
    whole: bool,
    snow: bool,
}
/// Woran ein Netz zu erkennen ist, und welche `Look` seine Materialien sind
type Link = (Arc<Reach>, Vec<u32>);
/// Kein Material mit diesem Namen
const NONE: u32 = u32::MAX;

#[derive(Default)]
pub struct Detail {
    sets: Vec<String>,
    ids: HashMap<String, u32>,
    /// Nummer zu jedem Material
    looks: HashMap<String, u32>,
    list: Vec<Look>,
    /// Zu jedem Netz die Nummern seiner Materialien, solange dieses Netz dasselbe ist
    links: Vec<Option<Link>>,
    /// Gesehene Punkte je Satz, in diesem Durchgang
    seen: Vec<f32>,
    /// Bis zu diesem Ding ist der Durchgang gekommen
    at: usize,
}
impl Detail {
    /// `shelf`: siehe `Assets::shelf_for`
    pub fn new(mats: &[(String, MaterialDesc)], shelf: &Shelf) -> Self {
        let mut d = Self::default();
        for (n, _, _, _) in SNOW.into_iter().chain([MOSS]) {
            d.id(n);
        }
        d.seen = vec![0.0; d.sets.len()];
        d.learn(mats, shelf);
        d
    }
    /// Weitere Materialien
    pub fn learn(&mut self, mats: &[(String, MaterialDesc)], shelf: &Shelf) {
        if mats.is_empty() {
            return;
        }
        let d = self;
        for (n, m) in mats {
            let one = |l: &LayerDesc, d: &mut Self| Use { set: d.id(&l.set), metres: l.size, uv: l.uv };
            let mut uses: Vec<_> = m.every_layer().map(|l| one(l, d)).collect();
            // Wie groß ein eigener Shader seine Bilder auflegt, weiß nur er: ein Meter ist üblich
            let own: Vec<_> = m.every_set(shelf).filter(|s| m.every_layer().all(|l| l.set != **s)).cloned().collect();
            uses.extend(own.iter().map(|s| Use { set: d.id(s), metres: 1.0, uv: false }));
            d.looks.insert(n.clone(), d.list.len() as u32);
            d.list.push(Look { uses, moss: m.moss > 0.0 || m.special == "terrain" });
        }
        d.seen = vec![0.0; d.sets.len()];
        // Netze merken sich, welche es noch nicht gab
        d.links.clear();
        d.at = 0;
    }
    /// Kommt dieser Satz an einem Ding vor? Sonst gehört er zu Teilchen oder zu einem Schritt über das ganze Bild
    pub fn knows(&self, n: &str) -> bool {
        self.ids.contains_key(n)
    }
    fn id(&mut self, n: &str) -> u32 {
        if let Some(i) = self.ids.get(n) {
            return *i;
        }
        self.sets.push(n.into());
        self.ids.insert(n.into(), self.sets.len() as u32 - 1);
        self.sets.len() as u32 - 1
    }
    /// Einen Teil der Dinge ansehen. Ist der Durchgang fertig, kommt für jeden Satz die nützliche Kante in Punkten.
    pub fn look(&mut self, w: &World, r: &Resources, g: &Gaze, part: usize) -> Option<Vec<(String, f32)>> {
        let n = w.entities.len();
        let step = n.div_ceil(part).max(64);
        let to = (self.at + step).min(n);
        for e in &w.entities[self.at.min(to)..to] {
            self.thing(e, w, r, g);
        }
        self.at = to;
        if to < n {
            return None;
        }
        self.country(w, r, g);
        self.town(w, r, g);
        self.at = 0;
        for f in &w.fields {
            self.field(f, w, r, g);
        }
        let seen = std::mem::replace(&mut self.seen, vec![0.0; self.sets.len()]);
        Some(self.sets.iter().cloned().zip(seen).collect())
    }
    /// Landschaft: Böden so nah wie die Kamera über ihnen, Pflanzen so, wie sie am nächsten stehen können
    fn country(&mut self, w: &World, r: &Resources, g: &Gaze) {
        let Some(c) = w.height.as_ref().and_then(|h| h.soil::<Country>()) else { return };
        let (up, snow) = ((g.pos.y - w.ground(g.pos.x, g.pos.z)).max(0.5), w.scene.env.snow_cover > 0.0);
        for d in &c.land.desc.ground {
            let look = self.looks.get(&skald_core::land::material(&c.name, &d.name)).copied().unwrap_or(NONE);
            self.surface(look, 1.0, 1.0, up, g, snow);
        }
        let grass = c.flora.grasses.iter().map(|k| (&k.desc.models, 1.2f32));
        for (models, near) in grass.chain(c.flora.kinds.iter().map(|k| (&k.desc.models, 2.5))) {
            for m in models.iter().filter_map(|m| r.mesh_ids.get(m)).map(|i| &r.meshes[*i as usize]) {
                for (k, name) in m.material_names.iter().enumerate() {
                    let look = self.looks.get(name).copied().unwrap_or(NONE);
                    self.surface(look, m.reach.uv[k] * UV_SPREAD, 1.0, up.max(near), g, false);
                }
            }
        }
    }
    /// Simulation: von jedem Modell das nächste, dazu Straßen und Höfe
    fn town(&mut self, w: &World, r: &Resources, g: &Gaze) {
        let eyes: Vec<Vec3> = std::iter::once(g.pos).chain(g.more.iter().copied()).collect();
        let (all, snow) = (w.sim_sights(&eyes), w.scene.env.snow_cover > 0.0);
        for t in &all.things {
            let at = Stand { pos: t.pos, rot: t.rot, scale: Vec3::ONE, whole: false, snow };
            self.mesh(t.model, &at, None, r, g);
            t.paints.iter().for_each(|p| self.mesh(t.model, &at, Some(p), r, g));
        }
        for (name, d) in &all.ground {
            let look = self.looks.get(*name).copied().unwrap_or(NONE);
            self.surface(look, 1.0, 1.0, *d, g, snow);
        }
    }
    fn thing(&mut self, e: &Entity, w: &World, r: &Resources, g: &Gaze) {
        if !e.visible || e.far > 0.0 && e.pos.distance(g.near(e.pos)) > e.far * 1.2 {
            return;
        }
        let snow = e.snow > 0.0 || e.snow < 0.0 && w.scene.env.snow_cover > 0.0;
        let at = Stand { pos: e.pos, rot: e.rot, scale: e.scale, whole: e.char.is_some(), snow };
        self.mesh(&e.model, &at, e.paint.as_deref(), r, g);
    }
    fn mesh(&mut self, name: &str, e: &Stand, paint: Option<&BTreeMap<String, String>>, r: &Resources, g: &Gaze) {
        let Some(nr) = r.mesh_ids.get(name).map(|i| *i as usize) else { return };
        let (m, from) = (&r.meshes[nr], g.near(e.pos));
        let (s, d) = (e.scale.abs().max_element(), e.pos.distance(from));
        let (reach, ids) = self.link(nr, &m.reach, &m.material_names);
        // Weit weg genügt eine Schätzung für das ganze Ding
        let far = d - (m.radius + m.center.length()) * s;
        let whole = e.whole || far > 60.0;
        let eye = (e.rot.inverse() * (from - e.pos)) / e.scale;
        let mut done = 0u64;
        for spot in &reach.spots {
            let k = spot.material as usize;
            if whole && k < 64 && done >> k & 1 == 1 {
                continue;
            }
            done |= 1u64.checked_shl(k as u32).unwrap_or(0);
            let near = if whole { far } else { ((eye - eye.clamp(spot.min, spot.max)) * e.scale).length() }.max(NEAR);
            let painted = paint.and_then(|p| p.get(&m.material_names[k]));
            let look = painted.map_or(ids[k], |n| self.looks.get(n).copied().unwrap_or(NONE));
            self.surface(look, reach.uv[k] * UV_SPREAD * s, s, near, g, e.snow);
        }
        self.links[nr] = Some((reach, ids));
    }
    /// Herausnehmen, was zu diesem Netz gehört. Namen nachzuschlagen kostete mehr als alles andere zusammen
    fn link(&mut self, nr: usize, reach: &Arc<Reach>, names: &[String]) -> Link {
        if self.links.len() <= nr {
            self.links.resize_with(nr + 1, || None);
        }
        self.links[nr].take().filter(|l| Arc::ptr_eq(&l.0, reach)).unwrap_or_else(|| {
            (reach.clone(), names.iter().map(|n| self.looks.get(n).copied().unwrap_or(NONE)).collect())
        })
    }
    /// Kopien in einem Feld: Der nächste Block zählt für alle
    fn field(&mut self, f: &Field, w: &World, r: &Resources, g: &Gaze) {
        let d = g.more.iter().map(|p| f.distance(*p)).fold(f.distance(g.pos), f32::min).max(NEAR);
        if f.looks.far > 0.0 && d > f.looks.far * 1.2 {
            return;
        }
        let snow = f.looks.snow > 0.0 || f.looks.snow < 0.0 && w.scene.env.snow_cover > 0.0;
        for m in f.looks.models.iter().filter_map(|m| r.mesh_ids.get(m)).map(|i| &r.meshes[*i as usize]) {
            for (n, uv) in m.material_names.iter().zip(&m.reach.uv) {
                let look = self.looks.get(n).copied().unwrap_or(NONE);
                self.surface(look, uv * UV_SPREAD, 1.0, d, g, snow);
            }
        }
    }
    /// Fläche mit diesem Material in der Entfernung `near`. `uv`: Meter je Einheit UV, `s`: Größe des Dings
    fn surface(&mut self, look: u32, uv: f32, s: f32, near: f32, g: &Gaze, snow: bool) {
        let Some(l) = self.list.get(look as usize) else { return };
        let px = g.density / near;
        for u in &l.uses {
            let metres = if u.uv { u.metres * uv } else { u.metres * s };
            let v = &mut self.seen[u.set as usize];
            *v = v.max(px * metres);
        }
        // `new` gibt diesen dreien die ersten Nummern
        let moss = l.moss.then_some((2, MOSS));
        for (k, (_, near_m, turn, far_m)) in SNOW.into_iter().enumerate().filter(|_| snow).chain(moss) {
            let v = &mut self.seen[k];
            *v = v.max(px * near_m).max(g.density / near.max(turn) * far_m);
        }
    }
}
/// Kante der Stufe, die für so viele sichtbare Punkte reicht
pub fn level(px: f32) -> u32 {
    (px.min(32768.0).ceil() as u32).next_power_of_two().max(LEAST)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn level_never_falls_short() {
        for px in [1.0, 256.0, 257.0, 1024.0, 1500.0, 1e9] {
            assert!(level(px) as f32 >= px.min(32768.0) && level(px) >= LEAST);
        }
        assert_eq!((level(1024.0), level(1025.0)), (1024, 2048));
    }
}
