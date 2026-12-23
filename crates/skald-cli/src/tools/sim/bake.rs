//! `skald sim bake`: eine Figur in ein paar stehende Modelle verwandeln, einen Schritt oder eine Animation lang.
use anyhow::{Context, Result, ensure};
use clap::Args;
use glam::{Quat, Vec3};
use skald_asset::{RawMesh, RawMorphs, pack_normal, unpack_normal};
use skald_core::{
    anim::{Animator, Clip, Input},
    assets::Assets,
    files::Workspace,
    scene::EntityDesc,
    script::Game,
};
use std::{collections::BTreeSet, sync::Arc};

/// Bilder je Sekunde, in denen die Bewegung gerechnet wird
const RATE: f32 = 120.0;
/// So lange läuft sie sich ein
const SETTLE: usize = 240;

#[derive(Args)]
pub struct Opts {
    /// Name of a file in characters/ without its ending
    figure: String,
    /// Name of the models: NAME_0, NAME_1 … Default: the figure and what it does
    #[arg(long)]
    name: Option<String>,
    /// Walk at this speed in metres per second. This is what happens without --clip
    #[arg(long, default_value_t = 1.5)]
    walk: f32,
    /// Bake this animation of the figure instead
    #[arg(long)]
    clip: Option<String>,
    /// Number of poses
    #[arg(long, default_value_t = 8)]
    poses: usize,
    /// Triangles of each model. 0 keeps all of the figure
    #[arg(long, default_value_t = 6000)]
    triangles: usize,
    /// Scene in which the figure can exist. Default: the first of the game
    #[arg(long)]
    scene: Option<String>,
}
type Skin = Vec<[[f32; 4]; 3]>;
/// Ein Augenblick: wo die Figur steht, ihre Knochen dazu und für die Karte
struct Shot {
    at: Vec3,
    bones: Vec<Vec3>,
    skin: Skin,
}

pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<String> {
    ensure!((1..=64).contains(&o.poses), "--poses: between 1 and 64");
    ensure!(o.walk > 0.1 || o.clip.is_some(), "--walk: at least 0.1 metres per second");
    let mut a = Assets::open(root, game)?;
    let all: BTreeSet<String> = a.all_models()?;
    a.ready(&all)?;
    a.load_infos(&all)?;
    let scenes = a.list("scenes", "toml");
    let scene = o.scene.as_ref().or(scenes.first()).context("the game has no scene")?;
    let g = Game::new(&a, scene, Default::default())?;
    let mut w = g.world.borrow_mut();
    let id = w.spawn(&EntityDesc { character: Some(o.figure.clone()), ..Default::default() })?;
    let e = w.get_mut(id).context("the figure vanished")?;
    let (model, scale) = (e.model.clone(), e.scale.x);
    let c = e.char.as_mut().context("this is not a figure")?;
    let clip = o.clip.as_ref().map(|n| {
        let known = || c.clips.0.keys().cloned().collect::<Vec<_>>().join(", ");
        c.clips.0.get(n).cloned().with_context(|| format!("{} has no clip '{n}'. Known: {}", o.figure, known()))
    });
    let clip = clip.transpose()?;
    let speed = if clip.is_some() { 0.0 } else { o.walk };
    let (shots, frames) = film(&mut c.anim, clip, speed, scale)?;
    let mut raw = RawMesh::load(&a.cook.source(&format!("models/{model}.skraw")))?;
    ensure!(!raw.skin.is_empty(), "the model {model} has no bones");
    if o.triangles > 0 {
        // Einmal für alle: So hat jede Haltung dieselben Dreiecke, und nichts zittert beim Gehen
        raw.thin(o.triangles)?;
    }
    let what = o.clip.as_deref().unwrap_or("walk");
    let name = o.name.clone().unwrap_or_else(|| format!("{}_{what}", o.figure));
    for k in 0..o.poses {
        let shot = &shots[(k as f32 / o.poses as f32 * frames as f32).round() as usize];
        still(&raw, shot, scale).save(&a.game.join("models").join(format!("{name}_{k}.skraw")))?;
    }
    let secs = frames as f32 / RATE;
    let line = if speed > 0.0 {
        format!("walk = \"{name}_#\"\nstride = {:.2}", speed * secs)
    } else {
        format!("idle = \"{name}_#\"\nidle_time = {secs:.2}")
    };
    Ok(format!(
        "{} models with {} triangles each: models/{name}_0.skraw … {name}_{}.skraw\n\n[look.{}]\n{line}\n",
        o.poses,
        raw.indices.len() / 3,
        o.poses - 1,
        o.figure
    ))
}
/// Laufen oder die Animation abspielen. Dazu, nach wie vielen Bildern sich alles wiederholt
fn film(a: &mut Animator, clip: Option<Arc<Clip>>, speed: f32, scale: f32) -> Result<(Vec<Shot>, usize)> {
    let long = clip.as_ref().map(|c| ((c.len * RATE).round() as usize).max(1));
    let extra = long.unwrap_or(4 * RATE as usize);
    if let Some(c) = clip {
        a.play(c, 0.0, 1.0, 0.0, true);
    }
    let vel = Vec3::new(0.0, 0.0, -speed);
    let mut i = Input { scale, vel, ..Default::default() };
    (i.go.want, i.go.accel) = (vel, 8.0);
    let flat = |_: f32, _: f32| (0.0, Vec3::Y);
    let warm = if long.is_some() { 1 } else { SETTLE };
    let mut shots = vec![];
    for k in 0..warm + extra {
        a.advance(if k == 0 { 0.0 } else { 1.0 / RATE });
        i.pos += vel / RATE;
        a.solve(&i, 1.0 / RATE, &flat, None);
        if k + 1 >= warm {
            let bones = a.global.iter().map(|b| b.1 - i.pos).collect();
            shots.push(Shot { at: i.pos, bones, skin: a.skin.clone() });
        }
    }
    let n = match long {
        Some(n) => n,
        None => period(&shots).context("the figure does not walk in even steps. Bake a clip with --clip")?,
    };
    Ok((shots, n))
}
/// Nach so vielen Bildern steht die Figur wieder wie am Anfang
fn period(all: &[Shot]) -> Option<usize> {
    let off = |k: usize| -> f32 { all[k].bones.iter().zip(&all[0].bones).map(|(a, b)| a.distance_squared(*b)).sum() };
    let far: Vec<f32> = (0..all.len()).map(off).collect();
    let most = far.iter().copied().fold(0.0, f32::max);
    let from = (0.25 * RATE) as usize;
    (from..far.len() - 1).find(|k| far[*k] < most * 0.04 && far[*k] <= far[k - 1] && far[*k] <= far[k + 1])
}
/// Das Netz in dieser Haltung, ohne Knochen
fn still(raw: &RawMesh, s: &Shot, scale: f32) -> RawMesh {
    let mut m = raw.clone();
    for (v, w) in m.vertices.iter_mut().zip(&raw.skin) {
        let first = Quat::from_array(s.skin[w.joints[0] as usize][0]);
        let (mut q, mut d) = ([0.0f32; 4], [0.0f32; 4]);
        for (j, k) in w.joints.iter().zip(&w.weights) {
            let b = &s.skin[*j as usize];
            // Beide Vorzeichen meinen dieselbe Drehung, gemischt wird die kürzere
            let k = *k as f32 * if first.dot(Quat::from_array(b[0])) < 0.0 { -1.0 } else { 1.0 };
            (0..4).for_each(|n| (q[n] += b[0][n] * k, d[n] += b[1][n] * k).0);
        }
        let len = q.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
        let (q, d) = (Quat::from_array(q.map(|x| x / len)), Quat::from_array(d.map(|x| x / len)));
        let t = (d * q.conjugate()).xyz() * 2.0;
        v.pos = (q * (Vec3::from(v.pos) * scale) + t - s.at).into();
        v.normal = pack_normal(q * unpack_normal(v.normal));
    }
    (m.skin, m.bones, m.morphs, m.tangents) = (vec![], vec![], RawMorphs::default(), false);
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::{Skin as Weights, Vertex};
    #[test]
    fn finds_the_length_of_a_step() {
        let at = |k: usize| Vec3::new((k as f32 / 100.0 * std::f32::consts::TAU).sin(), 0.0, 0.0);
        let up = |k: usize| Vec3::new(0.0, (k as f32 / 100.0 * std::f32::consts::TAU).cos(), 0.0);
        let all: Vec<_> = (0..400).map(|k| Shot { at: Vec3::ZERO, bones: vec![at(k), up(k)], skin: vec![] }).collect();
        assert_eq!(period(&all), Some(100));
    }
    #[test]
    fn a_still_follows_its_bone() {
        let q = Quat::from_rotation_y(1.0);
        let t = Vec3::new(3.0, 1.0, -2.0);
        let d = Quat::from_xyzw(t.x, t.y, t.z, 0.0) * q;
        let skin = vec![[q.into(), [d.x * 0.5, d.y * 0.5, d.z * 0.5, d.w * 0.5], [1.0, 0.0, 0.0, 0.0]]];
        let v = Vertex { pos: [1.0, 2.0, 3.0], normal: pack_normal(Vec3::X), ..Default::default() };
        let raw = RawMesh {
            vertices: vec![v],
            skin: vec![Weights { joints: [0; 4], weights: [255, 0, 0, 0] }],
            ..Default::default()
        };
        let s = Shot { at: Vec3::new(3.0, 0.0, 0.0), bones: vec![], skin };
        let m = still(&raw, &s, 1.0);
        let want = q * Vec3::new(1.0, 2.0, 3.0) + t - s.at;
        assert!(Vec3::from(m.vertices[0].pos).distance(want) < 1e-4, "{:?} {want}", m.vertices[0].pos);
        assert!(unpack_normal(m.vertices[0].normal).distance(q * Vec3::X) < 1e-3);
    }
}
