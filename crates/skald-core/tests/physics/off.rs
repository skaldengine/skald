use super::support::Yard;
use glam::Vec3;

const SACK: &str = "[[entity]]\nname = \"folder\"\n[[cloth]]\nname = \"sack\"\nmodel = \"sack\"\npos = [6, 3, 0]\n";

#[test]
fn a_soft_body_in_a_folder_waits_in_the_air_and_does_not_follow() {
    let mut y = Yard::new("sack_off", SACK);
    let points = |y: &Yard| y.g.world.borrow().cloths.list.values().next().unwrap().p.clone();
    let low = |y: &Yard| points(y).iter().map(|p| p.y).fold(f32::MAX, f32::min);
    let folder = {
        let mut w = y.g.world.borrow_mut();
        let (sack, folder) = (w.find("sack").unwrap(), w.find("folder").unwrap());
        w.hang_in_place(sack, Some(folder)).unwrap();
        folder
    };
    let switch = |y: &Yard, on: bool| y.g.world.borrow_mut().activate(folder, on).unwrap();
    y.run(0.1);
    switch(&y, false);
    let there = points(&y);
    y.eval("world:blast{ pos = v3(6, 2.5, 0), power = 900, radius = 4 }");
    y.run(1.0);
    assert!(points(&y) == there, "it moves while it is off");
    y.g.world.borrow_mut().get_mut(folder).unwrap().pos = Vec3::Z * 9.0;
    switch(&y, true);
    y.run(0.3);
    assert!((1.8..2.9).contains(&low(&y)), "it is at {}", low(&y));
    y.run(1.5);
    let lies = points(&y);
    assert!(low(&y) < 0.1 && lies.iter().all(|p| p.z.abs() < 1.5), "it lies at {}", lies[0]);
}
