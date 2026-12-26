#[allow(dead_code)]
#[path = "steps/support.rs"]
mod body;
#[allow(dead_code)]
mod support;

use skald_asset::MeshInfo;
use skald_core::{assets::Assets, script::Game};
use std::sync::Arc;
use support::{game, run};

const SCENE: &str = r#"
[nav]
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [32, 0.5, 32] }
[[entity]]
name = "hero"
character = "man"
pos = [0, 0, -12]
rot = [180, 0, 0]
"#;
const SCRIPT: &str = r#"
ai = require("skald/ai")
combat = require("skald/combat")
hero = combat.fighter(world:find("hero"), { hp = 100000, poise = 100000, team = "b" })
hero.e.team = "b"
said, answers, all = {}, 0, {}
on("ai:say", function(ev)
    said[ev.what] = (said[ev.what] or 0) + 1
    if ev.what == "covering" then
        assert(ev.to and ev.to ~= ev.who and ev.squad == "a")
        answers += 1
    end
end)
watch = function() end
local BLOW = { { clip = "swing", bone = "hand_r", damage = 1, reach = { 0.2, 2.2 } } }
local function put(name, at) return world:spawn({ name = name, character = "man", pos = at }) end
function blade(name, at, tactics)
    all[name] = ai.melee(put(name, at), { team = "a", squad = "a", hp = 40, attacks = BLOW, tactics = tactics })
end
function bow(name, at, tactics)
    local b = { damage = 1, range = { 5, 40 }, every = { 0.5, 1 } }
    local o = { team = "a", squad = "a", hp = 40, bow = b, senses = { range = 60 }, tactics = tactics }
    all[name] = ai.archer(put(name, at), o)
end
function tell()
    for _, me in all do
        me.e:tell(hero.e, nil, 1)
    end
end
function tick(dt)
    ai.update(dt)
    watch()
end
"#;
const CLIPS: &str = r#"
[stands]
loop = true
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]
[swing]
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 0.8 }]
event = [{ t = 0.2, name = "on" }, { t = 0.4, name = "off" }, { t = 0.5, name = "free" }]
"#;

fn field(name: &str) -> (Assets, Game) {
    let who = "model = \"man\"\nanims = \"a\"\nidle = \"stands\"\nradius = 0.3\nheight = 1.8\n";
    let at = |[x, z]: [i32; 2]| {
        let size = "collider = { shape = \"box\", size = [0.9, 0.6, 0.4], offset = [0, 0.6, 0] }";
        format!("[[entity]]\npos = [{x}, 0, {z}]\n{size}\n")
    };
    let crates: String = [[-5, 6], [0, 5], [5, 6], [-4, 1], [3, 0]].map(at).concat();
    let scene = format!("{SCENE}{crates}");
    let files = [
        ("scenes/s.toml", &scene[..]),
        ("scripts/s.luau", SCRIPT),
        ("characters/man.toml", who),
        ("anims/a.toml", CLIPS),
    ];
    let mut a = game(name, &files);
    let mut m = MeshInfo::default();
    m.bones = body::bones();
    a.models.insert("man".into(), Arc::new(m));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    (a, g)
}
fn text(g: &mut Game, code: &str) -> String {
    g.eval(&format!("return {code}")).unwrap()
}
fn number(g: &mut Game, code: &str) -> f32 {
    let r = text(g, code);
    r.parse().unwrap_or_else(|_| panic!("{code}: {r}"))
}

#[test]
fn one_moves_up_while_the_others_shoot() {
    let (a, mut g) = field("squad_vor");
    let g = &mut g;
    g.eval("for i = 1, 3 do bow('b' .. i, v3(i * 4 - 8, 0, 14), { advance = 10 }) end").unwrap();
    g.eval(
        "most, moved = 0, {}
        watch = function()
            local n = 0
            for name, me in all do
                if me.role == 'advance' then n += 1 end
                if me.moving then moved[name] = true end
            end
            most = math.max(most, n)
        end
        tell()",
    )
    .unwrap();
    run(g, &a, 1500);
    let doing = text(g, "table.concat(ai.why('b1'), ' ')");
    assert_eq!(number(g, "most"), 1.0, "{doing}");
    assert_eq!(text(g, "moved.b1 and moved.b2 and moved.b3"), "true", "everybody gets a turn: {doing}");
    for n in ["b1", "b2", "b3"] {
        let d = number(g, &format!("dist(all.{n}.e.pos, hero.e.pos)"));
        assert!((7.5..19.0).contains(&d), "{n} is {d} m away: {doing}");
    }
    let calls = text(g, "table.concat({ said['cover me'] or 0, answers, said['in place'] or 0 }, ' ')");
    assert!(calls.split(' ').all(|n| n.parse::<u32>().unwrap() > 1), "cover me, covering, in place: {calls}");
    assert!(doing.contains("The squad 'a' is in the state 'fight'"), "{doing}");
}

