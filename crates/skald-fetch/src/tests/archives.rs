use super::{
    Bench, Place, archive, calm, failed, from_studio, locked, package,
    server::Server,
    studio,
    zips::{Item, zip},
};
use crate::{
    Code, Result, disk,
    unpack::{self, From, Order, Planned},
};
use std::{fs, path::Path};

const LEAVES: &str = "could leave the folder";
const TWINS: &str = "differ only in capital letters";

fn unpack(place: &Place, items: &[Item], most: u64, from: From) -> Result<()> {
    let file = place.0.join("a.zip");
    fs::write(&file, zip(items)).unwrap();
    let to = place.0.join("deep/new");
    Order { archive: &file, to: &to, most, from, open: disk::open, watch: &calm }.run()
}

fn with_info(items: &[Item]) -> Vec<Item> {
    [Item::new("package.toml", "")].iter().chain(items).cloned().collect()
}

fn refused(what: &str, why: &str, items: &[Item]) {
    let place = Place::new(&format!("refused-{what}"));
    let (code, text) = failed(unpack(&place, &with_info(items), 1 << 20, From::List));
    assert_eq!((code, text.contains(why)), (Code::Unsafe, true), "{text}");
    let left: Vec<_> = place.files().into_iter().map(|f| f.0).collect();
    assert_eq!(left, ["a.zip"], "{text}");
}

fn all_refused(what: &str, why: &str, names: &[&str]) {
    for (i, name) in names.iter().enumerate() {
        refused(&format!("{what}-{i}"), why, &[Item::new(name, "x")]);
    }
}

#[test]
fn a_good_archive_is_unpacked_as_it_is() {
    let place = Place::new("good");
    let mut items = package("lanterns", "1.0.0");
    items.push(Item::new("empty/", "").mode(0o040_755));
    items.push(Item::new("README.md", "a\r\nb\n"));
    items.push(Item::new("LICENSE", "free"));
    items.push(Item::new("texts/a-b_2.txt", "ü"));
    unpack(&place, &items, 1 << 20, From::List).unwrap();
    for item in items.iter().filter(|i| !i.name.ends_with('/')) {
        assert_eq!(fs::read(place.0.join("deep/new").join(&item.name)).unwrap(), item.data, "{}", item.name);
    }
}

#[test]
fn a_name_that_climbs_out_is_refused() {
    all_refused("climbs", LEAVES, &["../evil.toml", "a/../../evil.toml", "a/..", "./evil.toml", "a//evil.toml", "../"]);
}

#[test]
fn an_absolute_name_is_refused() {
    all_refused(
        "absolute",
        LEAVES,
        &["/evil.toml", "C:/evil.toml", "C:evil.toml", r"\\host\evil.toml", r"..\evil.toml", r"a\b.toml"],
    );
}

#[test]
fn a_name_that_windows_reserves_is_refused() {
    let names =
        ["nul", "con.toml", "a/COM1.txt", "a/lpt².md", "AUX.luau", "a.toml.", "a.toml ", "a.toml:x.txt", "conin$"];
    all_refused("reserved", LEAVES, &names);
}

#[test]
fn a_name_with_signs_that_nobody_sees_is_refused() {
    all_refused("signs", LEAVES, &["a\nb.toml", "a\u{1b}[2J.toml", "a\0.toml", "a?.toml", "a*.toml"]);
}

#[test]
fn a_link_is_refused() {
    refused("link", "no links", &[Item::new("models/a.toml", "../../../evil").mode(0o120_777)]);
    refused("link-folder", "no links", &[Item::new("models", "/etc").mode(0o120_777), Item::new("models/a.toml", "x")]);
}

#[test]
fn a_device_is_refused() {
    for (what, mode) in [("pipe", 0o010_644), ("block", 0o060_644), ("chars", 0o020_644), ("socket", 0o140_644)] {
        refused(what, "only files and folders", &[Item::new("a.toml", "x").mode(mode)]);
    }
}

