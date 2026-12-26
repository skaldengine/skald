use super::{Project, first_game::STRIKE, here};
use std::fs;

const COINS: &str = r#"-- scene: start
-- time: 60
local hero, gate = world:find("hero"), world:find("gate")
local shut, got, k = gate.pos.y, 0, 1
local way = { v3(0, 0, 11.5), v3(0, 0, 3), v3(-3, 0, 2), v3(3, 0, 1), v3(3, 0, -2) }
on("score", function(ev) got, k = ev.value, k + 1 end)
return function()
    local up = gate.pos.y - shut
    if got < 3 and up > 0.01 then fail(`the door moves with {got} coins`) end
    if got == 3 then
        if up > 2.99 then pass("three coins open the door") end
        return {}
    end
    if k < 3 and dist(flat(hero.pos), way[k]) < 0.4 then k += 1 end
    local d, ahead = vector.normalize(flat(way[k] - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead), sprint = true }
end
"#;
const STRUCK: &str = r#"-- scene: start
-- time: 60
local hero, health = world:find("hero"), require("skald/health")
local before = health.of(hero).hp
on("died", function(ev) if ev.who == hero then pass("the captain struck the hero down") end end)
return function()
    local hp = health.of(hero).hp
    if hp ~= before and before - hp ~= 13 then fail(`a blow of 13 took {before - hp}`) end
    before = hp
    local d = flat(world:find("captain").pos - hero.pos)
    if vector.magnitude(d) < 1.2 then return {} end
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    d = vector.normalize(d)
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
end
"#;
const CAPTAIN: &str = r#"
[[object]]
name = "captain"
character = "wanderer"
pos = [0, 0, 16]
ground = true
mind = { is = "captain", team = "fort" }
"#;

fn example(page: &str, title: &str, file: &str) -> String {
    let all = fs::read_to_string(here().join("../../docs/en").join(page)).unwrap().replace("\r\n", "\n");
    let part = &all[all.find(&format!("# {title}\n")).unwrap_or_else(|| panic!("{page} has no '{title}'"))..];
    let mut blocks = part.split("```").skip(1).step_by(2).filter_map(|b| b.split_once('\n'));
    let found = blocks.find(|(_, text)| text.lines().next().is_some_and(|head| head.contains(file)));
    found.unwrap_or_else(|| panic!("'{title}' in {page} has nothing for {file}")).1.into()
}

#[test]
fn the_door_with_coins_and_the_blow_of_the_guides_work_as_written() {
    let place = Project::new("examples");
    place.works("new meadow");
    let game = Project(place.0.join("meadow"), place.1.clone());
    let write = |file: &str, text: String| fs::write(game.0.join(file), text).unwrap();
    let [scene, script, anims] = ["scenes/start.toml", "scripts/start.luau", "anims/wanderer.toml"]
        .map(|file| game.read(file).replace("\r\n", "\n"));
    let plays = |bot: &str, says: &str| {
        fs::remove_dir_all(game.0.join("bots")).unwrap();
        fs::create_dir(game.0.join("bots")).unwrap();
        fs::write(game.0.join("bots/guide.luau"), bot).unwrap();
        game.works("check");
        let said = game.works("test").to_string();
        assert!(said.contains(says), "{said}");
    };

    let door = |file| example("cookbook.md", "How do I make a door that opens with three coins", file);
    game.works("model new gate --like palisade --px 256");
    write("scenes/start.toml", format!("{scene}\n{}", door("scenes/start.toml")));
    write("scripts/start.luau", format!("{script}\n{}", door("scripts/start.luau")));
    plays(COINS, "three coins open the door");

    let blow = |file| example("ai.md", "What a blow needs", file);
    let scene = scene.replacen("name = \"hero\"\n", "name = \"hero\"\nhealth = { hp = 26 }\n", 1);
    write("scenes/start.toml", format!("nav = {{ area = [-6, 6, 7, 26] }}\n{scene}{CAPTAIN}"));
    write("scripts/start.luau", script);
    write("anims/wanderer.toml", format!("{anims}{STRIKE}{}", blow("anims/wanderer.toml")));
    fs::create_dir_all(game.0.join("minds")).unwrap();
    write("minds/captain.toml", blow("minds/captain.toml"));
    plays(STRUCK, "the captain struck the hero down");
}
