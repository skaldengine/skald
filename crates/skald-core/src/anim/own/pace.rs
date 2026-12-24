//! Eine Gangart aus einer Aufnahme: Wie schnell sie gemeint ist, verraten die Füße. Wer steht, rutscht in ihr so schnell
//! nach hinten, wie das Tier vorwärts kommt.
use super::fit::{Buf, Fit};
use crate::anim::{beast::Plan, clip::Clip, rig::Rig};
use std::sync::Arc;

#[derive(Debug)]
pub struct Pace {
    pub clip: Arc<Clip>,
    /// m/s bei Größe 1
    pub speed: f32,
    /// Wann welches Bein aufsetzt: Anteil der Runde, Bein
    pub lands: Vec<(f32, usize)>,
}
impl Pace {
    /// `None`: Kein Fuß schiebt nach hinten, und in der Datei steht auch kein Tempo
    pub fn new(rig: &Rig, plan: &Plan, fit: &Fit, clip: &Arc<Clip>) -> Option<Self> {
        let b = clip.bones.as_ref()?;
        let n = ((clip.len * 30.0) as usize).clamp(24, 120);
        let step = clip.len / n as f32;
        let mut feet = vec![vec![]; plan.legs.len()];
        let mut buf = Buf::default();
        for i in 0..n {
            fit.figure(rig, b, step * i as f32, &mut buf);
            feet.iter_mut().zip(&plan.legs).for_each(|(f, l)| f.push(buf.fig[l.foot].1));
        }
        let (mut back, mut lands) = (vec![], vec![]);
        for (k, f) in feet.iter().enumerate() {
            let (low, high) = f.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.y), a.1.max(p.y)));
            let down = |i: usize| f[i % n].y < low + 0.15 * (high - low);
            for i in 0..n {
                match (down(i), down(i + 1)) {
                    (true, true) => back.push((f[(i + 1) % n] - f[i]).z / step),
                    (false, true) => lands.push((((i + 1) % n) as f32 / n as f32, k)),
                    _ => {}
                }
            }
        }
        back.sort_by(f32::total_cmp);
        let pushed = back.get(back.len() / 2).copied().unwrap_or(0.0);
        let way = fit.way(b.travel(0.0, clip.len).pos).with_y(0.0).length() / clip.len.max(1e-3);
        let least = 0.15 * plan.h.sqrt();
        let speed = clip.speed.or([pushed, way].into_iter().find(|v| *v > least))?;
        Some(Self { clip: clip.clone(), speed, lands })
    }
}
