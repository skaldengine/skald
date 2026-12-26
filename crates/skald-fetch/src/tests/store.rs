use super::{Bench, archive, failed, from_studio, locked, package, server::Server, studio, zips::zip};
use crate::{Code, Store};
use skald_packages::source::Origin;
use std::fs;

#[test]
fn a_folder_with_something_else_in_it_is_not_used() {
    let (bench, server) = (Bench::new("something-else"), Server::start());
    let items = package("lanterns", "1.0.0");
    let wanted = locked("lanterns", "1.0.0", from_studio(), &items);
    let folder = bench.store.root().join(wanted.folder().unwrap());
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("package.toml"), "name = \"lanterns\"\nversion = \"1.0.0\"\n").unwrap();
    let (code, text) = failed(bench.store.find(&wanted));
    assert_eq!((code, text.contains("Delete this folder")), (Code::Content, true), "{text}");
    let bytes = zip(&items);
    let archive = archive(&server.put("/a.zip", bytes.clone()), &bytes);
    let loader = bench.loader();
    assert_eq!(failed(loader.from_list(&studio(&server, None), &wanted, &archive)).0, Code::Content);
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(loader.from_list(&studio(&server, None), &wanted, &archive).unwrap(), folder);
}

#[test]
fn a_folder_of_the_same_short_name_but_another_sum_is_not_used() {
    let bench = Bench::new("same-short-name");
    let items = package("lanterns", "1.0.0");
    let mut wanted = locked("lanterns", "1.0.0", from_studio(), &items);
    let folder = bench.store.root().join(wanted.folder().unwrap());
    for item in &items {
        let file = folder.join(&item.name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, &item.data).unwrap();
    }
    assert_eq!(bench.store.find(&wanted).unwrap(), Some(folder));
    let other = wanted.sum.as_ref().unwrap().to_string();
    let last = if other.ends_with('0') { "1" } else { "0" };
    wanted.sum = Some(format!("{}{last}", &other[..other.len() - 1]).try_into().unwrap());
    assert_eq!(failed(bench.store.find(&wanted)).0, Code::Content);
}

#[test]
fn a_name_from_a_file_never_leaves_the_store() {
    let (bench, server) = (Bench::new("names"), Server::start());
    let items = package("lanterns", "1.0.0");
    let archive = archive(&format!("{}/a.zip", server.url), b"x");
    for name in ["../lanterns", "/lanterns", "C:lanterns", "", "skald", "Lanterns"] {
        let wanted = locked(name, "1.0.0", from_studio(), &items);
        assert_eq!(failed(bench.store.find(&wanted)).0, Code::Content, "{name}");
        let got = bench.loader().from_list(&studio(&server, None), &wanted, &archive);
        assert_eq!(failed(got).0, Code::Content, "{name}");
    }
    assert!(bench.place.files().is_empty());
}

#[test]
fn a_package_is_only_taken_from_its_own_list() {
    let (bench, server) = (Bench::new("own-list"), Server::start());
    let items = package("lanterns", "1.0.0");
    let archive = archive(&server.put("/a.zip", zip(&items)), b"x");
    let git = Origin::Git("https://github.com/mira/lanterns".into());
    for from in [Origin::Skald, Origin::Registry("other".into()), Origin::Folder, git] {
        let wanted = locked("lanterns", "1.0.0", from, &items);
        assert_eq!(failed(bench.loader().from_list(&studio(&server, None), &wanted, &archive)).0, Code::Content);
    }
    let from_lock = bench.loader().from_lock(&locked("lanterns", "1.0.0", from_studio(), &items));
    assert_eq!(failed(from_lock).0, Code::Content);
    assert_eq!(server.asked("/a.zip"), 0);
}

#[cfg(windows)]
#[test]
fn a_new_folder_waits_until_a_virus_scanner_is_done() {
    use crate::{Stage, store::Slot};
    use std::{ops::ControlFlow, os::windows::fs::OpenOptionsExt, thread, time::Duration};
    let bench = Bench::new("scanner");
    let items = package("lanterns", "1.0.0");
    let wanted = locked("lanterns", "1.0.0", from_studio(), &items);
    let (slot, staged) = (Slot::of(&wanted).unwrap(), bench.place.0.join("new"));
    let lay_out = || {
        for item in &items {
            let file = staged.join(&item.name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, &item.data).unwrap();
        }
        fs::File::options().read(true).share_mode(1).open(staged.join("package.toml")).unwrap()
    };
    fs::create_dir_all(bench.store.root()).unwrap();
    let held = lay_out();
    let stop = |p: crate::Progress| {
        assert_eq!(p.stage, Stage::Waiting);
        ControlFlow::Break(())
    };
    assert_eq!(failed(bench.store.settle(&staged, &slot, &stop)).0, Code::Stopped);
    assert!(bench.installed().is_empty());
    drop(held);
    let held = lay_out();
    let scanner = thread::spawn(move || {
        thread::sleep(Duration::from_secs(4));
        drop(held);
    });
    let dir = bench.store.settle(&staged, &slot, &super::calm).unwrap();
    scanner.join().unwrap();
    assert_eq!((bench.store.find(&wanted).unwrap(), staged.exists()), (Some(dir), false));
}

#[test]
fn the_usual_place_belongs_to_the_user() {
    let store = Store::usual().unwrap();
    assert!(store.root().is_absolute() && store.root().ends_with("packages"));
}
