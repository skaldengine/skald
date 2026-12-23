//! Was ein Land in eine Szene stellt: Fahrbahnen, Brücken, Mauern, Dinge an Straßen. Bewuchs steht nicht darin, davon
//! gibt es zu viel.
use super::{Country, material};
use crate::{
    assets::Assets,
    scene::{ColliderDesc, EntityDesc, PlaceDesc, Row, SceneDesc},
};
use anyhow::{Context, Result, bail};
use glam::Vec3;

/// Festkörper für ein Modell: seine Dreiecke oder der Quader darum
fn solid(a: &Assets, shape: &str, model: &str) -> Result<Option<ColliderDesc>> {
    let of = |size, offset| Ok(Some(ColliderDesc { shape: shape.into(), size, offset }));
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
                let rows = self.land.along(l, d).iter().enumerate().map(|(k, t)| Row {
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
                    base: EntityDesc {
                        model: d.model.clone(),
                        collider: body,
                        far: d.far,
                        ..base()
                    },
                });
            }
        }
        let grown = self.flora.kinds.iter().flat_map(|k| &k.desc.models);
        s.grown = grown.chain(self.flora.grasses.iter().flat_map(|g| &g.desc.models)).cloned().collect();
        s.preload.extend(self.land.desc.ground.iter().map(|g| material(&self.name, &g.name)));
        Ok(())
    }
}
