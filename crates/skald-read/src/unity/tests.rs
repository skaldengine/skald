use crate::gltf::{Doc, Shape, index, place};
use glam::Vec3;
use image::{Rgba, RgbaImage};
use std::path::PathBuf;

/// Ein kleines Projekt auf der Platte. Jede Datei bekommt eine Kennung nach ihrem Platz in der Liste
struct Game(PathBuf);
impl Game {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!("skald_unity_{name}_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("ProjectSettings")).unwrap();
        for (i, (f, text)) in files.iter().enumerate() {
            let p = dir.join("Assets").join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, text).unwrap();
            let meta = format!("fileFormatVersion: 2\nguid: g{i}\nModelImporter:\n  externalObjects: {{}}\n");
            std::fs::write(p.with_added_extension("meta"), meta).unwrap();
        }
        Self(dir)
    }
    fn open(&self, f: &str) -> anyhow::Result<Doc> {
        crate::open(&self.0.join("Assets").join(f))
    }
}
impl Drop for Game {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}
const HEAD: &str = "%YAML 1.1\n%TAG !u! tag:unity3d.com,2011:\n";
/// g0: ein Würfel mit Körper, darüber eine Lampe
const CRATE: &str = "--- !u!1 &10\nGameObject:\n  m_Name: Crate\n  m_IsActive: 1\n--- !u!4 &11\nTransform:\n  \
    m_GameObject: {fileID: 10}\n  m_LocalPosition: {x: 9, y: 9, z: 9}\n  m_Father: {fileID: 0}\n\
    --- !u!33 &12\nMeshFilter:\n  m_GameObject: {fileID: 10}\n  m_Mesh: {fileID: 10202, guid: \
    0000000000000000e000000000000000, type: 0}\n--- !u!23 &13\nMeshRenderer:\n  m_GameObject: {fileID: 10}\n  \
    m_Enabled: 1\n  m_Materials:\n  - {fileID: 2100000, guid: g2, type: 2}\n--- !u!65 &14\nBoxCollider:\n  \
    m_GameObject: {fileID: 10}\n  m_Enabled: 1\n  m_Size: {x: 1, y: 1, z: 1}\n  m_Center: {x: 0, y: 0, z: 0}\n\
    --- !u!1 &20\nGameObject:\n  m_Name: Lamp\n  m_IsActive: 1\n--- !u!4 &21\nTransform:\n  m_GameObject: \
    {fileID: 20}\n  m_LocalPosition: {x: 1, y: 2, z: 0}\n  m_Father: {fileID: 11}\n--- !u!108 &22\nLight:\n  \
    m_GameObject: {fileID: 20}\n  m_Enabled: 1\n  m_Type: 0\n  m_Intensity: 2\n  m_Range: 6\n  m_SpotAngle: 60\n";
/// g1: zwei Kisten, eine ohne Bild, eine Kamera an der ersten, ein Modell
const LEVEL: &str = "--- !u!1001 &100\nPrefabInstance:\n  m_Modification:\n    m_TransformParent: {fileID: 0}\n    \
    m_Modifications:\n    - target: {fileID: 11, guid: g0, type: 3}\n      propertyPath: m_LocalPosition.x\n      \
    value: 5\n      objectReference: {fileID: 0}\n    - target: {fileID: 11, guid: g0, type: 3}\n      \
    propertyPath: m_LocalPosition.y\n      value: 0\n      objectReference: {fileID: 0}\n    \
    m_RemovedComponents: []\n  m_SourcePrefab: {fileID: 100100000, guid: g0, type: 3}\n\
    --- !u!1001 &200\nPrefabInstance:\n  m_Modification:\n    m_TransformParent: {fileID: 0}\n    \
    m_Modifications:\n    - target: {fileID: 10, guid: g0, type: 3}\n      propertyPath: m_IsActive\n      \
    value: 0\n      objectReference: {fileID: 0}\n  m_SourcePrefab: {fileID: 100100000, guid: g0, type: 3}\n\
    --- !u!4 &777 stripped\nTransform:\n  m_CorrespondingSourceObject: {fileID: 11, guid: g0, type: 3}\n  \
    m_PrefabInstance: {fileID: 100}\n--- !u!1 &30\nGameObject:\n  m_Name: View\n  m_IsActive: 1\n\
    --- !u!4 &31\nTransform:\n  m_GameObject: {fileID: 30}\n  m_LocalPosition: {x: 0, y: 1, z: -3}\n  \
    m_Father: {fileID: 777}\n--- !u!20 &32\nCamera:\n  m_GameObject: {fileID: 30}\n  m_Enabled: 1\n  field of \
    view: 50\n--- !u!114 &33\nMonoBehaviour:\n  m_GameObject: {fileID: 30}\n  m_Script: {fileID: 11500000, guid: \
    g4, type: 3}\n--- !u!1001 &300\nPrefabInstance:\n  m_Modification:\n    m_TransformParent: {fileID: 0}\n    \
    m_Modifications:\n    - target: {fileID: 5555, guid: g3, type: 3}\n      propertyPath: m_LocalPosition.x\n      \
    value: 8\n      objectReference: {fileID: 0}\n  m_SourcePrefab: {fileID: 100100000, guid: g3, type: 3}\n";
