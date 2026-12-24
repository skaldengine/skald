//! Wie weit ein neues Spiel ist. Gerechnet wird auf vielen Threads zugleich, gezählt wird, was fertig ist.
use crate::Kind;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static DONE: AtomicUsize = AtomicUsize::new(0);

/// Ein Modell, eine Oberfläche oder ein Klang ist fertig
pub(crate) fn step() {
    DONE.fetch_add(1, Relaxed);
}
/// Seit dem Start des Programms fertig geworden. Wer einen Balken zeigt, merkt sich den Stand am Anfang
pub fn written() -> usize {
    DONE.load(Relaxed)
}
/// So viele Schritte sind es bei dieser Art
pub fn steps(k: &Kind) -> usize {
    k.models.len() + k.textures.len() + k.sounds.len() + k.stock.len() + k.art.len()
}
