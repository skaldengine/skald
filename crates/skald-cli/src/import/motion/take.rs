//! Aus einem Ausschnitt eine Aufnahme machen: übertragen, Weg und Schritte finden, Runden schließen, Tempo anpassen.
use super::{
    fit::{Fit, Placed},
    guess,
    round::{Moving, close},
    source::Source,
    steps::{REST, steps},
    way::{Face, way, wrap},
};
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};
use serde::Deserialize;
use skald_asset::motion::{BonePose, Human as H, Mark, RawTake, Spot};
use std::collections::BTreeMap;

#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct TakeDesc {
    pub name: String,
    #[serde(default)]
    pub source: String,
    /// Ausschnitt in Sekunden oder in Bildern der Datei
    pub range: Option<[f32; 2]>,
    pub frames: Option<[f32; 2]>,
    /// Eine nahtlose Runde suchen, `lap`: kürzeste und längste Dauer in Sekunden
    #[serde(default, rename = "loop")]
    pub looped: bool,
    pub lap: Option<[f32; 2]>,
    #[serde(default)]
    pub mirror: bool,
    /// Bilder je Sekunde
    #[serde(default = "thirty")]
    pub rate: f32,
    /// Schneller oder langsamer abspielen, bis dieses Tempo erreicht ist, m/s
    pub speed: Option<f32>,
    /// Oder um diesen Faktor
    pub tempo: Option<f32>,
    /// Richtung, in die eine Runde geht: 0 vorwärts, 90 nach links, −90 nach rechts, 180 rückwärts
    pub heading: Option<f32>,
    #[serde(default)]
    pub face: Face,
    /// Knochen der Datei, der sagt, wo die Figur steht und wohin sie schaut, wie in Spielanimationen mit eigenem Weg
    pub root: Option<String>,
    /// Die Figur bleibt auf der Stelle
    #[serde(default)]
    pub still: bool,
    /// Die Aufnahme läuft auf der Stelle, der Weg ergibt sich aus den Füßen am Boden
    #[serde(default)]
    pub treadmill: bool,
    /// Glättung des Wegs, Sekunden
    #[serde(default = "soft")]
    pub soft: f32,
    /// Name → Sekunde nach dem Anfang
    #[serde(default)]
    pub marks: BTreeMap<String, f32>,
    /// Größter Fehler durch das Packen, Millimeter
    #[serde(default = "half")]
    pub error: f32,
    /// Ohne Rezept: an der Aufnahme erkennen, ob sie auf der Stelle läuft, eine Runde ist und wohin sie schaut
    #[serde(skip)]
    pub guess: bool,
}
fn thirty() -> f32 {
    30.0
}
fn soft() -> f32 {
    0.12
}
fn half() -> f32 {
    0.5
}
impl TakeDesc {
    pub fn named(name: &str) -> Self {
        toml::from_str(&format!("name = {name:?}")).unwrap()
    }
    fn span(&self, s: &Source) -> Result<[f32; 2]> {
        ensure!(self.range.is_none() || self.frames.is_none(), "give either range or frames, not both");
        let [a, b] = self.range.or(self.frames.map(|f| f.map(|x| x / s.rate))).unwrap_or([0.0, s.len()]);
        ensure!(a >= 0.0 && b > a + 0.03, "the range {a} to {b} s is empty");
        ensure!(a < s.len(), "the range starts at {a} s, but the file is only {:.2} s long", s.len());
        Ok([a, b.min(s.len())])
    }
}
/// Rand vor und hinter dem Ausschnitt, damit Weg und Schritte dort nicht abgeschnitten sind. Sekunden
const EDGE: f32 = 0.5;

