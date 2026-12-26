use super::support::Yard;

fn people(names: &[&str]) -> String {
    let one =
        |(k, n): (usize, &&str)| format!("[[entity]]\nname = \"{n}\"\ncharacter = \"man\"\npos = [{}, 0, 0]\n", k * 6);
    names.iter().enumerate().map(one).collect()
}
#[test]
fn a_figure_turns_all_the_way_however_fast_the_game_runs() {
    let mut y = Yard::new("turning", &people(&["held"]));
    y.run(0.2);
    y.eval("mind = {}; require('skald/ai/acts')(mind, function() end); held.yaw = 0");
    y.eval("go(function() mind.turn_to({ e = held }, v3(0, 0, 9)) done = true end)");
    y.frames(1200, 1.0 / 480.0);
    let off = y.num("math.abs(wrap(180 - held.yaw))");
    assert!(off < 5.0, "it still looks {off} degrees past the place");
    assert_eq!(y.eval("return done"), "true");
}
#[test]
fn whoever_follows_somebody_who_left_walks_on_in_the_same_step() {
    let mut y = Yard::new("walkers", &people(&["a", "b", "c", "d"]));
    y.run(0.2);
    y.eval(
        "crowd = require('skald/crowd') w = {}\n\
         for k, n in { 'a', 'b', 'c', 'd' } do\n\
             local e = world:find(n)\n\
             w[n] = crowd.walk(e, { points = { e.pos + v3(0, 0, -1), e.pos + v3(0, 0, -20) } })\n\
         end\n\
         world:find('a'):remove() world:find('c'):remove()",
    );
    y.run(1.0 / 60.0);
    y.eval("crowd.update(1 / 60)");
    assert_eq!(y.eval("return #crowd.list, w.b.now > 0, w.d.now > 0"), "2 true true");
}
#[test]
fn what_would_never_end_is_refused_with_a_reason() {
    let mut y = Yard::new("endless", "");
    let why = y.eval("return pcall(function() time.scale = 0 / 0 end)");
    assert!(why.starts_with("false") && why.contains("time.scale"), "{why}");
    y.run(0.1);
    assert!(y.num("time.now") > 0.05);
    let make = |every: &str| {
        format!("return pcall(require('skald/ability/desc').define, 'beam', {{ hold = 2, every = {every} }})")
    };
    let why = y.eval(&make("0"));
    assert!(why.starts_with("false") && why.contains("every = 0"), "{why}");
    assert!(y.eval(&make("0.5")).starts_with("true"));
}
#[test]
fn a_walker_of_a_crowd_stops_looks_and_reaches_its_end() {
    let mut y = Yard::new("crowd_stops", &people(&["held"]));
    y.run(0.2);
    y.eval(
        "crowd = require('skald/crowd') crowd.lens = 0 ends = 0 stood = 0\n\
         way = { points = { v3(0, 0, 0), v3(0, 0, -2), v3(0, 0, -4) }, speed = 2, side = 0,\n\
             stops = { [2] = { secs = 0.5, look = v3(3, 1, -2) } }, done = function() ends += 1 end }\n\
         w = crowd.walk(held, way)\n\
         function step(dt) crowd.update(dt) if w.wait > 0 then stood += dt end end",
    );
    for _ in 0..360 {
        y.eval("step(1 / 60)");
        y.run(1.0 / 60.0);
    }
    assert!(y.num("stood") > 0.4 && y.num("ends") >= 1.0, "{}", y.eval("return stood, ends, held.pos"));
    for (old, new) in [("halt = {}", "stops"), ("stops = { [1] = { gaze = held } }", "look")] {
        let why = y.eval(&format!("return pcall(crowd.walk, held, {{ points = {{ held.pos }}, {old} }})"));
        assert!(why.starts_with("false") && why.contains("has no key '") && why.contains(new), "{why}");
    }
}
