use super::{
    Bench, calm,
    server::{Server, Trick},
};
use crate::{
    Code, Net,
    disk::hex,
    free::{Asset, Haven, Kind, Offer},
};
use md5::{Digest, Md5};
use serde_json::{Value, json};
use std::{fs, path::Path};

struct Case {
    bench: Bench,
    server: Server,
}

fn md5(bytes: &[u8]) -> String {
    hex(&Md5::digest(bytes))
}

impl Case {
    fn new(name: &str) -> Self {
        let case = Self { bench: Bench::new(name), server: Server::start() };
        case.list(json!({
            "ArmChair_01": case.asset(2, "Arm Chair 01", &["furniture", "wood"], 900),
            "old_chair": case.asset(2, "Old Chair", &["seating"], 40),
            "brown_mud": case.asset(1, "Brown Mud", &["terrain"], 5000),
            "quarry": case.asset(0, "Quarry", &["outdoor"], 70),
            "../evil": case.asset(2, "Evil Chair", &[], 9),
            "half": {"type": 2},
        }));
        case
    }
    fn asset(&self, kind: u8, name: &str, tags: &[&str], loads: u32) -> Value {
        json!({
            "type": kind, "name": name, "categories": tags, "tags": [], "authors": {"Mira": "All"},
            "download_count": loads, "polycount": null, "dimensions": [2000, 2000], "files_hash": "a1",
            "thumbnail_url": format!("{}/thumbs/{}.png?width=256&format=webp", self.server.url, name.replace(' ', "")),
        })
    }
    fn list(&self, all: Value) {
        self.server.put("/assets", all.to_string());
    }
    fn file(&self, path: &str, bytes: &[u8]) -> Value {
        json!({"url": self.server.put(path, bytes), "size": bytes.len(), "md5": md5(bytes)})
    }
    fn chair(&self) -> Value {
        let mut whole = self.file("/dl/chair.gltf", b"{\"asset\": {}}");
        whole["include"] = json!({
            "chair.bin": self.file("/dl/chair.bin", &[7; 900]),
            "textures/chair_diff.jpg": self.file("/dl/diff.jpg", &[9; 4000]),
        });
        whole
    }
    fn haven<'a>(&'a self, net: Option<&'a Net>) -> Haven<'a> {
        Haven::there(net, self.bench.place.0.join("free"), &calm, &self.server.url)
    }
    fn on(&self) -> Haven<'_> {
        self.haven(Some(&self.bench.net))
    }
    fn find(&self, id: &str) -> Asset {
        self.on().all().unwrap().find(id).unwrap().clone()
    }
    fn offer(&self, id: &str, files: Value, size: &str) -> crate::Result<Offer> {
        self.server.put(&format!("/files/{id}"), files.to_string());
        self.on().files(&self.find(id), size)
    }
    fn age(&self) {
        let file = self.bench.place.0.join("free/polyhaven.json");
        let mut saved: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        saved["read"] = json!(5);
        fs::write(file, saved.to_string()).unwrap();
    }
}

fn names(offer: &Offer) -> Vec<&str> {
    offer.pieces.iter().map(|p| p.name.as_str()).collect()
}

