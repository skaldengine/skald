#[allow(dead_code)]
mod support;

use skald_core::script::Game;
use support::{game, run};

const SCRIPT: &str = r#"
    local track = world:track()
    local function under(p)
        return world:ray(v3(p.x, 150, p.z), v3(0, -1, 0), 300).pos.y
    end
    function worst(across)
        local ground, place, step, last = 0, 0, 0, nil
        for s = 0, track.length - 1, 0.5 do
            for _, side in { -1, 0, 1 } do
                local p = world:track_at(s, side * across)
                ground = math.max(ground, math.abs(world:ground(p.x, p.z) - under(p)))
                place = math.max(place, math.abs(p.y - under(p)))
                if side == 0 then
                    step = math.max(step, math.abs(p.y - (last or p).y))
                    last = p
                end
            end
        end
        return ground, place, step
    end
    function stands()
        local most = 0
        for k = 0, 40 do
            local p = world:track_at(k * track.length / 41, 2)
            local e = world:spawn({ name = "post" .. k, pos = v3(p.x, 0.5, p.z), ground = true })
            most = math.max(most, math.abs(e.pos.y - 0.5 - under(p)))
        end
        return most
    end
"#;

fn climbing() -> String {
    let point = |k: usize| {
        let a = k as f32 / 64.0 * std::f32::consts::TAU;
        format!("{} {} {}\n", 150.0 * a.cos(), 90.0 * a.sin(), 9.0 + 6.0 * (a * 2.0).sin())
    };
    format!(
        "width = 12\nshoulder = 5\ncolumns = \"x z y\"\npoints = \"\"\"\n{}\"\"\"\n",
        (0..64).map(point).collect::<String>()
    )
}
fn numbers(g: &mut Game, code: &str) -> Vec<f32> {
    g.eval(code).unwrap().split_whitespace().map(|n| n.parse().unwrap()).collect()
}
#[test]
fn every_height_of_a_climbing_track_is_the_one_a_ray_finds() {
    let files =
        [("scenes/s.toml", "track = \"hill\"\n"), ("scripts/s.luau", SCRIPT), ("tracks/hill.toml", &climbing())];
    let a = game("heights_track", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    for across in [2.0, 5.5, 9.0] {
        let [ground, place, step] = numbers(&mut g, &format!("return worst({across})"))[..] else { panic!() };
        assert!(ground < 0.04 && place < 0.04 && step < 0.08, "{across}: {ground} {place} {step}");
    }
    let stands = numbers(&mut g, "return stands()")[0];
    assert!(stands < 0.04, "{stands}");
}

#[test]
fn a_track_that_follows_a_land_lies_on_the_land() {
    let land = "size = 512\ngrid = 2\ncell = 0.25\nseed = 3\nbase = 20\n\
                [[layer]]\nkind = \"hills\"\nheight = 24\nsize = 180\n\
                [[spline]]\nname = \"lane\"\nkind = \"road\"\nwidth = 10\nsurface = \"asphalt\"\n\
                rows = \"\"\"\n-180 -120\n-60 -150\n60 -90\n150 0\n90 120\n-40 160\n\"\"\"\n";
    let files = [
        ("scenes/s.toml", "land = \"l\"\ntrack = \"lane\"\n"),
        ("scripts/s.luau", SCRIPT),
        ("lands/l.toml", land),
        ("tracks/lane.toml", "land = \"l\"\nspline = \"lane\"\n"),
    ];
    let a = game("heights_land", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    for across in [4.0, 8.0] {
        let [ground, place, _] = numbers(&mut g, &format!("return worst({across})"))[..] else { panic!() };
        assert!(ground < 0.02 && place < 0.02, "{across}: {ground} {place}");
    }
}
