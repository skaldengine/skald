//! Zurückspringen und noch einmal rechnen, wie es ein Netzspiel tut.
use super::hilfe::Yard;

#[test]
fn a_wall_that_was_put_back_breaks_the_same_way_again() {
    let wall = "[[entity]]\nname = \"wall\"\nmodel = \"wall\"\ncollider = { shape = \"box\", size = [2, 1, 0.15], \
                offset = [0, 1, 0] }\n";
    let mut y = Yard::new("back", wall);
    y.run(0.2);
    let (matter, rng, time) = {
        let w = y.g.world.borrow();
        (w.keep_matter(), w.rng.clone(), w.time)
    };
    let mut once = || {
        y.eval("world:blast{ pos = v3(0, 1, 1), power = 9000, radius = 4 }");
        y.run(1.5);
        let mut w = y.g.world.borrow_mut();
        let all: Vec<String> = w.wrecks.list.values().map(|x| format!("{:?}", x.places())).collect();
        w.back_matter(&matter);
        assert!(w.wrecks.list.is_empty(), "the pieces are still there");
        (w.rng, w.time) = (rng.clone(), time);
        all
    };
    let first = once();
    assert!(!first.is_empty());
    assert!(first == once(), "it breaks differently the second time");
}
