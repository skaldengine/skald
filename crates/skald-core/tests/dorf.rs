//! Miteinander: reden, sich unterstellen, sich an Diebe erinnern, ein eigenes Bett haben.
#[allow(dead_code)]
mod hilfe;
#[allow(dead_code)]
#[path = "laufen/hilfe.rs"]
mod leib;

use hilfe::{game, run};
use skald_asset::MeshInfo;
use skald_core::{assets::Assets, script::Game};
use std::sync::Arc;

const VILLAGER: &str = r#"like = "villager"
team = "village"
friends = ["player"]
social = 1
spread = 0
plan = [[6, "work"], [22, "sleep", "bed_2"]]
[lines]
talk = ["Cold today."]
"#;
const GUARD: &str = r#"like = "guard"
team = "village"
friends = ["player"]
law = 5
[[attacks]]
clip = "steht"
damage = 1
reach = [0.2, 2]
"#;
const SCENE: &str = r#"
[nav]
[weather]
state = "clear"
[[nav.spot]]
name = "field"
kind = "work"
pos = [-12, 0, 0]
[[nav.spot]]
name = "well"
kind = "work"
pos = [12, 0, 0]
[[nav.spot]]
name = "barn"
kind = "shelter"
pos = [0, 0, 10]
places = 4
ring = 1
[[nav.spot]]
name = "bed_1"
kind = "sleep"
pos = [2, 0, -10]
[[nav.spot]]
name = "bed_2"
kind = "sleep"
pos = [-6, 0, -10]
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [20, 0.5, 20] }
[[entity]]
name = "roof"
pos = [0, 4, 10]
collider = { shape = "box", size = [3, 0.1, 3] }
[[entity]]
name = "hero"
character = "mensch"
pos = [0, 0, -4]
"#;
const SCRIPT: &str = r#"
ai = require("skald/ai")
ai.spots.hour = 10
hero = world:find("hero")
hero.team = "player"
said, spots, crimes, pardons = {}, {}, 0, 0
on("ai:talk", function(ev) table.insert(said, `{ev.who.name} {ev.to.name} {ev.line} {ev.topic}`) end)
on("ai:spot", function(ev) if ev.on then spots[ev.who.name] = ev.spot.name end end)
on("ai:crime", function() crimes += 1 end)
on("ai:pardon", function() pardons += 1 end)
function put(name, mind, at, yaw)
    local e = world:spawn({ name = name, character = "mensch", pos = at, rot = { yaw or 0, 0, 0 } })
    return ai.make(e, mind)
end
function of(name) return ai.of(world:find(name)) end
function tick(dt) ai.update(dt) end
"#;

