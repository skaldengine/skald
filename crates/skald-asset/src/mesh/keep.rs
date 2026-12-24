//! Dünnes und Kleines behält beim Vergröbern sein Gewicht im Bild. Ein Geländer, dessen Stäbe der Vereinfacher flacher
//! macht, wird um das Fehlende dicker. Von zwei kleinen losen Teilen verschwindet eines, das andere übernimmt seine
//! Größe und Farbe. Ohne das stünde ein Zaun, der eben noch zu sehen war, auf der nächsten Stufe nicht mehr da.
use super::{
    foliage::by_place,
    hierarchy::{Fresh, Surface},
    parts::labels,
    shadow::Shadow,
    unpack_normal,
};
use glam::Vec3;
use std::collections::HashMap;

/// Bis zu so vielen Dreiecken ist ein loses Teil klein: ein Brett, ein Splitter
const SMALL: usize = 24;
/// Heben sich die Flächen eines Teils nicht mindestens so weit auf, ist es eine offene Haut wie Boden oder Stoff. Die
/// darf niemand anheben
const OPEN: f32 = 0.35;
/// Weniger Verlust gleicht niemand aus
const LOST: f32 = 0.015;

/// Eine Gruppe, die gerade vergröbert wird
pub(super) struct Keeper<'a> {
    s: &'a Surface,
    locks: &'a [bool],
    /// Dreiecke für den Vereinfacher, nach Teilen geordnet
    pub rest: Vec<u32>,
    /// Kleine lose Teile. Die fasst er nicht an
    small: Vec<Piece>,
    /// Zu jedem Ort die Nummer seines Teils
    part: HashMap<u32, u32>,
}
/// Loses Teil mit seinen Maßen
struct Piece {
    idx: Vec<u32>,
    mid: Vec3,
    reach: f32,
    /// Mittlerer Schattenriss in m²
    size: f32,
}
/// Neue Orte und wie viel sich die Farbe ändert
#[derive(Default)]
pub(super) struct Moved(HashMap<u32, (Vec3, Vec3)>);

/// Kleine Teile, nachdem jedes zweite verschwunden ist
pub(super) struct Halved {
    pub idx: Vec<u32>,
    pub moved: Moved,
    pub err: f32,
}

impl<'a> Keeper<'a> {
    /// `locks`: Ecken, die auch zu anderen Gruppen gehören
    pub fn new(all: &[u32], locks: &'a [bool], s: &'a Surface) -> Self {
        let part = labels(all, &s.pos_id);
        let parts = sorted(all, &part, &s.pos_id);
        let loose = |p: &Vec<u32>| p.len() <= SMALL * 3 && !p.iter().any(|i| locks[*i as usize]);
        let (small, rest): (Vec<_>, Vec<_>) = parts.into_iter().partition(loose);
        // Allein hat ein Teil niemanden, der es ablöst
        if small.len() < 2 {
            return Self { s, locks, rest: all.to_vec(), small: vec![], part };
        }
        let small = small.into_iter().map(|p| Piece::new(p, s)).collect();
        Self { s, locks, rest: rest.concat(), small, part }
    }
    /// Die kleinen Teile, wie sie sind
    pub fn small(&self) -> impl Iterator<Item = u32> {
        self.small.iter().flat_map(|p| p.idx.iter().copied())
    }

