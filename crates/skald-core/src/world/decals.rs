//! Aufkleber der Welt: die der Szenen, die der Skripte und die, die an einem Ding haften.
use super::{Entity, STUCK, World};
use crate::scene::DecalDesc;
use anyhow::{Result, ensure};
use glam::{Mat4, Quat};
use skald_render::{Decal, FOREVER, MAX_DECALS, MAX_ON_THING};
use std::sync::Arc;

/// Billig festzuhalten: Kopiert wird erst, wenn sich danach etwas ändert
pub type Thrown = Arc<Vec<(u32, Decal)>>;

#[derive(Default)]
pub struct Decals {
    /// Aus der Szene und ihren Zonen
    fixed: Vec<Decal>,
    /// Von Skripten, mit ihren Nummern, die ältesten zuerst
    thrown: Thrown,
    /// Beides zusammen, wie der Renderer es bekommt. Nur neu, wenn sich etwas geändert hat
    pub all: Arc<Vec<Decal>>,
    dirty: bool,
    pub(super) wipers: Vec<super::wiper::Wiper>,
}

impl Decals {
    /// Was Skripte bis jetzt aufklebten
    pub fn keep(&self) -> Thrown {
        self.thrown.clone()
    }
    pub fn go_back(&mut self, t: &Thrown) {
        if !Arc::ptr_eq(&self.thrown, t) {
            (self.thrown, self.dirty) = (t.clone(), true);
        }
    }
}
impl World {
    /// Die Aufkleber der Szene und ihrer Zonen neu sammeln
    pub(super) fn collect_decals(&mut self) {
        let list = self.places().flat_map(|s| &s.decal).map(|d| d.build(0.0)).collect();
        (self.decals.fixed, self.decals.dirty) = (list, true);
    }
    pub(super) fn check_decal(&self, d: &DecalDesc) -> Result<()> {
        ensure!(!d.material.is_empty(), "A decal needs a material");
        ensure!(self.materials.contains(&d.material), "decal: material '{}' is missing in materials.toml", d.material);
        ensure!(
            self.decal_materials.contains(&d.material),
            "decal: material '{}' has no decal = {{ … }}, add it in materials.toml",
            d.material
        );
        Ok(())
    }
    /// Materialien, die sich aufkleben lassen
    pub fn decal_materials(&self) -> impl Iterator<Item = &String> {
        self.decal_materials.iter()
    }
    /// Aufkleber werfen. Mit `on` haftet er an diesem Ding und wandert mit ihm
    pub fn decal(&mut self, d: &DecalDesc, on: Option<u32>) -> Result<u32> {
        self.check_decal(d)?;
        let (mut new, id) = (d.build(self.clock()), self.new_id());
        if let Some(e) = on.and_then(|e| self.get_mut(e)) {
            new.at = e.rest_space(&new.at) * new.at;
            let list = Arc::make_mut(&mut e.decals);
            list.push(new);
            // Der älteste weicht, Wischer nie
            if list.len() > MAX_ON_THING
                && let Some(k) = list.iter().position(|d| d.wipe.is_none())
            {
                list.remove(k);
            }
        } else if on.is_none() {
            let all = &mut self.decals;
            let thrown = Arc::make_mut(&mut all.thrown);
            thrown.push((id, new));
            let over = (all.fixed.len() + thrown.len()).saturating_sub(MAX_DECALS).min(thrown.len());
            thrown.drain(..over);
            all.dirty = true;
        }
        Ok(id)
    }
    /// Aufkleber vergehen lassen, ohne Nummer alle von Skripten geworfenen
    pub fn fade_decals(&mut self, id: Option<u32>, seconds: f32) {
        let ends = self.clock() + seconds.max(1e-3);
        for (_, d) in Arc::make_mut(&mut self.decals.thrown).iter_mut().filter(|(n, _)| id.is_none_or(|i| i == *n)) {
            (d.ends, d.fade) = (d.ends.min(ends), seconds);
        }
        self.decals.dirty = true;
    }
    /// Alles, was an diesem Ding klebt, vergeht. Wischer bleiben
    pub fn wash(&mut self, id: u32, seconds: f32) {
        let (ends, fade) = (self.clock() + seconds.max(1e-3), seconds.max(1e-3));
        let Some(e) = self.get_mut(id).filter(|e| e.decals.iter().any(|d| d.wipe.is_none())) else { return };
        for d in Arc::make_mut(&mut e.decals).iter_mut().filter(|d| d.wipe.is_none()) {
            (d.ends, d.fade) = (d.ends.min(ends), fade);
        }
    }
    /// Einmal je Bild: Vergangenes weglegen, Geändertes weiterreichen
    pub(crate) fn tend_decals(&mut self) {
        self.swing_wipers();
        let now = self.clock();
        let gone = |d: &Decal| d.ends < FOREVER && d.ends <= now;
        let mut k = 0;
        while let Some(i) = self.entities.next(k, STUCK) {
            k = i + 1;
            if self.entities[i].decals.iter().any(gone) {
                Arc::make_mut(&mut self.entities[i].decals).retain(|d| !gone(d));
            }
        }
        let all = &mut self.decals;
        if all.thrown.iter().any(|t| gone(&t.1)) {
            Arc::make_mut(&mut all.thrown).retain(|t| !gone(&t.1));
            all.dirty = true;
        }
        self.hand_on_decals();
    }
    /// Geändertes an den Renderer geben, ohne dass Zeit vergeht
    pub(super) fn hand_on_decals(&mut self) {
        let all = &mut self.decals;
        if all.dirty {
            all.all = Arc::new(all.fixed.iter().chain(all.thrown.iter().map(|t| &t.1)).cloned().collect());
            all.dirty = false;
        }
    }
    pub fn decal_count(&self) -> usize {
        let d = &self.decals;
        d.fixed.len() + d.thrown.len() + self.entities.of(STUCK).map(|e| e.decals.len()).sum::<usize>()
    }
}
impl Entity {
    /// Von der Welt in das ruhende Modell. Bei Figuren zählt der Knochen, der dem Aufkleber am nächsten ist
    fn rest_space(&self, at: &Mat4) -> Mat4 {
        let Some(c) = &self.char else { return self.xform().inverse() };
        let (p, a) = (at.w_axis.truncate(), &c.anim);
        // Näher am Ende eines Knochens als am Anfang des nächsten: der Mittelpunkt entscheidet
        let mid = |b: usize| {
            let kids = (0..a.rig.parent.len()).filter(|k| a.rig.parent[*k] == b as i32);
            let (sum, n) = kids.fold((a.global[b].1, 1.0), |(s, n), k| (s + a.global[k].1, n + 1.0));
            (sum / n).distance_squared(p)
        };
        let Some(b) = (0..a.global.len()).min_by(|x, y| mid(*x).total_cmp(&mid(*y))) else { return Mat4::IDENTITY };
        let (q, t): (Quat, _) = a.global[b];
        let world = Mat4::from_scale_rotation_translation(glam::Vec3::splat(self.scale.x.max(1e-4)), q, t);
        Mat4::from_translation(a.rig.bind[b]) * world.inverse()
    }
}
#[cfg(test)]
mod tests {
    use super::{Arc, DecalDesc};
    use crate::{assets::Assets, scene::SceneDesc, world::World};
    #[test]
    fn looking_after_decals_moves_nothing() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
        for _ in 0..3 {
            w.add("", "");
        }
        w.entities.begin();
        w.entities.begin();
        w.tend_decals();
        assert_eq!(w.entities.next_touched(0), None);
    }
    #[test]
    fn going_back_takes_the_marks_of_that_time() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
        let mark = |w: &mut World, id| {
            Arc::make_mut(&mut w.decals.thrown).push((id, DecalDesc::default().build(0.0)));
        };
        mark(&mut w, 1);
        let k = w.keep();
        mark(&mut w, 2);
        w.go_back(&k);
        mark(&mut w, 3);
        assert_eq!(w.decals.thrown.iter().map(|t| t.0).collect::<Vec<_>>(), [1, 3]);
    }
}
