//! Kleine Dateien in der Textform, von Hand geschrieben.
use super::{open, read, zip::tests::pack};
use crate::gltf::{Doc, Node, index};
use glam::{Mat4, Vec3};
use image::{Rgba, RgbaImage};
use std::path::PathBuf;

mod binary;

const HEAD: &str =
    "#usda 1.0\n(\n\t\"Made by hand\"\n\tdefaultPrim = \"World\"\n\tmetersPerUnit = 1\n\tupAxis = \"Z\"\n)\n";
/// Zwei Quadrate nebeneinander, einen Meter hoch, das zweite mit eigenem Material
const BOARD: &str = r#"def Xform "World" {
    def Mesh "Board" (prepend apiSchemas = ["MaterialBindingAPI"]) {
        uniform bool doubleSided = 1
        int[] faceVertexCounts = [4, 4]
        int[] faceVertexIndices = [0, 1, 2, 3, 1, 4, 5, 2]
        point3f[] points = [(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0), (2, 0, 0), (2, 1, 0)]
        normal3f[] normals = [(0, 0, 1)] (interpolation = "constant")
        texCoord2f[] primvars:st = [(0, 0), (1, 0), (1, 1), (0, 1)] (interpolation = "faceVarying")
        int[] primvars:st:indices = [0, 1, 2, 3, 0, 1, 2, 3]
        rel material:binding = </World/Looks/Wood>
        double3 xformOp:translate = (0, 0, 1)
        uniform token[] xformOpOrder = ["xformOp:translate"]
        def GeomSubset "Red" {
            uniform token elementType = "face"
            int[] indices = [1]
            rel material:binding = <../../Looks/Red>
        }
    }
    def Scope "Looks" {
        def Material "Wood" {
            token outputs:surface.connect = <Surface.outputs:surface>
            def Shader "Surface" {
                uniform token info:id = "UsdPreviewSurface"
                color3f inputs:diffuseColor.connect = <../Picture.outputs:rgb>
                float inputs:roughness.connect = <../Picture.outputs:g>
                float inputs:metallic = 0.25
                token outputs:surface
            }
            def Shader "Picture" {
                uniform token info:id = "UsdUVTexture"
                asset inputs:file = @./tex/wood.png@
                float2 inputs:st.connect = <../Place.outputs:result>
                float3 outputs:rgb
                float outputs:g
            }
            def Shader "Place" {
                uniform token info:id = "UsdTransform2d"
                float2 inputs:in.connect = <../Reader.outputs:result>
                float2 inputs:scale = (2, 2)
                float2 outputs:result
            }
            def Shader "Reader" {
                uniform token info:id = "UsdPrimvarReader_float2"
                string inputs:varname = "st"
                float2 outputs:result
            }
        }
        def Material "Red" {
            token outputs:surface.connect = </World/Looks/Red/Surface.outputs:surface>
            def Shader "Surface" {
                uniform token info:id = "UsdPreviewSurface"
                color3f inputs:diffuseColor = (1, 0, 0)
                color3f inputs:emissiveColor = (4, 0, 0)
                float inputs:opacity = 0.5
                token outputs:surface
            }
        }
    }
}
"#;

/// Dateien in einem eigenen Ordner, die erste davon gelesen
fn folder(name: &str, files: &[(&str, &[u8])]) -> Doc {
    let dir = std::env::temp_dir().join(format!("skald_usd_{name}_{}", std::process::id()));
    for (n, b) in files {
        let p: PathBuf = dir.join(n);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, b).unwrap();
    }
    let d = open(&dir.join(files[0].0));
    // Bilder liest erst, wer sie braucht
    let d = d.inspect(|d| (0..d.list("textures").len()).for_each(|i| drop(d.image(i).unwrap())));
    std::fs::remove_dir_all(dir).unwrap();
    d.unwrap_or_else(|e| panic!("{e:#}"))
}
fn wood() -> Vec<u8> {
    let mut b = std::io::Cursor::new(vec![]);
    RgbaImage::from_pixel(2, 2, Rgba([90, 60, 30, 255])).write_to(&mut b, image::ImageFormat::Png).unwrap();
    b.into_inner()
}
fn near(a: Vec3, b: [f32; 3]) -> bool {
    a.distance(b.into()) < 1e-4
}
fn field<const N: usize>(d: &Doc, part: usize, k: &str) -> Vec<[f32; N]> {
    d.vecs::<N>(index(&d.list("meshes")[0]["primitives"][part]["attributes"][k]).unwrap()).unwrap()
}
fn board(d: &Doc) -> Node {
    d.nodes().into_iter().find(|n| n.mesh.is_some()).unwrap()
}
/// Punkte eines Teils in der Welt und seine Dreiecke
fn world(d: &Doc, part: usize) -> (Vec<Vec3>, Vec<usize>) {
    let n = board(d);
    let pos = field::<3>(d, part, "POSITION").into_iter().map(|p| n.global.transform_point3(p.into())).collect();
    let (_, idx) = d.read(index(&d.list("meshes")[0]["primitives"][part]["indices"]).unwrap()).unwrap();
    (pos, idx.into_iter().map(|i| i as usize).collect())
}

