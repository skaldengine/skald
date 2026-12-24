//! Welche Feuer und Rauchquellen gerade wirklich strömen: die nächsten an einer Kamera, so viele, wie die Güte erlaubt.
//! Was nahe beieinander brennt, teilt sich einen Kasten. Die Teilchen desselben Effekts treten im selben Maß zurück, wie
//! der gerechnete Rauch sichtbar wird, und der bleibt, bis er sich verzogen hat.
use super::Source;
use crate::effects::{EffectDesc, FlowDesc, InFlow, Shape};
use glam::{Quat, Vec3};
use skald_render::{EffectGust, FLOW_TALL, FlowLook, FlowSource, FlowView};
use std::sync::Arc;

/// So viele Brandherde kennt ein Kasten zugleich. Jede Zelle fragt jeden
const SOURCES: usize = 12;
/// Um so viel darf ein Kasten wachsen, damit noch ein Feuer hineinpasst
const GROW: f32 = 1.8;
/// Sekunden, in denen er sichtbar wird und wieder verschwindet
const COMES: f32 = 1.2;
const GOES: f32 = 0.9;

/// Der Rauch eines Kastens
struct Fire {
    id: u64,
    name: String,
    of: Arc<EffectDesc>,
    /// Quellen darin
    from: Vec<u32>,
    sources: Vec<FlowSource>,
    foot: Vec3,
    wide: f32,
    /// Breite, Reichweite und Farbe der größten Quelle
    base: f32,
    reach: f32,
    tint: [f32; 4],
    share: f32,
    /// Sekunden, bis der Rauch sich verzogen hat, wenn nichts mehr brennt
    left: f32,
    /// Er macht einem näheren Platz
    leaves: bool,
    wind: Option<Vec3>,
}
#[derive(Default)]
pub struct Flows {
    /// So viele rechnet die Karte zugleich, 0 = keine
    pub most: usize,
    /// Orte aller Kameras
    pub eyes: Vec<Vec3>,
    fires: Vec<Fire>,
    nr: u64,
}

impl Flows {
    /// Einen Schritt weiter, bevor die Quellen ausstoßen
    pub(super) fn step(&mut self, all: &[Source], dt: f32) {
        if self.most == 0 {
            self.fires.clear();
            return;
        }
        let mut burn: Vec<_> = all.iter().filter_map(|s| Some((s, s.flow()?))).collect();
        if burn.is_empty() && self.fires.is_empty() {
            return;
        }
        for f in &mut self.fires {
            f.from.retain(|id| burn.iter().any(|(s, _)| s.id == *id && s.name == f.name));
            f.let_go(&burn);
        }
        burn.sort_by(|a, b| self.far(a.0.pos).total_cmp(&self.far(b.0.pos)));
        for (s, d) in &burn {
            if !self.fires.iter().any(|f| f.from.contains(&s.id)) {
                self.take_in(s, d);
            }
        }
        let eyes = std::mem::take(&mut self.eyes);
        self.fires.iter_mut().for_each(|f| f.step(&burn, dt, far(&eyes, f.foot)));
        self.fires.retain(|f| f.share > 0.0 || !f.is_over());
        self.eyes = eyes;
    }
    fn far(&self, p: Vec3) -> f32 {
        far(&self.eyes, p)
    }
    /// Ein Feuer, das noch in keinem Kasten brennt
    fn take_in(&mut self, s: &Source, d: &FlowDesc) {
        let (here, reach, wide) = (self.far(s.pos), d.reach() * s.scale, d.size * s.scale);
        if here > reach * 0.95 {
            return;
        }
        let ours = |f: &&mut Fire| f.name == s.name && !f.leaves && f.holds(s, d);
        if let Some(f) = self.fires.iter_mut().find(ours) {
            f.from.push(s.id);
            return;
        }
        if self.fires.len() >= self.most {
            // Der fernste geht, wenn er deutlich ferner ist. Rauch, der nur noch nachzieht, zählt weniger
            let rank = |f: &Fire| far(&self.eyes, f.foot) * if f.from.is_empty() { 1.8 } else { 1.0 };
            let worst = (0..self.fires.len()).max_by(|a, b| rank(&self.fires[*a]).total_cmp(&rank(&self.fires[*b])));
            if let Some(k) = worst.filter(|k| rank(&self.fires[*k]) > here * 1.4 + 1.0) {
                self.fires[k].leaves = true;
            }
            return;
        }
        self.nr += 1;
        self.fires.push(Fire {
            id: self.nr,
            name: s.name.clone(),
            of: s.effect.clone(),
            from: vec![s.id],
            sources: vec![],
            foot: s.pos + s.rot * d.at * s.scale,
            wide,
            base: wide,
            reach,
            tint: s.tint,
            // Was gerade erst ausbricht, hat noch keine Teilchen, die man ablösen müsste
            share: if s.age < 0.3 { 1.0 } else { 0.0 },
            left: d.linger,
            leaves: false,
            wind: None,
        });
    }
    /// So sehr ersetzt ein Kasten die Teilchen dieser Quelle, und wo er oben endet
    pub(super) fn over(&self, id: u32) -> Option<(f32, f32)> {
        let f = self.fires.iter().find(|f| f.from.contains(&id))?;
        Some((f.share, f.foot.y + f.wide * FLOW_TALL * 0.86))
    }
    /// `wind`: Luft an einem Ort. Sie dreht sich nicht auf einmal, auch wenn das Feuer unter ein Dach zieht
    pub fn air(&mut self, dt: f32, wind: &dyn Fn(Vec3) -> Vec3) {
        for f in &mut self.fires {
            let now = wind(f.foot + Vec3::Y * f.wide * 0.4);
            let old = f.wind.unwrap_or(now);
            f.wind = Some(old + (now - old) * (dt * 1.5).min(1.0));
        }
    }
    pub fn is_empty(&self) -> bool {
        self.fires.is_empty()
    }
    /// Was die Karte davon braucht, das Nächste zuerst. `gusts`: Druckwellen und wessen sie sind
    pub(super) fn view(&self, gusts: &[(u32, EffectGust)]) -> Vec<FlowView> {
        let mut all: Vec<&Fire> = self.fires.iter().collect();
        all.sort_by(|a, b| self.far(a.foot).total_cmp(&self.far(b.foot)));
        all.into_iter().map(|f| f.view(gusts)).collect()
    }
    /// In die Koordinaten einer neuen Welt
    pub(super) fn inherit(&mut self, old: &mut Flows, by: Vec3) {
        let fires = std::mem::take(&mut old.fires);
        self.nr = self.nr.max(old.nr);
        self.fires.extend(fires.into_iter().map(|mut f| {
            // Die Quellen blieben zurück, der Rauch noch nicht
            f.from.clear();
            f.foot += by;
            f
        }));
        (self.most, self.eyes) = (old.most, old.eyes.iter().map(|e| *e + by).collect());
    }
}
fn far(eyes: &[Vec3], p: Vec3) -> f32 {
    eyes.iter().map(|e| e.distance(p)).fold(f32::INFINITY, f32::min)
}

