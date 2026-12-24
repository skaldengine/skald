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
fn another_file_does_not_take_a_name_by_itself() {
    with("names", &chair(), &opts(), |game, bring| {
        bring().unwrap();
        bring().expect("the same file again");
        let root = Workspace::flat(game.ancestors().nth(2).unwrap().to_path_buf());
        std::fs::create_dir_all(root.join("other")).unwrap();
        std::fs::write(root.join("other/chair.glb"), chair()).unwrap();
        let other = |o: Opts| run(&root, "probe", &Opts { file: root.join("other/chair.glb"), ..o });
        let e = other(opts()).unwrap_err().to_string();
        assert!(e.contains("chair.glb") && e.contains("--name") && e.contains("--replace"), "{e}");
        other(Opts { name: Some("chair_two".into()), ..opts() }).unwrap();
        other(Opts { replace: true, ..opts() }).unwrap();
        assert!(bring().is_err(), "now it belongs to the other one");
    });
}
#[test]
fn a_part_does_not_take_the_name_of_a_model() {
    let mut g = Glb::default();
    let one = quad(&mut g, false);
    let b = g.build(json!({"meshes": [{"primitives": [one]}], "materials": [{}], "scenes": [{"nodes": [0]}],
        "nodes": [{"name": "Leg", "mesh": 0}]}));
    with("parts", &b, &Opts { split: true, ..opts() }, |game, bring| {
        let root = Workspace::flat(game.ancestors().nth(2).unwrap().to_path_buf());
        std::fs::write(root.join("chair_leg.glb"), &b).unwrap();
        let leg = |replace| run(&root, "probe", &Opts { file: root.join("chair_leg.glb"), replace, ..opts() });
        bring().unwrap();
        let e = leg(false).unwrap_err().to_string();
        assert!(e.contains("belongs to 'chair'"), "{e}");
        leg(true).unwrap();
        assert!(bring().unwrap_err().to_string().contains("belongs to 'chair_leg'"));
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
