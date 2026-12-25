use super::*;

const STUDIO: &str = "kit 2.0.0 base@1\nbase 1.0.0";

#[test]
fn a_private_list_gives_what_its_packages_need() {
    case("kit = { version = '2', from = 'studio' }", "base 1.5.0\nkit 2.5.0")
        .list("studio", STUDIO)
        .gets("base 1.0.0 studio\nkit 2.0.0 studio");
}
#[test]
fn no_way_leads_from_a_private_list_to_the_one_of_skald() {
    let list = "kit 2.0.0 base@1";
    case("kit = { version = '2', from = 'studio' }", "base 1.5.0").list("studio", list).says(
        "kit needs base 1, but the list 'studio' does not have it. The list of Skald has a package of this name: if it \
         is the right one, write base = \"1\" into [packages] of game.toml",
    );
    case("kit = { version = '2', from = 'studio' }", "kit 2.0.0").list("studio", "base 1.0.0").says(
        "game.toml asks for kit 2, but the list 'studio' does not have it. The list of Skald has a package of this \
         name: if it is the right one, write kit = \"2\" into [packages] of game.toml",
    );
}
#[test]
fn the_game_can_name_the_way() {
    case("kit = { version = '2', from = 'studio' }\nbase = '1'", "base 1.5.0")
        .list("studio", STUDIO)
        .gets("base 1.5.0\nkit 2.0.0 studio");
}
#[test]
fn a_name_from_two_lists_needs_a_word_of_the_game() {
    let c = case("kit = { version = '2', from = 'studio' }\nmaps = '1'", "base 1.5.0\nmaps 1.0.0 base@1");
    c.list("studio", STUDIO).says(
        "kit takes base from the list 'studio', maps from the list of Skald. Write into [packages] of game.toml which \
         one counts",
    );
}
#[test]
fn a_list_that_is_not_there() {
    case("kit = { version = '2', from = 'studio' }", "kit 2.0.0").says(
        "game.toml asks for kit 2 from the list 'studio', which is not loaded. Its address belongs under [registries]: \
         studio = \"https://…/index.json\"",
    );
    let mut c = case("cars = '1'", "");
    c.lists.clear();
    c.says("game.toml asks for cars 1, but the list of Skald is not loaded yet. Load it once with a connection");
}
#[test]
fn a_change_of_the_list_leaves_the_lock_behind() {
    case("base = { version = '1', from = 'studio' }", "base 1.0.0")
        .list("studio", "base 1.0.0\nbase 1.1.0")
        .locked("base 1.0.0")
        .gets("base 1.1.0 studio");
}
#[test]
fn a_folder_of_the_game_always_wins() {
    let c = case("cars = '1'\nracing = '1'", "cars 1.9.0\nracing 1.0.0 cars@1.2").folder("cars 1.2.0 maps@1");
    let list = c.clone().list("skald", "cars 1.9.0\nracing 1.0.0 cars@1.2\nmaps 1.0.0");
    let c = list.gets("cars 1.2.0 folder\nmaps 1.0.0\nracing 1.0.0");
    assert_eq!((&c.lock.get("cars").unwrap().sum, c.newer("cars")), (&None, ""));
}
#[test]
fn a_folder_with_the_wrong_version_says_so() {
    case("racing = '1'", "cars 1.9.0\nracing 1.0.0 cars@1.2")
        .folder("cars 1.1.0")
        .says("racing needs cars 1.2, but its folder has 1.1.0. Take a newer one or remove racing");
}
#[test]
fn git_and_folder_need_no_version() {
    let game = format!("lanterns = {{ git = '{GIT}', tag = 'v0.4.0' }}\ntools = {{ path = '../tools' }}");
    let c = case(&game, "fog 1.0.0").git("lanterns 0.4.0 fog@1 tools@2").folder("tools 2.1.0");
    let c = c.gets(&format!("fog 1.0.0\nlanterns 0.4.0 git {GIT}\ntools 2.1.0 folder"));
    let lanterns = c.lock.get("lanterns").unwrap();
    assert_eq!((&lanterns.commit, lanterns.tag.as_deref()), (&Some(commit()), Some("v0.4.0")));
    assert_eq!(c.of("lanterns").reason(), "new, game.toml names git https://github.com/mira/lanterns");
    assert_eq!(c.of("tools").reason(), "new, game.toml names its folder, lanterns needs tools 2");
}
#[test]
fn another_tag_for_the_same_commit_changes_only_the_lock() {
    let mut c = case(&format!("lanterns = {{ git = '{GIT}', tag = 'v0.4.0' }}"), "").git("lanterns 0.4.0");
    c.lock = c.choose().unwrap().lock;
    for (at, tag) in [("tag = 'stable'", Some("stable")), ("rev = '4be1c07f'", None)] {
        c.game = toml::from_str(&format!("lanterns = {{ git = '{GIT}', {at} }}")).unwrap();
        let choice = c.choose().unwrap();
        assert_eq!(
            (choice.lock.get("lanterns").unwrap().tag.as_deref(), choice.of("lanterns").change),
            (tag, Change::Same)
        );
    }
}
#[test]
fn git_and_folder_have_to_be_there() {
    let game = format!("lanterns = {{ git = '{GIT}', tag = 'v0.4.0' }}");
    case(&game, "lanterns 0.4.0").says(
        "game.toml names git https://github.com/mira/lanterns for lanterns, which is not loaded yet. Load it once with \
         a connection",
    );
    case("tools = { path = '../tools' }", "tools 1.0.0")
        .says("game.toml names the folder ../tools for tools, but there is no package in it");
}
#[test]
fn a_package_with_another_name_is_refused() {
    let mut c = case("tools = { path = '../tools' }", "").folder("lamps 1.0.0");
    let lamps = c.found.remove("lamps").unwrap();
    c.found.insert("tools".into(), lamps);
    c.says("the package for tools calls itself lamps in its package.toml. Use the same name in both");
}
#[test]
fn the_names_of_lists_are_checked() {
    use crate::source::Registries;
    let read = |text: &str| toml::from_str::<Registries>(text).map_err(|e| e.message().to_string());
    let good = read("studio = 'https://a.b/index.json'\nold_2 = 'https://a.b:8080/old.json'").unwrap();
    assert_eq!(good.get("studio"), Some("https://a.b/index.json"));
    assert_eq!((good.get("skald"), good.names().count()), (None, 2));
    assert_eq!(Registries::token("old_2"), "SKALD_TOKEN_OLD_2");
    for name in ["skald", "folder", "git", "My", "'a-b'", "'../a'", "''"] {
        let e = read(&format!("{name} = 'https://a.b/c'")).unwrap_err();
        assert!(e.contains("cannot be the name of a list"), "{name}: {e}");
    }
    for (address, why) in [
        ("http://a.b/c", "begins with https://"),
        ("https://", "begins with https://"),
        ("https:///c", "begins with https://"),
        ("https://a.b/c d", "begins with https://"),
        ("https://me:secret@a.b/c", "SKALD_TOKEN_STUDIO"),
    ] {
        let e = read(&format!("studio = '{address}'")).unwrap_err();
        assert!(e.contains(why) && !e.contains("secret"), "{address}: {e}");
    }
}