impl Fire {
    /// Passt noch ein Feuer hinein?
    fn holds(&self, s: &Source, d: &FlowDesc) -> bool {
        let size = d.size * s.scale;
        let away = (s.pos + s.rot * d.at * s.scale - self.foot).abs();
        // So breit wäre er mit beiden
        let (a, b) = (self.wide * 0.5, size * 0.5);
        let both = away.x.max(away.z) + a.max(b - away.x.max(away.z)) + b;
        both.max(self.wide) <= self.base.max(size) * GROW && away.y < self.wide * FLOW_TALL * 0.4
    }
    /// Die fernste Quelle, wenn sie nicht mehr hineinpasst. Zwei Fackeln, die auseinandergehen, zögen ihn sonst ohne
    /// Ende auf. Etwas Spiel, damit keine hin und her wechselt
    fn let_go(&mut self, burn: &[(&Source, &FlowDesc)]) {
        if self.from.len() < 2 {
            return;
        }
        let out = |s: &Source, d: &FlowDesc| {
            let away = (s.pos + s.rot * d.at * s.scale - self.foot).abs();
            let side = (away.x.max(away.z) * 2.0 + d.size * s.scale) / (self.base * GROW);
            side.max(away.y / (self.wide * FLOW_TALL * 0.5))
        };
        let mine = burn.iter().filter(|(s, _)| self.from.contains(&s.id)).map(|(s, d)| (out(s, d), s.id));
        let far = mine.max_by(|a, b| a.0.total_cmp(&b.0)).filter(|m| m.0 > 1.2);
        if let Some((_, id)) = far {
            self.from.retain(|f| *f != id);
        }
    }
    fn is_over(&self) -> bool {
        self.leaves || self.from.is_empty() && self.left <= 0.0
    }
    fn step(&mut self, burn: &[(&Source, &FlowDesc)], dt: f32, away: f32) {
        let mine: Vec<_> = burn.iter().filter(|(s, _)| self.from.contains(&s.id)).collect();
        self.sources.clear();
        let d = self.of.flow.clone().unwrap_or_default();
        if mine.is_empty() {
            self.left -= dt;
        } else {
            self.left = d.linger;
            self.settle(&mine);
        }
        let smoke = (self.left / (d.linger * 0.4)).clamp(0.0, 1.0);
        let near = ((1.0 - away / self.reach) / 0.2).clamp(0.0, 1.0);
        let to = if self.leaves { 0.0 } else { smoke.min(near) };
        let most = dt / if to > self.share { COMES } else { GOES };
        self.share += (to - self.share).clamp(-most, most);
        // Außer Sicht ist er vergessen, dann übernehmen wieder die Teilchen
        self.leaves |= near <= 0.0 && self.share <= 0.0;
    }
    /// Kasten und Herde aus den Quellen
    fn settle(&mut self, mine: &[&(&Source, &FlowDesc)]) {
        let (mut lo, mut hi, mut big) = (Vec3::INFINITY, Vec3::NEG_INFINITY, 0.0f32);
        for (s, d) in mine {
            let (at, k) = (s.pos + s.rot * d.at * s.scale, s.scale);
            let half = d.size * k * 0.5;
            lo = lo.min(at - Vec3::new(half, d.below * k, half));
            hi = hi.max(at + half);
            if d.size * k > big {
                (big, self.reach, self.tint, self.of) = (d.size * k, d.reach() * k, s.tint, s.effect.clone());
            }
        }
        self.base = big;
        let wide = (hi.x - lo.x).max(hi.z - lo.z);
        // Er wächst mit dem Feuer, schrumpft aber nicht: Darin hängt noch Rauch
        self.wide = self.wide.max(wide);
        self.foot = Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
        self.sources.extend(mine.iter().map(|(s, d)| herd(s, d)));
        self.sources.sort_by(|a, b| (b.fuel + b.soot).total_cmp(&(a.fuel + a.soot)));
        self.sources.truncate(SOURCES);
    }
    fn view(&self, gusts: &[(u32, EffectGust)]) -> FlowView {
        let d = self.of.flow.clone().unwrap_or_default();
        let (mid, half) = (self.foot + Vec3::Y * self.wide * FLOW_TALL * 0.5, self.wide * 0.9);
        let hits = |g: &&(u32, EffectGust)| {
            !self.from.contains(&g.0) && g.1.front > 0.0 && Vec3::from(g.1.pos).distance(mid) < g.1.radius + half
        };
        let tinted = |c: [f32; 3]| std::array::from_fn(|i| c[i] * self.tint[i]);
        FlowView {
            id: self.id,
            foot: self.foot,
            wide: self.wide,
            share: self.share,
            wind: self.wind.unwrap_or(Vec3::ZERO),
            look: FlowLook {
                burn: 3.0 / d.flame,
                soot: d.soot,
                swell: d.swell,
                cool: 5.7 / d.flame,
                fade: 3.0 / d.linger,
                rise: d.rise,
                swirl: d.swirl,
                color: tinted(d.color),
                density: d.density * self.tint[3],
                tint: tinted(d.tint),
                heat: 1.0,
            },
            sources: self.sources.clone(),
            gusts: gusts.iter().filter(hits).map(|g| g.1).collect(),
        }
    }
}
/// Ein Brandherd für die Karte
fn herd(s: &Source, d: &FlowDesc) -> FlowSource {
    let k = s.scale;
    // Ein Ding, das brennt, brennt ringsum, soweit seine Maße bekannt sind
    let (at, half) = match s.body.filter(|_| d.shape == Shape::Surface) {
        Some((mid, half)) => match s.patch {
            Some(p) => {
                let (lo, hi) = ((mid - half).max(p.at - p.reach), (mid + half).min(p.at + p.reach));
                ((lo + hi) * 0.5 - p.at, ((hi - lo) * 0.5).max(Vec3::ZERO) + 0.06)
            }
            None => (mid, half + 0.06),
        },
        None => (d.at * k, d.area * k),
    };
    let back: Quat = s.rot.inverse();
    let size = half.max_element().max(0.05);
    let strong = s.patch.map_or(s.rate.min(2.0), |p| p.power);
    FlowSource {
        pos: (s.pos + s.rot * at).into(),
        heat: d.heat,
        half: half.into(),
        fuel: d.fuel * strong,
        back: back.into(),
        vel: (s.rot * d.vel * k.sqrt()).into(),
        soot: d.smoke * strong,
        grain: (1.6 / size).clamp(0.6, 9.0),
        ragged: d.ragged,
        seed: (s.id % 512) as f32 * 3.7,
        ball: (d.shape == Shape::Ball) as u32,
    }
}

/// Was von einer Quelle noch entsteht, wenn der Rauch zu `share` gerechnet wird: Anteil, und wie weit höher
pub(super) fn beside(e: InFlow, over: Option<(f32, f32)>, from: f32, r: f32) -> (f32, f32) {
    let Some((share, top)) = over else { return (1.0, 0.0) };
    match e {
        InFlow::Keep => (1.0, 0.0),
        InFlow::Hide => (1.0 - share, 0.0),
        InFlow::Above if r < share => (1.0, (top - from).max(0.0)),
        InFlow::Above => (1.0, 0.0),
    }
}
