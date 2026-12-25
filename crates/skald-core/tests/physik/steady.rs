use super::hilfe::Yard;

fn people(names: &[&str]) -> String {
    let one = |(k, n): (usize, &&str)| {
        format!("[[entity]]\nname = \"{n}\"\ncharacter = \"mensch\"\npos = [{}, 0, 0]\n", k * 6)
    };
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
             w[n] = crowd.walk(e, { punkte = { e.pos + v3(0, 0, -1), e.pos + v3(0, 0, -20) } })\n\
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
