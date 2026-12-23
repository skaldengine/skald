//! Die Vorführung: wo sie gerade ist, und der Tausch mit der Welt für ein Bild.
use crate::{fx::Fx, world::World};
use glam::{Mat4, Quat, Vec3};
use std::collections::HashMap;

/// `[[Sekunde der Vorführung, Tempo], …]`
pub type Speed = Vec<[f32; 2]>;

pub struct Play {
    /// Gezeigte Zeit der Welt und wo sie endet
    pub at: f32,
    end: f32,
    run: f32,
    speed: Speed,
    pub(super) fx: Fx,
    /// Lagen im letzten gezeigten Bild, für die Bewegungsunschärfe
    was: HashMap<u32, Mat4>,
    /// Was während des Tauschs aus der Welt genommen ist
    out: Option<Out>,
}
/// Zustand der Gegenwart, solange die Aufnahme an ihrer Stelle steht
#[derive(Default)]
struct Out {
    figs: Vec<(usize, Vec<[[f32; 4]; 3]>)>,
    lay: Vec<(usize, Vec3, Quat, Vec3, Mat4)>,
    look: Vec<(bool, bool)>,
    count: usize,
    next: u32,
}
impl Play {
    pub(super) fn new(at: f32, secs: f32, speed: Speed) -> Self {
        Self { at, end: at + secs, run: 0.0, speed, fx: Fx::default(), was: HashMap::new(), out: None }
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

impl World {
    /// Die Aufnahme an die Stelle der Gegenwart setzen. Danach zeichnen, dann `reel_out`
    pub fn reel_in(&mut self) {
        // Nach einem Fehler beim Zeichnen steht sie noch dort
        self.reel_out();
        let Some(mut r) = self.reel.take() else { return };
        if let Some(mut p) = r.show.take() {
            let mut o = Out { count: self.entities.len(), next: self.next_id(), ..Default::default() };
            for i in 0..self.entities.len() {
                let e = &mut self.entities[i];
                o.look.push((e.visible, e.unseen));
                e.unseen = false;
                e.visible &= e.held.is_none();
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
                    p.was.insert(e.id, e.xform());
                }
            }
            self.ghosts(&r, &mut p);
            std::mem::swap(&mut self.fx, &mut p.fx);
            p.out = Some(o);
            r.show = Some(p);
        }
        self.reel = Some(r);
    }
    /// Was inzwischen fort ist, etwa eine Granate, für dieses Bild noch einmal hinstellen
    fn ghosts(&mut self, r: &super::Reel, p: &mut Play) {
        for (id, t) in r.things.iter().filter(|(_, t)| t.gone.is_some() && t.there(p.at)) {
            let Some(l) = t.keys.at(p.at).filter(|l| l.visible) else { continue };
            let new = self.add("", &t.model);
            let e = self.get_mut(new).unwrap();
            (e.pos, e.rot, e.scale, e.glow, e.tint, e.rt) = (l.pos, l.rot, l.scale, t.glow, t.tint, false);
            e.prev = p.was.get(id).copied().unwrap_or_else(|| e.xform());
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
            for (i, skin) in o.figs {
                self.entities[i].char.as_mut().unwrap().anim.skin = skin;
            }
            for (i, pos, rot, scale, prev) in o.lay {
                let e = &mut self.entities[i];
                (e.pos, e.rot, e.scale, e.prev) = (pos, rot, scale, prev);
            }
            for (e, l) in self.entities.iter_mut().zip(o.look) {
                (e.visible, e.unseen) = l;
            }
            std::mem::swap(&mut self.fx, &mut p.fx);
        }
        self.reel = Some(r);
    }
}
