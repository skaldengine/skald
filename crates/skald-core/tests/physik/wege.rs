//! Das Netz der Wege springt mit zurück: Wer sich verrechnet und noch einmal rechnet, geht genau dieselben Wege wie
//! jemand, der sich nie verrechnete, und zwar in jedem Bild.
use super::hilfe::Yard;

/// Eine Mauer, an deren rechtem Ende es weitergeht. In diesem Bild verschwindet sie
const FALLS: usize = 20;
const END: usize = 110;

fn yard(name: &str) -> Yard {
    let scene = "[nav]\narea = [-10, -10, 10, 10]\n\
                 [[entity]]\nname = \"held\"\ncharacter = \"mensch\"\npos = [-3, 0, 5]\n\
                 [[entity]]\nname = \"bar\"\npos = [-4, 1, 0]\ncollider = { shape = \"box\", size = [9, 1, 0.2] }\n";
    let mut y = Yard::new(name, scene);
    y.run(0.2);
    y.g.world.borrow_mut().begin_round();
    y.eval("held:go_to(v3(-3, 0, -5), { speed = 4 })");
    y
}
/// Was nach jedem Bild gilt: wo er steht und das wievielte Netz es ist
fn go(y: &mut Yard, frames: std::ops::Range<usize>) -> Vec<String> {
    let one = |t: usize| {
        if t == FALLS {
            y.eval("world:find('bar'):remove()");
        }
        y.run(1.0 / 60.0);
        let at = y.eval("return held.pos.x, held.pos.z");
        let w = y.g.world.borrow();
        format!("{at} {}", w.ai.nav.as_ref().unwrap().nets[0].mesh.version)
    };
    frames.map(one).collect()
}
#[test]
fn whoever_goes_back_walks_the_same_way_again() {
    let first = go(&mut yard("way_once"), 0..END);
    let version = |t: &String| t.split(' ').next_back().unwrap().to_owned();
    let new = first.iter().position(|t| version(t) != version(&first[0])).expect("the mesh never changed");
    assert!(new > FALLS + 12, "the mesh changed {} frames after the wall was gone", new - FALLS);
    let mut y = yard("way_again");
    let mut t = 0;
    let mut all = vec![];
    // Vor dem Verschwinden, solange es ruhig werden muss, während gebaut wird, und kurz bevor es gilt
    for back in [FALLS - 4, FALLS + 5, new - 4, new - 1] {
        all.extend(go(&mut y, t..back));
        t = back;
        let kept = y.g.world.borrow().keep();
        for ahead in [3, 14] {
            let seen = go(&mut y, back..back + ahead);
            assert_eq!(seen, first[back..back + ahead], "before going back to frame {back}");
            y.g.world.borrow_mut().go_back(&kept);
        }
    }
    all.extend(go(&mut y, t..END));
    let wrong = all.iter().zip(&first).position(|(a, b)| a != b);
    assert_eq!((wrong, all.len()), (None, END));
}
#[test]
fn everybody_begins_with_a_finished_mesh() {
    let mut y = yard("way_begin");
    let version = |y: &Yard| y.g.world.borrow().ai.nav.as_ref().unwrap().nets[0].mesh.version;
    let old = version(&y);
    y.eval("world:find('bar'):remove()");
    y.run(1.0 / 60.0);
    assert!(version(&y) == old && y.g.world.borrow().ai.nav.as_ref().unwrap().busy());
    y.g.world.borrow_mut().begin_round();
    assert!(version(&y) > old && !y.g.world.borrow().ai.nav.as_ref().unwrap().busy());
}
