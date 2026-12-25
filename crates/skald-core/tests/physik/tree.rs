use crate::hilfe::Yard;

const SHIP: &str = "[[entity]]\nname = \"held\"\ncharacter = \"mensch\"\npos = [1, 0, 0]\n\n\
                    [[entity]]\nname = \"ship\"\n";

fn aboard(name: &str) -> (Yard, u32) {
    let mut y = Yard::new(name, SHIP);
    y.run(0.2);
    let (held, ship) = {
        let w = y.g.world.borrow();
        (w.find("held").unwrap(), w.find("ship").unwrap())
    };
    y.g.world.borrow_mut().hang_in_place(held, Some(ship)).unwrap();
    (y, held)
}

#[test]
fn a_figure_below_a_parent_walks_by_itself_and_is_taken_along_by_teleport() {
    let (mut y, held) = aboard("figure_aboard");
    y.eval("world:find('ship').pos = v3(5, 0, 0)");
    y.run(0.3);
    let x = y.num("held.pos.x");
    assert!((x - 1.0).abs() < 0.02, "it was dragged to {x}");
    y.eval("world:find('ship'):teleport(v3(20, 0, 3))");
    let (x, z) = (y.num("held.pos.x"), y.num("held.pos.z"));
    assert!((x - 16.0).abs() < 0.02 && (z - 3.0).abs() < 0.02, "it stands at {x} {z}");
    y.run(0.3);
    let (x, height) = (y.num("held.pos.x"), y.num("held.pos.y"));
    assert!((x - 16.0).abs() < 0.05 && height.abs() < 0.05, "it stands at {x}, {height} m high");
    assert!(y.g.world.borrow().tree.parent(held).is_some());
}
#[test]
fn a_figure_that_is_switched_off_neither_falls_nor_stands_in_the_way() {
    let (mut y, held) = aboard("figure_off");
    y.eval("held:fall{ vel = v3(0, 1, 3) }");
    y.run(0.2);
    y.g.world.borrow_mut().activate(held, false).unwrap();
    let at = y.num("held.pos.z");
    y.run(0.5);
    assert_eq!((y.num("held.pos.z"), y.eval("return held.down")), (at, "false".into()));
    y.g.world.borrow_mut().activate(held, true).unwrap();
    y.run(0.5);
    assert_eq!(y.eval("return held.down"), "false");
}
#[test]
fn a_body_that_breaks_gives_its_shapes_back() {
    let scene = "[[entity]]\nname = \"jar\"\nmodel = \"jar\"\npos = [0, 1, 0]\nbreaks = true\nmass = 4\n\
                 collider = { shape = \"box\", size = [0.15, 0.2, 0.15], offset = [0, 0.2, 0] }\n\n\
                 [[entity]]\nname = \"lid\"\npos = [0, 3, 0]\n\
                 collider = { shape = \"box\", size = [0.1, 0.1, 0.1] }\n";
    let mut y = Yard::new("jar_with_lid", scene);
    let (jar, lid) = {
        let w = y.g.world.borrow();
        (w.find("jar").unwrap(), w.find("lid").unwrap())
    };
    y.g.world.borrow_mut().hang_in_place(lid, Some(jar)).unwrap();
    assert_eq!(y.g.world.borrow().phys.core(lid), jar);
    y.eval("world:find('jar'):crumble()");
    assert_eq!(y.eval("return world:find('jar').broken"), "true");
    assert_eq!(y.g.world.borrow().phys.core(lid), lid);
    y.run(0.1);
    y.eval("world:find('jar'):mend()");
    assert_eq!(y.g.world.borrow().phys.core(lid), jar);
}
