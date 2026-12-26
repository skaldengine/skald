use super::{
    Bench, archive, failed, locked, package,
    server::Server,
    studio,
    zips::{Item, zip},
};
use crate::{Code, LIST_OF_EXAMPLES, Registry};
use skald_packages::source::{Origin, Registries};

const PICTURE: &str = "/pictures/garden.jpg";

fn house(server: &Server) -> Registry {
    Registry::with(LIST_OF_EXAMPLES, &format!("{}/examples.json", server.url), None).unwrap()
}
fn garden() -> Vec<Item> {
    let info = "format = 2\nname = \"garden\"\nversion = \"0.1.0\"\nkind = \"example\"\n";
    vec![Item::new("package.toml", info), Item::new("game.toml", "title = \"Garden\"\n")]
}

#[test]
fn an_example_is_kept_beside_a_package_of_the_same_name() {
    let (bench, server) = (Bench::new("examples"), Server::start());
    let (game, part) = (garden(), package("garden", "0.1.0"));
    let (zipped, other) = (zip(&game), zip(&part));
    let here = archive(&server.put("/example.zip", zipped.clone()), &zipped);
    let there = archive(&server.put("/package.zip", other.clone()), &other);
    let from = Origin::Registry(LIST_OF_EXAMPLES.into());
    let example = locked("garden", "0.1.0", from.clone(), &game);
    let dir = bench.loader().from_list(&house(&server), &example, &here).unwrap();
    assert!(dir.join("game.toml").is_file());
    let own = locked("garden", "0.1.0", super::from_studio(), &part);
    assert_ne!(bench.loader().from_list(&studio(&server, None), &own, &there).unwrap(), dir);
    assert_eq!(bench.offline().from_list(&house(&server), &example, &here).unwrap(), dir);
    assert_eq!(server.asked("/example.zip"), 1);

    let wrong = locked("lanterns", "0.1.0", from, &package("lanterns", "0.1.0"));
    let bytes = zip(&package("lanterns", "0.1.0"));
    let sent = archive(&server.put("/wrong.zip", bytes.clone()), &bytes);
    let (code, text) = failed(bench.loader().from_list(&house(&server), &wrong, &sent));
    assert_eq!((code, text.contains("this is a package and no example")), (Code::Content, true), "{text}");
}

#[test]
fn a_picture_is_loaded_once() {
    let (bench, server) = (Bench::new("pictures"), Server::start());
    let house = house(&server);
    let url = server.put(PICTURE, [0xff, 0xd8, 0xff, 0xe0, 1, 2, 3]);
    assert_eq!(failed(bench.offline().picture(&house, &url)).0, Code::Missing);
    let file = bench.loader().picture(&house, &url).unwrap();
    assert_eq!(std::fs::read(&file).unwrap().len(), 7);
    assert_eq!(bench.offline().picture(&house, &url).unwrap(), file);
    assert_eq!(server.asked(PICTURE), 1);
    let page = server.put("/login.jpg", "<html>Please log in to this network</html>");
    assert_eq!(failed(bench.loader().picture(&house, &page)).0, Code::Answer);
    assert_eq!(bench.installed(), [""; 0]);
}

#[test]
fn the_list_of_examples_has_an_address_of_its_own() {
    let none = Registries::default();
    let found = Registry::find(LIST_OF_EXAMPLES, &none, &none).unwrap();
    assert_eq!(found.name(), Registry::examples().name());
    assert!(crate::EXAMPLES.starts_with("https://") && crate::EXAMPLES != crate::INDEX);
}
