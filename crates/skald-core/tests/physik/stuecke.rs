//! Was ein Skript noch an einem Ding ändert, das schon Risse hat, in Stücken liegt oder Stoff trägt
use super::hilfe::Yard;

const WALL: &str = "[[entity]]\nname = \"wall\"\nmodel = \"wall\"\ncollider = { shape = \"box\", \
                    size = [2, 1, 0.15], offset = [0, 1, 0] }\n";

#[test]
fn a_collider_that_comes_back_does_not_stand_whole_in_the_rubble() {
    let mut y = Yard::new("rubble", WALL);
    y.run(0.1);
    let stops = |y: &mut Yard| y.eval("return world:ray(v3(0, 1.85, 3), v3(0, 0, -1), 6) ~= nil");
    assert_eq!(stops(&mut y), "true");
    y.eval("world:find('wall'):crumble()");
    y.run(3.0);
    assert_eq!(stops(&mut y), "false", "the rubble is as high as the wall was");
    // So schließt sich auch eine Tür, die jemand eingeschlagen hat
    y.eval("local w = world:find('wall') w:collider(false) w:collider(true)");
    y.run(0.1);
    assert_eq!(stops(&mut y), "false", "nobody sees what is in the way");
    y.eval("world:find('wall'):mend()");
    y.run(0.1);
    assert_eq!(stops(&mut y), "true");
}
#[test]
fn another_model_does_not_take_over_the_cracks() {
    let mut y = Yard::new("other_model", WALL);
    y.run(0.1);
    let hits = "for k = 1, 60 do world:find('wall'):smash(v3(0, 1, 0.15), v3(0, 0, -4 * k), 0.3) wait(0.02)\n\
                if log.crack > 0 then return end end";
    y.eval(&format!("go(function() {hits} end)"));
    y.run(1.6);
    let hurt = |y: &Yard| {
        let w = y.g.world.borrow();
        w.wrecks.marked().count()
    };
    assert_eq!(hurt(&y), 1);
    y.eval("local w = world:find('wall') w.model = w.model");
    assert_eq!(hurt(&y), 1, "it is still the same");
    y.eval("world:find('wall').model = 'tower'");
    assert_eq!(hurt(&y), 0);
}
#[test]
fn a_cape_goes_with_the_model_it_belongs_to() {
    let scene = "[[entity]]\nname = \"held\"\ncharacter = \"mensch\"\n\
                 [[cloth]]\nname = \"sack\"\nmodel = \"sack\"\npos = [6, 0.8, 0]\n";
    let mut y = Yard::new("cape", scene);
    {
        // Der Mensch trägt den Stoff des Sacks
        let mut w = y.g.world.borrow_mut();
        let weave = w.cloths.kinds["sack"].clone();
        w.cloths.kinds.insert("mensch".into(), weave);
    }
    let mut worn = |code: &str| {
        y.eval(code);
        y.run(0.1);
        let w = y.g.world.borrow();
        w.cloths.list.len() - 1
    };
    assert_eq!(worn("held.scale = 1"), 1);
    assert_eq!(worn("held.model = 'mensch_kahl'"), 0, "the cape of the other model hangs on the wrong vertices");
    assert_eq!(worn("held.model = 'mensch'"), 1);
}
