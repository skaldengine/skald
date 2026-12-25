use super::*;

#[test]
fn the_newest_for_this_skald_is_taken_and_the_newer_one_named() {
    let list = "racing 2.0.0 skald@0.4\nracing 1.1.0 skald@0.3\nracing 1.0.0 skald@0.3";
    let c = case("racing = '1'", list).gets("racing 1.1.0");
    assert_eq!(c.newer("racing"), "racing 2.0.0 exists, but needs Skald 0.4");
}
#[test]
fn too_new_for_this_skald() {
    let say = "game.toml asks for racing 2, but racing 2.0.0 needs Skald 0.4 and this is 0.3.2. Take a newer Skald or \
               another version of racing";
    case("racing = '2'", "racing 2.0.0 skald@0.4\nracing 1.0.0 skald@0.3").says(say);
    case("racing = '2'", "racing 2.0.0 skald@0.3.3").says(&say.replace("Skald 0.4 ", "Skald 0.3.3 "));
    case("racing = '2'", "racing 2.0.0 skald@0.3.2").gets("racing 2.0.0");
}
#[test]
fn untested_is_taken_only_when_told() {
    let c = case("racing = '1'", "racing 1.0.0 skald@0.3").skald("0.4.0");
    c.says(
        "game.toml asks for racing 1, but racing 1.0.0 was made for Skald 0.3 and nobody has tried it with 0.4.0. Try \
         it anyway with --untested",
    );
    let c = c.untested().gets("racing 1.0.0");
    assert_eq!(c.of("racing").warnings, ["racing 1.0.0 was made for Skald 0.3 and nobody has tried it with 0.4.0"]);
}
#[test]
fn works_makes_an_older_package_fit() {
    let list = "racing 1.1.0 skald@0.3\nracing 1.0.0 skald@0.3; works 0.3 0.4";
    let c = case("racing = '1'", list).skald("0.4.1");
    let got = c.gets("racing 1.0.0");
    assert_eq!(got.newer("racing"), "racing 1.1.0 exists, but nobody has tried it with Skald 0.4.1 yet");
    assert!(got.of("racing").warnings.is_empty());
    c.untested().gets("racing 1.0.0");
}
#[test]
fn an_untested_one_in_the_lock_stays_with_a_warning() {
    let c = case("racing = '1'", "racing 1.0.0 skald@0.3").skald("0.4.0").locked("racing 1.0.0");
    assert_eq!(c.gets("racing 1.0.0").of("racing").warnings.len(), 1);
    c.update("all").gets("racing 1.0.0");
}
#[test]
fn a_lock_from_a_newer_skald_steps_back() {
    let list = "racing 1.1.0 skald@0.4\nracing 1.0.0 skald@0.3";
    let c = case("racing = '1'", list).locked("racing 1.1.0").gets("racing 1.0.0");
    assert_eq!(c.of("racing").change, Change::From(version("1.1.0")));
    assert_eq!(c.newer("racing"), "racing 1.1.0 exists, but needs Skald 0.4");
}
#[test]
fn a_part_of_the_engine_has_to_be_there() {
    case("a = '1'", "a 1.1.0; native wings\na 1.0.0; native cars").gets("a 1.0.0");
    case("a = '1'", "a 1.1.0; native wings").says(
        "game.toml asks for a 1, but a 1.1.0 switches on 'wings', which Skald 0.3.2 does not have. Take a newer Skald \
         or another version of a",
    );
}
#[test]
fn withdrawn_is_never_chosen_anew() {
    let list = "racing 1.1.0; withdrawn It loses times.\nracing 1.0.0";
    let c = case("racing = '1'", list).gets("racing 1.0.0");
    assert_eq!(c.newer("racing"), "");
    case("racing = '1.1'", list).says("game.toml asks for racing 1.1, but racing 1.1.0 was withdrawn: It loses times");
}
#[test]
fn withdrawn_in_the_lock_goes_on_with_a_warning() {
    let list = "racing 1.0.0; withdrawn It loses times. Use 1.0.1\nracing 1.0.1\nracing 1.1.0 skald@0.4";
    let c = case("racing = '1'", list).locked("racing 1.0.0");
    let warning = "racing 1.0.0 was withdrawn: It loses times. Use 1.0.1. skald package update racing takes 1.0.1";
    assert_eq!(c.gets("racing 1.0.0").of("racing").warnings, [warning]);
    c.update("racing").gets("racing 1.0.1");
    let alone = case("racing = '1'", "racing 1.0.0; withdrawn Broken").locked("racing 1.0.0");
    let warning = "racing 1.0.0 was withdrawn: Broken. There is no other version yet that suits";
    assert_eq!(alone.gets("racing 1.0.0").of("racing").warnings, [warning]);
    alone.update("all").gets("racing 1.0.0");
}
#[test]
fn blocked_is_refused_also_in_the_lock() {
    let list = "racing 1.1.0; blocked It steals saves\nracing 1.0.0";
    let c = case("racing = '1'", list);
    c.gets("racing 1.0.0");
    let c = c.locked("racing 1.1.0");
    c.says(
        "racing 1.1.0 in packages.lock is blocked: It steals saves. Take another version with skald package update \
         racing, or write allow_blocked = [\"racing 1.1.0\"] at the top of game.toml",
    );
    c.clone().update("racing").gets("racing 1.0.0");
    let got = c.allow("racing 1.1.0").gets("racing 1.1.0");
    let warning = "racing 1.1.0 is blocked: It steals saves. It is here only because game.toml allows it";
    assert_eq!(got.of("racing").warnings, [warning]);
}
#[test]
fn only_blocked_ones_are_no_choice() {
    let c = case("racing = '1'", "racing 1.0.0; blocked It steals saves");
    c.says("game.toml asks for racing 1, but racing 1.0.0 is blocked: It steals saves");
    c.clone().allow("racing 1.0.1").says("game.toml asks for racing 1, but racing 1.0.0 is blocked: It steals saves");
    c.allow("racing 1.0.0").gets("racing 1.0.0");
}
#[test]
fn what_may_be_allowed_has_a_form() {
    let read = |text: &str| Allowed::try_from(text.to_string());
    assert_eq!(read("cars 1.0.0").unwrap(), Allowed { name: "cars".into(), version: version("1.0.0") });
    for bad in ["cars", "cars 1.0", "cars  1.0.0", "Cars 1.0.0", "cars 1.0.0 b", ""] {
        assert!(read(bad).unwrap_err().contains("name and whole version"), "{bad}");
    }
}
#[test]
fn a_published_version_that_changed_is_refused() {
    let mut c = case("cars = '1'", "cars 1.0.0").locked("cars 1.0.0");
    c.lock.package[0].sum = Some(sum("other", "cars", "1.0.0"));
    let say = "cars 1.0.0 from the list of Skald is not the one in packages.lock, its sum is another. A published \
               version never changes: do not use it before its author has explained this";
    c.says(say);
    c.update("all").says(say);
}
#[test]
fn a_locked_version_that_the_list_does_not_know() {
    let c = case("cars = '1'", "cars 1.0.0").locked("cars 1.2.0");
    c.says(
        "cars 1.2.0 is in packages.lock, but the list of Skald does not have this version. Load the list again, or \
         take another version with skald package update cars",
    );
    c.update("cars").gets("cars 1.0.0");
}
#[test]
fn text_from_a_list_cannot_write_on_the_screen() {
    let mut c = case("a = '1'", "a 1.0.0");
    let long = format!("\u{1b}[2J\n{}", "x".repeat(900));
    c.lists.get_mut("skald").unwrap().packages[0].versions[0].withdrawn = Some(long);
    let e = c.choose().unwrap_err().to_string();
    assert!(!e.contains(char::is_control) && e.len() < 500, "{e}");
}
