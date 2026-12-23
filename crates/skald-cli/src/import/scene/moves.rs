//! Was sich in der Datei ohne Skelett bewegt: Türen, Räder, Lampen, Kameras. Jede Lage wird im festen Takt ausgerechnet
//! und auf das Nötigste gekürzt, weitergesagt wird nur, wie weit etwas von seinem Platz in der Szene weg ist.
use super::{
    group::{Moved, Row, flat},
    keys::{Key, thin},
};
use crate::import::{
    curve::{Poses, curves, names, rest},
    motion::titles,
    source::Source,
};
use glam::{Mat4, Quat, Vec3};
use std::collections::{BTreeSet, HashMap};

/// So viele Lagen auf einmal, danach wird der Takt gröber
const MOST: usize = 1 << 21;
/// Längste Animation in Sekunden
const LONGEST: f32 = 3600.0;
const RATES: [f32; 3] = [60.0, 30.0, 15.0];

/// Alle Animationen der Datei, die etwas ohne Skelett bewegen
#[derive(Default)]
pub struct Moves {
    clips: Vec<Clip>,
    /// Lage von allem, das in der Datei auf nichts zusammengedrückt ist, wenn es am größten ist
    seen: HashMap<usize, Mat4>,
}
struct Clip {
    name: String,
    poses: Poses,
    /// Knoten, die sich darin bewegen, und der oberste Knoten darüber, der es auch tut
    top: HashMap<usize, usize>,
}
/// Etwas, das sich bewegt. Es steht in der Szene an `row`
pub struct Ask {
    pub thing: String,
    pub row: Row,
    pub how: Moved,
}
/// Wie sich etwas in einer Animation bewegt
pub struct Track {
    pub thing: String,
    pub clip: String,
    pub secs: f32,
    /// Endet, wie es beginnt
    pub round: bool,
    /// Alles mit derselben Nummer hängt zusammen, etwa Tür und Klinke
    pub top: usize,
    pub keys: Vec<Key>,
}

impl Moves {
    pub fn read(file: &Source, name: &str, notes: &mut BTreeSet<String>) -> Self {
        let (mut clips, mut other) = (vec![], 0);
        let bones = |k: usize| file.skins.used.contains(&k);
        for (i, name) in titles(&names(file.doc), name).into_iter().enumerate() {
            let mut all = match curves(file.doc, i) {
                Ok(c) => c,
                Err(e) => {
                    notes.insert(format!("The animation '{name}' is left out: {e:#}"));
                    continue;
                }
            };
            let whole = file.doc.list("animations")[i]["channels"].as_array().map_or(0, Vec::len);
            other += whole - all.len().min(whole);
            all.retain(|c| file.doc.list("nodes").get(c.node).is_some_and(|n| !c.still(n)));
            if all.is_empty() {
                continue;
            }
            let poses = Poses::new(file.doc, &file.nodes, all);
            if poses.last - poses.first > LONGEST {
                notes.insert(format!("The animation '{name}' is left out: it lasts more than {LONGEST} s"));
                continue;
            }
            let mut top: HashMap<usize, usize> = HashMap::new();
            for k in poses.moving() {
                let above = file.nodes[k].parent.and_then(|p| top.get(&p)).copied();
                top.insert(k, above.unwrap_or(k));
            }
            // Was nur ein Skelett bewegt, gehört zu einer Figur
            if top.keys().any(|k| !bones(*k)) {
                clips.push(Clip { name, poses, top });
            }
        }
        if other > 0 {
            notes.insert(format!(
                "{other} curves of the animations change something else than place, turn and size, such as a shape, a \
                 colour or the strength of a lamp. They are left out"
            ));
        }
        let seen = largest(file, &clips);
        Self { clips, seen }
    }
    /// Bewegt sich dieser Knoten jemals?
    pub fn any(&self, node: usize) -> bool {
        self.clips.iter().any(|c| c.top.contains_key(&node))
    }
    /// Lage eines Knotens, in der man ihn sieht. Manches ist am Anfang noch auf nichts zusammengedrückt
    pub fn shown(&self, file: &Source, node: usize) -> Mat4 {
        self.seen.get(&node).copied().unwrap_or(file.nodes[node].global)
    }
    /// Alle Bewegungen aller Dinge
    pub fn tracks(&self, file: &Source, asks: &[Ask], notes: &mut BTreeSet<String>) -> Vec<Track> {
        let mut out = vec![];
        for c in &self.clips {
            let mine: Vec<(&Ask, Seen)> =
                asks.iter().filter(|a| c.top.contains_key(&a.how.node)).map(|a| (a, Seen::new(a, file.base))).collect();
            if mine.is_empty() {
                continue;
            }
            let secs = c.poses.last - c.poses.first;
            let count = |rate: f32| (secs * rate).ceil() as usize + 1;
            let Some(n) = RATES.into_iter().map(count).find(|n| n * mine.len() <= MOST) else {
                notes.insert(format!("The animation '{}' is left out: it moves too much for its length", c.name));
                continue;
            };
            let mut mine: Vec<(&Ask, Seen, Vec<Key>)> =
                mine.into_iter().map(|(a, s)| (a, s, Vec::with_capacity(n))).collect();
            let mut g = rest(&file.nodes);
            for k in 0..n {
                let t = secs * k as f32 / (n - 1).max(1) as f32;
                c.poses.at(c.poses.first + t, &mut g);
                mine.iter_mut().for_each(|(a, s, keys)| {
                    let key = s.key(t, &g[a.how.node]);
                    keys.push(key);
                });
            }
            // Fehlt einem Ding das letzte Bild seiner Runde, dauert sie für alle eins länger, sonst liefen sie auseinander
            let step = secs / (n - 1).max(1) as f32;
            let frame = if step > 0.0 { (c.poses.frame / step).round() as usize } else { 0 };
            let gap = mine.iter().any(|m| !m.2[0].near(&m.2[n - 1]) && Key::closes(&m.2, frame));
            for (a, s, mut keys) in mine {
                if s.uneven {
                    notes.insert(format!(
                        "'{}' changes its size more in one direction than in another. It changes evenly in the game",
                        a.thing
                    ));
                }
                let (mut round, mut secs) = (keys[0].near(&keys[n - 1]), secs);
                if gap && (round || Key::closes(&keys, frame)) {
                    (round, secs) = (true, secs + c.poses.frame);
                    keys.push(Key { t: secs, ..keys[0] });
                }
                let keys = thin(&keys);
                if keys.iter().all(|k| k.near(&Key::REST)) {
                    continue;
                }
                let (thing, clip, top) = (a.thing.clone(), c.name.clone(), c.top[&a.how.node]);
                out.push(Track { thing, clip, secs, round, top, keys });
            }
        }
        out
    }
}

