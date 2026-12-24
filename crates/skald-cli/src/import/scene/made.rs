//! Was bisher in der Szene steht: Modelle mit ihren Plätzen und alles, was sich bewegt.
use super::{
    group::{Group, Row},
    moves::Ask,
    text::{Thing, fits, thing},
};
use crate::import::{
    Job,
    convert::{Cut, Import},
    looks::free,
    lost::Lost,
    prefab::{body, keys},
    roles::label,
    solid::{Solid, fit},
    source::Source,
    split::{center, own_name},
    store::bounds,
};
use anyhow::Result;
use glam::Vec3;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Made {
    pub text: String,
    pub models: usize,
    pub things: usize,
    /// Kleinste und größte Ecke von allem
    pub ends: [Vec3; 2],
    pub taken: BTreeSet<String>,
    sets: BTreeSet<String>,
    /// Figuren, von denen schon eine steht
    pub figures: BTreeSet<String>,
    pub materials: BTreeMap<String, String>,
    pub notes: BTreeSet<String>,
    /// Was sich nicht lesen lässt
    pub lost: Lost,
    /// Irgendein Material, für unsichtbare Körper
    look: Option<String>,
    /// Was sich bewegt, mit seinem Text. Wie, steht erst am Ende fest
    pub late: Vec<(Ask, String)>,
}
/// Alles an einem Ding außer seinen Plätzen
struct Kind<'a> {
    name: &'a str,
    model: bool,
    visible: bool,
    keys: String,
    body: Solid,
}
impl Made {
    pub fn new() -> Self {
        Self { ends: [Vec3::MAX, Vec3::MIN], ..Default::default() }
    }
    /// Ein Modell mit allen seinen Plätzen
    pub fn add(&mut self, j: &Job, file: &mut Source, g: &Group) -> Result<()> {
        let name = label(file.doc, &file.nodes[g.node]);
        let own = free(own_name(&j.name, name.trim_end_matches("_lod0"), self.taken.len()), &mut self.taken);
        let cut = match g.posed {
            true => Cut::One(g.node),
            false => Cut::At(g.node, file.base.inverse() * g.form * file.base),
        };
        if let Some(look) = self.look.clone().filter(|_| g.solid) {
            let m = match file.bare(cut, &look) {
                Ok(m) => m,
                Err(e) => {
                    self.lost.add(&own, &e);
                    return Ok(());
                }
            };
            let body = Some(fit(&m, |_| false)).filter(|b| fits(b, &g.rows)).unwrap_or(Solid::MESH);
            let model = body == Solid::MESH;
            if model {
                j.save_model(&m, &own)?;
            }
            println!("  Body       {own}  {}, {} in the scene", body.shape, g.rows.len());
            self.put(j, file, g, &Kind { name: &own, model, visible: false, keys: String::new(), body }, &g.rows);
            return Ok(());
        }
        let mut i = match file.convert(cut) {
            Ok(i) => i,
            Err(e) => {
                self.lost.add(&own, &e);
                return Ok(());
            }
        };
        let mut rows = g.rows.clone();
        if g.posed {
            rows[0].pos = center(&mut i.mesh).0;
        }
        j.write_sets(&i, |s| self.sets.contains(s))?;
        self.sets.extend(i.sets.iter().map(|s| s.name.clone()));
        j.save_model(&i.mesh, &own)?;
        let body = if g.covered { Solid::NONE } else { body(&i) };
        let body = if fits(&body, &rows) { body } else { Solid::MESH };
        let ends = self.reach(&i, &rows);
        println!(
            "  Model      models/{own}.skraw  {} triangles, {:.2} × {:.2} × {:.2} m, {} in the scene",
            i.mesh.tri_material.len(),
            ends.x,
            ends.y,
            ends.z,
            rows.len()
        );
        self.put(j, file, g, &Kind { name: &own, model: true, visible: true, keys: keys(&i), body }, &rows);
        self.models += 1;
        self.things += rows.len();
        self.look = self.look.take().or(i.mesh.materials.first().cloned());
        self.materials.extend(i.materials);
        self.notes.append(&mut i.notes);
        Ok(())
    }
    /// Was steht, kommt in eine Tabelle. Was sich bewegt, braucht je Platz einen Namen
    fn put(&mut self, j: &Job, file: &Source, g: &Group, k: &Kind, rows: &[Row]) {
        let text = |name: &str, rows: &[Row]| {
            let model = k.model.then_some(k.name);
            thing(&Thing { name, model, visible: k.visible, keys: k.keys.clone(), body: k.body.clone(), rows })
        };
        // Das erste heißt wie sein Modell, die anderen wie in der Datei
        let mut led = false;
        let mut name = |node: usize| {
            if node == g.node && !std::mem::replace(&mut led, true) {
                return k.name.to_string();
            }
            let own = label(file.doc, &file.nodes[node]);
            free(own_name(&j.name, own.trim_end_matches("_lod0"), self.taken.len()), &mut self.taken)
        };
        let (mut still, mut late) = (vec![], vec![]);
        for ((row, node), how) in rows.iter().zip(&g.nodes).zip(&g.moved) {
            match how {
                None => still.push((*row, *node)),
                Some(how) => {
                    let thing = name(*node);
                    let own = text(&thing, &[*row]);
                    late.push((Ask { thing, row: *row, how: *how }, own));
                }
            }
        }
        match &still[..] {
            [] => {}
            [(row, node)] => self.text += &text(&name(*node), &[*row]),
            many => self.text += &text(k.name, &many.iter().map(|m| m.0).collect::<Vec<_>>()),
        }
        self.late.append(&mut late);
    }
    /// Ecken der Szene mitwachsen lassen. Rückgabe: Größe des Modells
    fn reach(&mut self, i: &Import, rows: &[Row]) -> Vec3 {
        let (lo, hi) = bounds(&i.mesh);
        for r in rows {
            for k in 0..8 {
                let corner = Vec3::select(glam::BVec3::new(k & 1 > 0, k & 2 > 0, k & 4 > 0), lo, hi);
                let p = r.pos + r.turn * (corner * r.scale);
                self.ends = [self.ends[0].min(p), self.ends[1].max(p)];
            }
        }
        hi - lo
    }
}
