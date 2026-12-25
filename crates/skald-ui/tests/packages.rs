use skald_files::Workspace;
use skald_ui::{Folder, settings::Settings, texts::Texts};
use std::path::PathBuf;

const GAME: &str =
    "title = \"t\"\nstart = \"s\"\nlanguages = [\"en\", \"de\"]\n[packages]\nlamps = \"1\"\nlights = \"1\"\n";
const INPUT: &str = r#"
[[group]]
name = "lamps"
[[action]]
name = "lamp"
group = "lamps"
keys = ["KeyL"]
[[action]]
name = "dim"
group = "lamps"
keys = ["KeyK"]
"#;
const SETTINGS: &str = r#"
[[group]]
name = "lamps"
label = "Lamps"
[[option]]
key = "lamps.glow"
range = [0, 10]
default = 5
[[option]]
key = "lamps.moths"
default = true
"#;

struct Place(PathBuf);
impl Place {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-ui-packages-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let place = Self(dir);
        place.put("game.toml", GAME);
        for p in ["lamps", "lights"] {
            place.put(&format!("packages/{p}/package.toml"), &format!("name = \"{p}\"\nversion = \"1.0.0\"\n"));
        }
        place
    }
    fn put(&self, path: &str, text: &str) -> &Self {
        let path = self.0.join("games/t").join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
        self
    }
    fn folder(&self) -> Folder {
        Folder::open(&Workspace::flat(&self.0), "t").unwrap()
    }
    fn settings(&self) -> Settings {
        Settings::new(&self.folder()).unwrap()
    }
    fn wrong(&self) -> String {
        Settings::new(&self.folder()).err().map(|e| format!("{e:#}")).unwrap_or_default()
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn a_package_brings_actions_and_the_game_wins() {
    let place = Place::new("actions");
    place.put("packages/lamps/input.toml", INPUT);
    let s = place.settings();
    assert_eq!(s.actions.get("lamp").unwrap().keys, ["KeyL"]);

    place.put("input.toml", "only = [\"use\"]\n[look]\npad = [90, 60]\n[[action]]\nname = \"lamp\"\nkeys = [\"KeyO\"]");
    let s = place.settings();
    let lamp = s.actions.get("lamp").unwrap();
    assert_eq!((lamp.keys.as_slice(), lamp.group.as_str()), (&["KeyO".to_string()][..], "lamps"));
    assert_eq!((s.actions.look.mouse, s.actions.look.pad), (0.075, [90.0, 60.0]));
    assert!(!s.actions.get("dim").unwrap().off && s.actions.get("attack").unwrap().off);
}
#[test]
fn a_package_cannot_take_actions_away() {
    let place = Place::new("only");
    place.put("packages/lamps/input.toml", "only = [\"use\"]");
    let e = place.wrong();
    assert!(e.contains("lamps") && e.contains("a package cannot say only"), "{e}");
    place.put("packages/lamps/input.toml", "[[action]]\nname = \"lamp\"\nfixed = true");
    assert!(place.wrong().contains("Action 'lamp': a package cannot say fixed"), "{}", place.wrong());
    place.put("packages/lamps/input.toml", "[look]\nmouse = 0.2");
    assert!(place.wrong().contains("a package cannot say [look]"), "{}", place.wrong());
}
#[test]
fn a_package_replaces_what_the_engine_has_only_if_the_game_says_so() {
    let place = Place::new("replaces");
    let option = "[[option]]\nkey = \"sound.music\"\nrange = [0, 10]\ndefault = 3";
    for (file, text, key) in [
        ("input.toml", "[[action]]\nname = \"attack\"\nkeys = [\"KeyL\"]", "actions/attack"),
        ("input.toml", "[[group]]\nname = \"combat\"\nlabel = \"Lamps\"", "groups/combat"),
        ("settings.toml", option, "options/sound.music"),
        ("settings.toml", "[defaults]\n\"sound.music\" = 3", "options/sound.music"),
        ("settings.toml", "hide = [\"sound.music\"]", "options/sound.music"),
        ("settings.toml", "[[group]]\nname = \"sound\"\nlabel = \"Lamps\"", "groups/sound"),
    ] {
        place.put(&format!("packages/lamps/{file}"), text).put("game.toml", GAME);
        let e = place.wrong();
        assert!(e.contains(file) && e.contains("the package 'lamps' and the engine both have"), "{key}: {e}");
        assert!(e.contains(&format!("write \"{key}\" = \"lamps\" under [replaces]")), "{key}: {e}");
        place.put("game.toml", &format!("{GAME}[replaces]\n\"{key}\" = \"lamps\"\n"));
        assert_eq!(place.wrong(), "", "{key}");
        let s = place.settings();
        assert_eq!(s.catalog.list.iter().filter(|o| o.key == "sound.music").count(), 1);
        assert_eq!(s.catalog.groups.iter().filter(|g| g.name == "sound").count(), 1);
        for file in ["input.toml", "settings.toml"] {
            place.put(&format!("packages/lamps/{file}"), "");
        }
    }
    place.put("packages/lamps/input.toml", "[[action]]\nname = \"attack\"\nkeys = [\"KeyL\"]");
    place.put("game.toml", &format!("{GAME}[replaces]\n\"actions/attack\" = \"lamps\"\n"));
    assert_eq!(place.settings().actions.get("attack").unwrap().keys, ["KeyL"]);
}
#[test]
fn a_package_brings_options_and_the_game_wins() {
    let place = Place::new("options");
    place.put("packages/lamps/settings.toml", SETTINGS);
    let s = place.settings();
    assert_eq!(s.catalog.get("lamps.glow").unwrap().default.to_string(), "5");

    place.put("settings.toml", "[defaults]\n\"lamps.glow\" = 7\n[[group]]\nname = \"lamps\"\nlabel = \"Light\"");
    let s = place.settings();
    assert_eq!(s.catalog.get("lamps.glow").unwrap().default.to_string(), "7");
    assert_eq!(s.catalog.groups.iter().filter(|g| g.name == "lamps").count(), 1);

    place.put("settings.toml", "[[option]]\nkey = \"lamps.moths\"\nvalues = [\"few\", \"many\"]\ndefault = \"few\"");
    let s = place.settings();
    assert_eq!(s.catalog.get("lamps.moths").unwrap().kind(), "choice");
    assert_eq!(s.catalog.list.iter().filter(|o| o.key == "lamps.moths").count(), 1);

    place.put("packages/lights/settings.toml", "languages = [\"en\"]");
    let e = place.wrong();
    assert!(e.contains("lights") && e.contains("a package cannot set languages"), "{e}");
}
#[test]
fn a_package_brings_texts_and_the_game_wins() {
    let place = Place::new("texts");
    place.put("packages/lamps/texts/en.toml", "[lamp]\non = \"On\"\noff = \"Off\"\nhum = \"Hums\"");
    place.put("packages/lamps/texts/de.toml", "[lamp]\non = \"An\"\noff = \"Aus\"");
    place.put("texts/en.toml", "[lamp]\noff = \"Dark\"");
    let read = |t: &Texts, key: &str| t.raw(key, None).unwrap_or_default();
    let t = Texts::load(&place.folder()).unwrap();
    t.select("en", &[]).unwrap();
    assert_eq!((read(&t, "lamp.on"), read(&t, "lamp.off")), ("On".into(), "Dark".into()));
    t.select("de", &[]).unwrap();
    assert_eq!((read(&t, "lamp.on"), read(&t, "lamp.off")), ("An".into(), "Dark".into()));
    assert_eq!(read(&t, "lamp.hum"), "Hums");
    assert_eq!(t.base().keys().collect::<Vec<_>>(), ["lamp.off"]);

    place.put("texts/de.toml", "[lamp]\non = \"Leuchtet\"\noff = \"Dunkel\"");
    t.select("de", &[]).unwrap();
    assert_eq!((read(&t, "lamp.on"), read(&t, "lamp.off")), ("Leuchtet".into(), "Dunkel".into()));
}
#[test]
fn the_first_package_counts_until_the_clash_is_settled() {
    let place = Place::new("both");
    for (p, key) in [("lamps", "KeyL"), ("lights", "KeyO")] {
        place.put(&format!("packages/{p}/input.toml"), &format!("[[action]]\nname = \"lamp\"\nkeys = [\"{key}\"]"));
    }
    assert_eq!(place.settings().actions.get("lamp").unwrap().keys, ["KeyL"]);
    let clashes = place.folder().packs.clashes().join("\n");
    assert!(clashes.contains("'lamps' and 'lights' both bring the action 'lamp' in input.toml"), "{clashes}");
}