/// g2: Glätte in der Deckkraft des Bilds für Metall
const WOOD: &str = "--- !u!21 &2100000\nMaterial:\n  m_Name: Wood\n  m_ShaderKeywords: _EMISSION _METALLICGLOSSMAP\n  \
    m_SavedProperties:\n    m_TexEnvs:\n    - _MainTex:\n        m_Texture: {fileID: 0}\n        m_Scale: {x: 2, y: \
    4}\n        m_Offset: {x: 0, y: 0.5}\n    - _MetallicGlossMap:\n        m_Texture: {fileID: 2800000, guid: g5, \
    type: 3}\n        m_Scale: {x: 1, y: 1}\n        m_Offset: {x: 0, y: 0}\n    m_Floats:\n    - _GlossMapScale: \
    1\n    - _Mode: 1\n    - _Cutoff: 0.3\n    m_Colors:\n    - _Color: {r: 1, g: 0.5, b: 1, a: 1}\n    - \
    _EmissionColor: {r: 4, g: 0, b: 0, a: 1}\n";

fn level(name: &str) -> (Game, Doc) {
    let (a, b, c) = (format!("{HEAD}{CRATE}"), format!("{HEAD}{LEVEL}"), format!("{HEAD}{WOOD}"));
    let tri = "o Tri\nv 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
    let g = Game::new(
        name,
        &[
            ("things/Crate.prefab", a.as_str()),
            ("a.unity", b.as_str()),
            ("art/Wood.mat", c.as_str()),
            ("art/tri.obj", tri),
            ("Player.cs", ""),
            ("art/metal.png", ""),
        ],
    );
    RgbaImage::from_pixel(2, 2, Rgba([200, 0, 0, 100])).save(g.0.join("Assets/art/metal.png")).unwrap();
    let d = g.open("a.unity").unwrap();
    (g, d)
}
#[test]
fn a_prefab_stands_where_the_scene_puts_it() {
    let (_g, d) = level("tree");
    let n = d.nodes();
    let crates: Vec<_> = n.iter().filter(|n| n.name == "Crate").collect();
    assert_eq!(crates.len(), 2);
    let at: Vec<Vec3> = crates.iter().map(|n| place(&n.global)).collect();
    assert!(at.iter().any(|p| p.distance(Vec3::new(-5.0, 0.0, 9.0)) < 1e-4), "{at:?}: x turns around");
    assert!(at.iter().any(|p| p.distance(Vec3::new(-9.0, 9.0, 9.0)) < 1e-4), "{at:?}");
    assert_eq!(crates.iter().filter(|n| n.mesh.is_some()).count(), 1, "the other is switched off");
    assert_eq!(n.iter().filter(|n| n.name == "Body-colonly").count(), 2);
    let tri = n.iter().find(|n| n.name == "tri").unwrap();
    assert!(place(&tri.global).distance(Vec3::new(-8.0, 0.0, 0.0)) < 1e-4, "{}", tri.global);
}
#[test]
fn lamps_and_cameras_look_ahead() {
    let (_g, d) = level("light");
    let l = d.lamps(&d.nodes());
    assert_eq!((l.len(), l[0].power, l[0].range), (1, 160.0, Some(6.0)));
    assert!(l[0].pos.distance(Vec3::new(-6.0, 2.0, 9.0)) < 1e-4 && l[0].dir.distance(Vec3::Z) < 1e-4);
    assert!(matches!(l[0].shape, Shape::Spot([_, outer]) if (outer - 30.0).abs() < 1e-3));
    let c = &d.cameras(&d.nodes())[0];
    assert!((c.fov - 50.0).abs() < 1e-3 && c.pos.distance(Vec3::new(-5.0, 1.0, 6.0)) < 1e-4, "{}", c.pos);
    assert!(c.dir.distance(Vec3::Z) < 1e-4);
    assert!(d.notes.iter().any(|n| n.contains("Scripts are left out") && n.contains("Player.cs")), "{:?}", d.notes);
}
#[test]
fn smoothness_becomes_roughness() {
    let (_g, d) = level("look");
    let m = d.list("materials").iter().find(|m| m["name"] == "Wood").unwrap();
    let t = &m["pbrMetallicRoughness"]["metallicRoughnessTexture"];
    assert_eq!(d.image(index(&t["index"]).unwrap()).unwrap().get_pixel(1, 1).0, [255, 155, 200, 255]);
    let way = &t["extensions"]["KHR_texture_transform"];
    assert_eq!((way["scale"][1].as_f64(), way["offset"][1].as_f64()), (Some(4.0), Some(-3.5)));
    assert_eq!((m["alphaMode"].as_str(), m["emissiveFactor"][1].as_f64()), (Some("MASK"), Some(0.0)));
    assert!((m["emissiveFactor"][0].as_f64().unwrap() - 1.0).abs() < 1e-4);
    assert_eq!(m["extensions"]["KHR_materials_emissive_strength"]["emissiveStrength"], 4.0);
}
#[test]
fn what_cannot_be_read_is_said() {
    let round = format!(
        "{HEAD}--- !u!1001 &1\nPrefabInstance:\n  m_Modification:\n    m_Modifications: []\n  m_SourcePrefab: \
         {{fileID: 1, guid: g0, type: 3}}\n"
    );
    let empty = format!("{HEAD}--- !u!1 &1\nGameObject:\n  m_Name: A\n");
    let g = Game::new("bad", &[("a.prefab", round.as_str()), ("b.unity", "\0\0binary"), ("c.unity", empty.as_str())]);
    let said = |f: &str| format!("{:#}", g.open(f).map(|_| ()).unwrap_err());
    assert!(said("a.prefab").contains("contains itself"));
    assert!(said("b.unity").contains("Force Text"));
    assert!(said("c.unity").contains("nothing in"));
}