#[test]
fn two_names_that_differ_only_in_case_are_refused() {
    refused("twins", TWINS, &[Item::new("a.toml", "1"), Item::new("A.toml", "2")]);
    refused("twin-folders", TWINS, &[Item::new("scripts/a.luau", "1"), Item::new("Scripts/b.luau", "2")]);
    refused("file-and-folder", "is a file and a folder", &[Item::new("LICENSE", "1"), Item::new("LICENSE/a.txt", "2")]);
}

#[test]
fn files_that_run_are_refused() {
    let names =
        ["a.exe", "a.dll", "a.so", "a.bat", "a.ps1", "a.py", "a.luau.EXE", "a.cmd", "a.sh", "a.lnk", "a.dylib", "run"];
    all_refused("runs", "is not a kind of file", &names);
    all_refused("letters", "cannot be a name here", &["größe.txt", "a b.txt", "-a.txt"]);
}

#[test]
fn an_archive_without_a_package_is_refused() {
    let place = Place::new("no-package");
    let (code, text) = failed(unpack(&place, &[Item::new("more/package.toml", "")], 1000, From::Git));
    assert_eq!((code, text.contains("package.toml is missing at the top")), (Code::Unsafe, true), "{text}");
    assert_eq!(place.files().len(), 1);
}

#[test]
fn rules_that_change_files_need_the_program_git() {
    let try_rules = |i: usize, at: &str, rules: &str| {
        let items = [Item::new("x/package.toml", ""), Item::new(&format!("x/{at}.gitattributes"), rules)];
        unpack(&Place::new(&format!("rules-{i}")), &items, 1000, From::GitHub)
    };
    let bad = ["* eol=crlf", "a export-ignore", "a -text export-subst", "a ident", "*.glb filter=lfs -text", "a crlf"];
    for (i, rules) in bad.into_iter().enumerate() {
        let (code, text) = failed(try_rules(i, ["", "scripts/"][i % 2], &format!("# all\n* -text\n{rules}\n")));
        assert_eq!((code, text.contains("program Git")), (Code::NoGit, true), "{rules}: {text}");
    }
    let good = ["", "* -text", "* text=auto eol=lf", "# a ident", "ident -diff", "*.png binary -ident !filter"];
    good.into_iter().enumerate().for_each(|(i, rules)| try_rules(10 + i, "", rules).unwrap());
}

#[test]
fn half_a_repository_is_refused_without_the_program_git_too() {
    let note = "version https://git-lfs.github.com/spec/v1\noid sha256:0\nsize 1\n";
    let folder = |name: &str| Item::new(name, "").mode(0o040_755);
    let first = || vec![folder("x/"), Item::new("x/package.toml", "")];
    let cases = [
        (folder("x/more/"), "'more' is a submodule"),
        (Item::new("x/models/lamp.skraw", note), "'models/lamp.skraw' lies in Git LFS"),
    ];
    for (i, (item, says)) in cases.into_iter().enumerate() {
        let place = Place::new(&format!("half-{i}"));
        let mut items = first();
        items.extend([item, Item::new("x/.gitattributes", "*.skraw filter=lfs")]);
        let (code, text) = failed(unpack(&place, &items, 1000, From::GitHub));
        assert_eq!((code, text.contains(says)), (Code::Content, true), "{text}");
        assert_eq!(place.files().len(), 1);
    }
    let mut items = first();
    items.extend([folder("x/parts/"), folder("x/parts/deep/"), Item::new("x/parts/deep/a.luau", "return {}")]);
    items.push(folder("x/.tools/"));
    unpack(&Place::new("half-whole"), &items, 1000, From::GitHub).unwrap();
}

#[test]
fn an_archive_that_grows_too_much_is_refused() {
    let place = Place::new("bomb");
    let items = with_info(&[Item::new("a.txt", vec![0; 600]), Item::new("b.txt", vec![0; 600])]);
    let (code, text) = failed(unpack(&place, &items, 1000, From::List));
    assert_eq!((code, text.contains("would grow")), (Code::Archive, true), "{text}");
    assert_eq!(place.files().len(), 1);
    assert_eq!(unpack::limit(1000), 30_000 + (64 << 20));
    assert_eq!(unpack::limit(u64::MAX), 512 << 20);
}

