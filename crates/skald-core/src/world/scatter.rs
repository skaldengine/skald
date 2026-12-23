//! Bewuchs ausstreuen: als Feld auf der Karte, oder als feste Dinge, an denen man hängen bleibt.
use super::{Body, Entity, World};
use crate::{
    assets::{Assets, Height},
    scene::{ColliderDesc, Placed, ScatterDesc, Surface},
};
use anyhow::Result;
use glam::{Quat, Vec3};
use rayon::prelude::*;
use skald_asset::apart;
use skald_render::{Field, Looks, Seed};
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

/// Boden für Bewuchs und die Dinge, aus denen er besteht
pub(super) struct Soil {
    /// Dinge, und Platz eines Feldes mit dem der Kopie darin
    ids: (Vec<u32>, Vec<(usize, usize)>),
    slope: f32,
    surface: Surface,
}

impl World {
    /// `kept` ist der Boden des letzten Bewuchses. Gras, Farn und Steine wachsen meist auf demselben. Zurück kommt das
    /// Feld, wenn eines daraus wurde
    pub(super) fn scatter(&mut self, a: &Assets, s: &ScatterDesc, kept: &mut Option<Soil>) -> Result<Option<u64>> {
        let body = (s.collide > 0.0).then(|| {
            Arc::new(ColliderDesc { shape: "capsule".into(), size: vec![s.collide, 1.2], ..Default::default() })
        });
        if !s.on.is_empty() {
            self.soil(a, s, kept)?;
        }
        let soil = kept.as_ref().filter(|_| !s.on.is_empty()).map(|k| &k.surface);
        let height: Option<Arc<Height>> = self.height.clone();
        let track = self.garage.as_ref().and_then(|g| g.track.clone());
        let all = s.place(height.as_deref(), soil, track.as_ref().map(|t| &t.road));
        // Was nichts aufhält, muss kein Ding sein: Als Feld kostet es das Spiel nichts
        let Some(body) = body else {
            return Ok(self.sow(s, &all));
        };
        for p in all {
            self.plant(s, &p, &body)?;
        }
        Ok(None)
    }
    /// Halbmesser eines Modells um seinen Ursprung
    pub(crate) fn reach_of(&self, model: &str) -> f32 {
        self.models.get(model).map_or(1.0, |m| m.radius + m.center.length())
    }
    /// So hoch reicht ein Modell
    pub(crate) fn top_of(&self, model: &str) -> f32 {
        self.models.get(model).map_or(1.0, |m| m.max.y)
    }
    fn sow(&mut self, s: &ScatterDesc, all: &[Placed]) -> Option<u64> {
        if all.is_empty() {
            return None;
        }
        let looks = Looks { models: s.models.clone(), snow: s.snow, far: s.far, wind: s.wind, rt: s.rt };
        let sizes: Vec<f32> = s.models.iter().map(|m| self.reach_of(m)).collect();
        let seeds = all.par_iter().map(|p| Seed::new(p.pos, p.rot, p.scale, p.model, p.variation)).collect();
        let field = Field::new(looks, seeds, &sizes);
        let key = field.key;
        self.fields.push(Arc::new(field));
        Some(key)
    }
    /// Oberfläche der Dinge, auf denen dieser Bewuchs steht
    fn soil(&self, a: &Assets, s: &ScatterDesc, kept: &mut Option<Soil>) -> Result<()> {
        let on = |e: &&Entity| {
            !e.model.is_empty()
                && e.char.is_none()
                && s.on.iter().any(|n| *n == e.name || *n == e.model || e.tags.contains(n))
        };
        let things: Vec<_> = self.entities.iter().filter(on).collect();
        // Auch auf Bewuchs, der selbst nur ein Feld ist, kann etwas wachsen
        let mut grown = vec![];
        for (f, x) in self.fields.iter().enumerate() {
            let on = |q: &Seed| s.on.contains(&x.looks.models[q.kind as usize]);
            grown.extend(x.seeds.iter().enumerate().filter(|(_, q)| on(q)).map(|(k, _)| (f, k)));
        }
        let ids = (things.iter().map(|e| e.id).collect::<Vec<_>>(), grown.clone());
        if kept.as_ref().is_some_and(|k| k.slope == s.max_slope && k.ids == ids) {
            return Ok(());
        }
        let grown: Vec<_> = grown.iter().map(|(f, k)| (&self.fields[*f], &self.fields[*f].seeds[*k])).collect();
        let kind = |f: &'_ Field, q: &Seed| f.looks.models[q.kind as usize].clone();
        let mut models: BTreeSet<String> = things.iter().map(|e| e.model.clone()).collect();
        models.extend(grown.iter().map(|(f, q)| kind(f, q)));
        let load = |m: &String| Ok((m.clone(), a.surface(m)?));
        let faces: HashMap<String, _> = apart(&models.into_iter().collect::<Vec<_>>(), load)?.into_iter().collect();
        let mut parts: Vec<_> = things.iter().map(|e| (faces[&e.model].clone(), e.xform())).collect();
        parts.extend(grown.iter().map(|(f, q)| (faces[&kind(f, q)].clone(), q.xform())));
        *kept = Some(Soil { ids, slope: s.max_slope, surface: Surface::new(parts, s.max_slope) });
        Ok(())
    }
    fn plant(&mut self, s: &ScatterDesc, p: &Placed, d: &Arc<ColliderDesc>) -> Result<()> {
        let id = self.add("", &s.models[p.model]);
        let e = self.entities.last_mut().unwrap();
        (e.pos, e.rot, e.scale) = (p.pos, p.rot, Vec3::splat(p.scale));
        e.snow = s.snow * (0.55 + 0.6 * p.variation);
        e.far = s.far * (0.4 + 0.6 * p.variation);
        (e.wind, e.variation, e.rt) = (s.wind, p.variation, s.rt);
        e.prev = e.xform();
        // Steht senkrecht, auch wenn das Ding geneigt ist
        e.body = Some(Body { desc: d.clone(), mass: 0.0, on: true, at: (e.pos, e.rot, e.scale), rode: (e.pos, e.rot) });
        self.phys.fixed(id, d, "", p.pos, Quat::IDENTITY, Vec3::splat(p.scale))
    }
}
