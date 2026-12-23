//! Skelette mit vier oder mehr Beinen, auch Vögel: erkennen, nach vorne drehen, eine spielbare Figur dazu schreiben.
use super::{
    Job,
    skeleton::{Joint, unique},
};
use anyhow::Result;
use glam::{Mat4, Quat, Vec3};
use skald_asset::Bone;
use skald_core::anim::{BeastDesc, Plan, Rig};
use std::sync::Arc;

/// Ein erkanntes Tier
#[derive(Clone, Debug)]
pub struct Beast {
    /// Um so viel Grad gedreht schaut es nach vorne
    pub turn: f32,
    pub kind: &'static str,
    plan: Arc<Plan>,
    names: Vec<String>,
}

/// `turn`: Drehung, die der Aufrufer vorgibt. Sonst zählt die, bei der der Kopf am weitesten vor den Beinen liegt.
pub fn beast(j: &[Joint], turn: Option<f32>) -> Option<Beast> {
    let mut j = j.to_vec();
    unique(&mut j);
    let all = [180.0, 0.0, 90.0, -90.0];
    let tries = turn.as_ref().map_or(&all[..], std::slice::from_ref);
    let found = tries.iter().filter_map(|t| {
        let rig = Rig::beast(&turned(&j, *t), &BeastDesc::default(), &[]).ok()?;
        let plan = rig.beast?;
        let legs = plan.legs.len();
        let head = rig.bind[plan.head?].z;
        let mid = plan.legs.iter().map(|l| l.home.z).sum::<f32>() / legs as f32;
        // Zwei Beine allein hat auch ein Mensch ohne Arme
        let sure = legs >= 4 || !plan.tail.is_empty();
        (sure && mid - head > 0.1 * plan.h).then_some((mid - head, *t, plan))
    });
    let (_, turn, plan) = found.max_by(|a, b| a.0.total_cmp(&b.0))?;
    let names: Vec<String> = j.iter().map(|b| b.name.clone()).collect();
    let says = |w: &[&str]| names.iter().any(|n| w.iter().any(|w| n.contains(w)));
    let kind = match plan.legs.len() {
        2 => "bird",
        4 if says(&["hoof", "horse", "deer", "pastern", "cannon"]) => "horse",
        4 if says(&["cat", "tiger", "lion", "panther"]) => "cat",
        4 => "dog",
        _ => "insect",
    };
    Some(Beast { turn, kind, plan, names })
}
fn turned(j: &[Joint], turn: f32) -> Vec<Bone> {
    let m = Mat4::from_rotation_y(turn.to_radians());
    let low = j.iter().map(|b| b.pos.y).fold(f32::MAX, f32::min);
    let at = |b: &Joint| m.transform_point3(b.pos - Vec3::Y * low);
    let up = |b: &Joint| if b.parent >= 0 { at(&j[b.parent as usize]) } else { Vec3::ZERO };
    j.iter().map(|b| Bone { name: b.name.clone(), parent: b.parent, pos: at(b) - up(b), rot: Quat::IDENTITY }).collect()
}

impl Beast {
    pub fn legs(&self) -> usize {
        self.plan.legs.len()
    }
    /// Was wofür gehalten wird, damit man eine falsche Zuordnung gleich sieht
    pub fn roles(&self) -> String {
        let n = |b: usize| self.names[b].as_str();
        let list = |v: &[usize]| v.iter().map(|b| n(*b)).collect::<Vec<_>>().join(" ");
        let legs: Vec<String> = self.plan.legs.iter().map(|l| format!("{} … {}", n(l.bones[0]), n(l.foot))).collect();
        format!(
            "{} legs ({}), spine: {}, neck: {}, head: {}, tail: {}",
            legs.len(),
            legs.join(", "),
            list(&self.plan.spine),
            list(&self.plan.neck),
            self.plan.head.map_or("none", n),
            list(&self.plan.tail)
        )
    }
    /// `characters/` und `anims/` anlegen. Vorhandene Dateien bleiben. `size`: Breite, Höhe, Länge
    pub fn write(&self, j: &Job, size: Vec3) -> Result<()> {
        let name = &j.name;
        let character = format!(
            "# Walks by itself, all keys: skald docs beasts\n\
             model = \"{name}\"\nanims = \"{name}\"          # anims/{name}.toml\nidle = \"rest\"\n\
             radius = {:.2}\nheight = {:.2}\nweight = 60\nprint = [0, 0, 0]\n\n\
             [beast]\nkind = \"{}\"              # dog, horse, cat, insect or bird\n",
            (size.x * 0.5).clamp(0.08, size.z * 0.3),
            size.y,
            self.kind
        );
        let anims = "# Differences from what gait and ground do. Angles are [turn, lift, roll] in degrees\n\
                     [rest]\nloop = true\nkey = [\n  { t = 0.0, neck = [0, -3, 0], ears = 0.3 },\n  \
                     { t = 2.4, neck = [6, 0, 0], head = [8, 0, 2], ears = 0.8 },\n  \
                     { t = 5.0, neck = [0, -3, 0], head = [0, 0, 0], ears = 0.3 },\n]\n";
        for (d, t) in [("characters", character.as_str()), ("anims", anims)] {
            let p = j.dir.join(d).join(format!("{name}.toml"));
            if !p.exists() {
                std::fs::create_dir_all(j.dir.join(d))?;
                std::fs::write(p, t)?;
                println!("  Character  {d}/{name}.toml");
            }
        }
        Ok(())
    }
}
