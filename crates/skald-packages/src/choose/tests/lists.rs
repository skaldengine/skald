use super::*;

#[test]
fn a_game_without_packages_gets_an_empty_lock() {
    let c = case("", "cars 1.0.0").gets("");
    assert_eq!(c.lock.text().unwrap(), "format = 1\n");
}
#[test]
fn the_newest_that_suits_and_what_it_needs() {
    let c =
        case("racing = '1'", "racing 1.0.0\nracing 1.1.0 cars@1.2\ncars 1.2.0\ncars 1.2.10\ncars 1.2.9\ncars 2.0.0");
    let c = c.gets("cars 1.2.10\nracing 1.1.0");
    assert_eq!(c.of("racing").reason(), "new, game.toml asks for racing 1");
    assert_eq!(c.of("cars").reason(), "new, racing needs cars 1.2");
    assert_eq!(c.newer("cars"), "cars 2.0.0 exists, but racing needs cars 1.2");
    assert_eq!(c.newer("racing"), "");
}
#[test]
fn a_lock_is_the_same_byte_for_byte() {
    let c = case("b = '1'\na = '1'", "b 1.0.0\na 1.0.0").gets("a 1.0.0\nb 1.0.0");
    let [a, b] = ["a", "b"].map(|n| sum("skald", n, "1.0.0").to_string());
    let block = |name: &str, sum: &str| {
        format!("\n[[package]]\nname = \"{name}\"\nversion = \"1.0.0\"\nfrom = \"skald\"\nsum = \"{sum}\"\n")
    };
    assert_eq!(c.lock.text().unwrap(), format!("format = 1\n{}{}", block("a", &a), block("b", &b)));
}
#[test]
fn what_is_locked_stays() {
    let list = "cars 1.2.0\ncars 1.3.0\nracing 1.0.0 cars@1.2";
    let c = case("cars = '1'\nracing = '1'", list).locked("cars 1.2.0").gets("cars 1.2.0\nracing 1.0.0");
    assert_eq!(c.of("cars").reason(), "stays as in packages.lock");
    assert_eq!(c.newer("cars"), "cars 1.3.0 exists, skald package update cars takes it");
    assert_eq!(c.of("racing").change, Change::New);
}
#[test]
fn adding_changes_only_what_it_must() {
    let list = "cars 1.2.0\ncars 1.3.0\nmaps 1.0.0\nmaps 1.1.0\nracing 1.1.0 cars@1.3";
    let have = "cars 1.2.0\nmaps 1.0.0";
    let c = case("cars = '1'\nmaps = '1'\nracing = '1'", list).locked(have);
    let c = c.gets("cars 1.3.0\nmaps 1.0.0\nracing 1.1.0");
    assert_eq!(c.of("cars").change, Change::From(version("1.2.0")));
    assert_eq!(c.of("cars").reason(), "instead of 1.2.0, game.toml asks for cars 1, racing needs cars 1.3");
}
#[test]
fn an_older_new_one_goes_before_changing_what_is_locked() {
    let list = "cars 1.2.0\ncars 1.3.0\nracing 1.1.0 cars@1.3\nracing 1.0.0 cars@1.2";
    let c = case("cars = '1'\nracing = '1'", list).locked("cars 1.2.0").gets("cars 1.2.0\nracing 1.0.0");
    assert_eq!(c.newer("racing"), "racing 1.1.0 exists, but needs cars 1.3 and cars 1.2.0 is taken");
}
#[test]
fn a_lock_that_no_longer_suits_the_game_gives_way() {
    let c = case("cars = '2'", "cars 1.2.0\ncars 2.0.0").locked("cars 1.2.0").gets("cars 2.0.0");
    assert_eq!(c.of("cars").reason(), "instead of 1.2.0, game.toml asks for cars 2");
}
#[test]
fn what_nobody_needs_leaves_the_lock() {
    let c = case("cars = '1'", "cars 1.0.0\nmaps 1.0.0").locked("cars 1.0.0\nmaps 1.0.0").gets("cars 1.0.0");
    assert_eq!(c.dropped, ["maps"]);
}
#[test]
fn update_raises_one_or_all() {
    let list = "cars 1.2.0\ncars 1.3.0\nmaps 1.0.0\nmaps 1.1.0";
    let c = case("cars = '1'\nmaps = '1'", list).locked("cars 1.2.0\nmaps 1.0.0");
    c.clone().update("cars").gets("cars 1.3.0\nmaps 1.0.0");
    c.update("all").gets("cars 1.3.0\nmaps 1.1.0");
}
#[test]
fn update_stops_where_the_others_stop() {
    let list = "cars 1.2.0\ncars 2.0.0\nracing 1.0.0 cars@1.2";
    let c = case("cars = '1'\nracing = '1'", list).locked("cars 1.2.0\nracing 1.0.0").update("cars");
    assert_eq!(c.gets("cars 1.2.0\nracing 1.0.0").newer("cars"), "cars 2.0.0 exists, but game.toml asks for cars 1");
}
#[test]
fn a_circle_is_no_problem() {
    let list = "a 1.1.0 b@1.1\na 1.0.0 b@1\nb 1.1.0 c@1\nc 1.0.0 a@1\nb 1.0.0";
    case("a = '1'", list).gets("a 1.1.0\nb 1.1.0\nc 1.0.0");
    case("b = '1'", list).locked("a 1.0.0\nb 1.0.0").gets("b 1.0.0");
}
#[test]
fn a_circle_can_force_a_step_back() {
    case("a = '1'", "a 1.1.0 b@1\na 1.0.0\nb 1.0.0 a@1.2").gets("a 1.0.0");
    case("a = '1'", "a 1.1.0 b@1\nb 1.0.0 a@2")
        .says("game.toml asks for a 1, but b needs a 2. Write a = \"2\" into [packages] of game.toml or remove b");
}
#[test]
fn a_package_that_needs_itself_newer_is_passed_over() {
    case("a = '1'", "a 1.1.0 a@1.2\na 1.0.0 a@1").gets("a 1.0.0");
}
#[test]
fn versions_below_one_count_by_the_second_number() {
    case("a = '0.2'", "a 0.2.4\na 0.3.0").gets("a 0.2.4");
    case("a = '0'", "a 0.2.4\na 0.3.0\na 1.0.0").gets("a 0.3.0");
}
