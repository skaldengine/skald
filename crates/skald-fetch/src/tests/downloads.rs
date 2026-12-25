use super::{
    Bench, archive, calm, failed, from_studio, locked, package,
    server::{Server, Trick},
    studio, sum,
    zips::zip,
};
use crate::{
    Code, Loader, Progress, Result, Stage,
    disk::{self, Mode, Sink},
    download::range_start,
};
use skald_packages::{Locked, index::Archive};
use std::{
    fs,
    io::{self, Write},
    ops::ControlFlow,
    path::{Path, PathBuf},
    time::Duration,
};

struct Case {
    bench: Bench,
    server: Server,
    locked: Locked,
    archive: Archive,
}

const PATH: &str = "/lanterns.zip";

impl Case {
    fn new(name: &str) -> Self {
        let (bench, server) = (Bench::new(name), Server::start());
        let items = package("lanterns", "1.2.0");
        let bytes = zip(&items);
        let archive = archive(&server.put(PATH, bytes.clone()), &bytes);
        Self { bench, server, locked: locked("lanterns", "1.2.0", from_studio(), &items), archive }
    }
    fn load(&self) -> Result<PathBuf> {
        self.load_with(&self.bench.loader())
    }
    fn load_with(&self, loader: &Loader) -> Result<PathBuf> {
        loader.from_list(&studio(&self.server, None), &self.locked, &self.archive)
    }
    fn good(&self, dir: &Path) {
        assert_eq!(dir, self.bench.store.root().join(self.locked.folder().unwrap()));
        assert_eq!(Some(sum(dir).unwrap()), self.locked.sum);
        assert_eq!(self.bench.leftovers(), [""; 0]);
    }
    fn nothing(&self) {
        assert_eq!((self.bench.installed(), self.bench.leftovers()), (vec![], vec![]));
    }
    fn part(&self) -> PathBuf {
        self.bench.store.work(&format!("{}.zip.part", self.locked.folder().unwrap())).unwrap()
    }
}

#[test]
fn a_package_is_loaded_once_and_then_found() {
    let case = Case::new("once");
    case.good(&case.load().unwrap());
    case.good(&case.load().unwrap());
    case.good(&case.load_with(&case.bench.offline()).unwrap());
    case.good(&case.bench.store.find(&case.locked, &sum).unwrap().unwrap());
    assert_eq!(case.server.asked(PATH), 1);
}

#[test]
fn a_broken_download_goes_on_where_it_stopped() {
    let case = Case::new("continued");
    case.server.trick(PATH, Trick::CutAt(1000), 1);
    case.good(&case.load().unwrap());
    assert_eq!(case.server.heard(PATH, "range"), [None, Some("bytes=1000-".into())]);
}

#[test]
fn what_another_run_began_is_continued() {
    let case = Case::new("other-run");
    let bytes = zip(&package("lanterns", "1.2.0"));
    fs::create_dir_all(case.part().parent().unwrap()).unwrap();
    fs::write(case.part(), &bytes[..500]).unwrap();
    case.good(&case.load().unwrap());
    assert_eq!(case.server.heard(PATH, "range"), [Some("bytes=500-".into())]);
}

#[test]
fn a_server_that_cannot_continue_sends_all_again() {
    for (i, trick) in [Trick::IgnoreRange, Trick::WrongRange].into_iter().enumerate() {
        let case = Case::new(&format!("no-range-{i}"));
        case.server.trick(PATH, Trick::CutAt(1000), 1);
        case.server.trick(PATH, trick, 1);
        case.good(&case.load().unwrap());
    }
}

#[test]
fn a_server_that_rests_is_asked_again() {
    let case = Case::new("rests");
    case.server.trick(PATH, Trick::Status(503), 2);
    case.good(&case.load().unwrap());
    let case = Case::new("rests-long");
    case.server.trick(PATH, Trick::Status(503), 99);
    assert_eq!(failed(case.load()).0, Code::Server);
    assert_eq!(case.server.asked(PATH), 4);
    case.nothing();
}

#[test]
fn a_wrong_checksum_installs_nothing() {
    let case = Case::new("spoiled");
    case.server.trick(PATH, Trick::Spoil, 99);
    let (code, text) = failed(case.load());
    assert_eq!((code, text.contains("checksum")), (Code::Spoiled, true), "{text}");
    case.nothing();
    let case = Case::new("spoiled-once");
    case.server.trick(PATH, Trick::Spoil, 1);
    case.good(&case.load().unwrap());
}

#[test]
fn a_wrong_size_installs_nothing() {
    for (i, (change, trick)) in [(-9i64, false), (9, false), (-9, true)].into_iter().enumerate() {
        let mut case = Case::new(&format!("size-{i}"));
        case.archive.size = case.archive.size.checked_add_signed(change).unwrap();
        if trick {
            case.server.trick(PATH, Trick::NoLength, 99);
        }
        let (code, text) = failed(case.load());
        assert_eq!(code, Code::Spoiled, "{text}");
        case.nothing();
    }
}