#[test]
fn a_board_with_two_materials() {
    let d = folder("board", &[("board.usda", format!("{HEAD}{BOARD}").as_bytes()), ("tex/wood.png", &wood())]);
    assert!(d.notes.is_empty(), "{:?}", d.notes);
    assert_eq!(d.nodes().iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["board", "World", "Board"]);
    for part in 0..2 {
        let (pos, idx) = world(&d, part);
        assert_eq!((pos.len(), idx.len()), (4, 6));
        assert!(pos.iter().all(|p| (p.y - 1.0).abs() < 1e-5), "{pos:?}");
        let [a, b, c] = [0, 1, 2].map(|k| pos[idx[k]]);
        assert!((b - a).cross(c - a).y > 0.0, "the triangles are turned inside out");
    }
    let (pos, uv) = (world(&d, 0).0, field::<2>(&d, 0, "TEXCOORD_0"));
    let i = pos.iter().position(|p| near(*p, [1.0, 1.0, 0.0])).unwrap();
    assert_eq!(uv[i], [1.0, 1.0], "v counts from the top");
    let looks = d.list("materials");
    assert_eq!((looks.len(), &looks[0]["name"], &looks[1]["name"]), (2, &"Wood".into(), &"Red".into()));
    let (w, r) = (&looks[0]["pbrMetallicRoughness"], &looks[1]);
    assert!(w["metallicFactor"] == 0.25 && w["roughnessFactor"] == 1.0 && looks[0]["doubleSided"] == true, "{w}");
    let at = &w["baseColorTexture"]["extensions"]["KHR_texture_transform"];
    // Unten links bleibt unten links: v = 1 wird zu 1
    assert!(at["offset"][1] == -1.0 && at["scale"][1] == 2.0, "{at}");
    let mixed = d.image(index(&w["metallicRoughnessTexture"]["index"]).unwrap());
    assert!(mixed.is_err(), "the folder is gone, the picture was only read when needed");
    assert!(r["alphaMode"] == "BLEND" && r["pbrMetallicRoughness"]["baseColorFactor"][3] == 0.5, "{r}");
    assert_eq!(r["extensions"]["KHR_materials_emissive_strength"]["emissiveStrength"], 4.0);
}
#[test]
fn an_archive_brings_its_pictures() {
    let text = format!("{HEAD}{BOARD}");
    let all = pack(&[("board.usda", text.as_bytes()), ("tex/wood.png", &wood())]);
    let d = folder("archive", &[("board.usdz", &all)]);
    let look = &d.list("materials")[0]["pbrMetallicRoughness"];
    let i = d.image(index(&look["metallicRoughnessTexture"]["index"]).unwrap()).unwrap();
    assert_eq!(i.get_pixel(0, 0).0, [255, 60, 255, 255]);
}
#[test]
fn missing_pictures_are_named() {
    let d = folder("missing", &[("board.usda", format!("{HEAD}{BOARD}").as_bytes())]);
    assert!(d.notes.iter().any(|n| n.contains("missing") && n.contains("wood.png")), "{:?}", d.notes);
}
#[test]
fn files_variants_and_classes_come_together() {
    let main = r#"class "_base" { double3 xformOp:scale = (2, 2, 2)
        uniform token[] xformOpOrder = ["xformOp:translate", "xformOp:scale"] }
