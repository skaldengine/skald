//! Eine Welt aus Quadern mit einem Menschen darin, für die Tests nebenan.
#[allow(dead_code)]
#[path = "../../tests/laufen/hilfe.rs"]
pub mod hilfe;
use super::ctx::{Ctx, Me};
use hilfe::{Lauf, quader};

/// Quader als Mitte und halbe Kanten
pub fn boxes(name: &str, all: &[([f32; 3], [f32; 3])]) -> Lauf {
    let all: Vec<_> = all.iter().map(|(at, half)| quader(*at, *half)).collect();
    Lauf::new(&format!("kante_{name}"), [0.0, 0.0, 9.0], &all)
}
pub fn with(l: &Lauf, f: impl FnOnce(&Ctx, &Me)) {
    let w = l.g.world.borrow();
    let me = Me::read(w.get(w.find("held").unwrap()).unwrap());
    f(&Ctx::new(&w, &me), &me);
}
