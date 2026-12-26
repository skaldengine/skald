#[allow(dead_code)]
#[path = "steps/support.rs"]
mod body;
#[allow(dead_code)]
mod support;

use skald_core::script::Game;
use support::{game, puppet, run};

const SCENE: &str = "[canvas]\ngravity = 0
[[entity]]\nname = \"hero\"\nsprite = \"person\"\npos = [0, 0]\nbody = { kind = \"mover\", size = [0.6, 0.4] }
[[entity]]\nname = \"wren\"\nsprite = \"person\"\npos = [0, 1.4]\nparts.use = { text = \"Talk\" }
[[entity]]\nname = \"chest\"\nsprite = \"person\"\npos = [0, -1.2]\nparts.use = { text = \"Open\" }\n";
const PERSON: &str = "image = \"doll\"\ncell = [4, 4]\n[clip.idle]\nframes = \"0\"\n";
const CAST: &str =
    "[Wren]\nname = \"Wren\"\nentity = \"wren\"\npitch = 1.4\n[Hero]\nplayer = true\nentity = \"hero\"\n";
const TALK: &str = "== start\nWren: The lamp went out, and nobody saw who took it.\n+ I will look.\n    -> end\n";

fn play(name: &str, script: &str) -> (Game, skald_core::assets::Assets) {
    let a = game(
        name,
        &[
            ("scenes/s.toml", SCENE),
            ("scripts/s.luau", script),
            ("sprites/person.toml", PERSON),
            ("dialogue/cast.toml", CAST),
            ("dialogue/wren.talk", TALK),
        ],
    );
    puppet::doll(&a);
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (g, a)
}

#[test]
fn a_line_waits_until_it_is_written_and_read() {
    let s = "D, B = require('skald/dialogue'), require('skald/dialogue/box')
        shown = 0
        local build = B.build
        function B.build(l) shown = l.at return build(l) end
        function start() D.start('wren') end
        on('talk_end', function() over = true end)";
    let (mut g, a) = play("role_window", s);
    let is = |g: &mut Game, code: &str| g.eval(&format!("return {code}")).unwrap();
    run(&mut g, &a, 20);
    assert_eq!(is(&mut g, "D.active and #D.choices() == 0"), "true");
    g.eval("D.next()").unwrap();
    run(&mut g, &a, 600);
    assert_eq!(is(&mut g, "D.active and #D.choices() == 0"), "true");
    g.eval("D.next()").unwrap();
    run(&mut g, &a, 4);
    assert_eq!(is(&mut g, "D.choices()[1]"), "I will look.");
    g.eval("D.choose(1)").unwrap();
    run(&mut g, &a, 30);
    assert_eq!(is(&mut g, "over, D.active"), "true false");
}

#[test]
fn whom_the_hero_looks_at_offers_itself() {
    let s = "local hero = require('skald/topdown').new(world:find('hero'))
        used, way = {}, v2(0, 0)
        on('used', function(e) table.insert(used, e.who.name) end)
        function tick(dt) hero:step(dt, { x = way.x, y = way.y }) end";
    let (mut g, a) = play("role_benutzen", s);
    let press = |g: &mut Game| {
        run(g, &a, 2);
        let mut i = support::frame();
        i.set("use");
        g.tick(&a, i, [1920, 1080]).unwrap();
        g.eval("return #used, used[#used]").unwrap()
    };
    assert_eq!(press(&mut g), "1 chest");
    g.eval("way = v2(0, 1)").unwrap();
    assert_eq!(press(&mut g), "2 wren");
    g.eval("way = v2(0, 0) require('skald/who').of(world:find('hero')).still = true").unwrap();
    assert_eq!(press(&mut g), "2 wren");
}

const PAIR: &str = "[camera]\npos = [3, 2, 5]\ntarget = [3, 1, 0]
[[entity]]\nname = \"hero\"\ncharacter = \"man\"\npos = [3, 0, 1.6]
[[entity]]\nname = \"wren\"\ncharacter = \"man\"\npos = [3, 0, 0]\n";
const MAN: &str = "model = \"man\"\nanims = \"a\"\nidle = \"stands\"\nradius = 0.3\nheight = 1.8\n";
const STANDS: &str = "[stands]\nloop = true\nkey = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]\n";

fn first_shot(name: &str, how: &str) -> [f32; 2] {
    let script = format!(
        "local view = require('skald/dialogue/camera')
        function start()
            head = view.head(world:find('wren'))
            require('skald/dialogue').start('wren'{how})
        end"
    );
    let files = [
        ("scenes/s.toml", PAIR),
        ("scripts/s.luau", &script),
        ("characters/man.toml", MAN),
        ("anims/a.toml", STANDS),
        ("dialogue/cast.toml", CAST),
        ("dialogue/wren.talk", TALK),
    ];
    let mut a = game(name, &files);
    let mut m = skald_asset::MeshInfo::default();
    m.bones = body::bones();
    a.models.insert("man".into(), std::sync::Arc::new(m));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    ["cam.pos - v3(3, 2, 5)", "head - v3(3, 1.6, 0)"]
        .map(|way| g.eval(&format!("return vector.magnitude({way})")).unwrap().parse().unwrap())
}
#[test]
fn a_conversation_says_that_it_cuts_in_the_frame_in_which_the_camera_jumps() {
    let talk =
        "== start\nWren: One. #cam:over\nWren: Two. #cam:close\nWren: Three. #cam:wide\nWren: Four. #cam:close\n";
    let files = [
        (
            "scenes/s.toml",
            "[camera]\npos = [0, 2, 9]\ntarget = [0, 1, 0]
        [[entity]]\nname = \"hero\"\npos = [0, 0, 1.6]\n[[entity]]\nname = \"wren\"\n",
        ),
        (
            "scripts/s.luau",
            "D = require('skald/dialogue')\nfunction start() go(function() wait(0.2) D.start('wren') end) end",
        ),
        ("dialogue/cast.toml", CAST),
        ("dialogue/wren.talk", talk),
    ];
    let a = game("role_jump", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    let mut jumps = 0;
    for k in 0..160 {
        let before = g.world.borrow().cam.pos;
        if k % 10 == 9 {
            g.eval("if D.active then D.next() end").unwrap();
        }
        run(&mut g, &a, 1);
        let w = g.world.borrow();
        let far = w.cam.pos.distance(before);
        assert_eq!(w.cut, far > 0.2, "frame {k}: the camera moved by {far} m");
        jumps += w.cut as u32;
    }
    assert_eq!(jumps, 4);
}
#[test]
fn a_conversation_cuts_to_its_first_shot_unless_it_is_told_to_glide() {
    let ([cut, head], [glide, _]) = (first_shot("role_cut", ""), first_shot("role_glide", ", { blend = 2 }"));
    assert!(cut > 1.0 && glide < 0.3, "{cut} {glide}");
    assert!(head < 0.3, "in the first frame the head is {head} m away from where it belongs");
}
