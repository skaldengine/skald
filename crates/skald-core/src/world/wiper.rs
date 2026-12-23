//! Scheibenwischer: Ein Ding, das über eine Scheibe streicht, nimmt ihr die Tropfen. Der Renderer erfährt nur, wo es
//! steht und wie es dorthin kam, und rechnet daraus aus, wo schon wieder Regen liegt.
use super::{STUCK, World};
use anyhow::{Context, Result, ensure};
use glam::{Mat4, Vec3};
use skald_render::{Decal, FOREVER, MAX_ON_THING, Wipe};
use std::sync::Arc;

pub(super) struct Wiper {
    pane: u32,
    blade: u32,
    /// Ruhelage des Blatts, gesehen von der Scheibe
    rest: Mat4,
    wipe: Wipe,
}

impl World {
    /// `blade` wischt ab jetzt `pane`. So, wie es gerade steht, ist sein Winkel 0, sein +x zeigt am Blatt entlang.
    /// reach: von wo bis wo es reicht (m), swing: zwischen welchen Winkeln es schwingt (Grad)
    pub fn wiper(&mut self, blade: u32, pane: u32, reach: [f32; 2], swing: [f32; 2]) -> Result<()> {
        ensure!(
            reach[1] > reach[0] && reach[0] >= 0.0,
            "wiper: reach needs two distances in metres, the smaller first"
        );
        ensure!((swing[1] - swing[0]).abs() >= 1.0, "wiper: swing needs two different angles in degrees");
        let rest = self.on_pane(blade, pane).context("wiper: the blade or the pane is gone")?;
        let [a, b] = swing.map(f32::to_radians);
        let wipe = Wipe { reach, swing: [a.min(b), a.max(b)], ..Default::default() };
        self.stop_wiper(blade);
        self.decals.wipers.push(Wiper { pane, blade, rest, wipe });
        Ok(())
    }
    pub fn stop_wiper(&mut self, blade: u32) {
        let all = &mut self.decals.wipers;
        let Some(k) = all.iter().position(|w| w.blade == blade) else { return };
        let pane = all.remove(k).pane;
        if let Some(e) = self.get_mut(pane) {
            Arc::make_mut(&mut e.decals).retain(|d| d.wipe.is_none() || d.cell != blade);
        }
    }
    /// Lage des Blatts im Raum der Scheibe
    fn on_pane(&self, blade: u32, pane: u32) -> Option<Mat4> {
        Some(self.get(pane)?.xform().inverse() * self.get(blade)?.xform())
    }
    /// Einmal je Bild, wenn alles an seinem Platz ist
    pub(super) fn swing_wipers(&mut self) {
        if self.decals.wipers.is_empty() {
            return;
        }
        let mut all = std::mem::take(&mut self.decals.wipers);
        all.retain_mut(|w| {
            let Some(now) = self.on_pane(w.blade, w.pane) else { return false };
            let along = w.rest.inverse().transform_vector3(now.transform_vector3(Vec3::X));
            w.wipe.to(along.y.atan2(along.x), self.dt);
            let new = w.decal();
            let list = Arc::make_mut(&mut self.get_mut(w.pane).unwrap().decals);
            match list.iter_mut().find(|d| d.wipe.is_some() && d.cell == w.blade) {
                Some(old) => *old = new,
                None => {
                    list.truncate(MAX_ON_THING - 1);
                    list.push(new);
                }
            }
            true
        });
        self.decals.wipers = all;
        // Ohne Blatt bleibt die Scheibe nicht ewig trocken
        let wipers = &self.decals.wipers;
        let lost = |d: &Decal| d.wipe.is_some() && !wipers.iter().any(|w| w.blade == d.cell);
        let mut k = 0;
        while let Some(i) = self.entities.next(k, STUCK) {
            k = i + 1;
            if self.entities[i].decals.iter().any(lost) {
                Arc::make_mut(&mut self.entities[i].decals).retain(|d| !lost(d));
            }
        }
    }
}
impl Wiper {
    /// Reist als Aufkleber der Scheibe zum Renderer, `cell` merkt sich das Blatt
    fn decal(&self) -> Decal {
        Decal {
            material: "".into(),
            at: self.rest,
            cell: self.blade,
            alpha: 0.0,
            tint: [0.0; 3],
            glow: 0.0,
            born: 0.0,
            ends: FOREVER,
            fade_in: 0.0,
            fade: 0.0,
            seed: 0.0,
            wipe: Some(self.wipe),
        }
    }
}