#[test]
fn nobody_strikes_before_the_flank_is_in_place() {
    let (a, mut g) = field("squad_flank");
    let g = &mut g;
    g.eval("for i = 1, 3 do blade('m' .. i, v3(i * 2 - 4, 0, 2), { together = true }) end").unwrap();
    g.eval(
        "early, blows, held = 0, 0, false
        watch = function()
            for _, me in all do
                held = held or me.squad.wait ~= nil
                if me.f.state == 'attack' and not me.f.free then
                    blows += 1
                    if not said.now then early += 1 end
                end
            end
        end
        tell()",
    )
    .unwrap();
    run(g, &a, 1200);
    let doing = text(g, "table.concat(ai.why('m1'), ' ')");
    assert_eq!(text(g, "held and said.now ~= nil"), "true", "{doing}");
    assert_eq!(number(g, "early"), 0.0, "{doing}");
    assert!(number(g, "blows") > 0.0, "{doing}");
}

#[test]
fn everybody_searches_somewhere_else() {
    let (a, mut g) = field("squad_search");
    let g = &mut g;
    g.eval("hero.e:profile({ team = 'b', visible = 0, noise = 0 }) hero.e:teleport(v3(30, 0, 30))").unwrap();
    g.eval("for i = 1, 3 do blade('m' .. i, v3(i * 2 - 4, 0, 6)) end").unwrap();
    g.eval(
        "twice, wide = 0, 0
        watch = function()
            local taken = {}
            for _, me in all do
                if me.area then
                    if taken[me.area] then twice += 1 end
                    taken[me.area] = true
                end
                for _, o in all do wide = math.max(wide, dist(o.e.pos, me.e.pos)) end
            end
        end
        for _, me in all do me.e:tell(hero.e, v3(0, 0, -6), 1) end",
    )
    .unwrap();
    run(g, &a, 1080);
    let doing = text(g, "table.concat(ai.why('m1'), ' ')");
    assert_eq!(text(g, "all.m1.level .. ' ' .. all.m1:doing()"), "searching search", "{doing}");
    assert_eq!(number(g, "twice"), 0.0);
    assert!(number(g, "wide") > 8.0, "they stay {} m together", number(g, "wide"));
    assert!(number(g, "(said.clear or 0)") > 0.0 && doing.contains("areas are clear"), "{doing}");
    let done = "local h = all.m1.hunting local n = 0 for _, x in h.list do if x.done then n += 1 end end return n";
    assert!(g.eval(done).unwrap().parse::<u32>().unwrap() >= 4, "{doing}");
}

#[test]
fn a_search_goes_on_while_somebody_still_fights() {
    let (a, mut g) = field("squad_teils");
    let g = &mut g;
    g.eval("hero.e:profile({ team = 'b', visible = 0, noise = 0 }) hero.e:teleport(v3(30, 0, 30))").unwrap();
    g.eval("for i = 1, 2 do blade('m' .. i, v3(i * 2 - 4, 0, 6)) end bow('b1', v3(0, 0, 14))").unwrap();
    g.eval(
        "all.b1.o.lose, hunts, both = 60, {}, 0
        watch = function()
            for _, me in all do
                if me.hunting then hunts[me.hunting] = true end
            end
            local x, y = all.m1.area, all.m2.area
            if all.b1.level == 'combat' and x and y and x ~= y then both += 1 end
        end
        for _, me in all do me.e:tell(hero.e, v3(0, 0, -6), 1) end",
    )
    .unwrap();
    run(g, &a, 600);
    let doing = text(g, "table.concat(ai.why('m1'), ' ')");
    assert!(number(g, "both") > 60.0, "{doing}");
    let count = "local n = 0 for _ in hunts do n += 1 end return n";
    assert_eq!(g.eval(count).unwrap(), "1", "{doing}");
}

