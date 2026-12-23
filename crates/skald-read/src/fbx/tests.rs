//! Kleine FBX-Dateien in ihrer lesbaren Form, in Zentimetern mit z nach oben, wie Maya und Max sie schreiben.
use super::parse;
use crate::gltf::{Doc, Node, index};
use glam::{Mat4, Vec3};
use std::path::Path;

const HEAD: &str = r#"; FBX 7.4.0 project file
FBXHeaderExtension:  {
	FBXHeaderVersion: 1003
	FBXVersion: 7400
}
GlobalSettings:  {
	Version: 1000
	Properties70:  {
		P: "UpAxis", "int", "Integer", "",2
		P: "UpAxisSign", "int", "Integer", "",1
		P: "FrontAxis", "int", "Integer", "",1
		P: "FrontAxisSign", "int", "Integer", "",-1
		P: "CoordAxis", "int", "Integer", "",0
		P: "CoordAxisSign", "int", "Integer", "",1
		P: "UnitScaleFactor", "double", "Number", "",1
	}
}
"#;
/// Ein Brett von 2 × 1 m, das einen Meter hoch liegt und nach oben schaut
const BOARD: &str = r#"	Geometry: 1, "Geometry::Board", "Mesh" {
		Vertices: *12 {
			a: 0,0,0,200,0,0,200,100,0,0,100,0
		}
		PolygonVertexIndex: *4 {
			a: 0,1,2,-4
		}
		GeometryVersion: 124
		LayerElementUV: 0 {
			Version: 101
			Name: "map1"
			MappingInformationType: "ByPolygonVertex"
			ReferenceInformationType: "IndexToDirect"
			UV: *8 {
				a: 0,0,1,0,1,1,0,1
			}
			UVIndex: *4 {
				a: 0,1,2,3
			}
		}
		Layer: 0 {
			Version: 100
			LayerElement:  {
				Type: "LayerElementUV"
				TypedIndex: 0
			}
		}
	}
	Model: 2, "Model::Board", "Mesh" {
		Version: 232
		Properties70:  {
			P: "Lcl Translation", "Lcl Translation", "", "A",0,0,100
		}
	}
	Material: 3, "Material::Red", "" {
		Version: 102
		ShadingModel: "phong"
		Properties70:  {
			P: "DiffuseColor", "Color", "", "A",0.5,0.25,0
			P: "TransparentColor", "Color", "", "A",1,1,1
			P: "TransparencyFactor", "Number", "", "A",0.25
		}
	}
"#;
/// Ein Knochen einen Meter über dem Boden, an dem das Brett ganz hängt, ein Regler und eine Sekunde Bewegung
const RIG: &str = r#"	Model: 10, "Model::Hips", "LimbNode" {
		Version: 232
		Properties70:  {
			P: "Lcl Translation", "Lcl Translation", "", "A",0,0,100
		}
	}
	Deformer: 11, "Deformer::", "Skin" {
		Version: 101
	}
	Deformer: 12, "SubDeformer::", "Cluster" {
		Version: 100
		Indexes: *4 {
			a: 0,1,2,3
		}
		Weights: *4 {
			a: 1,1,1,1
		}
		Transform: *16 {
			a: 1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1
		}
		TransformLink: *16 {
			a: 1,0,0,0,0,1,0,0,0,0,1,0,0,0,100,1
		}
	}
	Deformer: 13, "Deformer::", "BlendShape" {
		Version: 100
	}
	Deformer: 14, "SubDeformer::face.smile", "BlendShapeChannel" {
		Version: 100
		DeformPercent: 0
		FullWeights: *1 {
			a: 100
		}
	}
	Geometry: 15, "Geometry::smile", "Shape" {
		Version: 100
		Indexes: *1 {
			a: 2
		}
		Vertices: *3 {
			a: 0,0,50
		}
	}
	AnimationStack: 20, "AnimStack::Walk", "" {
		Properties70:  {
			P: "LocalStop", "KTime", "Time", "",46186158000
			P: "ReferenceStop", "KTime", "Time", "",46186158000
		}
	}
	AnimationLayer: 21, "AnimLayer::Base", "" {
	}
	AnimationCurveNode: 22, "AnimCurveNode::T", "" {
		Properties70:  {
			P: "d|X", "Number", "", "A",0
			P: "d|Y", "Number", "", "A",0
			P: "d|Z", "Number", "", "A",100
		}
	}
	AnimationCurve: 23, "AnimCurve::", "" {
		Default: 0
		KeyVer: 4008
		KeyTime: *2 {
			a: 0,46186158000
		}
		KeyValueFloat: *2 {
			a: 0,100
		}
		KeyAttrFlags: *1 {
			a: 4
		}
		KeyAttrDataFloat: *4 {
			a: 0,0,0,0
		}
		KeyAttrRefCount: *1 {
			a: 2
		}
	}