#[test]
fn the_list_is_searched_here_and_asked_for_once_in_a_while() {
    let case = Case::new("free-list");
    let all = case.on().all().unwrap();
    let ids = |words: &str, kind| all.search(words, kind).iter().map(|a| a.id.as_str()).collect::<Vec<_>>();
    assert_eq!(ids("", None), ["brown_mud", "ArmChair_01", "quarry", "old_chair"]);
    assert_eq!(ids("chair", None), ["ArmChair_01", "old_chair"]);
    assert_eq!(ids("WOOD chair", None), ["ArmChair_01"]);
    assert_eq!(ids("chair", Some(Kind::Sky)), [""; 0]);
    assert_eq!(ids("mud", Some(Kind::Surface)), ["brown_mud"]);
    assert_eq!((ids("qua", None), ids("uarry", None), ids("arr", None)), (vec!["quarry"], vec!["quarry"], vec![]));
    let chair = all.find("armchair_01").unwrap();
    assert_eq!(
        (chair.by.as_slice(), chair.metres.as_slice()),
        (["Mira".to_string()].as_slice(), [2.0, 2.0].as_slice())
    );
    assert_eq!(chair.page(), "https://polyhaven.com/a/ArmChair_01");
    case.on().all().unwrap();
    assert_eq!(case.server.asked("/assets"), 1);
    assert_eq!(case.server.heard("/assets", "user-agent"), [Some(concat!("skald/", env!("CARGO_PKG_VERSION")).into())]);
    case.age();
    assert_eq!(case.on().all().unwrap().assets.len(), 4);
    assert!(case.server.heard("/assets", "if-none-match")[1].is_some());
    case.on().all().unwrap();
    assert_eq!(case.server.asked("/assets"), 2);
}
#[test]
fn without_a_connection_the_old_list_still_works() {
    let case = Case::new("free-old");
    assert_eq!(case.haven(None).all().unwrap_err().code, Code::Missing);
    case.on().all().unwrap();
    case.age();
    case.server.trick("/assets", Trick::Status(503), 9);
    let all = case.on().all().unwrap();
    assert_eq!((all.assets.len(), all.old.unwrap().code), (4, Code::Server));
}
#[test]
fn a_model_comes_with_all_its_files_and_leaves_nothing_behind() {
    let case = Case::new("free-model");
    let files = json!({"gltf": {"1k": {"gltf": case.chair()}, "8k": {"gltf": {}}}, "blend": {}});
    let offer = case.offer("ArmChair_01", files, "2k").unwrap();
    assert_eq!((offer.size.as_str(), offer.bytes()), ("1k", 4913));
    assert_eq!(names(&offer), ["ArmChair_01.gltf", "chair.bin", "textures/chair_diff.jpg"]);
    let scratch = case.on().load(&case.find("ArmChair_01"), &offer).unwrap();
    let dir = scratch.path().to_path_buf();
    assert_eq!(fs::read(dir.join("textures/chair_diff.jpg")).unwrap(), [9; 4000]);
    drop(scratch);
    assert!(!dir.exists());
}
#[test]
fn a_file_that_is_not_what_was_promised_is_thrown_away() {
    let case = Case::new("free-spoiled");
    let offer = case.offer("ArmChair_01", json!({"gltf": {"1k": {"gltf": case.chair()}}}), "1k").unwrap();
    case.server.trick("/dl/diff.jpg", Trick::Spoil, 9);
    let e = case.on().load(&case.find("ArmChair_01"), &offer).map(|_| ()).unwrap_err();
    assert_eq!(e.code, Code::Spoiled);
    let work = case.bench.place.0.join("free/work");
    assert_eq!(fs::read_dir(work).unwrap().count(), 0);
}
#[test]
fn a_surface_takes_the_pictures_it_needs() {
    let case = Case::new("free-surface");
    let at = |name: &str| json!({"2k": {"exr": {}, "jpg": case.file(&format!("/dl/{name}.jpg"), name.as_bytes())}});
    let full = json!({
        "Diffuse": at("diff"), "nor_dx": at("dx"), "nor_gl": at("gl"), "arm": at("arm"), "Displacement": at("disp"),
        "AO": at("ao"), "blend": {},
    });
    let offer = case.offer("brown_mud", full, "2k").unwrap();
    assert_eq!(names(&offer), ["base.jpg", "norm_dx.jpg", "orm.jpg", "height.jpg"]);
    assert!(offer.has("orm").is_some() && offer.has("norm_gl").is_none());
    let poor = json!({"nor_gl": at("gl"), "col2": at("two"), "col1": at("one")});
    assert_eq!(names(&case.offer("brown_mud", poor, "1k").unwrap()), ["base.jpg", "norm_gl.jpg"]);
    let sky = json!({"hdri": {"1k": {"hdr": case.file("/dl/sky.hdr", b"sky"), "exr": {}}}});
    assert_eq!(names(&case.offer("quarry", sky, "4k").unwrap()), ["sky.hdr"]);
}
#[test]
fn names_addresses_and_checksums_that_are_odd_are_refused() {
    let case = Case::new("free-odd");
    let with = |name: &str, change: &dyn Fn(&mut Value)| {
        let mut chair = case.chair();
        let mut file = case.file("/dl/more.bin", b"more");
        change(&mut file);
        chair["include"][name] = file;
        case.offer("ArmChair_01", json!({"gltf": {"1k": {"gltf": chair}}}), "1k")
    };
    assert!(with("more.bin", &|_| {}).is_ok());
    for name in ["../more.bin", "/more.bin", "C:/more.bin", "a/b/more.bin", "more.exe", "more", "nul.bin"] {
        assert_eq!(with(name, &|_| {}).unwrap_err().code, Code::Answer, "{name}");
    }
    assert_eq!(with("more.bin", &|f| f["url"] = json!("https://a.b/more.bin")).unwrap_err().code, Code::Answer);
    assert_eq!(with("more.bin", &|f| f["md5"] = json!("short")).unwrap_err().code, Code::Answer);
    assert_eq!(with("more.bin", &|f| f["size"] = json!(600 << 20)).unwrap_err().code, Code::Archive);
}
#[test]
fn small_pictures_are_loaded_once() {
    let case = Case::new("free-pictures");
    case.server.put("/thumbs/ArmChair01.png", b"small".as_slice());
    let all = case.on().all().unwrap();
    let hits = all.search("chair", None);
    for _ in 0..2 {
        case.on().pictures(&hits);
    }
    let there = |id: &str| case.on().picture(all.find(id).unwrap());
    let read = |path: &Path| fs::read(path).ok();
    assert_eq!((read(&there("ArmChair_01")), read(&there("old_chair"))), (Some(b"small".to_vec()), None));
    assert_eq!(case.server.asked("/thumbs/ArmChair01.png"), 1);
}
