use skald_packages::{
    Index, Lock, Manifest, Version, Wish,
    index::{Record, Supplier},
    manifest::{Kind, skald},
    source::{Asked, At, Origin},
};
use std::collections::BTreeMap;

const PACKAGE: &str = include_str!("files/package.toml");
const FIRST: &str = include_str!("files/first_package.toml");
const GAME: &str = include_str!("files/game.toml");
const LOCK: &str = include_str!("files/packages.lock");
const REGISTRY: &str = include_str!("files/registry.toml");
const INDEX: &str = include_str!("files/index.json");

fn wish(text: &str) -> Wish {
    Wish::of(text).unwrap()
}
fn said<T>(result: anyhow::Result<T>) -> String {
    format!("{:#}", result.err().expect("it was accepted"))
}
fn asked(line: &str) -> Result<Asked, String> {
    let all: Result<BTreeMap<String, Asked>, _> = toml::from_str(&format!("x = {line}"));
    all.map(|mut a| a.remove("x").unwrap()).map_err(|e| e.message().to_string())
}

#[test]
fn a_manifest_says_what_a_package_is() {
    let m = Manifest::parse(PACKAGE).unwrap();
    assert_eq!((m.format, m.name.as_str(), m.version), (2, "racing", Version([1, 1, 0])));
    assert_eq!((m.title.as_str(), m.tags.len(), &m.kind), ("Racing", 3, &Kind::Package));
    assert_eq!((&m.needs["skald"], &m.needs["cars"]), (&wish("0.3"), &wish("1.2")));
    assert_eq!(Manifest::parse(&toml::to_string(&m).unwrap()).unwrap(), m);
    assert_eq!(m.engine(), skald());
}
#[test]
fn a_manifest_of_today_stays_valid() {
    let m = Manifest::parse(FIRST).unwrap();
    assert_eq!((m.format, m.engine()), (1, skald_packages::ENGINE));
    assert!(m.needs["skald"].takes(m.engine()));
}
#[test]
fn a_manifest_from_later_says_so() {
    let base = "name = 'a'\nversion = '1.0.0'\n";
    assert!(said(Manifest::parse(&format!("format = 3\nfuture = 1\n{base}"))).contains("Take a newer Skald"));
    let e = said(Manifest::parse(&format!("kind = 'mod'\nfuture = 1\n{base}")));
    assert!(e.contains("does not know packages of the kind 'mod'"), "{e}");
    let example = format!("kind = 'example'\n{base}");
    assert_eq!(Manifest::of(&example, &Kind::Example).unwrap().name, "a");
    assert!(said(Manifest::parse(&example)).contains("skald new --example"));
    assert!(said(Manifest::of(base, &Kind::Example)).contains("skald package add"));
    assert!(said(Manifest::parse(&format!("future = 1\n{base}"))).contains("future"));
    assert!(said(Manifest::parse("name = 'A-b'\nversion = '1.0.0'")).contains("only a-z, 0-9 and _"));
}
#[test]
fn a_package_says_that_it_uses_the_network() {
    let base = "name = 'a'\nversion = '1.0.0'\n";
    let read = |head: &str| Manifest::parse(&format!("{head}\n{base}"));
    assert!(read("").unwrap().may_use_network() && !read("format = 2").unwrap().may_use_network());
    let m = read("format = 2\nuses = ['network']").unwrap();
    assert!(m.may_use_network());
    assert_eq!(Manifest::parse(&toml::to_string(&m).unwrap()).unwrap(), m);
    assert!(said(read("format = 2\nuses = ['camera']")).contains("does not know uses = [\"camera\"], only network"));
}
#[test]
fn a_game_names_packages_from_five_places() {
    #[derive(serde::Deserialize)]
    struct Game {
        packages: BTreeMap<String, Asked>,
    }
    let p = toml::from_str::<Game>(GAME).unwrap().packages;
    assert_eq!(p["cars"], Asked::Listed { version: wish("1.2"), from: None });
    assert_eq!(p["kit"], Asked::Listed { version: wish("2"), from: Some("studio".into()) });
    let git = |address: &str, at| Asked::Git { address: address.into(), at };
    assert_eq!(p["lanterns"], git("https://github.com/mira/lanterns", At::Tag("v0.4.0".into())));
    assert_eq!(p["fog"], git("git@github.com:mira/fog.git", At::Rev("4be1c07f".into())));
    assert_eq!(p["tools"], Asked::Folder("../shared/tools".into()));
}
#[test]
fn a_wrong_place_is_explained() {
    for (line, why) in [
        ("'1.x'", "is not a version"),
        ("{ version = 'new' }", "is not a version"),
        ("{ git = 'https://a.b/c' }", "write a version, or"),
        ("{ git = 'https://a.b/c', tag = 'v1', rev = 'ab' }", "write a version, or"),
        ("{ git = 'https://a.b/c', tag = '--all' }", "is not the name of a tag"),
        ("{ git = '/home/c', tag = 'v1' }", "is not an address for Git"),
        ("{ git = 'https://me:secret@a.b/c', tag = 'v1' }", "write no name or password"),
        ("{ path = '../a', version = '1' }", "write a version, or"),
        ("{ version = '1', from = 'My list' }", "cannot be the name of a list"),
        ("{ version = '1', form = 'studio' }", "form"),
    ] {
        let e = asked(line).unwrap_err();
        assert!(e.contains(why), "{line}: {e}");
    }
    assert_eq!(asked("{ version = '1', from = 'skald' }"), asked("'1'"));
}
#[test]
fn a_lock_is_written_the_same_every_time() {
    let mut lock = Lock::parse(LOCK).unwrap();
    assert_eq!(lock.get("kit").unwrap().from, Origin::Registry("studio".into()));
    assert_eq!(lock.get("lanterns").unwrap().from, Origin::Git("https://github.com/mira/lanterns".into()));
    assert_eq!(lock.get("lanterns").unwrap().tag.as_deref(), Some("v0.4.0"));
    assert_eq!(lock.get("tools").unwrap().folder(), None);
    assert!(Lock::parse(&LOCK.replace("tag = \"v0.4.0\"", "")).unwrap().get("lanterns").unwrap().tag.is_none());
    let folder = lock.get("cars").unwrap().folder().unwrap();
    assert!(folder.starts_with("cars-1.2.3-") && folder.len() == "cars-1.2.3-".len() + 8, "{folder}");
    lock.package.reverse();
    assert_eq!(lock.text().unwrap(), LOCK.replace("\r\n", "\n"));
    assert_eq!(Lock::parse(&Lock::default().text().unwrap()).unwrap(), Lock::default());
}
#[test]
fn a_broken_lock_is_refused() {
    let sum = format!("h1:{}", "0a".repeat(32));
    let one = |more: &str| format!("format = 1\n[[package]]\nname = 'a'\nversion = '1.0.0'\n{more}\n");
    let good = one(&format!("from = 'skald'\nsum = '{sum}'"));
    assert!(Lock::parse(&good).is_ok());
    let twice = format!("{good}{}", good.trim_start_matches("format = 1\n"));
    for (text, why) in [
        ("format = 2".to_string(), "Take a newer Skald"),
        (twice, "is there twice"),
        (good.replace("'a'", "'../a'"), "cannot be the name of a package"),
        (one("from = 'skald'"), "needs a sum"),
        (one("from = 'skald'\nsum = 'h1:12'"), "is not a sum"),
        (one(&format!("from = 'git https://a.b/c'\nsum = '{sum}'")), "needs a commit"),
        (one(&format!("from = 'skald'\ntag = 'v1'\nsum = '{sum}'")), "only one from Git"),
        (one("from = '/home/a'"), "is no place for a package"),
        (one("from = 'folder'\nextra = 1"), "extra"),
    ] {
        let e = said(Lock::parse(&text));
        assert!(e.contains(why) && e.contains("packages.lock"), "{text}: {e}");
    }
}
#[test]
fn the_list_names_every_version() {
    let index = Index::parse(INDEX).unwrap();
    let racing = index.get("racing").unwrap();
    let [new, old] = racing.versions.as_slice() else { panic!("two versions") };
    assert_eq!((new.version, new.official, new.brings["scripts"]), (Version([1, 1, 0]), true, 15));
    assert_eq!(new.works, [wish("0.3"), wish("0.4")]);
    assert!(new.withdrawn.is_none() && old.withdrawn.is_some() && old.blocked.is_none());
    assert_eq!(index.get("kart_race").unwrap().kind, Kind::Example);
    assert_eq!(Index::parse(&serde_json::to_string(&index).unwrap()).unwrap(), index);
}
#[test]
fn the_list_of_the_repository_is_read() {
    assert!(Index::parse(include_str!("files/index_empty.json")).unwrap().packages.is_empty());
    let index = Index::parse(include_str!("files/index_one.json")).unwrap();
    let [version] = index.get("test_package").unwrap().versions.as_slice() else { panic!("one version") };
    assert_eq!((version.version, &version.needs["skald"]), (Version([0, 1, 0]), &wish("0.3")));
    assert!(version.official && version.works.is_empty() && version.uses.is_empty());
    assert_eq!((version.brings["scripts"], version.archive.size), (2, 5710));
}
#[test]
fn an_older_skald_reads_a_list_with_new_things_in_it() {
    let text = INDEX.replace("\"kind\": \"example\"", "\"kind\": \"mod\", \"stars\": 5");
    assert_eq!(Index::parse(&text).unwrap().get("kart_race").unwrap().kind, Kind::Other("mod".into()));
    let later = INDEX.replacen("\"format\": 1", "\"format\": 2", 1);
    assert!(said(Index::parse(&later)).contains("Take a newer Skald"));
    let plain = INDEX.replacen("https://github.com/skaldengine/packages/releases", "http://a.b", 1);
    assert!(said(Index::parse(&plain)).contains("does not begin with https://"));
    let twice = INDEX.replace("kart_race", "racing");
    assert!(said(Index::parse(&twice)).contains("is there twice"));
}
#[test]
fn a_record_of_the_registry_is_checked() {
    let r = Record::parse(REGISTRY).unwrap();
    assert_eq!((r.name.as_str(), r.owner.as_str(), r.version.len()), ("racing", "skaldengine", 2));
    assert_eq!(r.version[0].source, Supplier::Official);
    assert!(r.version[1].withdrawn.as_ref().unwrap().contains("Use 1.0.1"));
    let index = Index::parse(INDEX).unwrap();
    let same = |n: usize| index.get("racing").unwrap().versions[n].sum == r.version[n].sum;
    assert!(same(0) && same(1));
    assert!(r.version[0].works.is_empty() && !toml::to_string(&r).unwrap().contains("works"));
    let tried = REGISTRY.replacen("source = \"official\"", "source = \"official\"\nworks = [\"0.3\", \"0.4\"]", 1);
    let tried = Record::parse(&tried).unwrap();
    assert_eq!(tried.version[0].works, index.get("racing").unwrap().versions[0].works);
    assert_eq!(Record::parse(&toml::to_string(&tried).unwrap()).unwrap(), tried);
    assert!(said(Record::parse(&REGISTRY.replace("1.0.0", "1.1.0"))).contains("is there twice"));
    assert!(said(Record::parse(&REGISTRY.replace("official", "http://a.b"))).contains("neither official"));
}
