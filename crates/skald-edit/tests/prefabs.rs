//! Aus einer Auswahl wird ein Prefab und wieder zurück, und die Welt bleibt dieselbe.
mod hilfe;

use hilfe::{Place, world};
use skald_edit::{Project, json};

const SCENE: &str = "[[entity]]
name = \"boden\"
model = \"tal\"

[[entity]]
name = \"haus\"
model = \"haus\"
pos = [10, 1, 4]
rot = [90, 0, 0]

[[entity]]
name = \"lampe\"
model = \"lampe\"
pos = [12, 3, 6]
ground = true
light = { power = 3 }

[[place]]
model = \"zaun\"
rows = \"\"\"
8 1 2 45
8 1 6 45 0 0 2
\"\"\"

[[light]]
pos = [10, 5, 4]

[[scatter]]
models = [\"gras\"]
count = 5
center = [10, 4]
avoid = [[10, 4, 2]]
";

#[test]
fn a_selection_becomes_a_prefab_and_back() {
    let g = Place::new("prefab", &[("scenes/s.toml", SCENE)]);
    let mut p = Project::new(g.game());
    p.open_scene("s").unwrap();
    let before = world(&g.assets(), "s");
    let ids: Vec<_> = p.things("scenes/s.toml").into_iter().skip(2).collect();
    let i = p.make_prefab(&ids, "hof", None).unwrap();
    assert_eq!(p.get(i, "pos"), Some(json!([10, 1, 4])));
    p.save().unwrap();
    assert_eq!(world(&g.assets(), "s"), before);
    assert!(g.read("prefabs/hof.toml").contains("name = \"haus\"\nmodel = \"haus\"\nrot = [90, 0, 0]"));

    // Ein Exemplar anders als das andere
    let two = p.duplicate(&[i.into()]).unwrap()[0].thing;
    p.set(two, "pos", json!([100, 0, 0])).unwrap();
    p.set(two, "rot", json!([90, 0, 0])).unwrap();
    p.set(two, "scale", json!(2)).unwrap();
    p.set(two, "name", json!("b")).unwrap();
    p.set_part(two, "lampe", "light.power", json!(9)).unwrap();
    p.set(two, "without", json!(["haus"])).unwrap();
    let a = g.assets();
    p.publish(&a);
    let s = skald_core::scene::SceneDesc::load(&a, "s").unwrap();
    let e = |n: &str| s.entity.iter().find(|e| e.name == n);
    assert!(e("b/haus").is_none() && e("haus").is_some());
    let lamp = e("b/lampe").unwrap();
    assert_eq!(
        (lamp.light.as_ref().unwrap().power, e("lampe").unwrap().light.as_ref().unwrap().power),
        (Some(9.0), Some(3.0))
    );
    // (2, 2, 2) im Prefab, doppelt so groß und um 90 Grad gedreht
    assert!(lamp.pos.distance(glam::Vec3::new(104.0, 4.0, -4.0)) < 1e-4, "{}", lamp.pos);
    // Ein Klick findet das Exemplar und das Teil
    let o = lamp.origin.as_ref().unwrap();
    assert_eq!(p.resolve(o.root(), None).unwrap().thing, two);
    let part = p.resolve(o, None).unwrap().thing;
    assert_eq!(p.info(part).unwrap().file, "prefabs/hof.toml");
    assert_eq!(p.part_name(part).unwrap(), "lampe");

    // Aufgelöst steht dasselbe da
    let whole = world(&a, "s");
    p.unpack(two).unwrap();
    p.unpack(i).unwrap();
    p.publish(&a);
    assert_eq!(world(&a, "s").len(), whole.len());
    p.reset_part(i, "lampe", None).unwrap_err();
    while p.undo().is_some() {}
    p.publish(&a);
    assert_eq!(world(&a, "s"), before);
}
#[test]
fn a_large_map_has_its_own_file() {
    let map = "[[map]]\ntiles = \"stone\"\nrows = \"##\"\n";
    let two = format!("{map}layer = \"nowhere\"\n");
    let files = [
        ("scenes/s.toml", "[canvas]\nheight = 10\n[[map]]\ntiles = \"grass\"\nrows = \"#\"\n"),
        ("scenes/s/cave.toml", map),
        ("scenes/s/pond.toml", "[[pool]]\narea = [0, 0, 4, 2]\n[[entity]]\nname = \"a\"\n"),
        ("scenes/deep.toml", "[env]\nfog = 1\n"),
        ("scenes/deep/cave.toml", map),
        ("scenes/bad.toml", "[canvas]\n"),
        ("scenes/bad/cave.toml", &two),
    ];
    let g = Place::new("karten", &files);
    let a = g.assets();
    let s = skald_core::scene::SceneDesc::load(&a, "s").unwrap();
    let f = s.flat.unwrap();
    assert_eq!(f.maps.iter().map(|m| m.tiles.as_str()).collect::<Vec<_>>(), ["grass", "stone"]);
    assert_eq!((f.pools.len(), s.entity.len()), (1, 1));
    let bad = |s: &str| format!("{:#}", skald_core::scene::SceneDesc::load(&a, s).unwrap_err());
    // Ohne [canvas] gibt es keine Karten
    assert!(bad("deep").contains("scenes/deep/cave.toml:1: 'map' belongs into"), "{}", bad("deep"));
    assert!(bad("bad").contains("scenes/bad/cave.toml") && bad("bad").contains("nowhere"), "{}", bad("bad"));
}
#[test]
fn prefabs_hold_prefabs() {
    let files = [
        ("scenes/s.toml", "[[prefab]]\nprefab = \"hof\"\npos = [10, 0, 0]\nset.eck.set.ofen.glow = 4\n"),
        ("prefabs/hof.toml", "[[prefab]]\nname = \"eck\"\nprefab = \"ecke\"\npos = [1, 0, 0]\n"),
        ("prefabs/ecke.toml", "[[entity]]\nname = \"ofen\"\nmodel = \"ofen\"\npos = [0, 2, 0]\n"),
        ("prefabs/kreis.toml", "[[prefab]]\nprefab = \"kreis\"\n"),
        ("scenes/k.toml", "[[prefab]]\nprefab = \"kreis\"\n"),
        ("scenes/f.toml", "[[prefab]]\nprefab = \"ecke\"\nset.herd.glow = 1\n"),
        ("scenes/t.toml", "[env]\nfog = 1\n[[entity]]\nmodle = \"x\"\n"),
        ("scenes/u.toml", ""),
        ("scenes/u/a.toml", "[[light]]\n\n[env]\nfog = 1\n"),
    ];
    let g = Place::new("verschachtelt", &files);
    let a = g.assets();
    let s = skald_core::scene::SceneDesc::load(&a, "s").unwrap();
    let e = &s.entity[0];
    assert_eq!((e.name.as_str(), e.glow, e.pos.to_array()), ("eck/ofen", 4.0, [11.0, 2.0, 0.0]));
    let o = e.origin.as_ref().unwrap();
    assert_eq!((o.to_string(), o.root().to_string()), ("prefabs/ecke.toml:1".into(), "scenes/s.toml:1".into()));
    let bad = |s: &str| format!("{:#}", skald_core::scene::SceneDesc::load(&a, s).unwrap_err());
    assert!(bad("k").contains("contains itself: kreis → kreis"), "{}", bad("k"));
    assert!(bad("f").contains("'herd' does not exist in prefabs/ecke.toml"), "{}", bad("f"));
    assert!(bad("t").contains("scenes/t.toml") && bad("t").contains("line 4"), "{}", bad("t"));
    assert!(bad("u").contains("scenes/u/a.toml:3: 'env' belongs into scenes/u.toml"), "{}", bad("u"));
    let mut p = Project::new(g.game());
    p.open_scene("s").unwrap();
    assert_eq!(p.files().count(), 3);

    // Vom Exemplar über das innere Prefab bis zum Ofen
    let i = p.things("scenes/s.toml").into_iter().find(|t| p.get(*t, "prefab").is_some()).unwrap();
    let corner = p.parts(i)[0];
    let chain = [corner, p.parts(corner)[0]];
    assert_eq!(p.part_path(&chain, "glow").as_deref(), Some("set.eck.set.ofen.glow"));
    assert_eq!(p.part_value(&chain, "pos"), Some(json!([0, 2, 0])));
    // Was ein Prefab dazwischen sagt, geht vor
    p.set(corner, "set.ofen.glow", json!(2)).unwrap();
    assert_eq!(p.part_value(&chain, "glow"), Some(json!(2)));
    p.leave_out(i, &chain, true).unwrap();
    assert!(p.part_left_out(i, &chain) && !p.part_left_out(i, &chain[..1]));
    p.publish(&a);
    assert!(skald_core::scene::SceneDesc::load(&a, "s").unwrap().entity.is_empty());
    p.leave_out(i, &chain, false).unwrap();
    p.publish(&a);
    let s = skald_core::scene::SceneDesc::load(&a, "s").unwrap();
    assert_eq!((s.entity.len(), s.entity[0].glow), (1, 4.0));
}
#[test]
fn everything_in_a_prefab_moves_like_in_the_engine() {
    let t = "[[entity]]
name = \"tor\"
model = \"tor\"
pos = [2, 0, 1]
light = { kind = \"spot\", target = [5, 0, 1] }
rope = { end = [2, 4, 1] }

[[mist]]
pos = [1, 0, 2]
rot = [10, 20, 0]

[[water]]
pos = [3, 0, 1]
size = [4, 2]
top = 2
fill = [[4, 0, 1]]
sim = { center = [3, 1], size = [2, 1] }
swell = { height = 0.5, dir = 10 }
springs = [{ pos = [2, 0, 1], vel = [1, 0, 0], rate = 1 }]

[[light]]
kind = \"spot\"
pos = [2, 3, 1]
dir = [1, -1, 0]

[[decal]]
material = \"moos\"
pos = [2, 0, 3]
spin = 20

[[rope]]
model = \"glied\"
from = [0, 3, 0]
b = \"tor\"
to = [0, 2, 0]

[[volume]]
pos = [1, 1, 1]
size = [2, 1, 2]
wind = [3, 0, 0]
";
    let g = Place::new("prefab_alles", &[("scenes/s.toml", t)]);
    let mut p = Project::new(g.game());
    p.open_scene("s").unwrap();
    let ids: Vec<_> = p.things("scenes/s.toml").into_iter().skip(1).collect();
    let i = p.make_prefab(&ids, "tor", None).unwrap();
    p.set(i, "rot", json!([90, 0, 0])).unwrap();
    p.set(i, "scale", json!(2)).unwrap();
    let a = g.assets();
    let look = |p: &mut Project| {
        p.publish(&a);
        let s = skald_core::scene::SceneDesc::load(&a, "s").unwrap();
        let (l, d, r, v) = (&s.light[0], &s.decal[0], &s.rope[0], &s.volume[0]);
        let mut all = vec![s.entity[0].pos, l.pos, l.dir, d.pos, d.dir, d.size, r.from, r.to, v.pos];
        all.push(glam::Vec3::new(d.spin, r.scale, v.size[0]));
        let (e, m, w) = (&s.entity[0], &s.mist[0], &s.water[0]);
        all.extend([e.light.as_ref().unwrap().target.unwrap(), e.rope.as_ref().unwrap().end.unwrap(), v.wind]);
        all.extend([m.pos, m.rot.into(), m.size, w.pos, w.fill[0], w.springs[0].pos, w.springs[0].vel]);
        let (sim, dir) = (w.sim.as_ref().unwrap(), w.swell.unwrap().dir);
        let flat = [w.size, sim.center.unwrap(), sim.size.unwrap(), [w.top.unwrap(), dir], [w.springs[0].radius, 0.0]];
        all.extend(flat.map(|[x, y]| glam::Vec3::new(x, y, 0.0)));
        all
    };
    let whole = look(&mut p);
    p.unpack(i).unwrap();
    let apart = look(&mut p);
    assert!(whole.iter().zip(&apart).all(|(a, b)| a.distance(*b) < 0.01), "{whole:?}\n{apart:?}");
}
#[test]
fn a_prefab_of_pictures_keeps_places_and_angles() {
    let t = "[[entity]]\nsprite = \"a\"\npos = [4, 2]\n\n[[entity]]\nsprite = \"b\"\npos = [6, 3]\nrot = 30\n";
    let g = Place::new("prefab_flach", &[("scenes/s.toml", t)]);
    let mut p = Project::new(g.game());
    p.open_scene("s").unwrap();
    let ids: Vec<_> = p.things("scenes/s.toml").into_iter().skip(1).collect();
    let i = p.make_prefab(&ids, "paar", None).unwrap();
    p.set(i, "rot", json!(90)).unwrap();
    let new = p.unpack(i).unwrap();
    let of = |k: &str| new.iter().map(|n| p.get(*n, k)).collect::<Vec<_>>();
    assert_eq!(of("pos"), [Some(json!([5, 1])), Some(json!([4, 3]))]);
    assert_eq!(of("rot")[1], Some(json!(120)));
}
