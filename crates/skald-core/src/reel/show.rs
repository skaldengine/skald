//! Die Vorführung: wo sie gerade ist, und der Tausch mit der Welt für ein Bild.
use super::{keys::Track, sheet::Hung};
use crate::{
    fx::Fx,
    scene::object::DEPTH,
    world::{Bond, World, Wreck},
};
use glam::{Mat4, Quat, Vec3};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// `[[Sekunde der Vorführung, Tempo], …]`
pub type Speed = Vec<[f32; 2]>;

pub struct Play {
    /// Gezeigte Zeit der Welt und wo sie endet
    pub at: f32,
    pub(super) end: f32,
    pub(super) run: f32,
    pub(super) speed: Speed,
    pub(super) fx: Fx,
    /// Figuren, die nicht zu sehen sind, samt allem, was sie tragen
    pub(super) hide: Vec<u32>,
    /// Lagen im letzten gezeigten Bild, für die Bewegungsunschärfe
    was: HashMap<u32, Mat4>,
    /// Trümmer im letzten gezeigten Bild
    ruins: BTreeMap<u32, Wreck>,
    /// Was während des Tauschs aus der Welt genommen ist
    out: Option<Out>,
}
/// Zustand der Gegenwart, solange die Aufnahme an ihrer Stelle steht
#[derive(Default)]
struct Out {
    figs: Vec<(usize, Vec<[[f32; 4]; 3]>)>,
    lay: Vec<(usize, Vec3, Quat, Vec3, Mat4)>,
    look: Vec<(bool, bool, bool, Bond)>,
    wrecks: BTreeMap<u32, Wreck>,
    dents: BTreeMap<u32, Vec<f32>>,
    cloths: Hung,
    count: usize,
    next: u32,
}
impl Play {
    pub(super) fn new(at: f32, secs: f32, speed: Speed, hide: Vec<u32>) -> Self {
        let (fx, was, ruins) = (Fx::default(), HashMap::new(), BTreeMap::new());
        Self { at, end: at + secs, run: 0.0, speed, fx, hide, was, ruins, out: None }
    }
    /// Weiter. `false`: zu Ende
    pub(super) fn turn(&mut self, now: f32, dt: f32) -> bool {
        let s = &self.speed;
        let k = s.partition_point(|k| k[0] <= self.run);
        let speed = match (k.checked_sub(1).map(|k| s[k]), s.get(k)) {
            (Some(a), Some(b)) => a[1] + (b[1] - a[1]) * ((self.run - a[0]) / (b[0] - a[0]).max(1e-4)),
            (Some(a), None) => a[1],
            (None, Some(b)) => b[1],
            _ => 1.0,
        };
        self.run += dt;
        self.at += dt * speed.max(0.0);
        self.at < self.end.min(now)
    }
}
fn ways_up<'a>(r: &'a super::Reel, t: &Track) -> impl Iterator<Item = u32> + use<'a> {
    let up = |on: u32| (on != 0).then_some(on);
    std::iter::successors(up(t.on), move |on| r.things.get(on).filter(|t| t.gone.is_some()).and_then(|t| up(t.on)))
        .take(DEPTH)
}