#[test]
fn shooters_cover_each_other_when_they_fall_back() {
    let (a, mut g) = field("squad_weicht");
    let g = &mut g;
    g.eval("local t = { morale = 0.5, rally = v3(0, 0, 30) } bow('b1', v3(-6, 0, -2), t) bow('b2', v3(6, 0, -2), t)")
        .unwrap();
    g.eval("blade('m1', v3(-1, 0, -3)) blade('m2', v3(1, 0, -3))").unwrap();
    g.eval(
        "broken, pairs_seen = 0, {}
        on('ai:broken', function() broken += 1 end)
        watch = function()
            if broken > 0 then pairs_seen[`{all.b1.role} {all.b2.role}`] = true end
        end
        tell()",
    )
    .unwrap();
    run(g, &a, 90);
    g.eval("all.m1.f.hp, all.m2.f.hp = 0, 0").unwrap();
    run(g, &a, 700);
    let doing = text(g, "table.concat(ai.why('b1'), ' ')");
    assert_eq!(number(g, "broken"), 1.0, "{doing}");
    assert!(number(g, "said['man down']") >= 1.0);
    let both = "pairs_seen['cover withdraw'] and pairs_seen['withdraw cover']";
    assert_eq!(text(g, both), "true", "they take turns: {doing}");
    assert!(number(g, "math.max(all.b1.e.pos.z, all.b2.e.pos.z)") > 20.0, "somebody is back: {doing}");
}

#[test]
fn who_is_far_away_thinks_less_often_but_wakes_at_once() {
    let s = r#"
        ai = require("skald/ai")
        world:spawn({ name = "hero" })
        thoughts = { near = 0, far = 0 }
        for name, x in { near = 4, far = 400 } do
            ai.mind(world:spawn({ name = name, pos = v3(x, 0, 0) }), { team = "a", options = { {
                name = "think",
                want = function(me) thoughts[name] += 1 return 0, "only counts" end,
            } } })
        end
        function tick(dt) ai.update(dt) end
    "#;
    let a = game("minds_far", &[("scenes/s.toml", ""), ("scripts/s.luau", s)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let g = &mut g;
    run(g, &a, 1200);
    let (near, far) = (number(g, "thoughts.near"), number(g, "thoughts.far"));
    assert!(near > 60.0 && far > 6.0 && far < near / 4.0, "{near} and {far} times");
    assert_eq!(number(g, "ai.load().minds"), 2.0);
    assert!((3.0..=6.0).contains(&number(g, "ai.load().decisions")));
    g.eval("world:find('far'):tell(world:find('hero'), nil, 1)").unwrap();
    run(g, &a, 6);
    assert_eq!(text(g, "ai.who('far').level"), "combat");
    assert!(text(g, "table.concat(ai.why('far'), ' ')").contains("Its enemy is hero"));
}

#[test]
fn a_search_for_places_takes_whole_numbers_by_their_word() {
    let (_, mut g) = field("squad_whole");
    let g = &mut g;
    g.eval("at = hero.e.pos + v3(0, 0, 2)").unwrap();
    let nearest = "nav:seek({ at = at, from = at, radius = 14, range = { hero.e, 8, 16, 1 }, path = 0.4 })[1].pos";
    let away = number(g, &format!("dist({nearest}, at)"));
    assert!(away > 5.0, "a place {away} m from here is not 8 m from the hero");
    let wrong = g.eval("nav:seek({ at = at, range = { hero.e, 'far' } })").unwrap_err().to_string();
    assert!(wrong.contains("'range' needs a number in place 2"), "{wrong}");
}

#[test]
fn who_is_badly_hurt_gets_away_from_the_enemy() {
    let (a, mut g) = field("squad_hurt");
    let g = &mut g;
    g.eval("blade('m1', hero.e.pos + v3(0, 0, 3)) all.m1.f.hp = 5 tell()").unwrap();
    g.eval("most = 0 watch = function() most = math.max(most, dist(all.m1.e.pos, hero.e.pos)) end").unwrap();
    run(g, &a, 400);
    let (most, doing) = (number(g, "most"), text(g, "table.concat(ai.why('m1'), ' ')"));
    assert!(most > 6.5, "only {most} m away: {doing}");
}
