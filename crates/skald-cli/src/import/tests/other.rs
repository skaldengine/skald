//! Ein OBJ mit Material und Bild geht denselben Weg wie eine glTF-Datei, bis in den Ordner des Spiels.
use super::*;
use crate::import::run;
use skald_asset::RawMesh;

const SIGN: &str = "mtllib sign.mtl\no Sign\nv 0 0 0\nv 1 0 0\nv 1 2 0\nv 0 2 0\nvt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\n\
    usemtl wood\nf 1/1 2/2 3/3 4/4\n";
const LOOKS: &str = "newmtl wood\nKd 0.8 0.8 0.8\nPr 0.5\nmap_Kd pictures\\wood.png\n";

#[test]
fn an_obj_arrives_with_its_picture() {
    let root = std::env::temp_dir().join(format!("skald-import-obj-{}", std::process::id()));
    let root = skald_core::files::Workspace::flat(root);
    let game = root.game("probe");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::create_dir_all(root.join("pictures")).unwrap();
    std::fs::write(game.join("game.toml"), "").unwrap();
    std::fs::write(root.join("sign.obj"), SIGN).unwrap();
    std::fs::write(root.join("sign.mtl"), LOOKS).unwrap();
    // Oben rot, unten blau
    let of = |_: u32, y: u32| image::Rgb(if y < 16 { [255, 0, 0] } else { [0, 0, 255] });
    image::RgbImage::from_fn(32, 32, of).save(root.join("pictures/wood.png")).unwrap();
    run(&root, "probe", &Opts { file: root.join("sign.obj"), ..opts() }).unwrap();

    let base = image::open(game.join("textures/sign_base.png")).unwrap().into_rgb8();
    assert_eq!((base.get_pixel(3, 2).0, base.get_pixel(3, 29).0), ([255, 0, 0], [0, 0, 255]));
    let material = || -> skald_render::MaterialDesc {
        let t: toml::Table = std::fs::read_to_string(game.join("materials.toml")).unwrap().parse().unwrap();
        t["sign"].clone().try_into().unwrap()
    };
    let d = material();
    assert_eq!((d.a.set.as_str(), d.a.tint, d.a.rough), ("sign", [1.0; 3], 0.5));
    let m = RawMesh::load(&game.join("models/sign.skraw")).unwrap();
    // Die obere Kante zeigt den oberen Rand des Bilds
    let top = m.vertices.iter().filter(|v| v.pos[1] > 1.9);
    assert!(m.tri_material.len() == 2 && top.clone().count() == 2 && top.clone().all(|v| v.uv[1].abs() < 1e-3));

    // Jemand macht es von Hand glatter, danach ändert sich die Datei. Der Name genügt, um sie noch einmal zu holen
    let text = std::fs::read_to_string(game.join("materials.toml")).unwrap();
    std::fs::write(
        game.join("materials.toml"),
        text.replace("rough = 0.5", "rough = 0.2").replace("wear = 0", "wear = 0 # wet"),
    )
    .unwrap();
    std::fs::write(root.join("sign.mtl"), LOOKS.replace("Pr 0.5", "Pr 0.9\nKe 1 0 0")).unwrap();
    run(&root, "probe", &Opts { file: "sign".into(), ..opts() }).unwrap();
    let d = material();
    assert_eq!((d.a.rough, d.emissive), (0.2, [1.0, 0.0, 0.0]));
    assert!(std::fs::read_to_string(game.join("materials.toml")).unwrap().contains("# wet"));
    std::fs::remove_dir_all(&*root).ok();
}
#[test]
fn a_folder_arrives_as_a_whole() {
    let root = std::env::temp_dir().join(format!("skald-import-folder-{}", std::process::id()));
    let root = skald_core::files::Workspace::flat(root);
    let game = root.game("probe");
    let pack = root.join("pack");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::create_dir_all(pack.join("inside")).unwrap();
    std::fs::write(game.join("game.toml"), "").unwrap();
    std::fs::write(pack.join("sign.obj"), SIGN).unwrap();
    std::fs::write(pack.join("inside/broken.glb"), "nothing").unwrap();
    std::fs::write(pack.join("inside/sign.obj"), SIGN).unwrap();
    // Die kaputte Datei steht in der Meldung, die anderen sind trotzdem da
    let e = run(&root, "probe", &Opts { file: pack, ..opts() }).unwrap_err();
    assert!(e.to_string().contains("inside/broken.glb"), "{e:#}");
    assert!(["sign", "inside_sign"].iter().all(|n| game.join(format!("models/{n}.skraw")).exists()));
    std::fs::remove_dir_all(&*root).ok();
}
#[test]
fn unknown_files_are_named() {
    let o = Opts { file: "castle.blend".into(), ..opts() };
    let e = crate::import::open(&o).map(|_| ()).unwrap_err();
    assert!(format!("{e:#}").contains(".blend files cannot be read"), "{e:#}");
}