"#;
const RIG_LINKS: &str = r#"	C: "OO",10,0
	C: "OO",11,1
	C: "OO",12,11
	C: "OO",10,12
	C: "OO",13,1
	C: "OO",14,13
	C: "OO",15,14
	C: "OO",21,20
	C: "OO",22,21
	C: "OP",22,10, "Lcl Translation"
	C: "OP",23,22, "d|X"
"#;
fn file(more: &str, links: &str) -> String {
    let own = "\tC: \"OO\",2,0\n\tC: \"OO\",1,2\n\tC: \"OO\",3,2\n";
    format!("{HEAD}Objects:  {{\n{BOARD}{more}}}\nConnections:  {{\n{own}{links}}}\n")
}
fn read(more: &str, links: &str) -> Doc {
    parse(file(more, links).as_bytes(), Path::new("."), "board").unwrap()
}
fn near(a: Vec3, b: [f32; 3]) -> bool {
    a.distance(b.into()) < 1e-4
}
fn board(d: &Doc) -> Node {
    d.nodes().into_iter().find(|n| n.mesh.is_some()).unwrap()
}
fn field<const N: usize>(d: &Doc, k: &str) -> Vec<[f32; N]> {
    d.vecs::<N>(index(&d.list("meshes")[0]["primitives"][0]["attributes"][k]).unwrap()).unwrap()
}