    /// Je zwei Nachbarn werden zu einem. Nichts, wenn es keine kleinen Teile gibt
    pub fn halve(&self) -> Option<Halved> {
        if self.small.is_empty() {
            return None;
        }
        let at: Vec<Vec3> = self.small.iter().map(|p| p.mid).collect();
        let mut order: Vec<u32> = (0..at.len() as u32).collect();
        by_place(&mut order, &at);
        let mut out = Halved { idx: vec![], moved: Moved::default(), err: 0.0 };
        for pair in order.chunks(2) {
            let a = &self.small[pair[0] as usize];
            let Some(b) = pair.get(1).map(|b| &self.small[*b as usize]) else {
                out.idx.extend(&a.idx);
                continue;
            };
            let (stays, goes) = if a.size >= b.size { (a, b) } else { (b, a) };
            stays.take_over(goes, self.s, &mut out.moved);
            out.idx.extend(&stays.idx);
            // Etwa ab hier ist, was verschwindet, schmaler als ein Bildpunkt, und die Lücke fällt nicht mehr auf
            let wide = (goes.size / goes.reach.max(1e-6) * 2.0).min(goes.reach);
            let gap = (a.mid.distance(b.mid) - stays.reach).max(0.0) * 0.3;
            out.err = out.err.max(wide).max(gap);
        }
        Some(out)
    }

    /// Was der Vereinfacher aus `rest` gemacht hat, so weit nach außen rücken, dass es wieder so viel verdeckt wie
    /// vorher. `err`: weiter darf keine Ecke
    pub fn fill(&self, made: &[u32], err: f32, out: &mut Moved) {
        let was = sorted(&self.rest, &self.part, &self.s.pos_id);
        let mut now: HashMap<u32, Vec<u32>> = HashMap::new();
        for t in made.chunks_exact(3) {
            now.entry(self.part[&self.s.pos_id[t[0] as usize]]).or_default().extend(t);
        }
        for w in &was {
            if let Some(n) = now.get(&self.part[&self.s.pos_id[w[0] as usize]]) {
                self.fatten(w, n, err, out);
            }
        }
    }
    fn fatten(&self, was: &[u32], now: &[u32], err: f32, out: &mut Moved) {
        let verts = &self.s.verts;
        let tri = |t: &[u32]| [0, 1, 2].map(|k| Vec3::from(verts[t[k] as usize].pos));
        let before = was.chunks_exact(3).map(tri);
        let (mut sum, mut all) = (Vec3::ZERO, 0.0);
        for t in before.clone() {
            let a = (t[1] - t[0]).cross(t[2] - t[0]);
            (sum, all) = (sum + a, all + a.length());
        }
        if sum.length() > all * OPEN {
            return;
        }
        let mut shadow = Shadow::around(before.clone().flatten());
        let radius = shadow.reach;
        shadow.reach *= 1.1;
        let full = shadow.size(before);
        // Etwa die halbe Dicke: Mehr als doppelt so dick wird nichts
        let most = err.min(full / (2.0 * radius));
        let less = full - shadow.size(now.chunks_exact(3).map(tri));
        if less < full * LOST || most < radius * 1e-3 {
            return;
        }
        // Die Normale der Ecke, nicht die der neuen Dreiecke: Ein plattgedrückter Stab hat sonst keine mehr
        let mut out_of: HashMap<u32, Vec3> = HashMap::new();
        for i in now.iter().filter(|i| !self.locks[**i as usize]) {
            *out_of.entry(self.s.pos_id[*i as usize]).or_default() += unpack_normal(verts[*i as usize].normal);
        }
        out_of.values_mut().for_each(|n| *n = n.normalize_or_zero());
        let place = |i: u32, d: f32| {
            let n = out_of.get(&self.s.pos_id[i as usize]).copied().unwrap_or(Vec3::ZERO);
            Vec3::from(verts[i as usize].pos) + n * d
        };
        let size = |d: f32| shadow.size(now.chunks_exact(3).map(|t| [0, 1, 2].map(|k| place(t[k], d))));
        // Ein Schritt auf Probe, daraus der richtige
        let gain = size(most * 0.5) - (full - less);
        if gain.abs() < less * 0.1 {
            return;
        }
        let d = (most * 0.5 * less / gain).clamp(-most, most);
        if size(d) > full - less {
            for i in now.iter().filter(|i| !self.locks[**i as usize]) {
                out.0.insert(self.s.pos_id[*i as usize], (place(*i, d), Vec3::ZERO));
            }
        }
    }
}

