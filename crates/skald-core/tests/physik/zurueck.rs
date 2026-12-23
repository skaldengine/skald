//! Zurückspringen und noch einmal rechnen, wie es ein Netzspiel tut.
use super::hilfe::Yard;

#[test]
fn a_wall_that_was_put_back_breaks_the_same_way_again() {
    let wall = "[[entity]]\nname = \"wall\"\nmodel = \"wall\"\ncollider = { shape = \"box\", size = [2, 1, 0.15], \
                offset = [0, 1, 0] }\n";
    let mut y = Yard::new("back", wall);
    y.run(0.2);
    y.g.world.borrow_mut().begin_round();
    let kept = y.g.world.borrow().keep();
    let mut once = || {
        y.eval("world:blast{ pos = v3(0, 1, 1), power = 9000, radius = 4 }");
        y.run(1.5);
        let mut w = y.g.world.borrow_mut();
        let all: Vec<String> = w.wrecks.list.values().map(|x| format!("{:?}", x.places())).collect();
        w.go_back(&kept);
        assert!(w.wrecks.list.is_empty(), "the pieces are still there");
        assert!(w.entities.iter().all(|e| e.body.as_ref().is_none_or(|b| b.on)), "the wall is still broken");
        all
    };
    let first = once();
    assert!(!first.is_empty());
    assert!(first == once(), "it breaks differently the second time");
}
/// Lage von allem, was sich bewegen kann, auf das letzte Bit
fn all(y: &Yard) -> String {
    let w = y.g.world.borrow();
    let things: Vec<_> = w.entities.iter().map(|e| (e.id, e.pos, e.rot)).collect();
    let bones: Vec<_> = w.entities.iter().filter_map(|e| Some(e.char.as_ref()?.anim.global.clone())).collect();
    let stones: Vec<_> = w.wrecks.list.iter().map(|(k, x)| (*k, x.places())).collect();
    let soft: Vec<_> = w.cloths.list.values().map(|c| c.p.clone()).collect();
    format!("{things:?}\n{bones:?}\n{stones:?}\n{soft:?}")
}
fn same(a: &str, b: &str, what: &str) {
    if let Some(k) = a.lines().zip(b.lines()).position(|(a, b)| a != b) {
        panic!("{} {what}", ["things", "bones", "stones", "soft bodies"][k]);
    }
}
#[test]
fn everything_loose_can_go_back_in_the_middle_of_a_fall() {
    // Eine Mauer bricht, eine Lampe reißt mit, ein Mensch liegt, ein Sack wird gestaucht, ein Wagen rollt
    let wheel = |x: f32, z: f32| format!("{{ at = [{x}, 0.1, {z}], radius = 0.35 }}");
    let scene = format!(
        "[[entity]]\nname = \"held\"\ncharacter = \"mensch\"\npos = [1, 0, 2]\n\
         [[entity]]\nname = \"wall\"\nmodel = \"wall\"\n\
         collider = {{ shape = \"box\", size = [2, 1, 0.15], offset = [0, 1, 0] }}\n\
         [[entity]]\nname = \"ball\"\npos = [0, 1.2, 4]\nmass = 60\n\
         collider = {{ shape = \"sphere\", size = [0.18], fast = true }}\n\
         [[entity]]\nname = \"lamp\"\npos = [-1, 1.2, 0.6]\nmass = 4\n\
         collider = {{ shape = \"sphere\", size = [0.12] }}\n\
         [[joint]]\nname = \"hook\"\nkind = \"rope\"\na = \"lamp\"\nb = \"wall\"\nto = [-1, 1.8, 0.2]\nlength = 0.7\n\
         [[cloth]]\nname = \"sack\"\nmodel = \"sack\"\npos = [0.4, 0.5, -0.8]\n\
         [[entity]]\nname = \"cart\"\npos = [6, 0.4, 0]\nmass = 200\n\
         collider = {{ shape = \"box\", size = [0.5, 0.2, 0.9], offset = [0, 0.3, 0] }}\n\
         [[vehicle]]\nname = \"cart\"\nbody = \"cart\"\npower = 900\nwheel = [{}, {}, {}, {}]\n",
        wheel(-0.6, -0.7),
        wheel(0.6, -0.7),
        wheel(-0.6, 0.7),
        wheel(0.6, 0.7)
    );
    let mut y = Yard::new("middle", &scene);
    y.g.world.borrow_mut().begin_round();
    y.eval(
        "world:find('ball').speed = v3(0, 2, -40); held:fall{ vel = v3(0, 1, -2) }; world:vehicle('cart').drive = 1",
    );
    y.run(0.3);
    let (kept, before) = (y.g.world.borrow().keep(), all(&y));
    assert!(!y.g.world.borrow().wrecks.list.is_empty() && !y.g.world.borrow().cloths.list.is_empty());
    y.run(1.5);
    let first = all(&y);
    assert!(first != before);
    for _ in 0..2 {
        y.g.world.borrow_mut().go_back(&kept);
        same(&all(&y), &before, "are not back in their place");
        y.run(1.5);
        same(&all(&y), &first, "go on differently");
    }
}
#[test]
fn cars_go_back_with_everything_they_were_doing() {
    // Einer fährt in eine Mauer aus losen Kisten, einer schleudert hinter ihm her
    let scene = "[[entity]]\nname = \"one\"\ncar = \"gt\"\npos = [0, 0.05, 20]\n\
                 [[entity]]\nname = \"two\"\ncar = \"rally\"\npos = [2.4, 0.05, 24]\n\
                 [[entity]]\nname = \"box\"\npos = [0.3, 0.6, -2]\nmass = 80\n\
                 collider = { shape = \"box\", size = [0.6, 0.6, 0.6] }\n\
                 [[entity]]\nname = \"rock\"\npos = [-0.4, 0.5, -6]\n\
                 collider = { shape = \"box\", size = [1.5, 0.5, 0.5] }\n";
    let mut y = Yard::new("cars", scene);
    y.g.world.borrow_mut().begin_round();
    y.eval(
        "local a, b = world:find('one').car, world:find('two').car\n\
         a:place(v3(0, 0.05, 20), 0, 25); b:place(v3(2.4, 0.05, 24), 0, 22)\n\
         a.throttle = 1; b.steer = -1; b.handbrake = 1",
    );
    y.run(0.4);
    // Reifen, Motor, Gang, Schrammen, Schäden: alles, was ein Auto über sich weiß
    let cars = |y: &Yard| {
        let w = y.g.world.borrow();
        let g = w.garage.as_ref().unwrap();
        let of = |v: &skald_core::cars::Vehicle| format!("{:?} {:?} {:?} {}", v.car.s, v.scars, v.parts, v.damage);
        g.cars.values().map(of).collect::<Vec<_>>()
    };
    let (kept, before) = (y.g.world.borrow().keep(), (all(&y), cars(&y)));
    y.run(1.5);
    let first = (all(&y), cars(&y));
    assert!(y.g.world.borrow().garage.as_ref().unwrap().cars.values().any(|v| v.damage > 0.0), "nothing was hit");
    for _ in 0..2 {
        y.g.world.borrow_mut().go_back(&kept);
        same(&all(&y), &before.0, "are not back in their place");
        assert!(cars(&y) == before.1, "the cars do not remember what they were doing");
        y.run(1.5);
        same(&all(&y), &first.0, "go on differently");
        assert!(cars(&y) == first.1, "the cars go on differently");
    }
}
#[test]
fn fixed_things_ropes_and_what_stands_on_them_come_back() {
    // Ein Pfeiler trägt einen Balken mit `falls`, daran hängt an einer Kette eine Lampe
    let part = |name: &str, at: &str, size: &str, more: &str| {
        format!("[[entity]]\nname = \"{name}\"\npos = {at}\n{more}collider = {{ shape = \"box\", size = {size} }}\n")
    };
    let scene = [
        part("post", "[0, 1, 0]", "[0.3, 1, 0.3]", ""),
        part("beam", "[0, 2.1, 0]", "[1, 0.1, 0.2]", "falls = 30\n"),
        part("lamp", "[3, 1, 0]", "[0.1, 0.1, 0.1]", "mass = 3\n"),
        "[[rope]]\nname = \"chain\"\na = \"\"\nb = \"lamp\"\nfrom = [3, 3, 0]\nto = [0, 0.1, 0]\n".into(),
    ]
    .concat();
    let mut y = Yard::new("fixed", &scene);
    y.run(0.5);
    y.g.world.borrow_mut().begin_round();
    y.run(0.1);
    let (kept, before) = (y.g.world.borrow().keep(), all(&y));
    let mut once = || {
        y.eval("world:find('post'):remove(); world:slash(v3(2.5, 2, 0), v3(3.5, 2, 0), 0.1)");
        y.run(0.8);
        let after = all(&y);
        y.g.world.borrow_mut().go_back(&kept);
        same(&all(&y), &before, "are not back in their place");
        // Der Pfeiler ist wieder fest
        assert!(y.num("world:ray(v3(-3, 1, 0), v3(1, 0, 0), 9).dist") < 2.8, "the post is air");
        after
    };
    let first = once();
    assert!(first != before, "nothing happened");
    same(&once(), &first, "go on differently");
}
