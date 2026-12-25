use super::*;

const GUNS: &str = "arena 1.0.0 weapons@2\nracing_guns 1.3.0 weapons@1.4\nweapons 2.0.0\nweapons 1.4.0";

#[test]
fn a_step_back_solves_a_conflict() {
    let list = format!("{GUNS}\narena 0.9.0 weapons@1");
    let c = case("arena = '0'\nracing_guns = '1'", &list).gets("arena 0.9.0\nracing_guns 1.3.0\nweapons 1.4.0");
    assert_eq!(c.newer("arena"), "arena 1.0.0 exists, but game.toml asks for arena 0");
    let list = "arena 1.1.0 weapons@2\narena 1.0.0 weapons@1\nguns 1.0.0 weapons@1.4\nweapons 2.0.0\nweapons 1.4.0";
    let c = case("arena = '1'\nguns = '1'", list).gets("arena 1.0.0\nguns 1.0.0\nweapons 1.4.0");
    assert_eq!(c.newer("arena"), "arena 1.1.0 exists, but needs weapons 2 and weapons 1.4.0 is taken");
}
#[test]
fn two_that_do_not_go_together_are_named() {
    case("arena = '1'\nracing_guns = '1'", GUNS).says(
        "arena needs weapons 2, but racing_guns needs weapons 1.4. Remove one of them or wait for a newer racing_guns",
    );
}
#[test]
fn game_and_package_do_not_go_together() {
    case("racing_guns = '1'\nweapons = '2'", GUNS).says(
        "game.toml asks for weapons 2, but racing_guns needs weapons 1.4. Write weapons = \"1.4\" into [packages] of \
         game.toml or wait for a newer racing_guns",
    );
    case("arena = '1'\nweapons = '1'", GUNS).says(
        "game.toml asks for weapons 1, but arena needs weapons 2. Write weapons = \"2\" into [packages] of game.toml \
         or remove arena",
    );
}
#[test]
fn several_conflicts_are_solved_together() {
    let list = "
        a 1.2.0 x@2
        a 1.1.0 x@1 y@2
        a 1.0.0 x@1 y@1
        b 1.1.0 y@2 x@1
        b 1.0.0 y@1
        c 1.0.0 x@1 y@1
        x 1.0.0
        x 2.0.0
        y 1.0.0
        y 2.0.0";
    case("a = '1'\nb = '1'\nc = '1'", list).gets("a 1.0.0\nb 1.0.0\nc 1.0.0\nx 1.0.0\ny 1.0.0");
}
#[test]
fn of_several_conflicts_without_a_way_out_one_is_named() {
    let list = "a 1.0.0 x@2\nb 1.0.0 x@1\nc 1.0.0 y@2\nd 1.0.0 y@1\nx 1.0.0\nx 2.0.0\ny 1.0.0\ny 2.0.0";
    case("a = '1'\nb = '1'\nc = '1'\nd = '1'", list)
        .says("a needs x 2, but b needs x 1. Remove one of them or wait for a newer b");
    case("c = '1'\nd = '1'", list).says("c needs y 2, but d needs y 1. Remove one of them or wait for a newer d");
}
#[test]
fn a_conflict_deep_below_moves_the_top() {
    let list = "
        a 1.1.0 b@1.1
        a 1.0.0 b@1
        b 1.1.0 c@1.1
        b 1.0.0 c@1
        c 1.1.0 d@2
        c 1.0.0 d@1
        d 2.0.0
        d 1.0.0
        z 1.0.0 d@1";
    case("a = '1'\nz = '1'", list).gets("a 1.0.0\nb 1.0.0\nc 1.0.0\nd 1.0.0\nz 1.0.0");
}
#[test]
fn a_name_or_version_that_is_not_there() {
    let list = "cars 1.2.0\ncars 2.0.0\nracing 1.0.0 wheels@1";
    case("cras = '1'", list).says(
        "game.toml asks for cras 1, but the list of Skald does not have it. Look at the name, or write into \
         [packages] of game.toml where it comes from",
    );
    case("racing = '1'", list).says(
        "racing needs wheels 1, but the list of Skald does not have it. Look at the name, or write into [packages] of \
         game.toml where it comes from",
    );
    case("cars = '1.4'", list)
        .says("game.toml asks for cars 1.4, but the list of Skald has none that suits, the newest is 2.0.0");
    case("'../cars' = '1'", list).says(
        "'../cars' cannot be a package. A name has only a-z, 0-9 and _, and is not 'skald', 'engine', 'game' or a \
         word that Windows keeps, such as 'con'",
    );
}
#[test]
fn an_example_is_no_package() {
    case("kart_race = '0'", "kart_race 0.1.0")
        .says("game.toml asks for kart_race 0, but that is an example and not a package. Take it out of [packages]");
}
#[test]
fn a_missing_need_is_passed_over_if_an_older_one_does_without() {
    let c = case("a = '1'", "a 1.1.0 gone@1\na 1.0.0").gets("a 1.0.0");
    assert_eq!(c.newer("a"), "a 1.1.0 exists, but needs gone 1, of which no version suits");
}