impl Piece {
    fn new(idx: Vec<u32>, s: &Surface) -> Self {
        let p = |i: u32| Vec3::from(s.verts[i as usize].pos);
        let shadow = Shadow::around(idx.iter().map(|i| p(*i)));
        let size = shadow.size(idx.chunks_exact(3).map(|t| [p(t[0]), p(t[1]), p(t[2])]));
        Self { idx, mid: shadow.mid, reach: shadow.reach, size }
    }
    fn color(&self, s: &Surface) -> Vec3 {
        let c = |i: &u32| {
            let [r, g, b, _] = s.verts[*i as usize].color;
            Vec3::new(r as f32, g as f32, b as f32)
        };
        self.idx.iter().map(c).sum::<Vec3>() / self.idx.len() as f32
    }
    /// Quer zu seiner Länge wachsen, bis es so viel verdeckt wie beide zusammen
    fn take_over(&self, o: &Piece, s: &Surface, out: &mut Moved) {
        let p = |i: u32| Vec3::from(s.verts[i as usize].pos);
        let far = |from: Vec3| {
            let of = |i: &u32| p(*i).distance_squared(from);
            p(*self.idx.iter().max_by(|a, b| of(*a).total_cmp(&of(*b))).unwrap())
        };
        let root = far(self.mid);
        let tip = far(root);
        let (mid, axis) = ((root + tip) * 0.5, (tip - root).normalize_or(Vec3::Y));
        let foot = |q: Vec3| root + axis * (q - root).dot(axis);
        let wide = self.idx.iter().map(|i| p(*i).distance(foot(p(*i)))).fold(0.0, f32::max);
        let share = o.size / (self.size + o.size).max(1e-12);
        let more = 1.0 / (1.0 - share).max(0.5);
        // Was dadurch breiter als lang würde, wächst nach allen Seiten
        let round = wide * more > root.distance(tip) * 0.35;
        let tint = (o.color(s) - self.color(s)) * share;
        for i in &self.idx {
            let q = p(*i);
            let to = if round { mid + (q - mid) * more.sqrt() } else { foot(q) + (q - foot(q)) * more };
            out.0.insert(s.pos_id[*i as usize], (to, tint));
        }
    }
}

impl Moved {
    pub fn join(&mut self, o: &Moved) {
        self.0.extend(&o.0);
    }
    /// Verschobenes als neue Ecken. In `idx` stehen sie danach mit Nummern ab `from`
    pub fn fresh(&self, idx: &mut [u32], from: u32, s: &Surface) -> Vec<Fresh> {
        let mut out: Vec<Fresh> = vec![];
        // Neue Nummer jeder Ecke, und die erste an jedem Ort
        let (mut new, mut first) = (HashMap::new(), HashMap::new());
        for i in idx {
            let (of, place) = (*i, s.pos_id[*i as usize]);
            let Some((pos, tint)) = self.0.get(&place) else { continue };
            *i = from
                + *new.entry(of).or_insert_with(|| {
                    let n = out.len() as u32;
                    let mut color = s.verts[of as usize].color;
                    for (c, t) in color.iter_mut().zip(tint.to_array()) {
                        *c = (*c as f32 + t).round().clamp(0.0, 255.0) as u8;
                    }
                    out.push(Fresh { of, pos: pos.to_array(), color, first: *first.entry(place).or_insert(n) });
                    n
                });
        }
        out
    }
}

/// Dreiecke nach Teilen ordnen
fn sorted(idx: &[u32], part: &HashMap<u32, u32>, pos_id: &[u32]) -> Vec<Vec<u32>> {
    let mut out: Vec<Vec<u32>> = vec![];
    for t in idx.chunks_exact(3) {
        let k = part[&pos_id[t[0] as usize]] as usize;
        out.resize_with(out.len().max(k + 1), Vec::new);
        out[k].extend(t);
    }
    out.retain(|p| !p.is_empty());
    out
}