def Xform "World" {
    def "A" (prepend references = @parts/box.usda@ inherits = </_base>) { double3 xformOp:translate = (5, 0, 0) }
    def "B" (references = [@./parts/box.usda@</Box>] variants = { string size = "big" }) {}
    def "Gone" (active = false) {}
    def "C" (references = @../out.usda@) {}
    over "D" { def Cube "Never" {} }
}"#;
    let part = r#"#usda 1.0
( defaultPrim = "Box" )
def Xform "Box" (variants = { string size = "small" } prepend variantSets = "size") {
    def Cube "Shape" { double size = 1
        rel material:binding = </Box/Paint> }
    def Material "Paint" { token outputs:surface.connect = <S.outputs:surface>
        def Shader "S" { uniform token info:id = "UsdPreviewSurface"
            color3f inputs:diffuseColor = (0, 1, 0) } }
    variantSet "size" = {
        "small" { over "Shape" { double3 xformOp:scale = (1, 1, 1) } }
        "big" { over "Shape" { double3 xformOp:scale = (3, 3, 3)
            uniform token[] xformOpOrder = ["xformOp:scale"] } }
    }
}"#;
    let d = folder("parts", &[("main.usda", format!("{HEAD}{main}").as_bytes()), ("parts/box.usda", part.as_bytes())]);
    let nodes = d.nodes();
    let names: Vec<&str> = nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["main", "World", "A", "Shape", "B", "Shape", "C"]);
    let far = |i: usize| nodes[i].global.transform_point3(Vec3::new(0.5, 0.0, 0.0));
    assert!(near(far(3), [6.0, 0.0, 0.0]) && near(far(5), [1.5, 0.0, 0.0]), "{} {}", far(3), far(5));
    assert!(nodes[3].mesh.is_some() && nodes[3].mesh != nodes[5].mesh, "each has its own material");
    assert_eq!(d.list("materials")[0]["pbrMetallicRoughness"]["baseColorFactor"][1], 1.0);
    assert!(d.notes.iter().any(|n| n.contains("out.usda")), "{:?}", d.notes);
}
#[test]
fn a_file_that_contains_itself_ends() {
    let s = format!("{HEAD}def \"World\" {{ def \"Again\" (references = </World>) {{}} }}");
    let dir = std::env::temp_dir().join(format!("skald_usd_loop_{}.usda", std::process::id()));
    std::fs::write(&dir, s).unwrap();
    let e = open(&dir).err().unwrap();
    std::fs::remove_file(dir).unwrap();
    assert!(format!("{e:#}").contains("contain itself"), "{e:#}");
}
#[test]
fn bones_carry_the_mesh_and_move() {
    let rig = r#"#usda 1.0
( timeCodesPerSecond = 24 )
def SkelRoot "Man" {
    def Skeleton "Rig" {
        uniform token[] joints = ["Hips", "Hips/Spine"]
        uniform matrix4d[] bindTransforms = [( (1,0,0,0), (0,1,0,0), (0,0,1,0), (0,100,0,1) ),
            ( (1,0,0,0), (0,1,0,0), (0,0,1,0), (0,150,0,1) )]
        rel skel:animationSource = </Man/Walk>
    }
    def SkelAnimation "Walk" {
        uniform token[] joints = ["Hips/Spine"]
        float3[] translations.timeSamples = { 1: [(0, 50, 0)], 25: [(20, 50, 0)], }
        quatf[] rotations = [(1, 0, 0, 0)]
        half3[] scales = [(1, 1, 1)]
    }
    def Mesh "Body" {
        int[] faceVertexCounts = [3]
        int[] faceVertexIndices = [0, 1, 2]
        point3f[] points = [(0, 100, 0), (10, 150, 0), (0, 150, 0)]
        int[] primvars:skel:jointIndices = [0, 0, 1, 0, 1, 0] (interpolation = "vertex" elementSize = 2)
        float[] primvars:skel:jointWeights = [1, 0, 0.75, 0.25, 1, 0] (interpolation = "vertex" elementSize = 2)
        rel skel:skeleton = </Man/Rig>
        uniform token[] skel:blendShapes = ["smile"]
        rel skel:blendShapeTargets = </Man/Body/smile>
        def BlendShape "smile" { vector3f[] offsets = [(0, 0, 5)]
            int[] pointIndices = [2] }
    }
}"#;
    let d = folder("rig", &[("man.usda", rig.as_bytes())]);
    let (nodes, n) = (d.nodes(), board(&d));
    let skin = &d.list("skins")[n.skin.expect("the skin is missing")];
    let bone = |k: usize| nodes.iter().find(|b| Some(b.index) == index(&skin["joints"][k])).unwrap();
    assert_eq!((bone(0).name.as_str(), bone(1).name.as_str()), ("Hips", "Spine"));
    assert!(near(bone(1).global.w_axis.truncate(), [0.0, 1.5, 0.0]), "{}", bone(1).global);
    let bind = d.vecs::<16>(index(&skin["inverseBindMatrices"]).unwrap()).unwrap();
    let at = bone(1).global * Mat4::from_cols_array(&bind[1]);
    assert!(near(at.transform_point3(Vec3::new(10.0, 150.0, 0.0)), [0.1, 1.5, 0.0]));
    let (joints, weights) = (field::<4>(&d, 0, "JOINTS_0"), field::<4>(&d, 0, "WEIGHTS_0"));
    assert_eq!((joints[1], weights[1]), ([1.0, 0.0, 0.0, 0.0], [0.75, 0.25, 0.0, 0.0]));
    let m = &d.list("meshes")[0];
    assert_eq!(m["extras"]["targetNames"][0], "smile");
    let to = d.vecs::<3>(index(&m["primitives"][0]["targets"][0]["POSITION"]).unwrap()).unwrap();
    assert_eq!(to, [[0.0; 3], [0.0; 3], [0.0, 0.0, 5.0]]);
    let a = &d.list("animations")[0];
    assert_eq!((a["name"].as_str(), a["channels"].as_array().map(Vec::len)), (Some("Walk"), Some(1)), "{a}");
    let times = d.read(index(&a["samplers"][0]["input"]).unwrap()).unwrap().1;
    assert_eq!(times, [0.0, 1.0]);
}
#[test]
fn lamps_cameras_and_swarms() {
    let s = r#"def Xform "World" {
    def SphereLight "Bulb" { float inputs:intensity = 400
        bool inputs:normalize = 1
        color3f inputs:color = (1, 0.5, 0) }
    def Camera "Eye" { float focalLength = 50
        float verticalAperture = 100 }
    def Sphere "Hidden" { token visibility = "invisible" }
    def PointInstancer "Swarm" {
        rel prototypes = [</World/Swarm/Stone>]
        int[] protoIndices = [0, 0, 0]
        point3f[] positions = [(1, 0, 0), (2, 0, 0), (3, 0, 0)]
        int64[] invisibleIds = [1]
        def Cylinder "Stone" { double height = 4 }
    }
}"#;
    let d = folder("lamps", &[("lamps.usda", format!("{HEAD}{s}").as_bytes())]);
    let nodes = d.nodes();
    let (l, c) = (d.lamps(&nodes), d.cameras(&nodes));
    assert!(l.len() == 1 && (l[0].power - 100.0).abs() < 1e-3 && l[0].color.y == 0.5, "{l:?}");
    assert!((c[0].fov - 90.0).abs() < 1e-3 && near(c[0].dir, [0.0, -1.0, 0.0]), "{c:?}");
    let all: Vec<&Node> = nodes.iter().filter(|n| n.mesh.is_some()).collect();
    assert_eq!(all.len(), 2, "one is switched off, and the pattern itself does not stand there");
    assert!(near(all[1].global.w_axis.truncate(), [3.0, 0.0, 0.0]));
    // Die Säule steht in der Datei um z, und das zeigt nach oben
    let top = field::<3>(&d, 0, "POSITION").into_iter().map(|p| all[0].global.transform_point3(p.into()).y);
    assert!((top.fold(0.0, f32::max) - 2.0).abs() < 1e-4);
}
#[test]
fn damaged_files_are_refused() {
    let all = format!("{HEAD}{BOARD}");
    (0..all.len()).step_by(41).for_each(|n| drop(read(&all.as_bytes()[..n])));
    let e = read(format!("{HEAD}def Mesh \"A\" {{\n int x = ]\n}}").as_bytes()).err().unwrap();
    assert!(format!("{e:#}").contains("line 9"), "{e:#}");
    assert!(read(b"<html>").err().unwrap().to_string().contains("no USD file"));
}