impl World {
    /// Die Aufnahme an die Stelle der Gegenwart setzen. Danach zeichnen, dann `reel_out`
    pub fn reel_in(&mut self) {
        // Nach einem Fehler beim Zeichnen steht sie noch dort, wenn seitdem kein Schritt kam
        self.reel_out();
        self.settle();
        let Some(mut r) = self.reel.take() else { return };
        if let Some(mut p) = r.show.take() {
            let mut o = Out { count: self.entities.len(), next: self.edge(), ..Default::default() };
            let veil = self.veil(&p.hide);
            for (i, e) in self.entities.lent().iter_mut().enumerate() {
                o.look.push((e.visible, e.unseen, e.shown, e.bond));
                let stands = e.is_drawn() && e.held.is_none();
                (e.bond.off, e.bond.veiled) = (false, false);
                e.unseen = false;
                if let Some(c) = &mut e.char {
                    o.lay.push((i, e.pos, e.rot, e.scale, e.prev));
                    match r.fig(e.id, p.at) {
                        Some(f) if f.skin.len() == c.anim.skin.len() => {
                            let new = f.skin.iter().map(|b| b.rows()).collect();
                            o.figs.push((i, std::mem::replace(&mut c.anim.skin, new)));
                            (e.pos, e.rot, e.scale, e.visible) = (f.pos, f.rot, f.scale, f.visible);
                        }
                        _ => e.visible = false,
                    }
                } else if let Some(t) = r.things.get(&e.id) {
                    o.lay.push((i, e.pos, e.rot, e.scale, e.prev));
                    match t.keys.at(p.at).filter(|_| t.there(p.at)) {
                        Some(l) => (e.pos, e.rot, e.scale, e.visible) = (l.pos, l.rot, l.scale, l.visible),
                        None => e.visible = false,
                    }
                    e.prev = p.was.get(&e.id).copied().unwrap_or_else(|| e.xform());
                    e.shown = true;
                    p.was.insert(e.id, e.xform());
                } else {
                    e.visible = stands;
                }
                e.visible &= !veil.contains(&e.id);
            }
            self.veil_lens();
            let ruins = r.ruins.at(p.at, &p.ruins);
            o.wrecks = std::mem::replace(&mut self.wrecks.list, ruins);
            o.dents = std::mem::replace(&mut self.wrecks.dents, r.cracks.at(p.at));
            o.cloths = r.sheets.hang(p.at, &mut self.cloths.list);
            self.ghosts(&r, &mut p, &veil);
            std::mem::swap(&mut self.fx, &mut p.fx);
            p.out = Some(o);
            r.show = Some(p);
        }
        self.reel = Some(r);
    }
    /// Diese Figuren und was an ihnen hängt, auch über mehrere Ecken
    fn veil(&self, hide: &[u32]) -> BTreeSet<u32> {
        hide.iter().flat_map(|id| self.tree.stretch(*id).into_iter().chain([*id])).collect()
    }
    fn veil_lens(&mut self) {
        let mut dark = vec![];
        for e in self.entities.iter().filter(|e| e.held.is_some() && e.bond.linked) {
            dark.extend(self.tree.stretch(e.id).into_iter().skip(1));
        }
        for i in dark.into_iter().filter_map(|id| self.entities.at(id)).collect::<Vec<_>>() {
            self.entities.lent()[i].bond.veiled = true;
        }
    }
    /// Was inzwischen fort ist, etwa eine Granate, für dieses Bild noch einmal hinstellen
    fn ghosts(&mut self, r: &super::Reel, p: &mut Play, veil: &BTreeSet<u32>) {
        let now = p.at;
        let dark = |t: &Track| ways_up(r, t).any(|up| veil.contains(&up));
        let seen = |(id, t): &(&u32, &Track)| {
            t.gone.is_some() && t.there(now) && !r.sheets.knows(**id) && !veil.contains(*id) && !dark(t)
        };
        for (id, t) in r.things.iter().filter(seen) {
            let Some(l) = t.keys.at(p.at).filter(|l| l.visible) else { continue };
            let new = self.add("", &t.model);
            if let Some(w) = self.wrecks.list.remove(id) {
                self.wrecks.list.insert(new, w);
            }
            if let Some(d) = self.wrecks.dents.remove(id) {
                self.wrecks.dents.insert(new, d);
            }
            let e = self.get_mut(new).unwrap();
            (e.pos, e.rot, e.scale, e.glow, e.tint, e.rt) = (l.pos, l.rot, l.scale, t.glow, t.tint, false);
            e.prev = p.was.get(id).copied().unwrap_or_else(|| e.xform());
            e.shown = true;
            p.was.insert(*id, e.xform());
        }
    }
    /// Zurück in die Gegenwart
    pub fn reel_out(&mut self) {
        let Some(mut r) = self.reel.take() else { return };
        if let Some(p) = &mut r.show
            && let Some(o) = p.out.take()
        {
            self.entities.truncate(o.count);
            self.set_next_id(o.next);
            let all = self.entities.lent();
            for (i, skin) in o.figs {
                all[i].char.as_mut().unwrap().anim.skin = skin;
            }
            for (i, pos, rot, scale, prev) in o.lay {
                let e = &mut all[i];
                (e.pos, e.rot, e.scale, e.prev) = (pos, rot, scale, prev);
            }
            for (e, l) in all.iter_mut().zip(o.look) {
                (e.visible, e.unseen, e.shown, e.bond) = l;
            }
            p.ruins = std::mem::replace(&mut self.wrecks.list, o.wrecks);
            self.wrecks.dents = o.dents;
            for (id, at, bones, torn) in o.cloths {
                if let Some(c) = self.cloths.list.get_mut(&id) {
                    (c.p, c.bones, c.torn) = (at, bones, torn);
                }
            }
            std::mem::swap(&mut self.fx, &mut p.fx);
        }
        self.reel = Some(r);
    }
}
