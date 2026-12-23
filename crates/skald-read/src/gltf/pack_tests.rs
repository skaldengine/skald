//! Prüft gepackte Netze: meshopt mit seinen Filtern und Draco. Gepackt wird im Test selbst.
use super::{tests::doc, *};
use draco_core::{DataType, EncoderOptions, GeometryAttributeType, Mesh, MeshEncoder, PointAttribute, PointIndex};
use glam::Vec3;
use serde_json::json;

/// Ein Quadrat aus zwei Dreiecken
const AT: [[f32; 3]; 4] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
const CORNERS: [u32; 6] = [0, 1, 2, 0, 2, 3];

/// Eine Datei, deren Abschnitte nur gepackt da sind: Daten, Art, Filter, Bytes je Eintrag, Anzahl
fn squeezed(name: &str, parts: &[(&[u8], &str, &str, usize, usize)], accessors: Value) -> Result<Doc> {
    let (mut bin, mut views) = (vec![], vec![]);
    for (b, mode, filter, stride, count) in parts {
        let packed = json!({"buffer": 0, "byteOffset": bin.len(), "byteLength": b.len(), "byteStride": stride,
            "count": count, "mode": mode, "filter": filter});
        views.push(json!({"buffer": 1, "byteLength": stride * count, "extensions": {name: packed}}));
        bin.extend_from_slice(b);
    }
    let j = json!({"asset": {"version": "2.0"}, "extensionsRequired": [name], "bufferViews": views,
        "accessors": accessors, "buffers": [{"byteLength": bin.len()},
            {"byteLength": 1000, "extensions": {name: {"fallback": true}}}]});
    doc(j, &bin)
}
#[test]
fn meshopt_points_and_corners() {
    let at = meshopt::encode_vertex_buffer(&AT).unwrap();
    let tri = meshopt::encode_index_buffer(&CORNERS, 4).unwrap();
    let row = meshopt::encode_index_sequence(&CORNERS, 4).unwrap();
    let fields = json!([
        {"bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3"},
        {"bufferView": 1, "componentType": 5123, "count": 6, "type": "SCALAR"},
        {"bufferView": 2, "componentType": 5125, "count": 6, "type": "SCALAR"}]);
    let parts: [(&[u8], &str, &str, usize, usize); 3] =
        [(&at, "ATTRIBUTES", "NONE", 12, 4), (&tri, "TRIANGLES", "NONE", 2, 6), (&row, "INDICES", "NONE", 4, 6)];
    for name in ["EXT_meshopt_compression", "KHR_meshopt_compression"] {
        let d = squeezed(name, &parts, fields.clone()).unwrap();
        assert_eq!(d.vecs::<3>(0).unwrap(), AT);
        // Die Dreiecke dürfen sich drehen, nicht wenden
        let area = |i: usize| -> f32 {
            let v: Vec<Vec3> = d.read(i).unwrap().1.iter().map(|x| AT[*x as usize].into()).collect();
            v.chunks_exact(3).map(|t| (t[1] - t[0]).cross(t[2] - t[0]).z / 2.0).sum()
        };
        assert_eq!((area(1), area(2)), (1.0, 1.0));
        assert_eq!(d.read(2).unwrap().1, CORNERS.map(f64::from));
    }
}
#[test]
fn meshopt_filters() {
    let up = meshopt::encode_filter_oct::<i8>(&[[0.0, 1.0, 0.0, 0.0]; 3], 8);
    let turn = meshopt::encode_filter_quat(&[[0.0, 0.6, 0.0, 0.8]; 2], 16);
    let far = meshopt::encode_filter_exp(&[[1.5f32], [-200.0]], 15, meshopt::EncodeExpMode::Separate);
    let (up, turn, far) = (
        meshopt::encode_vertex_buffer(&up).unwrap(),
        meshopt::encode_vertex_buffer(&turn).unwrap(),
        meshopt::encode_vertex_buffer(&far).unwrap(),
    );
    let d = squeezed(
        "EXT_meshopt_compression",
        &[
            (&up, "ATTRIBUTES", "OCTAHEDRAL", 4, 3),
            (&turn, "ATTRIBUTES", "QUATERNION", 8, 2),
            (&far, "ATTRIBUTES", "EXPONENTIAL", 4, 2),
        ],
        json!([
            {"bufferView": 0, "componentType": 5120, "normalized": true, "count": 3, "type": "VEC3"},
            {"bufferView": 1, "componentType": 5122, "normalized": true, "count": 2, "type": "VEC4"},
            {"bufferView": 2, "componentType": 5126, "count": 2, "type": "SCALAR"}]),
    )
    .unwrap();
    let near = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.02);
    assert!(near(&d.vecs::<3>(0).unwrap()[2], &[0.0, 1.0, 0.0]));
    assert!(near(&d.vecs::<4>(1).unwrap()[1], &[0.0, 0.6, 0.0, 0.8]));
    assert!(near(d.vecs::<1>(2).unwrap().as_flattened(), &[1.5, -200.0]));
}
#[test]
fn damaged_meshopt_reports_errors() {
    let at = meshopt::encode_vertex_buffer(&AT).unwrap();
    let one = |b: &[u8], mode: &str, filter: &str, stride: usize, count: usize| {
        let e = squeezed("EXT_meshopt_compression", &[(b, mode, filter, stride, count)], json!([])).err();
        format!("{:#}", e.expect("an error"))
    };
    assert!(one(&at[..at.len() - 1], "ATTRIBUTES", "NONE", 12, 4).contains("damaged"));
    assert!(one(&at, "ATTRIBUTES", "NONE", 12, 4000).contains("damaged"));
    assert!(one(&at, "ATTRIBUTES", "NONE", 12, usize::MAX >> 12).contains("2 GB"));
    assert!(one(&at, "ATTRIBUTES", "NONE", 13, 4).contains("13 bytes"));
    assert!(one(&at, "ATTRIBUTES", "MAGIC", 12, 4).contains("'MAGIC'"));
    assert!(one(&at, "TRIANGLES", "NONE", 4, 4).contains("triangles"));
    assert!(one(&at, "TRIANGLES", "NONE", 4, 3).contains("damaged"));
}

