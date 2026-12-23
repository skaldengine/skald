//! Zugänglichkeit: Geräusche als Zeichen (skald/earshot) und Farben der Mannschaften, die jeder unterscheidet.
mod hilfe;

use hilfe::{game, run};
use skald_core::script::Game;

const SCENE: &str = r#"
[[entity]]
name = "wall"
pos = [3, 1, 0]
collider = { shape = "box", size = [0.2, 3, 3] }
"#;
const SCRIPT: &str = r#"
    local earshot = require("skald/earshot")
    local hues = require("skald/match/hues")
    local TEAMS = {
        { name = "red", color = { 1, 0.3, 0.2 } }, { name = "blue", color = { 0.3, 0.6, 1 } },
    }
    function start()
        cam.pos, cam.target = v3(0, 1, 0), v3(0, 1, -1)
    end
    function tick()
        if play then
            audio:play(play, { pos = at })
            play = nil
        end
    end
    function kinds()
        local out = {}
        for _, m in earshot.marks() do
            table.insert(out, m.kind)
        end
        return table.concat(out, " ")
    end
    function colour(i) return hues.of(TEAMS, TEAMS[i]) end
"#;

/// Ein Klang, und danach ist die Warteschlange leer wie nach jedem Bild der Engine
fn sound(g: &mut Game, a: &skald_core::assets::Assets, name: &str, at: &str) {
    g.eval(&format!("play, at = '{name}', v3({at})")).unwrap();
    run(g, a, 1);
    g.world.borrow_mut().audio.clear();
}

#[test]
fn sounds_leave_signs_only_if_the_player_wants_them() {
    let a = game("zugang", &[("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    g.world.borrow_mut().audio.clear();
    sound(&mut g, &a, "boot_1", "-5, 1, 0");
    g.eval("assert(kinds() == '', kinds())").unwrap();
    g.eval("settings:set('access.sounds', true)").unwrap();
    sound(&mut g, &a, "boot_1", "-5, 1, 0");
    sound(&mut g, &a, "gunshot", "-9, 1, 0");
    // Zu weit weg, und eins von einem selbst
    sound(&mut g, &a, "gunshot", "-90, 1, 0");
    sound(&mut g, &a, "boot_1", "0.2, 0.5, 0");
    g.eval("assert(kinds() == 'step shot', kinds())").unwrap();
    // Noch einmal vom selben Fleck ist dasselbe Zeichen
    sound(&mut g, &a, "boot_1", "-5.5, 1, 0");
    g.eval("assert(kinds() == 'step shot', kinds())").unwrap();
    run(&mut g, &a, 120);
    g.eval("assert(kinds() == '', kinds())").unwrap();
}
#[test]
fn a_wall_makes_a_sound_faint() {
    let a = game("zugang_wand", &[("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    g.world.borrow_mut().audio.clear();
    let ask = |at: &str| {
        format!(
            "audio:play('door', {{ pos = v3({at}) }}) \
             local all = audio:heard(v3(0, 1, 0)) \
             heard[#heard + 1] = all[#all]"
        )
    };
    g.eval("heard = {}").unwrap();
    g.eval(&ask("6, 1, 0")).unwrap();
    g.eval(&ask("-6, 1, 0")).unwrap();
    g.eval("assert(heard[1].hidden and not heard[2].hidden and heard[1].loud < heard[2].loud * 0.5)").unwrap();
}
#[test]
fn teams_get_the_safe_colour_that_is_most_like_their_own() {
    let a = game("zugang_farben", &[("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 1);
    g.eval("assert(colour(1)[2] == 0.3)").unwrap();
    g.eval("settings:set('access.team_colours', 'blue_orange')").unwrap();
    run(&mut g, &a, 2);
    // Rot wird Orange, Blau bleibt Blau
    g.eval("local r, b = colour(1), colour(2) assert(r[1] == 1 and r[2] == 0.6 and b[3] == 1 and b[1] < 0.5)").unwrap();
    g.eval("settings:set('access.team_colours', 'game')").unwrap();
    run(&mut g, &a, 2);
    g.eval("assert(colour(1)[2] == 0.3)").unwrap();
}
