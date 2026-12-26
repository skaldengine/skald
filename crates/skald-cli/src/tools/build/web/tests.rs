use super::{player::Player, *};
use serde_json::Value;
use skald_core::files::Pack;
use std::collections::BTreeSet;

const TITLE: &str = "<script>alert(1)</script> & 'Meadow'";

struct Trial {
    dir: PathBuf,
    root: Workspace,
    player: Player,
}
impl Trial {
    fn new(name: &str, kind: &str, more: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald_web_{name}_{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let (game, own) = (dir.join("game"), dir.join("player"));
        skald_start::create(&game, "game", skald_start::kind(kind).unwrap()).unwrap();
        let info = std::fs::read_to_string(game.join("game.toml")).unwrap();
        let old = info.lines().find(|l| l.starts_with("title")).unwrap();
        let new = info.replacen(old, &format!("title = \"{TITLE}\""), 1);
        std::fs::write(game.join("game.toml"), format!("{new}\n{more}\n")).unwrap();
        std::fs::create_dir_all(&own).unwrap();
        std::fs::write(own.join("start.js"), "export {};").unwrap();
        std::fs::write(own.join("program.bin"), [31, 139, 8]).unwrap();
        std::fs::write(own.join("licences.txt"), "Skald is under the Apache License 2.0").unwrap();
        listed(&own, env!("CARGO_PKG_VERSION"), &["start.js", "program.bin", "licences.txt"]);
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        Self { root: Workspace::of(&home, &game).0, player: Player::find(&home, Some(&own)).unwrap(), dir }
    }
    fn site(&self) -> Result<Site> {
        Site::make(&self.root, "game", &self.player)
    }
}
impl Drop for Trial {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.dir).ok();
    }
}
fn listed(dir: &Path, skald: &str, files: &[&str]) {
    std::fs::write(dir.join("player.json"), json!({"skald": skald, "files": files}).to_string()).unwrap();
}
fn there(dir: &Path) -> BTreeSet<String> {
    let all = files::walk(dir).into_iter();
    all.map(|p| p.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/")).collect()
}

#[test]
fn a_page_brings_the_whole_game_and_every_name_changes_with_its_content() {
    let t = Trial::new("whole", "topdown2d", "[build.web]\nabout = \"Bring <b>three</b> crystals\"");
    std::fs::write(t.dir.join("game/cover.jpg"), "a picture").unwrap();
    let site = t.site().unwrap();
    let page = std::fs::read_to_string(&site.files["index.html"]).unwrap();
    assert!(!page.contains("<script>alert") && !page.contains("<b>") && !page.contains("{{"), "{page}");
    assert!(page.contains("<h1>&lt;script&gt;alert(1)&lt;/script&gt; &amp; &#39;Meadow&#39;</h1>"), "{page}");
    let named = |start: &str| site.files.keys().find(|n| n.starts_with(start)).unwrap();
    for n in ["game-", "cover-"].map(named) {
        assert!(page.contains(&**n), "{n} is not on the page");
    }
    assert!(page.contains(&format!("./{}/start.js", t.player.folder())));
    let licences = format!("{}/licences.txt", t.player.folder());
    assert!(page.contains(&format!("href=\"./{licences}\"")) && site.files.contains_key(&licences), "{page}");
    assert_eq!(site.engine, "export {};".len() as u64 + 3);
    let info: Value = serde_json::from_slice(&std::fs::read(&site.files[named("game-")]).unwrap()).unwrap();
    assert_eq!((&info["game"], &info["title"]), (&json!("game"), &json!(TITLE)));
    let mut inside = BTreeSet::new();
    for p in info["packs"].as_array().unwrap() {
        let from = &site.files[p["from"].as_str().unwrap()];
        let bytes = std::fs::read(from).unwrap();
        assert_eq!((p["size"].as_u64(), &p["sum"]), (Some(bytes.len() as u64), &json!(Sha256::of(&bytes).to_string())));
        let (pack, all) = Pack::open(from).unwrap();
        assert_eq!(p["id"], json!(format!("{:016x}", pack.id)));
        inside.extend(all.into_iter().map(|e| e.path));
    }
    for n in ["games/game/game.toml", "cache/cooked/font.skt", "cache/cooked/font.json"] {
        assert!(inside.contains(n), "{n} is missing: {inside:?}");
    }
    assert!(inside.iter().any(|n| n.starts_with("cache/cooked/sounds/")), "{inside:?}");
    assert!(!inside.iter().any(|n| n.contains("shaders") || n.contains("/bots/")), "{inside:?}");
    assert!(site.first > 0 && site.first < 15_000_000, "{} of {}", site.first, site.packs);

    let told = Site { engine: 10_600_000, first: 11_100_000, packs: 30_000_000, ..t.site().unwrap() }.sizes();
    let numbers: Vec<_> = told.split(' ').filter(|w| w.contains('.') && w.parse::<f64>().is_ok()).collect();
    assert_eq!(numbers, ["11.1", "10.6", "30.0"], "{told}");

    let dist = t.dir.join("dist/My 1.5 web");
    site.write(&dist).unwrap();
    std::fs::write(t.dir.join("game/cover.jpg"), "another picture").unwrap();
    let new = t.site().unwrap();
    assert_ne!(site.files.keys().collect::<Vec<_>>(), new.files.keys().collect::<Vec<_>>());
    new.write(&dist).unwrap();
    let mut want: BTreeSet<_> = new.files.keys().cloned().collect();
    let zip = beside(&dist).unwrap();
    archive::write(&zip, &new.files).unwrap();
    let z = zip::ZipArchive::new(std::fs::File::open(&zip).unwrap()).unwrap();
    assert_eq!(z.file_names().map(|n| n.unwrap().into_owned()).collect::<BTreeSet<_>>(), want);
    want.insert("skald.pack".into());
    assert_eq!(there(&dist), want);
    std::fs::write(dist.join("mine.txt"), "x").unwrap();
    new.write(&dist).unwrap();
    assert!(dist.join("mine.txt").is_file());
}
#[test]
fn what_does_not_run_in_a_browser_is_said_before() {
    let said = |t: &Trial| format!("{:#}", t.site().err().expect("it has to be refused"));
    let t = Trial::new("deep", "arena", "");
    assert!(said(&t).starts_with("Only 2D games run in a browser so far"), "{}", said(&t));
    let t = Trial::new("wrong", "topdown2d", "[build.web]\ndownload = \"javascript:alert(1)\"");
    assert!(said(&t).contains("has to begin with https://"), "{}", said(&t));
    let t = Trial::new("picture", "topdown2d", "[build.web]\npicture = \"../secret.png\"");
    assert!(said(&t).contains("[build.web] picture"), "{}", said(&t));
}
#[test]
fn only_the_player_of_this_skald_is_taken() {
    let dir = std::env::temp_dir().join(format!("skald_web_player_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("start.js"), "").unwrap();
    let said = || format!("{:#}", Player::find(&dir, Some(&dir)).err().expect("it has to be refused"));
    assert!(said().contains("The player for browsers is not here"), "{}", said());
    listed(&dir, "0.0.7", &["start.js"]);
    assert!(said().contains("belongs to Skald 0.0.7"), "{}", said());
    listed(&dir, env!("CARGO_PKG_VERSION"), &["start.js", "../secret.js"]);
    assert!(said().contains("strange file"), "{}", said());
    listed(&dir, env!("CARGO_PKG_VERSION"), &["start.js"]);
    assert!(said().contains("does not name licences.txt"), "{}", said());
    std::fs::remove_dir_all(&dir).unwrap();
}
