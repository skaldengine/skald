//! Ordnet jeder Figur ihr verformbares Netz auf der Grafikkarte zu.
use anyhow::Result;
use skald_core::{face::Face, world::World};
use skald_render::{FaceLook, Renderer};
use std::collections::HashMap;

/// Mimik und Haut an die Karte geben
fn show(f: &Face, l: &mut FaceLook) {
    l.morphs.clone_from(&f.morphs);
    l.folds = f.folds;
    (l.wet, l.tears, l.flush, l.pupil) = (f.skin.wet, f.skin.tears, f.skin.flush, f.skin.pupil);
}

#[derive(Default)]
pub struct Slots {
    pub map: HashMap<u32, u32>,
    free: Vec<(u32, u32)>,
}
impl Slots {
    pub fn update(&mut self, w: &World, r: &mut Renderer) -> Result<()> {
        let gone: Vec<u32> =
            self.map.keys().copied().filter(|id| w.get(*id).is_none_or(|e| e.char.is_none())).collect();
        for id in gone {
            let s = self.map.remove(&id).unwrap();
            self.free.push((r.res.skinned[s as usize].mesh, s));
        }
        // Mit einem entladenen Netz sind auch seine Figuren fort
        self.free.retain(|f| r.res.skinned[f.1 as usize].mesh == f.0);
        for e in &w.entities {
            let Some(c) = &e.char else { continue };
            let Some(&m) = r.res.mesh_ids.get(&e.model) else { continue };
            // Neues Netz an derselben Figur: das alte freigeben
            if let Some(&s) = self.map.get(&e.id)
                && r.res.skinned[s as usize].mesh != m
            {
                self.map.remove(&e.id);
                self.free.push((r.res.skinned[s as usize].mesh, s));
            }
            let s = match self.map.get(&e.id) {
                Some(s) => *s,
                None => {
                    let s = match self.free.iter().position(|f| f.0 == m) {
                        Some(k) => self.free.swap_remove(k).1,
                        None => r.res.add_skinned(m, c.anim.skin.len())?,
                    };
                    r.res.skinned[s as usize].fresh = true;
                    self.map.insert(e.id, s);
                    s
                }
            };
            r.res.skinned[s as usize].bones.clone_from(&c.anim.skin);
            if let (Some(f), Some(g)) = (&c.face, &mut r.res.skinned[s as usize].face) {
                show(f, &mut g.look);
            }
        }
        Ok(())
    }
    /// Nahtlos gewechselt: Dieselben Figuren heißen jetzt anders. Die übrigen gibt es nicht mehr.
    pub fn rename(&mut self, ids: &[(u32, u32)], r: &Renderer) {
        let kept: Vec<_> = ids.iter().filter_map(|(a, b)| Some((*b, self.map.remove(a)?))).collect();
        self.clear(r);
        self.map.extend(kept);
    }
    /// Neues Spiel, gleiche Netze: alles wieder freigeben.
    pub fn clear(&mut self, r: &Renderer) {
        self.free.extend(self.map.drain().map(|(_, s)| (r.res.skinned[s as usize].mesh, s)));
    }
}