/// Das Quadrat mit Draco gepackt. Die UV sind x und y des Punkts
fn draco() -> Vec<u8> {
    let field = |kind, width: usize| {
        let mut a = PointAttribute::new();
        a.init(kind, width as u8, DataType::Float32, false, 4);
        for (i, p) in AT.iter().enumerate() {
            let b: Vec<u8> = p[..width].iter().flat_map(|x| x.to_le_bytes()).collect();
            a.buffer_mut().write(i * width * 4, &b);
        }
        a
    };
    let mut m = Mesh::new();
    m.add_attribute(field(GeometryAttributeType::Position, 3));
    m.add_attribute(field(GeometryAttributeType::TexCoord, 2));
    for t in CORNERS.chunks_exact(3) {
        m.add_face([PointIndex(t[0]), PointIndex(t[1]), PointIndex(t[2])]);
    }
    MeshEncoder::encode_to_vec(m, &EncoderOptions::new()).unwrap()
}
fn packed(bin: &[u8], uv: usize) -> Result<Doc> {
    let field = |kind: &str| json!({"componentType": 5126, "count": 4, "type": kind});
    doc(
        json!({"asset": {"version": "2.0"}, "extensionsRequired": ["KHR_draco_mesh_compression"],
            "buffers": [{"byteLength": bin.len()}], "bufferViews": [{"buffer": 0, "byteLength": bin.len()}],
            "accessors": [field("VEC3"), field("VEC2"), {"componentType": 5123, "count": 6, "type": "SCALAR"}],
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "TEXCOORD_0": 1}, "indices": 2, "extensions":
                {"KHR_draco_mesh_compression":
                    {"bufferView": 0, "attributes": {"POSITION": 0, "TEXCOORD_0": uv}}}}]}]}),
        bin,
    )
}
#[test]
fn draco_becomes_an_ordinary_mesh() {
    let bin = draco();
    let d = packed(&bin, 1).unwrap();
    let p = &d.j["meshes"][0]["primitives"][0];
    let of = |v: &Value| index(v).unwrap();
    let at = d.vecs::<3>(of(&p["attributes"]["POSITION"])).unwrap();
    let uv = d.vecs::<2>(of(&p["attributes"]["TEXCOORD_0"])).unwrap();
    assert!(at.iter().zip(&uv).all(|(a, u)| (a[0] - u[0]).abs() + (a[1] - u[1]).abs() < 0.01), "{at:?} {uv:?}");
    let v: Vec<Vec3> = d.read(of(&p["indices"])).unwrap().1.iter().map(|i| at[*i as usize].into()).collect();
    let area: f32 = v.chunks_exact(3).map(|t| (t[1] - t[0]).cross(t[2] - t[0]).z / 2.0).sum();
    assert!((area - 1.0).abs() < 0.01, "{area}");
    assert!(format!("{:#}", packed(&bin, 7).err().unwrap()).contains("no TEXCOORD_0"));
    assert!(format!("{:#}", packed(b"DRACO", 1).err().unwrap()).contains("without compression"));
    for n in 0..bin.len() {
        // Ein halbes Netz ist ein Fehler oder ein kleineres Netz, aber kein Absturz
        let _ = packed(&bin[..n], 1);
    }
}
