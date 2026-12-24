//! Musikflächen: ein Akkord, der ohne Ende steht und sich dabei bewegt. Für Menüs, Orte und Spannung, wo ein ganzes
//! Stück zu viel wäre.
use crate::{
    buf::{Buf, HZ},
    kit::{Kit, times},
};
use skald_sound::dsp::Shape;

/// `notes` in Hz mit Stärke, `cut`: Grenze des Tiefpasses, `wander`: um welchen Anteil sie wandert
fn chord(k: &mut Kit, notes: &[[f32; 2]], cut: f32, wander: f32) -> Buf {
    let secs = k.all();
    let mut o = k.still(secs);
    for [hz, g] in notes.iter().copied() {
        for off in [0.996, 1.0, 1.0045] {
            // Geht genau auf, darum schwebt der Akkord auch über die Naht gleichmäßig weiter
            let hz = k.even(hz * off);
            let breath = k.drift(secs, 0.35);
            let mut b = times(k.rough(secs, hz, |_| hz), &breath);
            let top = b.top();
            b.lay(0.0, top * 0.35, k.tone(secs, |_| hz));
            o.lay(0.0, g, b);
        }
    }
    let way = k.drift(secs, 0.3);
    let at = move |t: f32| {
        let i = ((t * HZ) as usize).min(way.x.len() - 1);
        cut * (1.0 + wander * (way.x[i] - 0.5))
    };
    o.sweep(Shape::Lowpass, 0.8, at)
}
pub fn warm(k: &mut Kit) -> Buf {
    chord(k, &[[110.0, 0.8], [164.8, 0.6], [220.0, 0.6], [277.2, 0.45], [329.6, 0.35]], 900.0, 1.0)
}
pub fn dark(k: &mut Kit) -> Buf {
    chord(k, &[[55.0, 1.0], [82.4, 0.6], [110.0, 0.6], [130.8, 0.35]], 420.0, 1.0)
}
pub fn bright(k: &mut Kit) -> Buf {
    chord(k, &[[220.0, 0.6], [329.6, 0.55], [493.9, 0.45], [554.4, 0.4], [830.6, 0.25]], 2600.0, 1.2)
}
/// Zwei Töne, die sich reiben
pub fn tense(k: &mut Kit) -> Buf {
    let mut o = chord(k, &[[61.7, 1.0], [87.3, 0.6], [123.5, 0.4], [130.8, 0.4], [185.0, 0.3]], 650.0, 1.4);
    let secs = k.all();
    let (top, slow) = (o.top(), k.drift(secs, 1.4));
    o.lay(0.0, 0.25 * top, times(k.noise(secs).band(2600.0, 6.0), &slow));
    o
}
