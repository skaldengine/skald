//! Bewohner mit einem eigenen Tag: Uhr, Plan, Türen, Gedächtnis, Hilfe holen, und Leben, wo niemand hinsieht.
#[path = "../hilfe/mod.rs"]
mod hilfe;
#[allow(dead_code)]
#[path = "../laufen/hilfe.rs"]
mod leib;
mod ort;

use hilfe::run;
use ort::{SCENE, number, text, until, world};
use skald_core::script::Game;

#[test]
fn a_plan_knows_days_weather_and_luck() {
    let (_, mut g) = world("leben_plan", SCENE);
    let g = &mut g;
    g.eval(
        r#"
        plan = {
            { 6, "work" },
            { hour = 6, kind = "inside", weather = "rain" },
            { hour = 19, kind = "talk", place = "inn", days = { 6, 7 } },
            { 22, "sleep", "bed" },
        }
        function at(hour, date, wet)
            local s = ai.spots
            s.set(hour, date)
            s.wet = wet or 0
            local kind, own, since = s.now(plan)
            return `{kind} {own} {since}`
        end
        "#,
    )
    .unwrap();
    assert_eq!(text(g, "at(8, 1)"), "work nil 2");
    assert_eq!(text(g, "at(8, 1, 1)"), "inside nil 2");
    assert_eq!(text(g, "at(20, 1)"), "work nil 14");
    assert_eq!(text(g, "at(20, 6)"), "talk inn 1");
    assert_eq!(text(g, "at(13, 13)"), "work nil 7");
    // Nach Mitternacht gilt noch der Abend davor
    assert_eq!(text(g, "at(1, 7)"), "sleep bed 3");
    // Die Hälfte der Leute geht, und wer heute geht, geht den ganzen Tag
    let some = r#"(function()
        local n, turns = 0, 0
        ai.spots.set(12, 3)
        for k = 1, 200 do
            local me = { e = { name = "someone" .. k } }
            local p = { { 6, "work" }, { hour = 8, kind = "inn", chance = 0.5 } }
            local first = ai.spots.now(p, me)
            if first == "inn" then n += 1 end
            if ai.spots.now(p, me) ~= first then turns += 1 end
        end
        return `{n > 60 and n < 140} {turns}`
    end)()"#;
    assert_eq!(text(g, some), "true 0");
    let bad = "pcall(ai.make, hero, 'folk', { plan = { { hour = 6, kind = 'work', days = { 1 } } } })";
    assert!(text(g, &format!("select(2, {bad})")).contains("needs one entry without days"));
}

#[test]
fn the_clock_goes_with_the_sun_until_a_script_sets_it() {
    let scene = SCENE.replace("hour = 10", "") + "[sky]\ntime = 23.5\nspeed = 60\n";
    let (a, mut g) = world("leben_uhr", &scene);
    let g = &mut g;
    assert!((number(g, "ai.spots.hour") - 23.5).abs() < 0.2);
    assert_eq!(text(g, "ai.spots.date"), "1");
    // Eine Stunde je Sekunde
    run(g, &a, 90);
    assert!((0.3..1.2).contains(&number(g, "ai.spots.hour")), "{}", text(g, "ai.spots.hour"));
    assert_eq!(text(g, "ai.spots.date .. ' ' .. ai.spots.weekday()"), "2 2");
    g.eval("ai.skip_to(9)").unwrap();
    run(g, &a, 40);
    assert!((9.0..10.0).contains(&number(g, "ai.spots.hour")), "{}", text(g, "ai.spots.hour"));
    assert!((9.0..10.0).contains(&number(g, "world.sky.time")), "the sun goes along");
    g.eval("ai.spots.hour = 15").unwrap();
    run(g, &a, 90);
    assert_eq!(text(g, "ai.spots.hour"), "15");
}

