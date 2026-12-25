use super::{
    Bench, TOKEN, failed,
    server::{Server, Trick},
    studio,
};
use crate::{Code, INDEX, Registry};
use std::fs;

const LIST: &str = include_str!("../../../skald-packages/tests/files/index.json");
const PATH: &str = "/index.json";

#[test]
fn a_list_that_did_not_change_is_not_sent_again() {
    let (bench, server) = (Bench::new("not-modified"), Server::start());
    server.put(PATH, LIST);
    let registry = studio(&server, None);
    let first = bench.loader().list(&registry).unwrap();
    let second = bench.loader().list(&registry).unwrap();
    assert!(first.index == second.index && first.old.is_none() && second.old.is_none());
    assert_eq!(first.index.get("racing").unwrap().versions.len(), 2);
    let tags = server.heard(PATH, "if-none-match");
    assert!(tags[0].is_none() && tags[1].is_some());
}

#[test]
fn a_changed_list_replaces_the_old_one() {
    let (bench, server) = (Bench::new("changed"), Server::start());
    server.put(PATH, LIST);
    let registry = studio(&server, None);
    bench.loader().list(&registry).unwrap();
    server.put(PATH, r#"{"format": 1, "packages": []}"#);
    assert!(bench.loader().list(&registry).unwrap().index.packages.is_empty());
    assert!(bench.offline().list(&registry).unwrap().index.packages.is_empty());
}

#[test]
fn the_last_good_list_is_used_when_nothing_better_comes() {
    let (bench, server) = (Bench::new("last-good"), Server::start());
    let registry = studio(&server, None);
    assert_eq!(failed(bench.offline().list(&registry)).0, Code::Missing);
    assert_eq!(failed(bench.loader().list(&registry)).0, Code::Gone);
    server.put(PATH, LIST);
    let good = bench.loader().list(&registry).unwrap().index;
    assert_eq!(bench.offline().list(&registry).unwrap().index, good);
    server.trick(PATH, Trick::Status(500), 1);
    server.trick(PATH, Trick::CutAt(10), 1);
    server.put(PATH, "<html>Please log in to this network</html>");
    for code in [Code::Server, Code::Offline, Code::Answer] {
        let list = bench.loader().list(&registry).unwrap();
        assert_eq!((list.index, list.old.unwrap().code), (good.clone(), code));
    }
}

#[test]
fn a_kept_list_belongs_to_its_address() {
    let (bench, one, two) = (Bench::new("address"), Server::start(), Server::start());
    one.put(PATH, LIST);
    bench.loader().list(&studio(&one, None)).unwrap();
    assert_eq!(failed(bench.offline().list(&studio(&two, None))).0, Code::Missing);
    assert_eq!(failed(bench.loader().list(&studio(&two, None))).0, Code::Gone);
}

#[test]
fn a_damaged_copy_is_loaded_again() {
    let (bench, server) = (Bench::new("damaged"), Server::start());
    server.put(PATH, LIST);
    let registry = studio(&server, None);
    bench.loader().list(&registry).unwrap();
    fs::write(bench.store.list("studio").unwrap(), "{ half").unwrap();
    assert!(bench.loader().list(&registry).unwrap().old.is_none());
    assert_eq!(server.heard(PATH, "if-none-match"), [None, None]);
}

#[test]
fn a_closed_list_says_where_the_login_belongs() {
    let (bench, server) = (Bench::new("closed"), Server::start());
    server.put(PATH, LIST);
    server.close(PATH, TOKEN);
    let (code, text) = failed(bench.loader().list(&studio(&server, None)));
    assert_eq!((code, text.contains("SKALD_TOKEN_STUDIO is not set")), (Code::Login, true), "{text}");
    let (code, text) = failed(bench.loader().list(&studio(&server, Some("wrong"))));
    assert_eq!((code, text.contains("not accepted")), (Code::Login, true), "{text}");
    assert!(bench.loader().list(&studio(&server, Some(TOKEN))).is_ok());
}

#[test]
fn a_list_has_a_plain_name_and_an_address() {
    for name in ["skald", "git", "folder", "../x", "Studio", ""] {
        assert_eq!(failed(Registry::with(name, "https://studio.example/index.json", None)).0, Code::Address);
    }
    for address in ["studio.example", "", "/index.json", "https://"] {
        assert_eq!(failed(Registry::with("studio", address, None)).0, Code::Address, "{address}");
    }
    assert!(INDEX.starts_with("https://") && Registry::skald().name() == "skald");
}

#[test]
#[ignore = "needs the internet"]
fn the_real_list_and_a_real_tag_can_be_read() {
    let bench = Bench::new("real");
    let net = crate::Net::new();
    let loader = crate::Loader { net: Some(&net), ..bench.loader() };
    for _ in 0..2 {
        let list = loader.list(&Registry::skald()).unwrap();
        assert!(list.old.is_none(), "{:?}", list.old);
    }
    let repo = crate::github::Repo::of("https://github.com", "https://github.com/skaldengine/skald").unwrap();
    let commit = repo.commit(&net, &skald_packages::source::At::Tag("v0.2.1".into())).unwrap();
    assert_eq!(commit.to_string(), "e0cc27789d7c39c7dc55dc39732b537d8c407c80");
    let ask = crate::net::Ask { url: &repo.archive(&commit), login: None, headers: &[], limit: None };
    assert_eq!(net.ask(&ask).unwrap().status().as_u16(), 200);
}
