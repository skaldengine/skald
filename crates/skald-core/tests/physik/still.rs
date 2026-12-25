use super::hilfe::Yard;
use glam::Vec3;
use skald_core::assets::Height;
use std::sync::Arc;

#[test]
fn nothing_moves_while_time_stands_still() {
    let jar = "[[entity]]\nname = \"box\"\npos = [0, 6, 0]\nmass = 3\n\
               collider = { shape = \"box\", size = [0.2, 0.2, 0.2] }\n";
    let mut y = Yard::new("still", jar);
    y.run(0.3);
    y.eval("time.scale = 0");
    y.run(1.0 / 60.0);
    let place = |y: &Yard| {
        let w = y.g.world.borrow();
        w.get(w.find("box").unwrap()).unwrap().pos
    };
    let before = place(&y);
    y.run(10.0);
    assert_eq!(place(&y), before, "it falls although the game is paused");
    y.eval("world:find('floor').pos = v3(0, 2, 0)");
    y.run(2.0 / 60.0);
    let down = |y: &Yard| y.g.world.borrow().phys.ray(Vec3::new(5.0, 9.0, 0.0), Vec3::NEG_Y, 20.0, None).unwrap().dist;
    assert!((down(&y) - 6.0).abs() < 1e-3, "the floor was moved in the pause and is not there: {}", down(&y));
    y.eval("time.scale = 1");
    y.run(0.3);
    assert!(place(&y).y < before.y - 0.4, "it does not fall on: {before} and {}", place(&y));
}
#[test]
fn a_shot_through_a_wall_hits_the_ground_behind_it() {
    let wall = "[[entity]]\nname = \"plank\"\npos = [0, 1, -2]\n\
                collider = { shape = \"box\", size = [1, 1, 0.01], material = \"wood\" }\n";
    let mut y = Yard::new("behind", wall);
    y.eval("world:find('floor'):remove()");
    y.run(0.1);
    y.g.world.borrow_mut().height = Some(Arc::new(Height::flat().clone()));
    y.eval("hits = world:shoot{ from = v3(0, 1.6, 0), dir = v3(0, -1.6, -6), range = 60, pierce = 1 }");
    assert_eq!(y.eval("return #hits, hits[1].entity.name, hits[2].entity == nil"), "2 plank true");
    let far = y.num("hits[2].dist");
    assert!((far - 6.21).abs() < 0.05, "the ground is {far} m away");
}
#[test]
fn a_giant_flies_as_far_as_his_weight_allows() {
    let scene = "[[entity]]\nname = \"small\"\ncharacter = \"mensch\"\npos = [0, 0, -8]\n\
                 [[entity]]\nname = \"big\"\ncharacter = \"mensch\"\npos = [0, 0, 8]\nscale = 2\n";
    let mut y = Yard::new("giant", scene);
    y.run(0.3);
    y.eval("world:find('small'):fall{ impulse = v3(200, 0, 0) }");
    y.eval("world:find('big'):fall{ impulse = v3(1600, 0, 0) }");
    y.run(0.4);
    let (small, big) = (y.num("world:find('small'):bone('chest').x"), y.num("world:find('big'):bone('chest').x"));
    assert!(small > 0.1, "the small one stays where it is: {small}");
    assert!(big < small * 2.0, "eight times the push on eight times the weight: {small} m and {big} m");
}
