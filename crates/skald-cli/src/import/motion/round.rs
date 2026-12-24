//! Runden: Anfang und Ende so wählen, dass die Bewegung nahtlos von vorne beginnt, und den Rest verteilen.
use anyhow::{Context, Result};
use glam::{Quat, Vec3};
use skald_asset::motion::{BonePose, Skeleton, Spot};

pub struct Moving<'a> {
    pub skel: &'a Skeleton,
    pub rate: f32,
    pub poses: &'a [BonePose],
    pub way: &'a [Spot],
    pub down: &'a [[bool; 2]],
}
impl Moving<'_> {
    /// Abstand zweier Augenblicke: Orte der Knochen und ihr Tempo, dazu das Tempo der Figur
    fn far(&self, a: usize, b: usize) -> f32 {
        let place = |i: usize| {
            let mut v = vec![];
            self.skel.places(&self.poses[i], &mut v);
            v.into_iter().map(|p| p.1).collect::<Vec<Vec3>>()
        };
        let last = self.poses.len() - 1;
        let step = |i: usize| (place(i.min(last)), place((i + 1).min(last)));
        let ((a0, a1), (b0, b1)) = (step(a), step(b));
        let mut d = 0.0;
        for i in 0..a0.len() {
            d += a0[i].distance(b0[i]) + 0.12 * self.rate * (a1[i] - a0[i]).distance(b1[i] - b0[i]);
        }
        let go = |i: usize| {
            let (a, b) = (self.way[i.min(last - 1)], self.way[(i + 1).min(last)]);
            a.to(b).pos * self.rate
        };
        d / a0.len() as f32 + 0.15 * go(a).distance(go(b))
    }
    /// Setzt der linke Fuß in diesem Bild auf?
    fn lands(&self, i: usize) -> bool {
        i > 0 && self.down[i][0] && !self.down[i - 1][0]
    }
    /// Beste Runde, `len`: erlaubte Dauer in Sekunden. Geht die Figur, beginnt sie mit dem linken Fuß
    pub fn find(&self, len: [f32; 2]) -> Result<(usize, usize)> {
        let n = self.poses.len();
        let land: Vec<usize> = (0..n).filter(|i| self.lands(*i)).collect();
        let walks = land.len() > 1 && self.way[0].to(self.way[n - 1]).pos.length() > 0.3 * n as f32 / self.rate;
        let step = ((self.rate / 10.0) as usize).max(1);
        let from: Vec<usize> = if walks { land } else { (0..n).step_by(step).collect() };
        let span = len.map(|s| (s * self.rate) as usize);
        let mut best: Option<(f32, usize, usize)> = None;
        for a in &from {
            for b in from.iter().filter(|b| **b >= a + span[0].max(2) && **b <= a + span[1]) {
                let turn = (self.way[*b].yaw - self.way[*a].yaw).abs();
                let c = self.far(*a, *b) + if walks { 0.25 * turn } else { 0.0 };
                if best.is_none_or(|x| c < x.0) {
                    best = Some((c, *a, *b));
                }
            }
        }
        let (_, a, b) = best.with_context(|| {
            format!("no loop between {} and {} s found. Give the range and `lap` by hand", len[0], len[1])
        })?;
        Ok((a, b))
    }
}
/// Das letzte Bild soll dem ersten gleichen: Der Unterschied verteilt sich auf die ganze Runde
pub fn close(p: &mut [BonePose]) {
    let last = p.len() - 1;
    let (first, end) = (p[0].clone(), p[last].clone());
    let root = first.root - end.root;
    let turn: Vec<Quat> = first.rot.iter().zip(&end.rot).map(|(a, b)| (b.inverse() * *a).normalize()).collect();
    for (i, p) in p.iter_mut().enumerate() {
        // Weich um die Naht herum: davor und danach je die Hälfte
        let u = i as f32 / last as f32;
        let w = u - 0.5;
        p.root += root * w;
        for (q, t) in p.rot.iter_mut().zip(&turn) {
            let t = if t.w < 0.0 { -*t } else { *t };
            let t = Quat::from_scaled_axis(t.to_scaled_axis() * w);
            *q = (*q * t).normalize();
        }
    }
    // Finger springen nicht, sie gleiten im letzten Stück zur ersten Haltung hin
    let n = (last / 5).max(1);
    for i in 0..n {
        p[last - i].hands.blend(&first.hands, [1.0 - i as f32 / n as f32; 2]);
        p[last - i].things.blend(&first.things, [1.0 - i as f32 / n as f32; 2]);
    }
    let a = p[0].clone();
    p[last] = a;
}
