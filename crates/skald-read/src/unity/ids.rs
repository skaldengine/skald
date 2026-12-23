//! Nummern der Dinge in einem Modell. Unity schreibt sie in Szenen und Prefabs statt der Namen. Ältere Fassungen führen
//! dafür eine Liste in der `.meta` des Modells, neuere rechnen sie aus dem Weg des Dings: xxHash64 mit Startwert 0 über
//! `Type:Mesh->Name0`. Das lässt sich an jeder Szene nachrechnen.
use super::yaml::parse;
use serde_json::Value;
use std::collections::HashMap;

/// Was die `.meta` eines Modells sagt
#[derive(Default)]
pub struct Meta {
    /// Klasse und Name → Nummer
    ids: HashMap<(u32, String), i64>,
    /// Material im Modell → Kennung der Datei, die es ersetzt
    pub looks: HashMap<String, String>,
    /// So viel größer macht Unity das Modell
    pub scale: f32,
    /// Die Achsen sind schon in die Ecken gerechnet
    pub baked: bool,
    /// Auch ein einzelner oberster Knoten bleibt, was er ist
    pub whole: bool,
}
impl Meta {
    pub fn read(text: &str) -> Self {
        let j = parse(text).unwrap_or(Value::Null);
        let i = j.as_object().and_then(|o| o.values().find(|v| v.is_object())).unwrap_or(&j);
        let mut m = Self {
            scale: super::yaml::number(&i["meshes"]["globalScale"]).filter(|s| *s > 0.0).unwrap_or(1.0),
            baked: super::yaml::on(&i["meshes"]["bakeAxisConversion"], false),
            whole: super::yaml::on(&i["meshes"]["preserveHierarchy"], false),
            ..Default::default()
        };
        let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
        // Die Nummer enthält hier ihre Klasse: 4300002 ist ein Netz (43)
        for (k, v) in i["fileIDToRecycleName"].as_object().into_iter().flatten() {
            if let Ok(id) = k.parse::<i64>() {
                m.ids.insert(((id / 100_000) as u32, text(v)), id);
            }
        }
        for v in i["internalIDToNameTable"].as_array().into_iter().flatten() {
            for (class, id) in v["first"].as_object().into_iter().flatten() {
                if let (Ok(class), Some(Ok(id))) = (class.parse(), id.as_str().map(str::parse)) {
                    m.ids.insert((class, text(&v["second"])), id);
                }
            }
        }
        for v in i["externalObjects"].as_array().into_iter().flatten() {
            if v["first"]["type"].as_str() == Some("UnityEngine:Material") {
                m.looks.insert(text(&v["first"]["name"]), text(&v["second"]["guid"]));
            }
        }
        m
    }
    /// Nummer eines Dings mit diesem Namen: Netz oder Material
    pub fn named(&self, class: u32, name: &str) -> i64 {
        self.ids.get(&(class, name.into())).copied().unwrap_or_else(|| made(class, name))
    }
    /// Nummern, die etwas an einem Knoten haben kann. `way`: sein Weg von oben mit `/` davor, leer für den obersten.
    /// `single`: Das Modell hat nur einen obersten Knoten, und Unity nennt ihn `root`
    pub fn at(&self, class: u32, way: &str, single: bool) -> Vec<i64> {
        let old = way.rsplit('/').next().filter(|o| !o.is_empty()).unwrap_or("//RootNode");
        if let Some(id) = self.ids.get(&(class, old.into())) {
            return vec![*id];
        }
        let long = format!("//RootNode{}{way}", if single { "/root" } else { "" });
        // Was an einem Knoten hängt, steht noch einmal mit seiner Art dahinter
        let mut out = vec![if class == 1 { made(1, &long) } else { made(class, &format!("{long}/{}", kind(class))) }];
        if class != 1 && way.is_empty() && !single {
            out.push(made(class, &long));
        }
        out
    }
}
fn kind(class: u32) -> &'static str {
    match class {
        1 => "GameObject",
        4 => "Transform",
        21 => "Material",
        23 => "MeshRenderer",
        33 => "MeshFilter",
        43 => "Mesh",
        137 => "SkinnedMeshRenderer",
        _ => "",
    }
}
fn made(class: u32, name: &str) -> i64 {
    hash(format!("Type:{}->{name}0", kind(class)).as_bytes()) as i64
}

