//! Prüft den Leser an kleinen, im Speicher gebauten Dateien, auch an kaputten.
use super::*;
use glam::Vec3;
use serde_json::json;

pub fn glb(j: Value, bin: &[u8]) -> Vec<u8> {
    let mut j = serde_json::to_vec(&j).unwrap();
    j.resize(j.len().next_multiple_of(4), b' ');
    let mut b = b"glTF\x02\0\0\0".to_vec();
    b.extend((28 + j.len() as u32 + bin.len() as u32).to_le_bytes());
    for (k, d) in [(0x4E4F_534Au32, &j[..]), (0x004E_4942, bin)] {
        b.extend((d.len() as u32).to_le_bytes());
        b.extend(k.to_le_bytes());
        b.extend(d);
    }
    b
}
pub fn doc(j: Value, bin: &[u8]) -> Result<Doc> {
    Doc::parse(&glb(j, bin), Path::new("."))
}

#[test]
fn fields_strides_and_sparse_values() {
    let bin: Vec<u8> = [0u8, 255, 9, 9, 128, 64, 9, 9].into_iter().chain([1, 0, 0, 0]).chain([51, 102, 0, 0]).collect();
    let d = doc(
        json!({"asset": {"version": "2.0"}, "buffers": [{"byteLength": 16}],
            "bufferViews": [
                {"buffer": 0, "byteLength": 8, "byteStride": 4},
                {"buffer": 0, "byteOffset": 8, "byteLength": 4},
                {"buffer": 0, "byteOffset": 12, "byteLength": 2}],
            "accessors": [
                {"bufferView": 0, "componentType": 5121, "normalized": true, "count": 2, "type": "VEC2"},
                {"bufferView": 0, "componentType": 5121, "normalized": true, "count": 2, "type": "VEC2",
                 "sparse": {"count": 1, "indices": {"bufferView": 1, "componentType": 5123},
                            "values": {"bufferView": 2}}},
                {"bufferView": 0, "componentType": 5121, "count": 9, "type": "VEC2"},
                {"componentType": 5126, "count": 2, "type": "SCALAR"}]}),
        &bin,
    )
    .unwrap();
    assert_eq!(d.vecs::<2>(0).unwrap(), [[0.0, 1.0], [128.0 / 255.0, 64.0 / 255.0]]);
    assert_eq!(d.vecs::<2>(1).unwrap(), [[0.0, 1.0], [0.2, 0.4]]);
    assert!(d.read(2).is_err(), "too long");
    assert_eq!(d.read(3).unwrap(), (1, vec![0.0; 2]));
    assert!(d.vecs::<3>(0).is_err());
    assert!(d.read(7).is_err());
}
#[test]
fn nodes_inherit_and_survive_loops() {
    let d = doc(
        json!({"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [1]}], "nodes": [
            {"name": "kind", "translation": [0, 1, 0], "children": [1]},
            {"name": "wurzel", "scale": [2, 2, 2], "translation": [5, 0, 0], "children": [0]},
            {"name": "fremd"}]}),
        &[],
    )
    .unwrap();
    let n = d.nodes();
    assert_eq!(n.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["wurzel", "kind"]);
    assert_eq!((n[1].parent, place(&n[1].global)), (Some(0), Vec3::new(5.0, 2.0, 0.0)));
}
#[test]
fn broken_files_report_errors() {
    assert_eq!(base64("SGFs bG8=").unwrap(), b"Hallo");
    let ok = glb(json!({"asset": {"version": "2.0"}, "buffers": [{"byteLength": 8}]}), &[0; 8]);
    assert!(Doc::parse(&ok, Path::new(".")).is_ok());
    for n in 0..ok.len() {
        assert!(Doc::parse(&ok[..n], Path::new(".")).is_err(), "{n} bytes");
    }
    let e = doc(json!({"asset": {"version": "2.0"}, "extensionsRequired": ["KHR_draco_mesh_compression"]}), &[])
        .err()
        .unwrap();
    assert!(e.to_string().contains("KHR_draco"));
    assert!(doc(json!({"asset": {"version": "1.0"}}), &[]).is_err());
    let far = json!({"asset": {"version": "2.0"}, "buffers": [{"uri": "//server/share/a.bin", "byteLength": 1}]});
    assert!(doc(far, &[]).err().unwrap().to_string().contains("full path"));
}