#[test]
fn a_door_is_locked_at_night_except_for_who_has_the_key() {
    // Ohne eigene Fläche reichte das Netz um die Wände herum
    let scene = SCENE.replace("[nav]\n", "[nav]\narea = [-20, -20, 20, 20]\n")
        + r#"
[[nav.door]]
name = "gate"
hours = [8, 18]
[[entity]]
name = "gate"
pos = [0, 1, 4]
collider = { shape = "box", size = [0.6, 1, 0.1] }
[[entity]]
pos = [-60.6, 1, 4]
collider = { shape = "box", size = [60, 1, 0.1] }
[[entity]]
pos = [60.6, 1, 4]
collider = { shape = "box", size = [60, 1, 0.1] }
"#;
    let (a, mut g) = world("leben_tuer", &scene);
    let g = &mut g;
    let way = |g: &mut Game, o: &str| {
        text(g, &format!("(nav:path(v3(0, 0, 0), v3(0, 0, 10), {{ costs = {{ {o} }} }}) or {{}}).whole == true"))
            == "true"
    };
    run(g, &a, 40);
    assert_eq!(text(g, "nav:door('gate').locked"), "false");
    assert!(way(g, ""));
    g.eval("ai.spots.hour = 19").unwrap();
    run(g, &a, 40);
    assert_eq!(text(g, "nav:door('gate').locked"), "true");
    assert!(!way(g, ""));
    assert!(way(g, "gate = 1"), "with the key");
    // Abends nach Hause: Sie schließt auf, er kommt nicht hinein
    g.eval("put('ada', 'folk', v3(1, 0, 0), 180, { keys = { 'gate' } })").unwrap();
    g.eval("put('cy', 'folk', v3(-3, 0, 0), 180, { plan = { { 0, 'sleep', 'home' } } })").unwrap();
    g.eval("ai.spots.hour = 21").unwrap();
    run(g, &a, 1500);
    assert_eq!(text(g, "of('ada').at_spot ~= nil and of('ada').at_spot.name"), "home");
    assert_eq!(text(g, "world:find('ada').visible"), "false", "she is inside");
    assert_eq!(text(g, "world:find('cy').pos.z < 4"), "true");
    // Morgens kommt sie wieder heraus
    g.eval("ai.spots.hour = 8").unwrap();
    run(g, &a, 120);
    assert_eq!(text(g, "world:find('ada').visible and world:find('ada').solid"), "true");
}

#[test]
fn deeds_are_remembered_told_and_forgiven() {
    let (a, mut g) = world("leben_taten", SCENE);
    let g = &mut g;
    g.eval("put('ada', 'folk', v3(0, 0, 0)) put('bo', 'folk', v3(1, 0, 0), 180) put('cy', 'folk', v3(12, 0, 14), 180)")
        .unwrap();
    run(g, &a, 20);
    // Sie sieht zu ihm, die anderen kehren ihm den Rücken
    let look = "of('ada').e.yaw = 0 of('bo').e.yaw = 180 of('cy').e.yaw = 180";
    g.eval(look).unwrap();
    assert_eq!(text(g, "ai.deed(hero, 'song', { of = 'village' })"), "1");
    assert_eq!(text(g, "string.format('%.2f', ai.opinion(world:find('ada'), hero))"), "0.40");
    assert_eq!(text(g, "ai.opinion(world:find('bo'), hero)"), "0");
    assert!(text(g, "select(2, pcall(ai.deed, hero, 'dance'))").contains("there is no deed 'dance'"));
    // Was ihrem Freund geschah, wiegt schwerer
    g.eval("ai.crime(hero, { what = 'theft', of = 'village', whom = world:find('bo') })").unwrap();
    assert_eq!(text(g, "string.format('%.2f', of('ada').memory[2].worth)"), "-0.80");
    g.eval("memory = require('skald/ai/memory')").unwrap();
    // Das Lied behält sie für sich, vom Diebstahl erzählt sie, und das nur einmal
    assert_eq!(text(g, "memory.gossip(of('ada'), of('cy')).what"), "theft");
    assert_eq!(text(g, "memory.gossip(of('ada'), of('cy')) == nil"), "true");
    assert_eq!(text(g, "of('cy').memory[1].from .. of('cy').memory[1].hops"), "ada1");
    assert_eq!(text(g, "ai.standing(hero, 'village') < 0"), "true");
    assert_eq!(text(g, "memory.line(of('cy'), hero, of('cy').lines, 'greet')"), "Thief.");
    run(g, &a, 90);
    assert_eq!(text(g, "crimes .. hero.team"), "1outlaw");
    assert_eq!(text(g, "require('skald/logic').value('wanted() and fine_of(\"village\")')"), "70");
    let before = number(g, "ai.opinion(world:find('ada'), hero)");
    assert_eq!(text(g, "ai.settle(hero, 'village') .. hero.team .. ai.fine(hero)"), "70player0");
    let after = number(g, "ai.opinion(world:find('ada'), hero)");
    assert!(after > before + 0.3, "{before} {after}");
    // Ein Spielstand kennt Tag und Taten
    g.eval("ai.spots.set(10, 5)").unwrap();
    g.eval("emit('saving', {})").unwrap();
    let store = g.world.borrow_mut().kept(true);
    let mut new = Game::new(&a, "s", store).unwrap();
    new.eval("put('ada', 'folk', v3(0, 0, 0))").unwrap();
    run(&mut new, &a, 10);
    assert_eq!(text(&mut new, "ai.spots.date .. ' ' .. #of('ada').memory"), "5 2");
}

