//! Hall, der fest in der Datei steht. Meist ist trocken besser: Mit `space = true` rechnet die Engine den Raum, in dem
//! man wirklich steht.
use crate::level::Sides;
use skald_sound::{
    BLOCK,
    dsp::{Fdn, Hall},
};

/// 0 = trocken, 0.3 = Kammer, 0.6 = Halle, 1 = Höhle
fn hall(room: f32) -> Hall {
    let rt = 0.25 + 3.6 * room * room;
    Hall { rt: [rt * 1.15, rt, rt * 0.55], path: 1.8 + 24.0 * room * room, level: 0.12 + 0.5 * room, sides: [1.0; 8] }
}
/// So lange klingt es nach (Abtastungen)
fn tail(room: f32) -> usize {
    (hall(room).rt[0] * crate::buf::HZ) as usize
}
/// Legt den Hall dazu. Eine Schleife läuft dafür zweimal, sonst fehlte ihm am Anfang, was vom Ende noch klingt
pub fn add(x: &mut Sides, room: f32, looped: bool, seed: u32) {
    if room <= 0.0 || x.is_empty() || x[0].is_empty() {
        return;
    }
    let (n, sides) = (x[0].len(), x.len());
    let more = tail(room);
    // Kurze Schleifen drehen so viele Runden, bis der Hall voll ist
    let before = if looped { more.div_ceil(n) * n } else { 0 };
    let len = if looped { n } else { n + more };
    let mut f = Fdn::new(seed);
    f.begin(hall(room));
    let mut wet = vec![vec![0.0; len]; sides];
    let whole = before + len;
    for at in (0..whole).step_by(BLOCK) {
        let m = BLOCK.min(whole - at);
        let dry = |i: usize| -> f32 {
            let i = if looped { i % n } else { i };
            x.iter().map(|c| c.get(i).copied().unwrap_or(0.0)).sum::<f32>() / sides as f32
        };
        let part: Vec<f32> = (0..m).map(|i| dry(at + i)).collect();
        let mut bed = [[0.0; BLOCK]; 8];
        f.run(&part, &mut bed);
        for i in (0..m).filter(|i| at + i >= before) {
            for (s, w) in wet.iter_mut().enumerate() {
                // Jede Seite hört andere Richtungen
                w[at + i - before] += (0..8).filter(|d| d % sides == s).map(|d| bed[d][i]).sum::<f32>();
            }
        }
    }
    for (c, w) in x.iter_mut().zip(wet) {
        c.resize(len, 0.0);
        c.iter_mut().zip(w).for_each(|(x, w)| *x += w);
    }
}
