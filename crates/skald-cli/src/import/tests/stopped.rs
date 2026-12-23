//! Abbruch mittendrin: Der nächste Import macht weiter, als wäre nichts gewesen.
use super::*;
use crate::import::run;
use skald_core::files::Workspace;

#[test]
fn a_second_try_keeps_the_names_of_the_first() {
    let root = Workspace::flat(std::env::temp_dir().join(format!("skald-import-stopped-{}", std::process::id())));
    let game = root.game("probe");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("game.toml"), "title = \"Probe\"\n").unwrap();
    let mut g = Glb::default();
    let (wood, mut iron) = (quad(&mut g, false), quad(&mut g, false));
    iron["material"] = 1.into();
    g.image([200, 100, 50]);
    g.image([128, 128, 255]);
    let whole = g.build(json!({"meshes": [{"primitives": [wood, iron]}], "nodes": [{"mesh": 0}],
        "scenes": [{"nodes": [0]}], "materials": [
            {"name": "Wood", "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}},
            {"name": "Iron", "normalTexture": {"index": 1}}]}));
    // Das zweite Bild ist keins, das merkt der Import erst, wenn die Bilder des ersten Materials schon da sind
    let mut broken = whole.clone();
    let at = whole.windows(4).rposition(|w| w == b"\x89PNG").unwrap();
    broken[at..at + 4].fill(0);
    let bring = |b: &[u8]| {
        std::fs::write(root.join("chair.glb"), b).unwrap();
        run(&root, "probe", &Opts { file: root.join("chair.glb"), ..opts() })
    };
    assert!(bring(&broken).is_err());
    assert!(game.join("textures/chair_wood_base.png").exists() && !game.join("materials.toml").exists());
    bring(&whole).unwrap();
    let text = std::fs::read_to_string(game.join("materials.toml")).unwrap();
    assert!(text.contains("[chair_wood]") && text.contains("[chair_iron]") && !text.contains("_2"), "{text}");
    std::fs::remove_dir_all(&*root).ok();
}
