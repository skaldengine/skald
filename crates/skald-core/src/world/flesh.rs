//! Weiche Körper in der Welt: Stoffe aus `fabrics.toml` mit `solid = true`. Die Physik rechnet ihre Zellen, gezeichnet
//! werden sie wie ein Tuch.
use super::{Blast, World};
use crate::{
    phys::FleshDesc,
    soft::{self, Cloth, PinDesc},
};
use anyhow::{Context, Result};
use glam::Vec3;

impl World {
    /// Dem Ding `id` seinen weichen Körper geben
    pub(super) fn fill(&mut self, id: u32, c: &Cloth, pins: &[PinDesc]) -> Result<()> {
        let d = &c.weave.desc;
        let kind = self.phys.rules.kind(&d.material);
        self.phys.add_flesh(&FleshDesc {
            id,
            points: &c.p,
            // Wie im Modell: außen ist außen
            tris: &c.weave.tris,
            // Zellen dürfen gröber sein als die Haut, die auf ihnen sitzt
            cell: d.spacing * c.scale * 1.6,
            density: d.density,
            firm: d.firm * 1e3,
            dent: d.dent,
            damping: d.damping,
            friction: d.grip,
            kind,
        })?;
        (0u32..).zip(pins).try_for_each(|(k, p)| self.stitch_solid(id, c, p, k))
    }
    /// Festmachen, was gerade an dieser Stelle ist
    fn stitch_solid(&mut self, id: u32, c: &Cloth, d: &PinDesc, group: u32) -> Result<()> {
        let to = self.end(&d.to)?;
        let at = self.end_at(to).with_context(|| format!("'{}' no longer exists", d.to))?;
        self.phys.stitch_flesh(id, &soft::knots(d, &c.weave), to, at, group);
        Ok(())
    }
    /// Einen weichen Körper zusätzlich festmachen
    pub(super) fn sew_solid(&mut self, id: u32, d: &PinDesc) -> Result<()> {
        let Some(mut c) = self.cloths.list.remove(&id) else { return Ok(()) };
        let group = c.groups.len() as u32;
        c.groups.push(d.name.clone());
        let done = self.stitch_solid(id, &c, d, group);
        self.cloths.list.insert(id, c);
        done
    }
    /// Lösen, was so heißt, ohne Namen alles. Gibt zurück, wie viele Punkte jetzt frei sind
    pub fn unsew(&mut self, id: u32, name: Option<&str>) -> usize {
        let Some(c) = self.cloths.list.get_mut(&id) else { return 0 };
        if !c.weave.desc.solid {
            return c.unpin_named(name);
        }
        self.phys.unstitch_flesh(id, |g| name.is_none_or(|n| c.groups.get(g as usize).is_some_and(|x| x == n)))
    }
    /// Nach dem Rechenschritt: Lage der weichen Körper übernehmen
    pub(crate) fn read_flesh(&mut self) {
        let Self { cloths, phys, entities, .. } = self;
        for (id, c) in cloths.list.iter_mut().filter(|c| c.1.weave.desc.solid) {
            let Some((p, v)) = phys.flesh_at(*id) else { continue };
            (c.p, c.v) = (p, v);
            c.show();
            if let Ok(i) = entities.binary_search_by_key(id, |e| e.id) {
                entities[i].pos = c.p.iter().sum::<Vec3>() / c.p.len().max(1) as f32;
            }
        }
    }
    pub(super) fn blast_solid(&mut self, id: u32, b: &Blast) {
        let Some(mass) = self.phys.flesh_mass(id) else { return };
        let density = self.cloths.list.get(&id).map_or(100.0, |c| c.weave.desc.density);
        let area = (mass / density.max(1.0)).powf(2.0 / 3.0);
        self.phys.shove_flesh(id, |p| {
            let (power, dir) = b.at(p);
            dir * (power * area / mass).min(25.0)
        });
    }
}
