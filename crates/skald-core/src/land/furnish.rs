//! Was ein Land in eine Szene stellt: Fahrbahnen, Brücken, Mauern, Dinge an Straßen. Bewuchs steht nicht darin, davon
//! gibt es zu viel.
use super::{Country, material};
use crate::{
    assets::Assets,
    scene::{ColliderDesc, EmitterDesc, EntityDesc, PlaceDesc, Row, SceneDesc},
    weather::OwnDesc,
    world::region,
};
use anyhow::{Context, Result, bail};
use glam::Vec3;

/// Festkörper für ein Modell: seine Dreiecke oder der Quader darum
fn solid(a: &Assets, shape: &str, model: &str) -> Result<Option<ColliderDesc>> {
    let of = |size, offset| Ok(Some(ColliderDesc { shape: shape.into(), size, offset, ..Default::default() }));
    match shape {
        "" => Ok(None),
        "mesh" => of(vec![], Vec3::ZERO),
        "box" => {
            let i = a.cook.mesh_info(model)?;
            of(((i.max - i.min) * 0.5).to_array().into(), (i.max + i.min) * 0.5)
        }
        x => bail!("collider = \"{x}\" does not exist here. Allowed: mesh, box"),
    }
}
impl Country {
    /// Das Wetter der Gegenden als eigene Lagen der Szene: was sie nicht nennen, bleibt wie in ihr
    fn climate(&self, s: &mut SceneDesc) -> Result<()> {
        let Some(w) = &mut s.weather else { return Ok(()) };
        for r in &self.land.desc.region {
            let Some(t) = &r.weather else { continue };
            let at = || format!("[[region]] '{}', weather", r.name);
            let own: OwnDesc = toml::Value::Table(t.clone()).try_into().with_context(at)?;
            let first =
                w.states.get(&w.state).cloned().unwrap_or(OwnDesc { base: w.state.clone(), ..Default::default() });
            let mut all = if own.base.is_empty() { first } else { OwnDesc { base: own.base, ..Default::default() } };
            all.change.extend(own.change);
            let name = region::state(&r.name);
            w.states.insert(name.clone(), all);
            w.find(&name).with_context(at)?;
        }
        Ok(())
    }
    /// Flüsse klingen an ihrem ganzen Lauf, in Stücken, damit die Quelle fein genug ist
    fn murmur(&self, s: &mut SceneDesc) {
        for l in &self.land.lines {
            let Some(r) = &l.river else { continue };
            let sound = &self.land.desc.layer[r.layer].sound;
            if sound.is_empty() {
                continue;
            }
            let run: Vec<Vec3> = l.way.points().step_by(8).map(|p| p.pos).collect();
            for (k, path) in run.chunks(48).enumerate().filter(|c| c.1.len() > 1) {
                let name = format!("{} {k}", l.name);
                s.sound.emitter.push(EmitterDesc {
                    name,
                    sound: sound.clone(),
                    path: path.into(),
                    ..Default::default()
                });
            }
        }
    }
    /// Dinge mit dem Tag "land" ans Ende der Szene hängen
    pub(crate) fn furnish(&self, a: &Assets, s: &mut SceneDesc) -> Result<()> {
        let base = || EntityDesc { tags: vec!["land".into()], snow: -1.0, ..Default::default() };
        for p in &self.parts {
            s.entity.push(EntityDesc {
                model: p.model.clone(),
                pos: p.at,
                visible: !p.hidden,
                collider: solid(a, if p.solid { "mesh" } else { "" }, &p.model)?,
                ..base()
            });
        }
        for l in &self.land.lines {
            for d in l.desc.place.iter().filter(|d| !d.model.is_empty()) {
                let body = solid(a, &d.collider, &d.model)
                    .with_context(|| format!("[[spline]] '{}', place '{}'", l.name, d.model))?;
                let along = self.land.along(l, d);
                let rows = along.iter().enumerate().map(|(k, t)| Row {
                    pos: t.pos,
                    rot: [t.yaw, t.pitch, 0.0],
                    scale: Vec3::splat(t.scale),
                    variation: (k as f32 * 0.618).fract(),
                    snow: -1.0,
                    glow: 0.0,
                    model: 0,
                    line: 0,
                });
                s.place.push(PlaceDesc {
                    rows: rows.collect(),
                    models: vec![d.model.clone()],
                    base: EntityDesc { model: d.model.clone(), collider: body, far: d.far, ..base() },
                });
            }
        }
        let grown = self.flora.kinds.iter().flat_map(|k| &k.desc.models);
        s.grown = grown.chain(self.flora.grasses.iter().flat_map(|g| &g.desc.models)).cloned().collect();
        let firm = self.flora.kinds.iter().filter(|k| k.desc.mesh);
        s.firm = firm.flat_map(|k| &k.desc.models).cloned().collect();
        self.climate(s)?;
        self.murmur(s);
        s.preload.extend(self.land.desc.ground.iter().map(|g| material(&self.name, &g.name)));
        Ok(())
    }
}
