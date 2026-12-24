//! Abbruch mittendrin und Kaputtes neben Heilem: Der nächste Import macht weiter, als wäre nichts gewesen, und ein
//! kaputtes Stück hält den Rest nicht auf.
use super::*;
use crate::import::run;
use skald_core::files::Workspace;

/// Ein Stuhl aus Holz mit Farbe und Eisen mit Normalen
fn chair() -> Vec<u8> {
    let mut g = Glb::default();
    let (wood, mut iron) = (quad(&mut g, false), quad(&mut g, false));
    iron["material"] = 1.into();
    g.image([200, 100, 50]);
    g.image([200, 100, 250]);
    g.build(json!({"meshes": [{"primitives": [wood, iron]}], "nodes": [{"mesh": 0}], "scenes": [{"nodes": [0]}],
        "materials": [{"name": "Wood", "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}},
            {"name": "Iron", "normalTexture": {"index": 1}}]}))
}
/// Ein leeres Spiel und die Datei daneben. `then`: was damit geschieht
fn with(name: &str, file: &[u8], o: &Opts, then: impl Fn(&Path, &dyn Fn() -> Result<()>)) {
    let root = std::env::temp_dir().join(format!("skald-import-{name}-{}", std::process::id()));
    let root = Workspace::flat(root);
    let game = root.game("probe");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("game.toml"), "title = \"Probe\"\n").unwrap();
    std::fs::write(root.join("chair.glb"), file).unwrap();
    then(&game, &|| run(&root, "probe", &Opts { file: root.join("chair.glb"), ..o.clone() }));
    std::fs::remove_dir_all(&*root).ok();
}
fn materials(game: &Path) -> Vec<String> {
    let t: toml::Table = std::fs::read_to_string(game.join("materials.toml")).unwrap().parse().unwrap();
    let mut all: Vec<String> = t.keys().cloned().collect();
    all.sort();
    all
}

#[test]
fn a_second_try_keeps_the_names_of_the_first() {
    with("stopped", &chair(), &opts(), |game, bring| {
        // Hier lässt sich nicht schreiben, da sind die Bilder des ersten Materials schon da
        let wall = game.join("textures/chair_iron_norm.png");
        std::fs::create_dir_all(&wall).unwrap();
        assert!(bring().is_err());
        assert!(game.join("textures/chair_wood_base.png").exists() && !game.join("materials.toml").exists());
        std::fs::remove_dir(&wall).unwrap();
        bring().unwrap();
        assert_eq!(materials(game), ["chair_iron", "chair_wood"]);
    });
}
#[test]
fn a_damaged_picture_is_left_out() {
    let mut b = chair();
    let at = b.windows(4).rposition(|w| w == b"\x89PNG").unwrap();
    b[at..at + 4].fill(0);
    with("damaged", &b, &opts(), |game, bring| {
        bring().unwrap();
        assert_eq!(materials(game), ["chair_iron", "chair_wood"]);
        let flat = image::open(game.join("textures/chair_iron_norm.png")).unwrap().into_rgb8();
        assert_eq!(flat.get_pixel(0, 0).0, [128, 128, 255]);
    });
}
#[test]
fn a_damaged_object_does_not_stop_the_others() {
    let mut g = Glb::default();
    let good = quad(&mut g, false);
    let bad = json!({"attributes": {"POSITION": 99}, "material": 0});
    let b = g.build(json!({"meshes": [{"primitives": [bad]}, {"primitives": [good]}], "materials": [{}],
        "nodes": [{"name": "Bad", "mesh": 0}, {"name": "Good", "mesh": 1}], "scenes": [{"nodes": [0, 1]}]}));
    for o in [Opts { split: true, ..opts() }, Opts { scene: Some("plaza".into()), ..opts() }] {
        with("object", &b, &o, |game, bring| {
            bring().unwrap();
            let there = |n: &str| game.join(format!("models/{n}.skraw")).exists();
            assert!(there("chair_good") && !there("chair_bad"));
        });
    }
}
