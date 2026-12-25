use super::{
    Bench, failed, package,
    server::Server,
    zips::{Item, zip},
};
use crate::{
    Code, Git,
    github::{Repo, find},
};
use skald_packages::{source::At, sum::Sum};

const ONE: &str = "1111111111111111111111111111111111111111";
const TWO: &str = "2222222222222222222222222222222222222222";

fn line(text: &str) -> String {
    format!("{:04x}{text}", text.len() + 4)
}

fn refs() -> String {
    let all = [
        line("# service=git-upload-pack\n"),
        "0000".into(),
        line(&format!("{ONE} HEAD\0multi_ack symref=HEAD:refs/heads/main\n")),
        line(&format!("{ONE} refs/heads/v1\n")),
        line(&format!("{ONE} refs/tags/v1\n")),
        line(&format!("{TWO} refs/tags/v1^{{}}\n")),
        line(&format!("{ONE} refs/tags/v1.0\n")),
        "0000".into(),
    ];
    all.concat()
}

fn without_git(name: &str) -> (Bench, Server, String) {
    let (mut bench, server) = (Bench::new(name), Server::start());
    bench.git = Git::build("skald-has-no-such-program", "http:https:ssh", &server.url);
    let address = format!("{}/mira/lanterns", server.url);
    (bench, server, address)
}

#[test]
fn a_public_address_works_without_git() {
    let (bench, server, address) = without_git("no-git");
    server.put("/mira/lanterns/info/refs", refs());
    let mut items = vec![Item::new("lanterns-2/", "").mode(0o040_755), Item::new("lanterns-2/.gitignore", "x")];
    items
        .extend(package("lanterns", "1.2.0").into_iter().map(|i| Item { name: format!("lanterns-2/{}", i.name), ..i }));
    server.lead(&format!("/mira/lanterns/archive/{TWO}.zip"), "/code.zip");
    server.put("/code.zip", zip(&items));
    let (dir, locked) = bench.loader().from_git("lanterns", &address, &At::Tag("v1".into())).unwrap();
    assert_eq!(
        (locked.commit.as_ref().unwrap().to_string().as_str(), locked.sum.clone()),
        (TWO, Sum::of_folder(&dir).ok())
    );
    assert!(dir.join("package.toml").exists() && !dir.join(".gitignore").exists());
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(bench.loader().from_lock(&locked).unwrap(), dir);
    assert_eq!(bench.leftovers(), [""; 0]);
}

#[test]
fn without_git_the_message_says_what_is_missing() {
    let (bench, server, address) = without_git("no-git-says");
    server.put("/mira/lanterns/info/refs", refs());
    let ask = |address: &str, at: At| failed(bench.loader().from_git("lanterns", address, &at));
    assert_eq!(ask(&address, At::Tag("v9".into())).0, Code::Gone);
    assert_eq!(ask(&address, At::Rev(TWO[..9].into())).0, Code::NoGit);
    let (code, text) = ask("ssh://git@studio.example/x", At::Tag("v1".into()));
    assert_eq!((code, text.contains("program Git")), (Code::NoGit, true), "{text}");
}

#[test]
fn a_tag_is_found_among_the_refs() {
    let found = |tag: &str| find(refs().as_bytes(), tag).map(|c| c.to_string());
    assert_eq!((found("v1").as_deref(), found("v1.0").as_deref(), found("v")), (Some(TWO), Some(ONE), None));
    for bad in ["", "00", "zzzz", "0003", "ffff1", "0005", "<html>"] {
        assert!(find(bad.as_bytes(), "v1").is_none(), "{bad}");
    }
}

#[test]
fn only_plain_addresses_of_github_are_one() {
    let is = |address: &str| Repo::of("https://github.com", address).is_some();
    for good in ["mira/lanterns", "mira/lanterns.git", "mira/lanterns/", "a-b/c.d_e"] {
        assert!(is(&format!("https://github.com/{good}")), "{good}");
    }
    for bad in ["mira", "mira/", "/x", "../x", "mira/..", "a/b/c", "a/b?x", "a/b%2f"] {
        assert!(!is(&format!("https://github.com/{bad}")), "{bad}");
    }
    assert!(!is("https://github.com.evil.net/a/b") && !is("git@github.com:a/b"));
}
