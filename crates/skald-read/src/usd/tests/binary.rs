//! Eine binäre Datei von Hand gebaut: sechs Dreiecke, Zahlen gepackt wie in echten Dateien.
use super::super::{read, squeeze::tests::pack, squeeze::tests::pack_numbers};
use super::folder;

const WORDS: [&str; 15] = [
    "",
    "T",
    "Mesh",
    "points",
    "faceVertexIndices",
    "faceVertexCounts",
    "specifier",
    "typeName",
    "default",
    "point3f[]",
    "int[]",
    "upAxis",
    "Z",
    "defaultPrim",
    "metersPerUnit",
];
/// Verweis mit dem Wert darin
fn within(kind: u64, v: u64) -> u64 {
    1 << 62 | kind << 48 | v
}
fn packed(v: &[i32]) -> Vec<u8> {
    let b = pack_numbers(v);
    [&(b.len() as u64).to_le_bytes()[..], &b].concat()
}
fn long(n: usize) -> [u8; 8] {
    (n as u64).to_le_bytes()
}
fn file() -> Vec<u8> {
    let mut b = b"PXR-USDC\0\x08\0\0\0\0\0\0".to_vec();
    b.extend([0; 8]);
    let (points, list) = (b.len() as u64, 1u64 << 63);
    b.extend(long(3));
    [0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0].iter().for_each(|x| b.extend(x.to_le_bytes()));
    let ids = b.len() as u64;
    b.extend(long(18));
    b.extend(packed(&[0, 1, 2].repeat(6)));
    let counts = b.len() as u64;
    b.extend(long(6));
    [3i32; 6].iter().for_each(|x| b.extend(x.to_le_bytes()));
    let fields: [(i32, u64); 9] = [
        (11, within(11, 12)),
        (13, within(11, 1)),
        (14, within(9, 1f32.to_bits() as u64)),
        (6, within(42, 0)),
        (7, within(11, 2)),
        (7, within(11, 9)),
        (8, list | 24 << 48 | points),
        (8, list | 1 << 61 | 3 << 48 | ids),
        (8, list | 3 << 48 | counts),
    ];
    let mut parts: Vec<(&str, Vec<u8>)> = vec![];
    let text: Vec<u8> = WORDS.iter().flat_map(|w| w.bytes().chain([0])).collect();
    let small = pack(&text);
    parts.push(("TOKENS", [&long(WORDS.len())[..], &long(text.len()), &long(small.len()), &small].concat()));
    parts.push(("STRINGS", long(0).to_vec()));
    let reps = pack(&fields.iter().flat_map(|f| f.1.to_le_bytes()).collect::<Vec<u8>>());
    let names = packed(&fields.map(|f| f.0));
    parts.push(("FIELDS", [&long(fields.len())[..], &names, &long(reps.len()), &reps].concat()));
    let groups = [0, 1, 2, -1, 3, 4, -1, 5, 6, -1, 7, -1, 8, -1];
    parts.push(("FIELDSETS", [&long(groups.len())[..], &packed(&groups)].concat()));
    let (own, words, jumps) = ([0, 1, 2, 3, 4], [0, 1, -3, -4, -5], [-1, -1, 0, 0, -2]);
    let ways = [packed(&own), packed(&words), packed(&jumps)].concat();
    parts.push(("PATHS", [&long(5)[..], &long(5), &ways].concat()));
    let specs = [packed(&own), packed(&[0, 4, 7, 10, 12]), packed(&[7, 6, 1, 1, 1])].concat();
    parts.push(("SPECS", [&long(5)[..], &specs].concat()));
    let mut list = long(parts.len()).to_vec();
    for (name, data) in parts {
        let mut own = [0; 16];
        own[..name.len()].copy_from_slice(name.as_bytes());
        list.extend(own);
        list.extend(long(b.len()));
        list.extend(long(data.len()));
        b.extend(data);
    }
    let at = long(b.len());
    b[16..24].copy_from_slice(&at);
    b.extend(list);
    b
}
#[test]
fn numbers_come_out_of_the_tables() {
    let l = read(&file()).unwrap();
    assert_eq!((l.first.as_str(), l.z_up, l.meters), ("T", Some(true), Some(1.0)));
    let p = &l.root.children[0];
    assert_eq!((p.name.as_str(), p.kind.as_str(), p.props["points"].kind.as_str()), ("T", "Mesh", "point3f[]"));
    assert_eq!(p.value("points").unwrap().rows::<3>(), [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
    assert_eq!(p.value("faceVertexIndices").unwrap().ids(), [0, 1, 2].repeat(6));
    assert_eq!(p.value("faceVertexCounts").unwrap().ids(), [3; 6]);
    let d = folder("binary", &[("t.usd", &file())]);
    let idx = d.read(crate::gltf::index(&d.list("meshes")[0]["primitives"][0]["indices"]).unwrap()).unwrap().1;
    assert_eq!(idx.len(), 18);
}
#[test]
fn a_damaged_table_is_an_error_and_no_crash() {
    let b = file();
    (0..b.len()).for_each(|n| drop(read(&b[..n])));
    for k in 8..b.len() {
        for x in [0, 1, 127, 255] {
            let mut c = b.clone();
            c[k] = x;
            drop(read(&c));
        }
    }
}
