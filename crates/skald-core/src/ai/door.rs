//! Türen: Wer hindurch will, öffnet sie, hinter dem Letzten fällt sie zu. Solange sie offen ist, hält sie niemanden auf.
use super::Nav;
use crate::{
    scene::{ColliderDesc, DoorDesc},
    world::{CHAR, Event, World},
};
use glam::{Quat, Vec2, Vec3};
use serde_json::{Map, Value, json};
use skald_nav::{DOOR, Mark};
use std::sync::Arc;

#[derive(Clone)]
pub struct Door {
    pub desc: DoorDesc,
    /// Ding in der Welt, 0 = noch nicht da
    pub id: u32,
    pub at: Vec3,
    /// Lage im geschlossenen Zustand
    shut: (Vec3, Quat),
    /// 0 = zu, 1 = offen
    pub open: f32,
    side: f32,
    asked: bool,
    /// Sekunden, bis sie wieder zugeht. Unendlich: Ein Skript hält sie auf
    hold: f32,
}
impl Nav {
    /// Türen suchen, die es noch nicht oder nicht mehr gibt. `true`, wenn sich etwas geändert hat.
    pub(super) fn link_doors(&mut self, w: &World) -> bool {
        if self.doors.is_empty() {
            let new = |d: &DoorDesc| Door {
                desc: d.clone(),
                id: 0,
                at: Vec3::ZERO,
                shut: Default::default(),
                open: 0.0,
                side: 1.0,
                asked: false,
                hold: 0.0,
            };
            self.doors = self.desc.door.iter().map(new).collect();
            self.shut = self.desc.door.iter().map(|d| d.locked).collect();
            self.gone = vec![false; self.doors.len()];
        }
        let mut marks = vec![];
        for (k, d) in self.doors.iter_mut().enumerate() {
            let gone = d.id != 0 && w.get(d.id).is_none();
            if gone {
                // Ging nur ihre Zone, dann kommt sie so wieder, wie sie war
                self.gone[k] = w.place_of(d.id).is_some();
                d.id = 0;
            }
            if d.id != 0 {
                continue;
            }
            let Some((e, b)) = w.find(&d.desc.name).and_then(|i| w.get(i)).and_then(|e| Some((e, e.body.as_ref()?)))
            else {
                continue;
            };
            // Aus einem Spielstand kommt sie vielleicht offen: Zu ist sie so, wie sie in der Szene steht
            (d.id, d.shut, d.open) = (e.id, w.began(e.id).unwrap_or((e.pos, e.rot)), 0.0);
            if let Some(v) = w.saved_door(e.id, &d.desc.name) {
                self.shut[k] = d.recall(v);
            }
            let (ring, mid) = outline(&b.desc, d.desc.depth, (d.shut.0, d.shut.1, e.scale));
            d.at = mid;
            marks.push(Mark { area: DOOR + k as u8, ring, low: mid.y - 2.0, high: mid.y + 2.0 });
        }
        if marks.is_empty() {
            return false;
        }
        let mut all: Vec<Mark> = (*self.marks).clone();
        all.retain(|m| !marks.iter().any(|n| n.area == m.area));
        all.extend(marks);
        self.marks = Arc::new(all);
        true
    }
    pub(super) fn stain_doors(&mut self, _: &World) {
        let all: Vec<Vec3> = self.doors.iter().filter(|d| d.id != 0).map(|d| d.at).collect();
        all.into_iter().for_each(|p| self.stain(p - 2.5, p + 2.5));
    }
    pub fn door(&self, name: &str) -> Option<usize> {
        self.doors.iter().position(|d| d.desc.name == name)
    }
    /// Jemand steht bei `p` und will hindurch. `key`: Er kann aufschließen
    pub(super) fn knock(&mut self, k: usize, p: Vec3, key: bool) {
        let locked = self.shut[k] && !key;
        let Some(d) = self.doors.get_mut(k).filter(|_| !locked) else { return };
        if d.open <= 0.0 && !d.asked {
            let out = d.shut.1.inverse() * (p - d.shut.0);
            // Sie schwingt von ihm weg, je nachdem, auf welcher Seite er steht
            let thin = if out.z.abs() > 1e-3 { out.z } else { out.x };
            let hand = if d.desc.hinge.x + d.desc.hinge.z > 0.0 { -1.0 } else { 1.0 };
            d.side = if thin > 0.0 { hand } else { -hand };
        }
        d.asked = true;
    }
    /// Von Hand öffnen und offen halten, oder schließen. Eine abgeschlossene öffnet sich nicht
    pub fn set_door(&mut self, k: usize, open: bool, from: Option<Vec3>) {
        if open && self.shut[k] {
            return;
        }
        if open {
            let at = from.unwrap_or(self.doors[k].at + self.doors[k].shut.1 * Vec3::Z);
            self.knock(k, at, false);
        }
        self.doors[k].hold = if open { f32::INFINITY } else { 0.0 };
    }
    /// Türen bewegen
    pub(crate) fn doors(&mut self, w: &mut World, _frame: u32) {
        for (d, gone) in self.doors.iter_mut().zip(&mut self.gone).filter(|d| d.0.id != 0) {
            *gone = w.wrecks.list.get(&d.id).is_some_and(|b| b.standing() < 0.25);
            let near = |e: &crate::world::Entity| {
                let r = e.char.as_ref().map_or(0.0, |c| c.desc.radius * e.scale.x);
                e.char.is_some() && (e.pos - d.at).with_y(0.0).length() < r + d.desc.depth + 0.35 && e.visible
            };
            // Niemandem ins Kreuz fallen
            let held = d.open > 0.0 && w.entities.of(CHAR).any(near);
            if d.asked || held {
                d.hold = d.hold.max(d.desc.close);
            }
            d.hold -= w.dt;
            let was = d.open;
            let step = w.dt / d.desc.time.max(0.05);
            d.open = (d.open + if d.hold > 0.0 { step } else { -step }).clamp(0.0, 1.0);
            d.asked = false;
            if was == d.open {
                continue;
            }
            let told = |name: &str| Event::Note {
                kind: "door",
                who: d.id,
                by: 0,
                pos: d.at,
                name: name.into(),
                value: d.open,
            };
            if was == 0.0 {
                w.events.push(told("open"));
                let _ = w.collider(d.id, false);
            }
            if d.open == 0.0 {
                w.events.push(told("closed"));
            }
            if d.desc.swing != 0.0
                && let Some(e) = w.get_mut(d.id)
            {
                let t = d.open * d.open * (3.0 - 2.0 * d.open);
                let hinge = d.desc.hinge * e.scale;
                e.rot = d.shut.1 * Quat::from_rotation_y((d.desc.swing * d.side * t).to_radians());
                e.pos = d.shut.0 + d.shut.1 * hinge - e.rot * hinge;
            }
            if d.open == 0.0 {
                let _ = w.collider(d.id, true);
            }
        }
    }
}
impl Door {
    /// Was der Spielstand über sie wissen muss, `None`: Sie ist, wie die Szene sie hinstellt
    fn saved(&self, locked: bool) -> Option<Value> {
        let held = self.hold.is_infinite();
        let new = self.open > 0.0 || held || locked != self.desc.locked;
        new.then(|| json!({ "open": self.open, "side": self.side, "held": held, "locked": locked }))
    }
    /// Zurück in diesen Zustand. Rückgabe: Ist sie abgeschlossen?
    fn recall(&mut self, v: &Value) -> bool {
        let num = |k: &str, or: f32| v.get(k).and_then(Value::as_f64).map_or(or, |v| v as f32);
        let on = |k: &str, or: bool| v.get(k).and_then(Value::as_bool).unwrap_or(or);
        self.open = num("open", 0.0).clamp(0.0, 1.0);
        self.side = if num("side", 1.0) < 0.0 { -1.0 } else { 1.0 };
        self.hold = if on("held", false) { f32::INFINITY } else { self.desc.close };
        on("locked", self.desc.locked)
    }
}
impl World {
    /// Türen einer Szene oder Zone für den Spielstand, nach Namen
    pub(crate) fn doors_of(&self, place: &str) -> Map<String, Value> {
        let nav = self.ai.nav.as_deref().into_iter();
        let all = nav.flat_map(|n| n.doors.iter().zip(&n.shut)).filter(|d| self.place_of(d.0.id) == Some(place));
        all.filter_map(|(d, locked)| Some((d.desc.name.clone(), d.saved(*locked)?))).collect()
    }
    fn saved_door(&self, id: u32, name: &str) -> Option<&Value> {
        self.store.get("_doors")?.get(self.place_of(id)?)?.get(name)
    }
    /// Nach dem Laden eines Spielstands: Türen, die das Netz schon kennt, so öffnen und schließen wie damals
    pub(crate) fn recall_doors(&mut self) {
        let mut ai = std::mem::take(&mut self.ai);
        if let Some(n) = &mut ai.nav {
            for (d, shut) in n.doors.iter_mut().zip(&mut n.shut).filter(|d| d.0.id != 0) {
                if let Some(v) = self.saved_door(d.id, &d.desc.name) {
                    *shut = d.recall(v);
                }
            }
        }
        self.ai = ai;
    }
}
/// Durchgang als Viereck in der Ebene und seine Mitte. Die dünne Seite des Quaders zeigt hindurch.
fn outline(c: &ColliderDesc, depth: f32, (p, q, s): (Vec3, Quat, Vec3)) -> (Vec<Vec2>, Vec3) {
    let half = match c.size[..] {
        [x, y, z] => Vec3::new(x, y, z) * s,
        [r, h] => Vec3::new(r, h, r) * s,
        [r] => Vec3::splat(r) * s,
        _ => Vec3::ONE,
    };
    let (x, z) = if half.x > half.z { (half.x, depth.max(half.z)) } else { (depth.max(half.x), half.z) };
    let mid = p + q * (c.offset * s);
    let at = |a: f32, b: f32| {
        let v = mid + q * Vec3::new(a * x, 0.0, b * z);
        Vec2::new(v.x, v.z)
    };
    (vec![at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)], mid)
}