#[test]
fn a_witness_runs_for_help_and_nobody_knows_until_then() {
    let (a, mut g) = world("leben_hilfe", SCENE);
    let g = &mut g;
    g.eval("put('ada', 'teller', v3(0, 0, 0)) put('guard', 'guard', v3(0, 0, 15), 180)").unwrap();
    run(g, &a, 20);
    g.eval("of('ada').e.yaw = 0 of('guard').e.yaw = 180").unwrap();
    assert_eq!(text(g, "ai.crime(hero, { what = 'theft', of = 'village' })"), "1");
    run(g, &a, 100);
    assert_eq!(text(g, "reports .. crimes .. hero.team .. ' ' .. of('ada'):doing()"), "10player report");
    run(g, &a, 400);
    assert_eq!(text(g, "crimes .. hero.team .. ' ' .. tostring(of('guard').level ~= 'calm')"), "1outlaw true");
    // Wer sie aufhält, kommt davon
    let (a, mut g) = world("leben_hilfe2", SCENE);
    let g = &mut g;
    g.eval("put('ada', 'teller', v3(0, 0, 0)) put('guard', 'guard', v3(0, 0, 15), 180)").unwrap();
    run(g, &a, 20);
    g.eval("of('ada').e.yaw = 0 of('guard').e.yaw = 180 ai.crime(hero, { what = 'theft', of = 'village' })").unwrap();
    run(g, &a, 100);
    g.eval("world:find('ada'):remove()").unwrap();
    run(g, &a, 500);
    assert_eq!(text(g, "crimes .. hero.team"), "0player");
}

#[test]
fn far_from_the_camera_life_goes_on_and_nobody_jumps() {
    let (a, mut g) = world("leben_fern", SCENE);
    let g = &mut g;
    g.eval("cam.pos = v3(0, 2, 10) put('ada', 'far', v3(6, 0, 10))").unwrap();
    // Am Anfang ist sie dort, wo sie um zehn wäre
    run(g, &a, 5);
    assert_eq!(text(g, "near('ada', -12, 0)"), "true", "{}", text(g, "world:find('ada').pos"));
    // Wie lange sie noch bleibt, ist Zufall, und danach geht sie wieder hin
    until(g, &a, "of('ada').at_spot ~= nil and of('ada').at_spot.name == 'field'");
    g.eval("cam.pos = v3(0, 2, 200)").unwrap();
    run(g, &a, 90);
    assert_eq!(text(g, "of('ada').trip ~= nil and not world:find('ada').visible"), "true");
    assert_eq!(text(g, "ai.load().only_computed"), "1");
    // Feierabend, ohne dass die Uhr springt: Sie geht los und ist nach sechs Sekunden unterwegs
    g.eval("ai.spots.set(20)").unwrap();
    run(g, &a, 420);
    assert_eq!(text(g, "of('ada').trip.there or near('ada', -12, 0, 3) or near('ada', 12, 10, 3)"), "false");
    g.eval("was = world:find('ada').pos cam.pos = v3(0, 2, 10)").unwrap();
    run(g, &a, 40);
    assert_eq!(text(g, "of('ada').trip == nil and world:find('ada').visible"), "true");
    // Aufgewacht ist sie dort, wo sie war, und geht weiter
    let moved = number(g, "dist(was, world:find('ada').pos)");
    assert!(moved < 2.5, "{moved}");
    run(g, &a, 1200);
    assert_eq!(text(g, "of('ada').at_spot.name .. ' ' .. tostring(world:find('ada').visible)"), "home false");
    // Jemand stellt die Uhr vor, während niemand zusieht
    g.eval("cam.pos = v3(0, 2, 200)").unwrap();
    run(g, &a, 90);
    g.eval("ai.spots.hour = 9").unwrap();
    run(g, &a, 90);
    assert_eq!(text(g, "of('ada').trip.there and near('ada', -12, 0)"), "true");
    g.eval("cam.pos = v3(0, 2, 10)").unwrap();
    until(g, &a, "of('ada').at_spot ~= nil and of('ada').at_spot.name == 'field' and world:find('ada').visible");
}