pub fn build(s: &Source, fit: &Fit, d: &TakeDesc, credit: &str) -> Result<RawTake> {
    let [a, b] = d.span(s)?;
    ensure!((5.0..=120.0).contains(&d.rate), "rate has to be between 5 and 120");
    let pre = (a.min(EDGE) * d.rate).floor() as usize;
    let post = ((s.len() - b).min(EDGE) * d.rate).floor() as usize;
    let n = ((b - a) * d.rate).round() as usize + 1;
    let root = d.root.as_deref().map(|n| s.find(n)).transpose()?;
    let mut f = vec![];
    let mut placed: Vec<Placed> = (0..pre + n + post)
        .map(|i| {
            s.at(a + (i as f32 - pre as f32) / d.rate, &mut f);
            Placed { spot: root.map(|r| fit.spot(s, &f, r)), ..fit.place(&f) }
        })
        .collect();
    let go = belt(&placed, d.rate);
    if d.treadmill || d.guess && guess::on_the_spot(&placed, go, d.rate) {
        carry(&mut placed, go / d.rate);
    }
    let inner = pre..pre + n;
    let mut d = d.clone();
    if d.guess {
        d.face = guess::face(&way(&placed[inner.clone()], d.rate, Face::Body, false, d.soft));
        let (a, b) = (placed[pre].root, placed[pre + n - 1].root);
        d.still |= guess::stands(&d.name) && (b - a).with_y(0.0).length() < 0.1;
    }
    let d = &d;
    // Weg nur über den Ausschnitt, wenn er stillsteht oder seine Enden zählen
    let own = d.still || d.face != Face::Body;
    let w = if root.is_some() && !d.still {
        spots(&placed)
    } else if own {
        let w = way(&placed[inner.clone()], d.rate, d.face, d.still, d.soft);
        let at = |i: usize| w[i.saturating_sub(pre).min(n - 1)];
        (0..placed.len()).map(at).collect()
    } else {
        way(&placed, d.rate, d.face, false, d.soft)
    };
    let pose = |(p, w): (&Placed, &Spot)| fit.pose(p, w.pos, w.turn());
    let poses: Vec<BonePose> = placed.iter().zip(&w).map(pose).collect();
    let down = feet(fit, &poses, &w, d.rate);
    let mut t = RawTake {
        name: d.name.clone(),
        rate: d.rate,
        looped: d.looped,
        poses: poses[inner.clone()].to_vec(),
        way: w[inner.clone()].to_vec(),
        down: down[inner].to_vec(),
        marks: vec![],
        source: credit.into(),
    };
    if d.looped {
        ring(&mut t, fit, d)?;
    } else if d.guess && guess::round(&t, &fit.skel) {
        t.looped = true;
        let heading = guess::heading(&t);
        seal(&mut t, heading)?;
    }
    settle(&mut t);
    if let Some(v) = d.speed {
        let is = speed(&t);
        ensure!(is > 0.05, "'{}' does not move, `speed` cannot be reached", d.name);
        t.rate *= v / is;
    }
    t.rate *= d.tempo.unwrap_or(1.0);
    let mark = |(n, t): (&String, &f32)| Mark { t: *t, name: n.clone() };
    t.marks = d.marks.iter().map(mark).collect();
    t.marks.sort_by(|a, b| a.t.total_cmp(&b.t));
    if d.mirror {
        mirror(&mut t, &fit.skel.mirror());
    }
    Ok(t)
}
/// Der Weg eines eigenen Knochens, die Richtung ohne Sprünge
fn spots(p: &[Placed]) -> Vec<Spot> {
    let mut last = 0.0;
    p.iter()
        .filter_map(|p| p.spot)
        .map(|s| {
            last += wrap(s.yaw - last);
            Spot { yaw: last, ..s }
        })
        .collect()
}
/// Der tiefere Fuß steht auf einem Laufband. Sein mittleres Tempo, rückwärts genommen, ist das der Figur
fn belt(p: &[Placed], rate: f32) -> Vec3 {
    let mut v: Vec<(f32, Vec3)> = vec![];
    for w in p.windows(2) {
        v.extend((0..2).map(|k| {
            let (a, b) = (w[0].ankle[k], w[1].ankle[k]);
            (a.y + b.y, (a - b).with_y(0.0) * rate)
        }));
    }
    // Unten geht es nach hinten, oben nach vorn. Beim Abrollen und Aufsetzen ist der Knöchel langsamer als das Band,
    // also zählen die schnellsten Augenblicke der tieferen Hälfte
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v.truncate((v.len() / 2).max(1));
    let ahead = v.iter().map(|v| v.1).sum::<Vec3>().normalize_or_zero();
    let mut fast: Vec<f32> = v.iter().map(|v| v.1.dot(ahead)).collect();
    fast.sort_by(f32::total_cmp);
    fast.get(fast.len() * 7 / 8).map_or(Vec3::ZERO, |v| ahead * *v)
}
/// Die Figur geht wirklich, `go`: Meter je Bild
fn carry(p: &mut [Placed], go: Vec3) {
    for (i, p) in p.iter_mut().enumerate() {
        let by = go * i as f32;
        p.root += by;
        p.ankle.iter_mut().for_each(|a| *a += by);
    }
}
/// Mittleres Tempo über Grund, m/s
pub fn speed(t: &RawTake) -> f32 {
    let far: f32 = t.way.windows(2).map(|w| w[0].pos.distance(w[1].pos)).sum();
    far * t.rate / (t.way.len() - 1) as f32
}
fn feet(fit: &Fit, poses: &[BonePose], way: &[Spot], rate: f32) -> Vec<[bool; 2]> {
    let mut g = vec![];
    fit.skel.places(&BonePose::rest(&fit.skel), &mut g);
    let low = Vec3::new(0.0, REST - g[H::FOOT[0]].1.y, 0.05);
    let (mut ball, mut heel) = (vec![], vec![]);
    for (p, w) in poses.iter().zip(way) {
        fit.skel.places(p, &mut g);
        let world = |v: Vec3| w.pos + w.turn() * v;
        ball.push(H::TOE.map(|k| world(g[k].1)));
        heel.push(H::FOOT.map(|k| world(g[k].1 + g[k].0 * low)));
    }
    let n = way.len();
    let go = |i: usize| {
        let (a, b) = (i.saturating_sub(1), (i + 1).min(n - 1));
        way[a].pos.distance(way[b].pos) * rate / (b - a) as f32
    };
    let speed: Vec<f32> = (0..n).map(go).collect();
    steps(&ball, &heel, rate, &speed, false)
}
/// Auf eine Runde kürzen und die Naht schließen
fn ring(t: &mut RawTake, fit: &Fit, d: &TakeDesc) -> Result<()> {
    let m = Moving { skel: &fit.skel, rate: t.rate, poses: &t.poses, way: &t.way, down: &t.down };
    let [lo, hi] = d.lap.unwrap_or(if d.still { [2.0, 8.0] } else { [0.4, 2.2] });
    let (a, b) = m.find([lo, hi])?;
    t.poses = t.poses[a..=b].to_vec();
    t.way = t.way[a..=b].to_vec();
    t.down = t.down[a..=b].to_vec();
    seal(t, d.heading)
}
/// Die Naht einer Runde schließen. `heading`: Richtung, in die sie genau gehen soll
fn seal(t: &mut RawTake, heading: Option<f32>) -> Result<()> {
    close(&mut t.poses);
    *t.down.last_mut().unwrap() = t.down[0];
    let n = t.way.len() - 1;
    let lap = t.way[0].to(t.way[n]);
    let Some(h) = heading else { return Ok(()) };
    // Genau geradeaus: Drehung über die Runde herausnehmen, dann den Weg in die Richtung legen
    let first = t.way[0];
    let mean = t.way[..n].iter().map(|w| w.yaw - first.yaw).sum::<f32>() / n as f32;
    let mut at = Vec3::ZERO;
    let mut line = vec![Vec3::ZERO];
    for i in 0..n {
        let s = t.way[i].to(t.way[i + 1]).pos;
        let own = t.way[i].yaw - first.yaw - mean;
        at += Quat::from_rotation_y(own - lap.yaw * (i as f32 / n as f32 - 0.5)) * s;
        line.push(at);
    }
    let is = (-at.x).atan2(-at.z);
    let off = wrap(h.to_radians() - is);
    ensure!(off.abs() < 0.7, "'{}' goes {:.0}° instead of {h}°", t.name, is.to_degrees());
    let q = Quat::from_rotation_y(off);
    // Die Drehung des Körpers gegen den Weg bleibt klein: Er schaut im Mittel geradeaus
    for (i, w) in t.way.iter_mut().enumerate() {
        let own = w.yaw - first.yaw - mean - lap.yaw * (i as f32 / n as f32 - 0.5);
        let turn = Quat::from_rotation_y(own);
        let p = &mut t.poses[i];
        p.root = turn * p.root;
        p.rot[H::HIPS] = (turn * p.rot[H::HIPS]).normalize();
        *w = Spot { pos: q * line[i], yaw: 0.0 };
    }
    let a = t.poses[0].clone();
    *t.poses.last_mut().unwrap() = a;
    Ok(())
}
/// Der Weg beginnt im Ursprung und schaut nach −z
fn settle(t: &mut RawTake) {
    let first = t.way[0];
    t.way.iter_mut().for_each(|w| *w = first.to(*w));
}
fn mirror(t: &mut RawTake, other: &[usize]) {
    t.poses.iter_mut().for_each(|p| *p = p.mirrored(other));
    t.way.iter_mut().for_each(|w| *w = Spot { pos: w.pos * Vec3::new(-1.0, 1.0, 1.0), yaw: -w.yaw });
    t.down.iter_mut().for_each(|d| d.swap(0, 1));
}
