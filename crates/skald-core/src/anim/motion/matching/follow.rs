//! Einer Suchtabelle folgen: den Weg voraussagen, im Takt suchen, springen, wenn es woanders deutlich besser passt.
use super::{
    AHEAD, HIPS, Table, WIDTH,
    features::{Row, write_path},
};
use crate::anim::motion::{Drive, PoseSource, Report, SoleState};
use glam::Vec3;
use skald_asset::motion::{BonePose, Spot};
use std::sync::Arc;

/// Weiterspielen ist so viel billiger als ein Sprung
const STAY: f32 = 0.88;
/// Unter diesem Unterschied lohnt kein Sprung
const LEAST: f32 = 0.35;

#[derive(Clone)]
pub struct Follow {
    pub table: Arc<Table>,
    clip: usize,
    t: f32,
    rate: f32,
    timer: f32,
    want: Vec3,
    face: f32,
    cut: Option<f32>,
    cost: f32,
    /// Vorausgesagter Weg der letzten Suche
    path: [Spot; 3],
}
impl Follow {
    pub fn new(table: Arc<Table>) -> Self {
        // Anfangen, wo jemand still steht: ruhige Hüfte, kein Weg
        let still = |i: &usize| {
            let r = &table.rows[*i];
            let mut q = [0.0; WIDTH];
            write_path(&mut q, [Spot::default(); 3]);
            let q = table.normal(&q);
            (6..super::USED).map(|k| (r[k] - q[k]).powi(2)).sum::<f32>()
        };
        let i = (0..table.rows.len()).min_by(|a, b| still(a).total_cmp(&still(b))).unwrap_or(0);
        let m = table.at[i];
        let (clip, t) = (m.clip as usize, m.frame as f32 / table.clips[m.clip as usize].take.rate);
        Self {
            table,
            clip,
            t,
            rate: 1.0,
            timer: 0.0,
            want: Vec3::ZERO,
            face: 0.0,
            cut: None,
            cost: 0.0,
            path: Default::default(),
        }
    }
    /// Wo die Figur in einer Drittelsekunde, in zwei Dritteln, in einer Sekunde sein wird, von ihr aus gesehen
    fn predict(&self, d: &Drive) -> [Spot; 3] {
        let gap = d.want - d.vel;
        let ramp = (gap.length() / d.accel.max(0.5)).max(1e-3);
        AHEAD.map(|t| {
            // Gleichmäßig beschleunigen, danach geradeaus
            let a = t.min(ramp);
            let run = d.vel * a + gap * (0.5 * a * a / ramp) + d.want * (t - a);
            let yaw = d.face * (1.0 - (-t * 7.0).exp());
            Spot { pos: run - d.drift.pos * (1.0 - (-t * 5.0).exp()), yaw }
        })
    }
    fn search(&mut self, d: &Drive, ended: bool) {
        self.path = self.predict(d);
        let t = self.table.clone();
        let here = t.row(self.clip, self.t);
        let mut q: Row = [0.0; WIDTH];
        write_path(&mut q, self.path);
        (q[HIPS], q[HIPS + 2]) = (d.vel.x, d.vel.z);
        let mut q = t.normal(&q);
        // Die Füße stehen schon fertig in der Tabelle. Das Tempo ist das wirkliche: Ist die Figur längst schneller
        // als ihre Aufnahme, soll sie nicht aus Trägheit dabei bleiben
        let pose = &t.rows[here];
        q[..HIPS].copy_from_slice(&pose[..HIPS]);
        q[HIPS + 1] = pose[HIPS + 1];
        let own = super::search::distance(&q, &t.rows[here]);
        let limit = if ended { f32::MAX } else { own * STAY - LEAST };
        self.cost = own;
        if let Some((i, cost)) = t.search(&q, limit, (!ended).then_some(here)) {
            let m = t.at[i];
            (self.clip, self.cost) = (m.clip as usize, cost);
            self.t = m.frame as f32 / t.clips[self.clip].take.rate;
            self.cut = Some(t.desc.fade);
        }
    }
    /// Tempo der Aufnahme an das der Figur angleichen, damit die Schritte zum Weg passen
    fn pace(&mut self, d: &Drive) {
        let c = &self.table.clips[self.clip];
        let own = c.travel(self.t, self.t + 0.25).pos.length() / 0.25;
        let go = d.vel.length();
        let [lo, hi] = self.table.desc.rate;
        let want = if own > 0.6 && go > 0.6 { (go / own).clamp(lo, hi) } else { 1.0 };
        self.rate += (want - self.rate) * (1.0 - (-8.0 * d.dt).exp());
    }
}
impl PoseSource for Follow {
    fn step(&mut self, d: &Drive) -> Spot {
        self.cut = None;
        self.timer -= d.dt;
        let c = &self.table.clips[self.clip].take;
        let ended = !c.looped && self.t + d.dt * 2.0 >= c.len();
        // Neue Befehle warten nicht auf den Takt
        let new = (d.want - self.want).length() > 1.0 || (d.face - self.face).abs() > 0.7;
        if self.timer <= 0.0 || ended || new {
            (self.timer, self.want, self.face) = (self.table.desc.every, d.want, d.face);
            self.search(d, ended);
        }
        self.pace(d);
        let (a, b) = (self.t, self.t + d.dt * self.rate);
        let c = &self.table.clips[self.clip];
        self.t = if c.take.looped { b.rem_euclid(c.len()) } else { b.min(c.len()) };
        c.travel(a, b)
    }
    fn pose(&self, out: &mut BonePose) {
        self.table.clips[self.clip].sample(self.t, out);
    }
    fn cut(&self) -> Option<f32> {
        self.cut
    }
    fn feet(&self) -> Option<[SoleState; 2]> {
        Some(self.table.clips[self.clip].soles(self.t))
    }
    fn may_drift(&self) -> bool {
        true
    }
    fn report(&self) -> Report {
        let c = &self.table.clips[self.clip];
        Report {
            state: String::new(),
            take: format!("{}{}", c.take.name, if c.mirror.is_some() { " (mirrored)" } else { "" }),
            t: self.t,
            cost: self.cost,
            want: self.path.to_vec(),
            have: AHEAD.map(|h| c.travel(self.t, self.t + h)).to_vec(),
        }
    }
}