#[test]
fn a_file_that_is_larger_than_it_says_is_refused() {
    let place = Place::new("lies");
    let (code, text) =
        failed(unpack(&place, &with_info(&[Item::new("a.txt", vec![7; 5000]).claims(10)]), 1000, From::List));
    assert_eq!(code, Code::Archive, "{text}");
    assert!(place.files().iter().all(|f| f.0 == "a.zip" || f.1.is_empty()));
}

#[test]
fn unpacking_stops_at_the_size_that_was_planned() {
    let place = Place::new("planned");
    let order = |to: &Path| {
        let order = Order { archive: to, to, most: 1000, from: From::List, open: disk::open, watch: &calm };
        [("more.txt", 10), ("less.txt", 9000), ("same.txt", 5000)].map(|(name, size)| {
            let file = Planned { index: 0, name: name.into(), size };
            order.write(&mut &[7; 5000][..], &file, &mut 0, size)
        })
    };
    let [more, less, same] = order(&place.0);
    assert!(failed(more).1.contains("larger than the archive says"));
    assert!(failed(less).1.contains("smaller than the archive says"));
    same.unwrap();
    assert!(place.files().iter().any(|f| f.0 == "more.txt" && f.1.is_empty()));
}

#[test]
fn an_archive_with_far_too_many_files_is_refused() {
    let place = Place::new("many");
    let items: Vec<_> = (0..20_001).map(|i| Item::new(&format!("{i}.txt"), "")).collect();
    let (code, text) = failed(unpack(&place, &items, 1 << 20, From::List));
    assert_eq!((code, text.contains("20001 files")), (Code::Archive, true), "{text}");
}

#[test]
fn a_hidden_name_in_an_archive_of_a_list_is_refused() {
    all_refused(
        "hidden",
        "not covered by the checksum",
        &[".gitignore", ".git/config.toml", "scripts/.cache/x.luau", ".hidden.luau", ".x/"],
    );
}

#[test]
fn hidden_files_of_a_repository_stay_outside() {
    let place = Place::new("hidden");
    let items = [Item::new("package.toml", "x"), Item::new(".gitignore", "x"), Item::new("b/.github/run.py", "x")];
    unpack(&place, &items, 1000, From::Git).unwrap();
    let names: Vec<_> = place.files().into_iter().map(|f| f.0).collect();
    assert_eq!(names, ["a.zip", "deep/new/package.toml"]);
}

#[test]
fn the_folder_at_the_top_can_be_left_out() {
    let place = Place::new("top");
    let items = [Item::new("lanterns-1/", "").mode(0o040_755), Item::new("lanterns-1/package.toml", "x")];
    unpack(&place, &items, 1000, From::GitHub).unwrap();
    assert!(place.0.join("deep/new/package.toml").exists());
    let two = [Item::new("one/a.txt", "x"), Item::new("two/b.txt", "x")];
    assert_eq!(failed(unpack(&Place::new("top-two"), &two, 1000, From::GitHub)).0, Code::Archive);
}

#[test]
fn something_else_than_an_archive_is_refused() {
    let place = Place::new("noise");
    let file = place.0.join("a.zip");
    let to = place.0.join("new");
    for bytes in [&b""[..], b"<html>login</html>", &zip(&package("lanterns", "1.0.0"))[..900]] {
        fs::write(&file, bytes).unwrap();
        let order = Order { archive: &file, to: &to, most: 1000, from: From::List, open: disk::open, watch: &calm };
        assert_eq!(failed(order.run()).0, Code::Archive);
    }
}

#[test]
fn a_malicious_archive_leaves_nothing_in_the_store() {
    let (bench, server) = (Bench::new("evil-store"), Server::start());
    let mut items = package("lanterns", "1.0.0");
    items.push(Item::new("../../../evil.toml", "x"));
    let bytes = zip(&items);
    let url = server.put("/a.zip", bytes.clone());
    let wanted = locked("lanterns", "1.0.0", from_studio(), &items);
    let got = bench.loader().from_list(&studio(&server, None), &wanted, &archive(&url, &bytes));
    assert_eq!(failed(got).0, Code::Unsafe);
    assert!(bench.installed().is_empty() && bench.leftovers().is_empty());
}
