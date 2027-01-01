use super::*;
use std::{fs, path::PathBuf};

const HOME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const POINTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../skald-packages/tests/files/points");

struct Place(PathBuf);
impl Place {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-check-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        for from in files::walk(POINTS) {
            let to = dir.join(from.strip_prefix(POINTS).unwrap());
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(from, to).unwrap();
        }
        Self(dir)
    }
    fn put(&self, path: &str, text: &str) {
        fs::write(self.0.join(path), text).unwrap();
    }
    fn mistakes(&self, game: &str) -> String {
        check(&Workspace::shared(HOME, &self.0), game, true).unwrap().join("\n")
    }
    fn packages(&self, game: &str) -> String {
        let a = Assets::open(&Workspace::shared(HOME, &self.0), game).unwrap();
        let mut err = Errors::new();
        arms::packages(&a, &Sounds::find(&a), &mut err);
        Vec::from_iter(err).join("\n")
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn a_game_with_a_package_at_every_point_is_fine() {
    let place = Place::new("fine");
    assert_eq!(place.mistakes("plain"), "");
    assert_eq!(place.mistakes("own"), "");
}
#[test]
fn a_sky_that_is_not_there_is_a_mistake() {
    let place = Place::new("sky");
    place.put("games/plain/scenes/start.toml", "[env]\nsky_image = \"dusk\"\n");
    let says = place.mistakes("plain");
    assert!(
        says.contains("scenes/start.toml, sky_image: the sky 'dusk' is missing, it belongs into skies/dusk.hdr"),
        "{says}"
    );
    fs::create_dir_all(place.0.join("games/plain/skies")).unwrap();
    let sky = |size: &str| {
        let head = "#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n";
        place.put("games/plain/skies/dusk.hdr", &format!("{head}{size}\n"));
        place.mistakes("plain")
    };
    assert_eq!(sky("-Y 512 +X 1024"), "");
    let says = sky("-Y 512 +X 1000");
    assert!(says.contains("dusk.hdr: a sky must be twice as wide as high") && says.contains("1000×512"), "{says}");
}
#[test]
fn rain_on_the_ground_of_a_land_is_told_in_one_sentence() {
    let place = Place::new("rain");
    fs::create_dir_all(place.0.join("games/plain/lands")).unwrap();
    let land = |keys: &str| {
        let ground = format!("[[ground]]\nname = \"meadow\"\nmaterial = {{ set = \"rock\"{keys} }}\n");
        place.put("games/plain/lands/hill.toml", &format!("size = 64\nbase = 2\n{ground}"));
        place.mistakes("plain")
    };
    let told = |all: &str| all.lines().filter(|l| l.contains("rain")).count();
    assert_eq!(told(&land("")), 0);
    let says = land(", rain = 0.5");
    assert_eq!(told(&says), 1, "{says}");
    assert!(
        says.contains("lands/hill.toml, [[ground]] 'meadow', material: rain does not work on the ground"),
        "{says}"
    );
    assert!(!says.contains("missing in materials.toml"), "{says}");
}
#[test]
fn a_cutout_without_its_shape_is_named() {
    let place = Place::new("cutout");
    let leaves = "[leaf]\na = { set = \"leaf\" }\ncutout = true\n[fern]\na = { set = \"fern\" }\ncutout = true\n\
                  [bark]\na = { set = \"leaf\" }\n";
    place.put("games/plain/materials.toml", leaves);
    fs::create_dir_all(place.0.join("games/plain/textures")).unwrap();
    let says = || {
        let all = hints(&Workspace::shared(HOME, &place.0), "plain").unwrap();
        all.into_iter().filter(|h| h.contains("cutout")).collect::<Vec<_>>()
    };
    assert_eq!(says(), Vec::<String>::new(), "no set is there at all, that is a mistake of its own");
    place.put("games/plain/textures/leaf_base.png", "");
    let found = says();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("the material 'leaf' needs the picture textures/leaf_alpha.png"), "{found:?}");
    place.put("games/plain/textures/leaf_alpha.png", "");
    assert_eq!(says(), Vec::<String>::new());
}
#[test]
fn pictures_of_a_material_that_do_not_fit_together_are_a_mistake() {
    let place = Place::new("sizes");
    place.put("games/plain/materials.toml", "[wall]\na = { set = \"brick\" }\n");
    let put = |file: &str, n: u32| {
        let to = place.0.join("games/plain").join(file);
        skald_asset::make::save_png(&to, n, n, 3, &vec![128; (n * n * 3) as usize]).unwrap();
    };
    for dir in ["textures", "lights", "luts"] {
        fs::create_dir_all(place.0.join("games/plain").join(dir)).unwrap();
    }
    ["base", "orm", "height"].into_iter().for_each(|k| put(&format!("textures/brick_{k}.png"), 32));
    put("textures/brick_norm.png", 16);
    let says = place.mistakes("plain");
    assert!(says.starts_with("Material 'wall', texture set 'brick': "), "{says}");
    assert!(says.contains("brick_norm.png is 16×16, the colour brick_base.png is 32×32"), "{says}");
    assert_eq!(says.lines().count(), 1, "{says}");
    put("textures/brick_norm.png", 32);
    assert_eq!(place.mistakes("plain"), "");
    put("lights/window.png", 33);
    place.put("games/plain/luts/film.cube", "LUT_3D_SIZE 1\n");
    let says = place.mistakes("plain");
    assert!(says.contains("window.png: a light picture needs an edge of 256"), "{says}");
    assert!(says.contains("luts/film.cube: LUT_3D_SIZE has to be between 2 and 65"), "{says}");
    assert_eq!(says.lines().count(), 2, "{says}");
}
#[test]
fn a_mistake_is_told_once() {
    let place = Place::new("once");
    place.put("games/plain/scripts/start.luau", "require('skald/player').new(world:spawn({ name = 'cube' }))\n");
    let says = place.mistakes("plain");
    assert_eq!(says.matches("skald/move needs a character").count(), 1, "{says}");
    assert!(says.contains("'cube' is none"), "{says}");
}
#[test]
fn planted_mistakes_are_found() {
    let found = Place::new("wrong").mistakes("wrong");
    for says in [
        "lamps/cellar.toml: there is no key 'powr', did you mean 'power'?",
        "lamps/cellar.toml: power = 400: possible are 0 to 100",
        "lamps/cellar.toml: mood = \"hot\": possible are warm, cold",
        "lamps/cellar.toml: 'place' is missing, it has to be a text in quotes",
        "lamps/cellar.toml, [flicker]: speed = \"fast\" has to be a number",
        "lamps/cellar.toml, [[step]] no. 1: 'at' is missing, it has to be a number",
        "lamps/roof.toml: 'part' has to be written as a table with the heading [part.<name>]",
        "lamps/roof.toml: power = 0 gives no light, write at least 1",
        "lamps/roof.toml: there is no model 'no_such_lamp' in models/",
        "lamps/roof.toml: there is no sound 'synth:no_such_hum'",
        "lamps/roof.toml: There is no effect 'no_such_glow'",
    ] {
        assert!(found.lines().any(|l| l.starts_with(says)), "{says}\nis not in\n{found}");
    }
    assert_eq!(found.lines().count(), 11, "{found}");
}
#[test]
fn two_packages_with_the_same_things_are_named() {
    let place = Place::new("both");
    let found = place.mistakes("both");
    for what in ["rule file 'lamps'", "folder 'lamps'", "text 'lamp.on'", "action 'lamp'", "option 'lamps.glow'"] {
        assert!(found.contains(&format!("'lamps' and 'lights' both bring the {what}")), "{what}\nis not in\n{found}");
    }
    assert!(found.contains("'lamps' and 'lights' both bring the effect 'lamp_glow'"), "{found}");
    assert!(found.contains("with: the packages 'lamps' and 'lights' both bring net/lamps.toml"), "{found}");
}
#[test]
fn components_of_a_package_are_checked() {
    let place = Place::new("components");
    let file = "packages/lamps/components/lamp_flicker.luau";
    place.put(file, "return component({ speed = need(\"speed\") })");
    let found = place.mistakes("plain");
    assert!(found.contains("lamps/components/lamp_flicker.luau:1: there is no kind 'speed'"), "{found}");
    place.put(file, "return component({ speed = 1 })");
    place.put("packages/lamps/components/pos.luau", "return component({ speed = 1 })");
    let found = place.mistakes("plain");
    assert!(found.contains("'pos' cannot be a component"), "{found}");
}
#[test]
fn a_line_that_replaces_nothing_is_found() {
    let place = Place::new("replaces");
    let game = fs::read_to_string(place.0.join("games/plain/game.toml")).unwrap();
    place.put("games/plain/game.toml", &format!("{game}\n[replaces]\n\"effects/confetti\" = \"lamps\"\n"));
    let says = "game.toml, [replaces] \"effects/confetti\": the package 'lamps' brings nothing with this name";
    let found = place.mistakes("plain");
    assert!(found.starts_with(says) && found.lines().count() == 1, "{found}");
}
#[test]
fn check_luau_only_reads() {
    let place = Place::new("reads");
    let file = "packages/lamps/check.luau";
    for (code, says) in [
        ("require('skald/net') return {}", "check.luau cannot use the network"),
        ("_saves.keep('lamps', 1) return {}", "check.luau only reads files, it cannot write or load a save"),
        ("while true do end", "the script runs for more than 3 s"),
        ("return folder('../../secret')", "does not name a file of the game"),
        ("print('fine')", "packages/lamps/check.luau has to return a table"),
        ("return { wrong = 'no' }", "packages/lamps/check.luau has to return a table"),
        ("return { mistakes = { 'no' } }", "mistakes"),
        ("return { models = { 'lamp' } }", "packages/lamps/check.luau has to return a table"),
        ("local x = nil return x.y", "packages/lamps/check.luau:1"),
    ] {
        place.put(file, code);
        let found = place.packages("plain");
        assert!(found.contains(says), "{code}\ndoes not say\n{says}\nbut\n{found}");
    }
    place.put(file, "return {}");
    assert_eq!(place.packages("plain"), "");
}
#[test]
fn markers_of_the_game_itself_are_known() {
    let place = Place::new("marks");
    let hears = |mark: &str| {
        let text = format!("on(\"anim\", function(ev)\n    if ev.name == \"{mark}\" then print(1) end\nend)\n");
        place.put("games/plain/scripts/start.luau", &text);
        let a = Assets::open(&Workspace::shared(HOME, &place.0), "plain").unwrap();
        assert!(a.packs.list.iter().all(|p| p.dir != a.game));
        marks::hints(&a).join("\n")
    };
    for dir in ["anims", "dist"] {
        fs::create_dir_all(place.0.join("games/plain").join(dir)).unwrap();
    }
    place
        .put("games/plain/anims/hero.toml", "[a]\nevent = [{ t = 0.1, name = \"an\" }, { t = 0.2, name = \"aus\" }]\n");
    place.put("games/plain/dist/old.toml", "[a]\nevent = [{ t = 0.1, name = \"gone\" }]\n");
    assert_eq!((hears("an"), hears("aus")), (String::new(), String::new()));
    let gone = hears("gone");
    assert!(gone.starts_with("Hint: scripts/start.luau:2 waits for the marker 'gone'"), "{gone}");
}
#[test]
fn a_cave_without_rock_is_a_mistake() {
    let place = Place::new("den");
    fs::create_dir_all(place.0.join("games/plain/lands")).unwrap();
    let cave = "size = 64\nbase = 2\n[[volume]]\nkind = \"cave\"\nname = \"den\"\nrows = \"0 0 0 4\"\n";
    let says = "lands/hill.toml: [[volume]] 'den' is made of the material 'rock', which is missing in materials.toml";
    let told = |land: &str, materials: &str| {
        place.put("games/plain/lands/hill.toml", land);
        place.put("games/plain/materials.toml", materials);
        let all = place.mistakes("plain");
        assert!(!all.contains("unknown field"), "{all}");
        all.lines().filter(|l| l.starts_with(says)).count()
    };
    assert_eq!(told(cave, ""), 1);
    assert_eq!(told(cave, "[rock]\n"), 0);
    let stone = "[[ground]]\nname = \"stone\"\nsides = true\nmaterial = { set = \"stone\" }\n";
    assert_eq!(told(&format!("{cave}{stone}"), ""), 0);
    assert_eq!(told(&cave.replace("kind", "off = true\nkind"), ""), 0);
}
#[test]
fn a_material_that_the_card_would_refuse_is_a_mistake() {
    let place = Place::new("special");
    place.put("games/plain/materials.toml", "[lamp]\nspecial = \"glass\"\n");
    let says = place.mistakes("plain");
    assert_eq!(says.matches("Material 'lamp': unknown special 'glass'. Allowed: terrain, runes").count(), 1, "{says}");
    place.put("games/plain/materials.toml", "[lamp]\nspecial = \"gem\"\n");
    let says = place.mistakes("plain");
    assert!(!says.contains("special"), "{says}");
}
#[test]
fn an_image_that_nothing_names_is_a_hint() {
    let place = Place::new("images");
    for dir in ["shaders", "lands", "effects"] {
        fs::create_dir_all(place.0.join("games/plain").join(dir)).unwrap();
    }
    let code = "struct Values {\n    float wet = 0;\n    Image cracks;\n}\nvoid surface(inout Surface s, Point p, Values v) {\n    \
                s.color *= v.cracks.wrap(p, 2).rgb;\n}\n";
    place.put("games/plain/shaders/wall.slang", code);
    let told = |values: &str| {
        let own = format!("shader = \"wall\"\nvalues = {{ {values} }}\n");
        let row = format!("{{ shader = \"wall\", values = {{ {values} }} }}");
        place.put("games/plain/materials.toml", &format!("[stone]\n{own}"));
        let ground = format!("[[ground]]\nname = \"meadow\"\nmaterial = {row}\n");
        place.put("games/plain/lands/hill.toml", &format!("size = 64\nsea = 0\nsea_water = {row}\n{ground}"));
        place.put("games/plain/effects/dust.toml", &format!("[[emitter]]\nname = \"puff\"\n{own}"));
        place.put(
            "games/plain/scenes/start.toml",
            &format!("[[water]]\nname = \"pond\"\nsize = [4, 4]\n{own}[[screen]]\nname = \"haze\"\n{own}"),
        );
        images::hints(&Assets::open(&Workspace::shared(HOME, &place.0), "plain").unwrap())
    };
    let all = told("wet = 1");
    let at = [
        "materials.toml, [stone]",
        "lands/hill.toml, [[ground]] 'meadow'",
        "lands/hill.toml, sea_water",
        "effects/dust.toml, [[emitter]] 'puff'",
        "scenes/start.toml, [[water]] 'pond'",
        "scenes/start.toml, [[screen]] 'haze'",
    ];
    assert_eq!(all.len(), at.len(), "{all:#?}");
    for (hint, at) in all.iter().zip(at) {
        assert!(hint.starts_with(&format!("Hint: {at}: shaders/wall.slang has the image 'cracks'")), "{hint}");
    }
    assert_eq!(told("cracks = \"stone\""), [""; 0]);
    assert_eq!(told("cracks = \"\""), [""; 0]);
}
