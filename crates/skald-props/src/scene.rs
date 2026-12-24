//! Das Prefab zu einem Ding: Modelle, Festkörper, Licht, bewegliche Teile.
use crate::{Part, Solid, Thing, mats};
use glam::Vec3;
use std::fmt::Write;

fn num(x: f32) -> String {
    let t = format!("{x:.3}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".into() } else { t.into() }
}
fn list(v: Vec3) -> String {
    format!("[{}, {}, {}]", num(v.x), num(v.y), num(v.z))
}
/// Zeile `collider`. Der Klang kommt vom Material, aus dem das meiste besteht
fn collider(s: &Solid, sound: &str) -> String {
    let kind = match s {
        Solid::Box(at, half, _) => format!("shape = \"box\", size = {}, offset = {}", list(*half), list(*at)),
        Solid::Round(at, r, half) => {
            format!("shape = \"cylinder\", size = [{}, {}], offset = {}", num(*r), num(*half), list(*at))
        }
        Solid::Mesh => "shape = \"mesh\"".into(),
    };
    line(&kind, sound)
}
fn line(kind: &str, sound: &str) -> String {
    let sound = if sound.is_empty() { String::new() } else { format!(", material = \"{sound}\"") };
    format!("collider = {{ {kind}{sound} }}\n")
}
impl Part {
    fn sound(&self) -> &'static str {
        let mut n = vec![0; self.mesh.materials.len()];
        self.mesh.tri_material.iter().for_each(|m| n[*m as usize] += 1);
        let most = (0..n.len()).max_by_key(|i| n[*i]).map(|i| self.mesh.materials[i].as_str());
        most.and_then(mats::find).map_or("", |m| m.sound)
    }
}
impl Thing {
    /// Name des Modells eines Teils
    pub fn model(name: &str, p: &Part) -> String {
        if p.name.is_empty() { name.into() } else { format!("{name}_{}", p.name) }
    }
    /// Datei prefabs/<name>.toml. `loose`: Es lässt sich umwerfen und tragen
    pub fn prefab(&self, name: &str, about: &str, loose: bool) -> String {
        let mut t = format!("# {about}\n");
        for p in &self.parts {
            let own = Self::model(name, p);
            let _ = write!(t, "[[entity]]\nname = \"{own}\"\nmodel = \"{own}\"\n");
            if p.at != Vec3::ZERO {
                let _ = writeln!(t, "pos = {}", list(p.at));
            }
            let sound = p.sound();
            if loose {
                // Ein loses Ding hat genau einen Körper
                match &p.solid[..] {
                    [one @ (Solid::Box(_, _, 0.0) | Solid::Round(..))] => t += &collider(one, sound),
                    _ => t += &line("shape = \"hull\"", sound),
                }
                let _ = writeln!(t, "mass = {}", num(self.kg.max(0.1)));
                t += &p.keys;
                continue;
            }
            // Der erste gehört zum Modell, alle weiteren stehen für sich daneben
            let flat = |s: &Solid| !matches!(s, Solid::Box(_, _, turn) if turn.abs() > 0.01);
            let first = p.solid.first().filter(|s| flat(s));
            if let Some(s) = first {
                t += &collider(s, sound);
            }
            t += &p.keys;
            for (i, s) in p.solid.iter().enumerate().skip(first.is_some() as usize) {
                let (at, turn, s) = match *s {
                    Solid::Box(at, half, turn) => (at, turn, Solid::Box(Vec3::ZERO, half, 0.0)),
                    Solid::Round(at, r, half) => (at, 0.0, Solid::Round(Vec3::ZERO, r, half)),
                    Solid::Mesh => continue,
                };
                let _ = write!(t, "[[entity]]\nname = \"{own}_solid{i}\"\npos = {}\n", list(at + p.at));
                if turn.abs() > 0.01 {
                    let _ = writeln!(t, "rot = [{}, 0, 0]", num(turn));
                }
                t += &collider(&s, sound);
            }
        }
        t
    }
}
