#[allow(dead_code)]
#[path = "../../tests/steps/support.rs"]
pub mod support;
use super::ctx::{Ctx, Me};
use support::{Run, block};

pub fn boxes(name: &str, all: &[([f32; 3], [f32; 3])]) -> Run {
    let all: Vec<_> = all.iter().map(|(at, half)| block(*at, *half)).collect();
    Run::new(&format!("ledge_{name}"), [0.0, 0.0, 9.0], &all)
}
pub fn with(l: &Run, f: impl FnOnce(&Ctx, &Me)) {
    let w = l.g.world.borrow();
    let me = Me::read(w.get(w.find("held").unwrap()).unwrap());
    f(&Ctx::new(&w, &me), &me);
}