fn village(name: &str) -> (Assets, Game) {
    let who = "model = \"mensch\"\nanims = \"a\"\nidle = \"steht\"\nradius = 0.3\nheight = 1.8\n";
    let files = [
        ("scenes/s.toml", SCENE),
        ("scripts/s.luau", SCRIPT),
        ("minds/villager.toml", VILLAGER),
        ("minds/guard.toml", GUARD),
        ("characters/mensch.toml", who),
        ("anims/a.toml", "[steht]\nloop = true\nkey = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]\n"),
    ];
    let mut a = game(name, &files);
    let mut m = MeshInfo::default();
    m.bones = leib::bones();
    a.models.insert("mensch".into(), Arc::new(m));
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
fn who_meets_talks_and_passes_news_on() {
    let (a, mut g) = village("dorf");
    let g = &mut g;
    // Jeder will dorthin, woher der andere kommt
    g.eval("put('ada', 'villager', v3(-2, 0, 0)).last_spot = ai.spots.named('field')").unwrap();
    g.eval("put('bo', 'villager', v3(2, 0, 0.5)).last_spot = ai.spots.named('well') of('ada').data.news = 'fire'")
        .unwrap();
    run(g, &a, 700);
    assert!(number(g, "#said") >= 2.0, "{}", text(g, "of('ada'):doing() .. ' ' .. of('bo'):doing()"));
    let all = text(g, "table.concat(said, '; ')");
    assert!(all.contains("ada bo Cold today. fire"), "{all}");
    assert_eq!(text(g, "of('bo').data.news"), "fire");
    // Danach geht jeder wieder seiner Wege
    run(g, &a, 1500);
    assert_eq!(text(g, "of('ada').chat == nil and of('bo').chat == nil"), "true");
    assert_eq!(text(g, "spots.ada ~= nil and spots.bo ~= nil"), "true");
}

#[test]
fn rain_drives_them_under_a_roof_and_night_to_their_bed() {
    let (a, mut g) = village("dorf_regen");
    let g = &mut g;
    g.eval("put('ada', 'villager', v3(-11, 0, 0))").unwrap();
    run(g, &a, 200);
    assert_eq!(text(g, "of('ada').at_spot.name"), "field");
    g.eval("world.weather:set('storm', 0)").unwrap();
    run(g, &a, 700);
    assert_eq!(text(g, "of('ada').at_spot.name .. ': ' .. of('ada'):doing()"), "barn: take shelter");
    g.eval("world.weather:set('clear', 0)").unwrap();
    run(g, &a, 900);
    assert_ne!(text(g, "spots.ada"), "barn");
    // Das nähere Bett gehört einem anderen. In ihrem bleibt sie, bis es Tag ist
    g.eval("ai.spots.hour = 23").unwrap();
    run(g, &a, 2600);
    assert_eq!(text(g, "of('ada').at_spot and of('ada').at_spot.name"), "bed_2");
    g.eval("ai.spots.hour = 7").unwrap();
    run(g, &a, 120);
    assert_eq!(text(g, "of('ada').at_spot == nil"), "true");
}

/// Auch ohne eigenes Bett, und Mitternacht ist kein Grund aufzustehen
#[test]
fn whoever_sleeps_stays_in_bed_until_morning() {
    let (a, mut g) = village("dorf_nacht");
    let g = &mut g;
    g.eval("ai.spots.hour = 23").unwrap();
    g.eval("beds = 0 on('ai:spot', function(ev) if ev.on and ev.spot.kind == 'sleep' then beds += 1 end end)").unwrap();
    g.eval("cy = world:spawn({ name = 'cy', character = 'mensch', pos = v3(0, 0, -8) })").unwrap();
    g.eval("ai.make(cy, 'villager', { plan = { { 0, 'sleep' }, { 6, 'work' }, { 22, 'sleep' } } })").unwrap();
    run(g, &a, 1800);
    assert_eq!(text(g, "beds .. ' ' .. of('cy').at_spot.name"), "1 bed_1");
    g.eval("ai.spots.hour = 1").unwrap();
    run(g, &a, 1200);
    assert_eq!(text(g, "beds .. ' ' .. of('cy').at_spot.name"), "1 bed_1");
    g.eval("ai.spots.hour = 7").unwrap();
    run(g, &a, 120);
    assert_eq!(text(g, "of('cy').at_spot == nil"), "true");
}

#[test]
fn a_thief_is_wanted_only_if_somebody_saw_it() {
    let (a, mut g) = village("dorf_dieb");
    let g = &mut g;
    // Er steht mit dem Rücken zu ihm
    g.eval("put('guard', 'guard', v3(0, 0, 4), 180)").unwrap();
    run(g, &a, 30);
    assert_eq!(text(g, "ai.crime(hero, { what = 'theft', of = 'village' }) .. hero.team"), "0player");
    assert_eq!(text(g, "of('guard').foe == nil"), "true", "a friend is nobody to fight");
    g.eval("of('guard').e.yaw = 0").unwrap();
    assert_eq!(text(g, "ai.crime(hero, { what = 'theft', of = 'fort' })"), "0", "not their business");
    assert_eq!(text(g, "ai.crime(hero, { what = 'theft', of = 'village' }) .. hero.team"), "1player");
    run(g, &a, 90);
    assert_eq!(text(g, "crimes .. hero.team .. of('guard').data.news"), "1outlawtheft");
    assert_eq!(text(g, "of('guard').level .. of('guard').foe.who.name"), "combathero");

    // Auch ein Spielstand vergisst es nicht
    g.eval("emit('saving', {})").unwrap();
    let store = g.world.borrow_mut().kept(true);
    g.eval("emit('saved', {})").unwrap();
    let mut new = Game::new(&a, "s", store).unwrap();
    // Auch nicht, wenn sofort wieder gespeichert wird
    new.eval("emit('saving', {}) emit('saved', {})").unwrap();
    run(&mut new, &a, 10);
    assert_eq!(text(&mut new, "hero.team"), "outlaw");
    assert_eq!(text(&mut new, "nav:foes('outlaw', 'player')"), "false");

    // Solange ihn jemand sieht, verjährt es nicht. Weit weg schon
    run(g, &a, 400);
    assert_eq!(text(g, "hero.team"), "outlaw");
    g.eval("ai.drop(world:find('guard'))").unwrap();
    run(g, &a, 400);
    assert_eq!(text(g, "hero.team .. pardons"), "player1");
}

#[test]
fn a_companion_acts_for_whom_it_follows_and_a_pardon_ends_the_fight() {
    let (a, mut g) = village("dorf_begleiter");
    let g = &mut g;
    g.eval("put('guard', 'guard', v3(0, 0, 4), 0)").unwrap();
    g.eval("mate = world:spawn({ name = 'mate', character = 'mensch', pos = v3(1, 0, -3) })").unwrap();
    g.eval("ai.companion(mate, { of = 'hero' })").unwrap();
    run(g, &a, 60);
    g.eval(
        "require('skald/combat').damage(of('guard').f, of('mate').f, { damage = 1, stop = 0 }, v3(0, 1, 4), v3(0, 0, 1))",
    )
    .unwrap();
    run(g, &a, 90);
    assert_eq!(text(g, "hero.team .. ' ' .. mate.team"), "outlaw player");
    assert_eq!(text(g, "of('guard').level"), "combat");
    assert_eq!(text(g, "tostring(ai.pardon(hero)) .. hero.team"), "trueplayer");
    run(g, &a, 120);
    assert_eq!(text(g, "of('guard').foe == nil and of('mate').foe == nil and hero.team == 'player'"), "true");
}