#[test]
fn an_endless_download_ends_at_the_size_of_the_list() {
    let mut case = Case::new("endless");
    case.server.put(PATH, vec![0; 4 << 20]);
    case.server.trick(PATH, Trick::NoLength, 99);
    case.archive.size = 1000;
    let most = std::cell::Cell::new(0);
    let watch = |p: Progress| {
        most.set(p.done.max(most.get()));
        ControlFlow::Continue(())
    };
    assert_eq!(failed(case.load_with(&Loader { watch: &watch, ..case.bench.loader() })).0, Code::Spoiled);
    assert!(most.get() <= 1000);
    case.nothing();
}

#[test]
fn a_wrong_content_installs_nothing() {
    let mut case = Case::new("content");
    case.locked.sum = locked("lanterns", "1.2.0", from_studio(), &package("lanterns", "1.2.1")).sum;
    assert_eq!(failed(case.load()).0, Code::Content);
    case.nothing();
}

#[test]
fn a_package_with_another_name_or_version_is_refused() {
    let mut case = Case::new("name");
    case.locked.name = "lamps".into();
    let (code, text) = failed(case.load());
    assert_eq!((code, text.contains("'lanterns', not 'lamps'")), (Code::Content, true), "{text}");
    case.nothing();
    let mut case = Case::new("version");
    case.locked.version.0 = [9, 0, 0];
    let (code, text) = failed(case.load());
    assert_eq!((code, text.contains("holds the version 1.2.0")), (Code::Content, true), "{text}");
    case.nothing();
}

struct Small(usize);

impl Write for Small {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 = self.0.checked_sub(bytes.len()).ok_or(io::ErrorKind::StorageFull)?;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Sink for Small {
    fn settle(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn full(path: &Path, mode: Mode) -> io::Result<Box<dyn Sink>> {
    disk::open(path, mode)?.write_all(b"the first bytes still fit")?;
    Ok(Box::new(Small(100)))
}

fn full_later(path: &Path, mode: Mode) -> io::Result<Box<dyn Sink>> {
    if path.extension().is_some_and(|e| e == "part") { disk::open(path, mode) } else { full(path, mode) }
}

#[test]
fn a_full_disk_leaves_nothing_behind() {
    for (name, open) in [("full", full as disk::Open), ("full-later", full_later as disk::Open)] {
        let mut case = Case::new(name);
        case.bench.store.open = open;
        let (code, text) = failed(case.load());
        assert_eq!((code, text.contains("disk is full")), (Code::Full, true), "{text}");
        case.nothing();
        case.bench.store.open = disk::open;
        case.good(&case.load().unwrap());
    }
}

#[test]
fn two_at_once_end_with_one_good_folder() {
    let case = Case::new("two");
    case.server.trick(PATH, Trick::Slow(Duration::from_millis(20)), 99);
    let (case, registry) = (&case, &studio(&case.server, None));
    let load = || {
        let store = case.bench.store.clone();
        let loader = Loader { store: &store, watch: &calm, ..case.bench.loader() };
        loader.from_list(registry, &case.locked, &case.archive).unwrap()
    };
    std::thread::scope(|s| {
        let all: Vec<_> = (0..4).map(|_| s.spawn(load)).collect();
        all.into_iter().for_each(|one| case.good(&one.join().unwrap()));
    });
    assert_eq!((case.server.asked(PATH), case.bench.installed().len()), (1, 1));
}

#[test]
fn a_stopped_download_goes_on_later() {
    let case = Case::new("stopped");
    case.server.trick(PATH, Trick::Slow(Duration::from_millis(20)), 1);
    let watch = |p: Progress| {
        if p.stage == Stage::Loading && p.done > 0 { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
    };
    assert_eq!(failed(case.load_with(&Loader { watch: &watch, ..case.bench.loader() })).0, Code::Stopped);
    assert!(case.bench.installed().is_empty() && case.part().exists());
    case.good(&case.load().unwrap());
    assert!(case.server.heard(PATH, "range")[1].is_some());
}

#[test]
fn stopping_while_unpacking_leaves_nothing_behind() {
    let case = Case::new("stopped-late");
    let watch = |p: Progress| {
        if p.stage == Stage::Unpacking && p.done > 0 { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
    };
    assert_eq!(failed(case.load_with(&Loader { watch: &watch, ..case.bench.loader() })).0, Code::Stopped);
    case.nothing();
}

#[test]
fn what_a_crash_left_behind_does_not_get_in() {
    let case = Case::new("crash");
    let staged = case.bench.store.work(&format!("{}.new", case.locked.folder().unwrap())).unwrap();
    fs::create_dir_all(staged.join("scripts")).unwrap();
    fs::write(staged.join("scripts/old.luau"), "old").unwrap();
    fs::write(case.part(), "rubbish").unwrap();
    case.good(&case.load().unwrap());
}

#[test]
fn without_a_net_only_what_is_there_can_be_used() {
    let case = Case::new("offline");
    let (code, text) = failed(case.load_with(&case.bench.offline()));
    assert_eq!((code, text.contains("'lanterns'")), (Code::Missing, true), "{text}");
    assert_eq!(case.server.asked(PATH), 0);
}

#[test]
fn a_range_has_a_start() {
    assert_eq!(range_start("bytes 100-199/200"), Some(100));
    assert_eq!(range_start("bytes */200"), None);
    assert_eq!(range_start("items 1-2/3"), None);
}
