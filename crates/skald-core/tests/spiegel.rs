#[allow(dead_code)]
mod hilfe;
#[allow(dead_code)]
#[path = "laufen/hilfe.rs"]
mod leib;

use hilfe::{game, run};
use skald_asset::MeshInfo;
use skald_core::{assets::Assets, script::Game};
use std::sync::Arc;

const SCENE: &str = r#"
[[entity]]
name = "hero"
character = "mensch"
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [4, 0.5, 4] }
"#;
const WHO: &str = "model = \"mensch\"\nanims = \"a\"\nidle = \"steht\"\nradius = 0.3\nheight = 1.8\n";
const CLIPS: &str = r#"
[steht]
loop = true
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]
[reach]
key = [{ t = 0, hand_r = [0.5, 0.1, -0.3], hand_l = [-0.1, -0.4, -0.1] }, { t = 2 }]
event = [{ t = 0.5, name = "half" }]
"#;

fn stage(name: &str) -> (Game, Assets) {
    let script = "heard = 0\non(\"anim\", function() heard += 1 end)";
    let files = [
        ("scenes/s.toml", SCENE),
        ("scripts/s.luau", script),
        ("characters/mensch.toml", WHO),
        ("anims/a.toml", CLIPS),
    ];
    let mut a = game(name, &files);
    let mut m = MeshInfo::default();
    m.bones = leib::bones();
    a.models.insert("mensch".into(), Arc::new(m));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("hero = world:find('hero')").unwrap();
    run(&mut g, &a, 2);
    (g, a)
}

fn hands(g: &mut Game) -> [f32; 4] {
    let code =
        "local r, l = hero:bone('hand_r') - hero.pos, hero:bone('hand_l') - hero.pos return `{r.x} {r.y} {l.x} {l.y}`";
    let all = g.eval(code).unwrap();
    let mut n = all.split(' ').map(|n| n.parse().unwrap());
    std::array::from_fn(|_| n.next().unwrap())
}

#[test]
fn a_mirrored_figure_does_with_the_left_what_it_did_with_the_right() {
    let (mut g, a) = stage("spiegel");
    g.eval("hero:play('reach', { hold = true, fade = 0 })").unwrap();
    run(&mut g, &a, 60);
    let [rx, ry, lx, ly] = hands(&mut g);
    assert!(ry - ly > 0.2, "{ry} {ly}");
    g.eval("hero.mirrored = true").unwrap();
    run(&mut g, &a, 60);
    let [mrx, mry, mlx, mly] = hands(&mut g);
    let off = [(rx, -mlx), (ry, mly), (lx, -mrx), (ly, mry)];
    assert!(off.iter().all(|(a, b)| (a - b).abs() < 0.08), "{off:?}");
    assert_eq!(g.eval("return hero.mirrored").unwrap(), "true");
}

#[test]
fn a_clip_follows_a_count_of_the_script() {
    let (mut g, a) = stage("spiegel_zeit");
    g.eval("hero:play('reach', { hold = true, speed = 0 })").unwrap();
    g.eval("hero.clip_time = 1.25").unwrap();
    run(&mut g, &a, 5);
    assert_eq!(g.eval("return hero.clip_time, heard").unwrap(), "1.25 0");
    assert_eq!(g.eval("hero.clip_time = 99 return hero.clip_time").unwrap(), "2");
    assert_eq!(g.eval("hero.clip_time = 0 / 0 return hero.clip_time").unwrap(), "0");
}
