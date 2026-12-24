//! Ein Modell kommt so an, dass man es gleich hinstellen kann.
use super::*;
use crate::import::run;
use skald_core::scene::EntityDesc;

fn cube(m: &mut String, from: usize, at: [f32; 3], half: f32) {
    for k in 0..8 {
        let p = [0, 1, 2].map(|a| at[a] + if k >> a & 1 == 1 { half } else { -half });
        *m += &format!("v {} {} {}\n", p[0], p[1], p[2]);
    }
    for f in [[1, 3, 4, 2], [5, 6, 8, 7], [1, 2, 6, 5], [3, 7, 8, 4], [1, 5, 7, 3], [2, 4, 8, 6]] {
        let f = f.map(|i: usize| (i + from).to_string());
        *m += &format!("f {}\n", f.join(" "));
    }
}
#[test]
fn a_model_brings_its_collider_and_its_size() {
    let root = std::env::temp_dir().join(format!("skald-import-ready-{}", std::process::id()));
    let root = skald_core::files::Workspace::flat(root);
    let game = root.game("probe");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("game.toml"), "").unwrap();
    // Eine Kiste in Zentimetern, Mitte im Ursprung, dazu eine grobe Fassung und ein eigener Körper
    let mut crate_obj = "o Crate_LOD0\n".to_string();
    cube(&mut crate_obj, 0, [0.0; 3], 50.0);
    std::fs::write(root.join("box.obj"), &crate_obj).unwrap();
    crate_obj += "o Crate_LOD1\n";
    cube(&mut crate_obj, 8, [0.0; 3], 51.0);
    crate_obj += "o UCX_Crate_01\n";
    cube(&mut crate_obj, 16, [0.0; 3], 50.0);
    std::fs::write(root.join("crate.obj"), &crate_obj).unwrap();
    let of = |n: &str| -> Vec<EntityDesc> {
        run(&root, "probe", &Opts { file: root.join(format!("{n}.obj")), ..opts() }).unwrap();
        let t: toml::Table = std::fs::read_to_string(game.join(format!("prefabs/{n}.toml"))).unwrap().parse().unwrap();
        t["entity"].as_array().unwrap().iter().map(|e| e.clone().try_into().unwrap()).collect()
    };
    let e = of("box");
    let c = e[0].collider.clone().unwrap();
    assert_eq!((e.len(), c.shape.as_str()), (1, "box"));
    assert!(c.size.iter().all(|s| (s - 0.5).abs() < 1e-3), "{:?}", c.size);
    let e = of("crate");
    assert!(e[0].collider.is_none() && e[1].name == "crate_solid" && !e[1].visible);
    assert_eq!(e[1].collider.clone().unwrap().shape, "mesh");
    let m = skald_asset::RawMesh::load(&game.join("models/crate.skraw")).unwrap();
    assert!(m.tri_material.len() == 12 && m.vertices.iter().all(|v| v.pos[0].abs() < 0.501), "only the finest version");
    assert!(game.join("models/crate_solid.skraw").exists());

    // Aus dem Würfel wird eine flache Platte: Ihr Körper folgt, bis jemand die Datei ändert
    let flat = |h: f32| {
        let mut m = "o Box\n".to_string();
        cube(&mut m, 0, [0.0; 3], 50.0);
        let m = m.lines().map(|l| match l.strip_prefix("v ").map(|v| v.split(' ').collect::<Vec<_>>()) {
            Some(v) => format!("v {} {} {}\n", v[0], v[1].parse::<f32>().unwrap() * h, v[2]),
            None => format!("{l}\n"),
        });
        std::fs::write(root.join("box.obj"), m.collect::<String>()).unwrap();
        of("box")[0].collider.clone().unwrap().size[1]
    };
    assert!((flat(0.5) - 0.25).abs() < 1e-3);
    let file = game.join("prefabs/box.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text + "\n# mine\n").unwrap();
    assert!((flat(1.0) - 0.25).abs() < 1e-3, "a prefab that somebody has changed stays");
    std::fs::remove_dir_all(&*root).ok();
}