/// Zu jedem Ding, das am Anfang keine Größe hat, die Lage, in der man es am besten sieht
fn largest(file: &Source, clips: &[Clip]) -> HashMap<usize, Mat4> {
    let hidden = |k: &usize| file.nodes[*k].mesh.is_some() && flat(&file.nodes[*k].global);
    let hidden: Vec<usize> = (0..file.nodes.len()).filter(hidden).collect();
    let mut best: HashMap<usize, Mat4> = HashMap::new();
    for c in clips {
        let mine: Vec<usize> = hidden.iter().copied().filter(|k| c.top.contains_key(k)).collect();
        if mine.is_empty() {
            continue;
        }
        let mut g = rest(&file.nodes);
        for k in 0..=64 {
            c.poses.at(c.poses.first + (c.poses.last - c.poses.first) * k as f32 / 64.0, &mut g);
            for n in mine.iter().filter(|n| g[**n].is_finite()) {
                let old = best.entry(*n).or_insert(file.nodes[*n].global);
                if g[*n].determinant().abs() > old.determinant().abs() {
                    *old = g[*n];
                }
            }
        }
    }
    best
}

/// Rechnet Lagen des Knotens in Abstände vom Platz um
struct Seen {
    base: Mat4,
    by: Mat4,
    back: Mat4,
    row: Row,
    last: Quat,
    uneven: bool,
}
impl Seen {
    fn new(a: &Ask, base: Mat4) -> Self {
        let place = Mat4::from_quat(a.row.turn) * Mat4::from_scale(a.row.scale);
        let back = linear(&a.how.rest).inverse() * place;
        let back = if back.is_finite() { back } else { Mat4::IDENTITY };
        Self { base, by: a.how.by, back, row: a.row, last: a.row.turn, uneven: false }
    }
    fn key(&mut self, t: f32, node: &Mat4) -> Key {
        let m = self.base * *node * self.by;
        let own = linear(&m) * self.back;
        let at = m.w_axis.truncate();
        let det = own.determinant();
        let mut size = 0.0;
        if det > 1e-9 && own.is_finite() {
            let (s, turn, _) = own.to_scale_rotation_translation();
            self.uneven |= s.max_element() > 1.02 * s.min_element();
            (size, self.last) = (s.element_sum() / 3.0, turn.normalize());
        }
        let home = self.row.turn.inverse();
        let pos = if at.is_finite() { home * (at - self.row.pos) } else { Vec3::ZERO };
        let whole = self.row.scale.element_sum() / 3.0;
        Key { t, pos, turn: (home * self.last).normalize(), size: size / whole.max(1e-6) }
    }
}
fn linear(m: &Mat4) -> Mat4 {
    Mat4 { w_axis: glam::Vec4::W, ..*m }
}