const P: [u64; 5] = [
    11_400_714_785_074_694_791,
    14_029_467_366_897_019_727,
    1_609_587_929_392_839_161,
    9_650_029_242_287_828_579,
    2_870_177_450_012_600_261,
];
/// xxHash64 mit Startwert 0, nach der öffentlichen Beschreibung
fn hash(b: &[u8]) -> u64 {
    let step = |a: u64, x: u64| a.wrapping_add(x.wrapping_mul(P[1])).rotate_left(31).wrapping_mul(P[0]);
    let long = |b: &[u8]| b.iter().rev().fold(0, |n: u64, x| (n << 8) | *x as u64);
    let mut rest = b;
    let mut h = P[4];
    if b.len() >= 32 {
        let mut v = [P[0].wrapping_add(P[1]), P[1], 0, 0u64.wrapping_sub(P[0])];
        while rest.len() >= 32 {
            for (k, v) in v.iter_mut().enumerate() {
                *v = step(*v, long(&rest[k * 8..k * 8 + 8]));
            }
            rest = &rest[32..];
        }
        h = [1, 7, 12, 18].iter().zip(v).fold(0, |h: u64, (r, v)| h.wrapping_add(v.rotate_left(*r)));
        for v in v {
            h = (h ^ step(0, v)).wrapping_mul(P[0]).wrapping_add(P[3]);
        }
    }
    h = h.wrapping_add(b.len() as u64);
    while rest.len() >= 8 {
        h = (h ^ step(0, long(&rest[..8]))).rotate_left(27).wrapping_mul(P[0]).wrapping_add(P[3]);
        rest = &rest[8..];
    }
    if rest.len() >= 4 {
        h = (h ^ long(&rest[..4]).wrapping_mul(P[0])).rotate_left(23).wrapping_mul(P[1]).wrapping_add(P[2]);
        rest = &rest[4..];
    }
    for x in rest {
        h = (h ^ (*x as u64).wrapping_mul(P[4])).rotate_left(11).wrapping_mul(P[0]);
    }
    h = (h ^ (h >> 33)).wrapping_mul(P[1]);
    h = (h ^ (h >> 29)).wrapping_mul(P[2]);
    h ^ (h >> 32)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_are_those_unity_writes() {
        assert_eq!(hash(b""), 0xef46_db37_51d8_e999);
        let m = Meta::read("");
        assert_eq!(m.at(1, "", true), [919_132_149_155_446_097]);
        assert_eq!(m.at(4, "", true), [-8_679_921_383_154_817_045]);
        assert_eq!(m.at(23, "", true), [-7_511_558_181_221_131_132]);
        assert_eq!(m.at(1, "", false), [-927_199_367_670_048_503]);
        assert_eq!((m.named(43, "Cube"), m.scale), (-5_495_902_117_074_765_545, 1.0));
    }
    #[test]
    fn older_projects_keep_a_list() {
        let m = Meta::read(
            "fileFormatVersion: 2\nguid: 0a\nModelImporter:\n  fileIDToRecycleName:\n    100000: //RootNode\n    \
             4300002: Door\n  externalObjects:\n  - first:\n      type: UnityEngine:Material\n      assembly: x\n      \
             name: Wood\n    second: {fileID: 2100000, guid: ab12, type: 2}\n  meshes:\n    globalScale: 2\n",
        );
        assert_eq!((m.named(43, "Door"), m.at(1, "", true), m.scale), (4_300_002, vec![100_000], 2.0));
        assert_eq!(m.looks["Wood"], "ab12");
        let m = Meta::read(
            "ModelImporter:\n  internalIDToNameTable:\n  - first:\n      43: 77\n    second: Door\n  \
                            externalObjects: {}\n",
        );
        assert_eq!((m.named(43, "Door"), m.whole), (77, false));
    }
}
