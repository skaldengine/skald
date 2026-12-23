//! Bilder und Bewegungen aus Aseprite: aus seiner eigenen Datei oder aus dem JSON neben einem ausgegebenen Bogen.
mod export;
mod file;
mod paint;
mod pieces;

pub use export::parse;
pub use paint::{Painted, open, still};
pub use pieces::pieces;

use crate::{Clip, puppet::Piece};

/// Ein Bogen: wo seine Bilder liegen und welche Bewegungen sie ergeben
pub struct Ase {
    pub cells: Vec<[u32; 4]>,
    /// So weit liegt ein beschnittenes Bild im ganzen
    pub shift: Vec<[f32; 2]>,
    pub size: [f32; 2],
    pub clips: Vec<Clip>,
    /// Statt der Bilder die Teile einer Figur, siehe [`pieces`]
    pub pieces: Vec<Piece>,
}
/// Ein Tag: von, bis, Richtung wie in der Datei: 0 vorwärts, 1 rückwärts, 2 hin und her, 3 her und hin
struct Tag {
    name: String,
    from: u32,
    to: u32,
    way: u8,
    once: bool,
}
/// Ohne Tags ist das Ganze eine Bewegung. `times`: Sekunden je Bild
fn clips(tags: &[Tag], times: &[f32]) -> Vec<Clip> {
    let make = |name: &str, list: Vec<u32>, once: bool| {
        let frames = list.into_iter().map(|f| (f, times[f as usize].max(1e-3))).collect();
        Clip { name: name.into(), frames, once, next: None, events: vec![] }
    };
    if tags.is_empty() {
        return vec![make("all", (0..times.len() as u32).collect(), false)];
    }
    let one = |t: &Tag| {
        let mut list: Vec<u32> = (t.from..=t.to).collect();
        if t.way > 1 && list.len() > 2 {
            list.extend((t.from + 1..t.to).rev());
        }
        match t.way {
            1 => list.reverse(),
            // Rückwärts beginnen: das letzte Bild nach vorn
            3 => list.rotate_left((t.to - t.from) as usize),
            _ => {}
        }
        make(&t.name, list, t.once)
    };
    tags.iter().map(one).collect()
}
