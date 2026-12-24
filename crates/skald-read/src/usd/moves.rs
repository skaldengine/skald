//! Animationen: Dinge, deren Lage sich mit der Zeit ändert, und die Bewegung der Knochen. Eine Datei hat eine einzige
//! Zeitleiste, also kommt eine Animation heraus.
use super::{
    Prim, Prop,
    nodes::{Build, Thing},
    place::{local, parts, times, turn},
};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Längste Aufnahme in Sekunden
const LONGEST: f64 = 3600.0;
/// Schlüssel einer Datei insgesamt
const MOST: usize = 50_000_000;

/// Eine Angabe eines Knotens über die Zeit
struct Track {
    node: usize,
    path: &'static str,
    wide: usize,
    times: Vec<f64>,
    values: Vec<f32>,
}
#[derive(Default)]
struct Take {
    tracks: Vec<Track>,
    /// Bewegt sich überhaupt etwas?
    alive: bool,
}
impl Take {
    fn add<const N: usize>(&mut self, node: usize, path: &'static str, keys: Vec<(f64, [f32; N])>, rest: [f32; N]) {
        let good = |k: &(f64, [f32; N])| k.0.is_finite() && k.1.iter().all(|x| x.is_finite());
        let mut keys: Vec<(f64, [f32; N])> = keys.into_iter().filter(good).collect();
        let Some(first) = keys.first().map(|k| k.1) else { return };
        let same = |a: &[f32; N], b: &[f32; N]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6);
        if keys.iter().all(|k| same(&k.1, &first)) {
            keys.truncate(1);
            if same(&first, &rest) {
                return;
            }
        } else {
            self.alive = true;
        }
        let (times, values) = (keys.iter().map(|k| k.0).collect(), keys.iter().flat_map(|k| k.1).collect());
        self.tracks.push(Track { node, path, wide: N, times, values });
    }
}
impl<'a> Build<'a> {
    pub fn moves(&mut self, things: &[Thing<'a>], stem: &str) {
        let (mut t, mut names, mut count) = (Take::default(), BTreeSet::new(), 0);
        for x in things {
            if x.prim.kind == "Skeleton" {
                names.extend(self.figure(&x.path, &mut t));
            }
            let all = times(x.prim);
            count += all.len();
            if all.is_empty() || count > MOST {
                continue;
            }
            let rest = parts(&local(x.prim, None).0);
            let keys: Vec<_> = all.iter().map(|at| (*at, parts(&local(x.prim, Some(*at)).0))).collect();
            t.add(x.node, "translation", keys.iter().map(|k| (k.0, k.1.0)).collect(), rest.0);
            t.add(x.node, "rotation", near(keys.iter().map(|k| (k.0, k.1.1)).collect()), rest.1);
            t.add(x.node, "scale", keys.iter().map(|k| (k.0, k.1.2)).collect(), rest.2);
        }
        // In einer Datei ohne Modell ist auch ein einziger Schlüssel gemeint: eine Haltung
        if t.tracks.is_empty() || !(t.alive || self.out.doc.list("meshes").is_empty()) {
            return;
        }
        // Was still steht, sagt nichts über Anfang und Ende
        let all =
            || t.tracks.iter().filter(|k| k.times.len() > 1).flat_map(|k| [k.times[0], k.times[k.times.len() - 1]]);
        let (from, to) = (all().fold(f64::MAX, f64::min), all().fold(f64::MIN, f64::max));
        if (to - from) / self.rate > LONGEST {
            self.note("The animation is left out, it claims to be longer than an hour");
            return;
        }
        let (mut channels, mut samplers): (Vec<Value>, Vec<Value>) = (vec![], vec![]);
        for k in &t.tracks {
            let times: Vec<f32> = k.times.iter().map(|t| ((t - from) / self.rate).max(0.0) as f32).collect();
            let (input, output) = (self.out.doc.add_floats(1, &times), self.out.doc.add_floats(k.wide, &k.values));
            channels.push(json!({"sampler": samplers.len(), "target": {"node": k.node, "path": k.path}}));
            samplers.push(json!({"input": input, "output": output}));
        }
        // Nur wenn sich genau eine Figur bewegt, gehört ihr der Name
        let name = names.pop_first().filter(|_| names.is_empty()).unwrap_or_else(|| stem.into());
        self.out.doc.add("animations", json!({"name": name, "channels": channels, "samplers": samplers}));
    }
    /// Bewegung der Knochen eines Skeletts. Zurück kommt ihr Name
    fn figure(&mut self, path: &str, t: &mut Take) -> Option<String> {
        let source = self.above(path).find_map(|(_, p)| p.link("skel:animationSource"))?;
        let p: &'a Prim = self.all.get(source).copied()?;
        let bones = self.bones(path)?;
        if p.props.get("blendShapeWeights").is_some_and(|w| w.samples.len() > 1) {
            self.out.lose("Movements of the face and of other shapes are left out", &p.name);
        }
        let joints = p.value("joints").map_or(&[][..], |v| &v.texts);
        for (k, n) in joints.iter().enumerate() {
            let Some(b) = bones.names.iter().position(|x| x == n) else { continue };
            let (node, rest) = (bones.nodes[b], bones.rest[b]);
            t.add(node, "translation", keys(p.props.get("translations"), k, joints.len()), rest.0);
            let turned = keys::<4>(p.props.get("rotations"), k, joints.len()).into_iter();
            let turned = turned.map(|(t, q)| (t, turn(&q.map(f64::from)).as_quat().to_array())).collect();
            t.add(node, "rotation", near(turned), rest.1);
            t.add(node, "scale", keys(p.props.get("scales"), k, joints.len()), rest.2);
        }
        Some(p.name.clone())
    }
}
/// Werte des Knochens `k` zu allen Zeiten. Ohne Bewegung ist es ein einziger
fn keys<const N: usize>(p: Option<&Prop>, k: usize, n: usize) -> Vec<(f64, [f32; N])> {
    let Some(p) = p else { return vec![] };
    let one = |v: &super::Val| -> Option<[f32; N]> {
        let own = v.nums.get(k * N..k * N + N).filter(|_| v.wide == N && v.nums.len() == n * N)?;
        Some(std::array::from_fn(|i| own[i] as f32))
    };
    if p.samples.is_empty() {
        return p.now().and_then(one).map(|v| (0.0, v)).into_iter().collect();
    }
    p.samples.iter().filter_map(|(t, v)| Some((*t, one(v)?))).collect()
}
/// Eine Drehung und ihr Gegenteil bedeuten dasselbe. Zum Mischen zählt die nähere
fn near(mut keys: Vec<(f64, [f32; 4])>) -> Vec<(f64, [f32; 4])> {
    for k in 1..keys.len() {
        let (a, b) = (keys[k - 1].1, keys[k].1);
        if a.iter().zip(&b).map(|(a, b)| a * b).sum::<f32>() < 0.0 {
            keys[k].1 = b.map(|x| -x);
        }
    }
    keys
}