#[test]
fn centimetres_and_z_up_become_metres_and_y_up() {
    let d = read("", "");
    let n = board(&d);
    let pos: Vec<Vec3> = field::<3>(&d, "POSITION").into_iter().map(|p| n.global.transform_point3(p.into())).collect();
    assert_eq!(pos.len(), 4);
    for want in [[0.0, 1.0, 0.0], [2.0, 1.0, 0.0], [2.0, 1.0, -1.0], [0.0, 1.0, -1.0]] {
        assert!(pos.iter().any(|p| near(*p, want)), "{want:?} is missing in {pos:?}");
    }
    let up = field::<3>(&d, "NORMAL").into_iter().all(|v| near(n.global.transform_vector3(v.into()), [0.0, 1.0, 0.0]));
    assert!(up, "the board does not face up");
    let (_, idx) = d.read(index(&d.list("meshes")[0]["primitives"][0]["indices"]).unwrap()).unwrap();
    assert_eq!(idx.len(), 6);
    let [a, b, c] = [0, 1, 2].map(|k| pos[idx[k] as usize]);
    assert!((b - a).cross(c - a).y > 0.0, "the triangles are turned inside out");
}
#[test]
fn cameras_look_where_the_file_says() {
    let eye = "\tNodeAttribute: 30, \"NodeAttribute::\", \"Camera\" {\n\t\tTypeFlags: \"Camera\"\n\t}\n\
        \tModel: 31, \"Model::Eye\", \"Camera\" {\n\t\tVersion: 232\n\t\tProperties70:  {\n\
        \t\t\tP: \"Lcl Translation\", \"Lcl Translation\", \"\", \"A\",0,0,200\n\t\t}\n\t}\n";
    let d = read(eye, "\tC: \"OO\",30,31\n\tC: \"OO\",31,0\n");
    let c = d.cameras(&d.nodes());
    assert_eq!((c.len(), c[0].name.as_str()), (1, "Eye"));
    assert!(near(c[0].pos, [0.0, 2.0, 0.0]) && near(c[0].dir, [1.0, 0.0, 0.0]), "{c:?}");
}
#[test]
fn pictures_start_at_the_top() {
    let d = read("", "");
    let n = board(&d);
    let (pos, uv) = (field::<3>(&d, "POSITION"), field::<2>(&d, "TEXCOORD_0"));
    let i = pos.iter().position(|p| near(n.global.transform_point3((*p).into()), [2.0, 1.0, 0.0])).unwrap();
    assert_eq!(uv[i], [1.0, 1.0]);
}
#[test]
fn old_materials_keep_colour_and_opacity() {
    let d = read("", "");
    let m = &d.list("materials")[0];
    let c = crate::gltf::floats::<4>(&m["pbrMetallicRoughness"]["baseColorFactor"], [0.0; 4]);
    assert!(m["name"] == "Red" && m["alphaMode"] == "BLEND", "{m}");
    assert!(c.iter().zip([0.5, 0.25, 0.0, 0.75]).all(|(a, b)| (a - b).abs() < 1e-4), "{c:?}");
}
#[test]
fn bones_carry_the_mesh() {
    let d = read(RIG, RIG_LINKS);
    let (nodes, n) = (d.nodes(), board(&d));
    let skin = &d.list("skins")[n.skin.expect("the skin is missing")];
    let bone = nodes.iter().find(|b| Some(b.index) == index(&skin["joints"][0])).unwrap();
    assert_eq!(bone.name, "Hips");
    let bind = d.vecs::<16>(index(&skin["inverseBindMatrices"]).unwrap()).unwrap();
    // In der Grundhaltung steht der Knochen einen Meter hoch, die Ecken des Bretts hängen genau an ihm
    let at = bone.global * Mat4::from_cols_array(&bind[0]);
    let pos: Vec<Vec3> = field::<3>(&d, "POSITION").into_iter().map(|p| at.transform_point3(p.into())).collect();
    assert!(pos.iter().any(|p| near(*p, [2.0, 1.0, -1.0])), "{pos:?}");
    assert!(field::<4>(&d, "WEIGHTS_0").iter().all(|w| (w[0] - 1.0).abs() < 1e-4));
}
#[test]
fn shapes_move_only_their_corners() {
    let d = read(RIG, RIG_LINKS);
    let m = &d.list("meshes")[0];
    assert_eq!(m["extras"]["targetNames"][0], "smile");
    let to = d.vecs::<3>(index(&m["primitives"][0]["targets"][0]["POSITION"]).unwrap()).unwrap();
    let moved: Vec<Vec3> = to.into_iter().map(Vec3::from).filter(|v| v.length() > 1e-5).collect();
    assert_eq!(moved.len(), 1);
    assert!((moved[0].length() - 0.5).abs() < 1e-4, "{moved:?}");
}
#[test]
fn animations_are_in_metres_too() {
    let d = read(RIG, RIG_LINKS);
    let a = &d.list("animations")[0];
    assert_eq!((a["name"].as_str(), a["channels"].as_array().map(Vec::len)), (Some("Walk"), Some(1)));
    assert_eq!(a["channels"][0]["target"]["path"], "translation");
    let s = &a["samplers"][0];
    let (times, v) =
        (d.read(index(&s["input"]).unwrap()).unwrap().1, d.vecs::<3>(index(&s["output"]).unwrap()).unwrap());
    assert!((times[times.len() - 1] - 1.0).abs() < 1e-3, "{times:?}");
    assert!(near(v[0].into(), [0.0, 1.0, 0.0]) && near(v[v.len() - 1].into(), [1.0, 1.0, 0.0]), "{v:?}");
}
#[test]
fn missing_pictures_are_named() {
    let tex = r#"	Texture: 4, "Texture::wood", "" {
		Type: "TextureVideoClip"
		FileName: "D:\work\wood_missing.png"
		RelativeFilename: "tex\wood_missing.png"
	}
"#;
    let d = read(tex, "\tC: \"OP\",4,3, \"DiffuseColor\"\n");
    assert!(d.notes.iter().any(|n| n.contains("'wood_missing.png' is missing")), "{:?}", d.notes);
    assert!(d.list("materials")[0]["pbrMetallicRoughness"]["baseColorTexture"].is_null());
}
#[test]
fn damaged_files_are_refused() {
    for b in [&b""[..], b"Kaydara FBX Binary  \0\x1a\0\xe8\x1c\0\0", b"\0\x01\x02 nothing"] {
        let e = parse(b, Path::new("."), "x").map(|_| ()).unwrap_err();
        assert!(format!("{e:#}").contains("FBX"), "{e:#}");
    }
    // Abgeschnitten an jeder Stelle: ein Fehler oder ein Rest, aber nie ein Absturz
    let all = file(RIG, RIG_LINKS);
    (0..all.len()).step_by(97).for_each(|n| drop(parse(&all.as_bytes()[..n], Path::new("."), "x")));
}
