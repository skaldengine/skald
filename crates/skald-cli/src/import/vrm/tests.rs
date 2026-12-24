//! Beide Fassungen von VRM sagen dasselbe, nur anders. Gebaut sind die Dateien von Hand.
use super::*;
use serde_json::json;
use skald_asset::{RawMesh, RawMorph, motion::Human as H};
use skald_core::face::{Controls, FaceDesc, FaceKind};
use std::path::Path;

fn doc(j: Value) -> Doc {
    let mut j = j;
    j["asset"] = json!({"version": "2.0"});
    Doc::parse(j.to_string().as_bytes(), Path::new(".")).unwrap()
}
#[test]
fn both_versions_name_their_bones() {
    for x in [
        json!({"VRM": {"humanoid": {"humanBones": [{"bone": "leftUpperArm", "node": 7}, {"bone": "leftEye", "node": 9}]}}}),
        json!({"VRMC_vrm": {"humanoid": {"humanBones": {"leftUpperArm": {"node": 7}, "leftEye": {"node": 9}}}}}),
    ] {
        let d = doc(json!({"extensions": x}));
        assert_eq!(bones(&d), [(H::ARM[0], 7, "leftUpperArm".to_string())]);
        assert_eq!(eyes(&d), [Some(9), None]);
    }
}
#[test]
fn springs_of_both_versions() {
    let end = json!({"node": 4, "stiffness": 9.0});
    for x in [
        json!({"VRM": {"secondaryAnimation": {"boneGroups": [{"comment": "Hair", "stiffiness": 1, "dragForce": 0.5,
            "gravityPower": 0.5, "gravityDir": {"x": 0, "y": -1, "z": 0}, "hitRadius": 0.02, "bones": [3]}]}}}),
        json!({"VRMC_springBone": {"springs": [{"name": "Hair", "joints": [{"node": 3, "stiffness": 1.0,
            "dragForce": 0.5, "gravityPower": 0.5, "gravityDir": [0, -1, 0], "hitRadius": 0.02}, end]}]}}),
    ] {
        let all = soft(&doc(json!({"extensions": x})));
        let s = &all[0];
        assert_eq!((s.0, s.1.name.as_str(), s.1.stiff, s.1.damping), (3, "Hair", 0.5, 0.4));
        assert_eq!((s.1.gravity, s.1.thick), (Some(1.5), Some(0.02)));
    }
}

/// Formziele eines gezeichneten Gesichts: Freude schließt die Augen und öffnet den Mund. Jedes bewegt andere Ecken
const TARGETS: [(&str, &[u32]); 6] =
    [("Joy", &[0, 1, 2, 3]), ("Shut", &[0, 1]), ("Ah", &[2, 3]), ("Oo", &[4]), ("Cross", &[5]), ("Rest", &[])];

fn mesh() -> RawMesh {
    let mut m = RawMesh::default();
    let one = |(n, s): &(&str, &[u32])| RawMorph {
        name: n.to_string(),
        slots: s.to_vec(),
        pos: vec![[0.0, 0.01, 0.0]; s.len()],
        normal: vec![[0.0; 3]; s.len()],
    };
    m.morphs.targets = TARGETS.iter().map(one).collect();
    m
}
/// Dasselbe Gesicht in Fassung 0 und 1
fn figures() -> [Doc; 2] {
    let names: Vec<&str> = TARGETS.iter().map(|t| t.0).collect();
    let part = json!({"targets": vec![json!({}); names.len()], "attributes": {}});
    let base = json!({"nodes": [{"mesh": 0}], "meshes": [{"primitives": [part], "extras": {"targetNames": names}}]});
    let old = |name: &str, preset: &str, k: usize| json!({"name": name, "presetName": preset, "binds": [{"mesh": 0, "index": k, "weight": 100}]});
    let new = |k: usize| json!({"morphTargetBinds": [{"node": 0, "index": k, "weight": 1.0}]});
    let far = |v: f32| json!({"xRange": 90, "yRange": v});
    let out = |v: f32| json!({"inputMaxValue": 90, "outputScale": v});
    let x0 = json!({"VRM": {
        "humanoid": {"humanBones": [{"bone": "leftEye", "node": 1}, {"bone": "rightEye", "node": 2}]},
        "firstPerson": {"lookAtTypeName": "Bone", "lookAtHorizontalInner": far(8.0),
            "lookAtHorizontalOuter": far(12.0), "lookAtVerticalUp": far(9.0), "lookAtVerticalDown": far(7.0)},
        "blendShapeMaster": {"blendShapeGroups": [old("Joy", "joy", 0), old("Blink", "blink", 1), old("A", "a", 2),
            old("U", "u", 3), old("Angry", "angry", 4), old("Neutral", "neutral", 5), old("Böse!", "unknown", 4)]}}});
    let x1 = json!({"VRMC_vrm": {
        "humanoid": {"humanBones": {"leftEye": {"node": 1}, "rightEye": {"node": 2}}},
        "lookAt": {"type": "bone", "rangeMapHorizontalInner": out(8.0), "rangeMapHorizontalOuter": out(12.0),
            "rangeMapVerticalUp": out(9.0), "rangeMapVerticalDown": out(7.0)},
        "expressions": {"preset": {"happy": new(0), "blink": new(1), "aa": new(2), "ou": new(3), "angry": new(4),
            "neutral": new(5)}, "custom": {"Böse!": new(4)}}}});
    [x0, x1].map(|x| {
        let mut j = base.clone();
        j["extensions"] = x;
        doc(j)
    })
}
#[test]
fn a_drawn_face_blinks_speaks_and_laughs() {
    for d in figures() {
        let m = mesh();
        let f = face(&d, &m, |k| Some(format!("x_eye_{k}"))).unwrap();
        // So liest es die Engine
        let names = || Controls::new(m.morphs.targets.iter().map(|t| t.name.as_str()));
        let kind = FaceKind::new(FaceDesc::parse(&f.text).unwrap(), names()).unwrap();
        let e = &kind.desc.eyes;
        assert_eq!((e.yaw, e.up, e.down), (10.0, 9.0, 7.0), "{}", f.text);
        assert_eq!(e.bones, ["x_eye_1", "x_eye_2"]);
        let c = &kind.controls;
        let moved = |on: &[&str]| {
            let (mut v, mut out) = (vec![0.0; c.len()], vec![]);
            on.iter().for_each(|n| v[c.at(n).unwrap()] = 1.0);
            c.morphs(&v, &mut out);
            out
        };
        assert_eq!(moved(&["eyeBlinkLeft", "eyeBlinkRight"]), [0.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(moved(&["jawOpen", "mouthPucker"]), [0.0, 0.0, 1.0, 1.0, 0.0, 0.0]);
        // Freude hat Augen und Mund schon, Zorn nicht
        let (joy, cross) = (&kind.desc.expressions["happy"], &kind.desc.expressions["angry"]);
        assert_eq!((joy.shape["Joy"], joy.blink, joy.talk), (1.0, Some(100.0), Some(0.3)));
        assert!(cross.blink.is_none_or(|b| b < 2.0) && cross.talk.is_none());
        assert_eq!(kind.desc.expressions["stern"].shape["Cross"], 0.4, "mixed from what is there");
        assert!(kind.expressions.contains_key("boese") && !kind.expressions.contains_key("neutral"));
        assert!(f.notes.iter().any(|n| n.contains("happy") && n.contains("boese")), "{:?}", f.notes);
    }
}
#[test]
fn a_face_with_the_shapes_of_a_phone_keeps_them() {
    let names = ["Joy", "browDown_L", "browDown_R", "mouthSmileLeft", "Jaw"];
    let part = json!({"targets": vec![json!({}); names.len()], "attributes": {}});
    let new = |k: usize| json!({"morphTargetBinds": [{"node": 0, "index": k, "weight": 1.0}]});
    let d = doc(json!({"nodes": [{"mesh": 0}],
        "meshes": [{"primitives": [part], "extras": {"targetNames": names}}],
        "extensions": {"VRMC_vrm": {"expressions": {"preset": {"happy": new(0), "aa": new(4)},
            "custom": {"BrowDownLeft": new(1), "JawOpen": new(4)}}}}}));
    let mut m = mesh();
    m.morphs.targets = names.iter().map(|n| RawMorph { name: n.to_string(), ..m.morphs.targets[0].clone() }).collect();
    let f = face(&d, &m, |_| None).unwrap();
    let own = FaceDesc::parse(&f.text).unwrap();
    assert_eq!(own.shapes.keys().collect::<Vec<_>>(), ["jawOpen"], "{}", f.text);
    assert!(!f.text.contains("[speech]") && !f.text.contains("[expressions.stern]"), "{}", f.text);
}
#[test]
fn the_author_has_a_say() {
    let old = json!({"VRM": {"meta": {"title": "Mia\nMio", "author": "A. Maker", "licenseName": "CC_BY",
        "allowedUserName": "Everyone", "commercialUssageName": "Disallow", "violentUssageName": "Allow"}}});
    let t = terms(&doc(json!({"extensions": old}))).unwrap();
    assert_eq!(t.by, "'Mia Mio' was made by A. Maker, licence CC_BY");
    assert!(t.limits.contains("earn money") && !t.limits.contains("violent"), "{}", t.limits);
    let new = json!({"VRMC_vrm": {"meta": {"name": "Mia", "authors": ["A", "B"], "avatarPermission": "everyone",
        "licenseUrl": "https://vrm.dev/licenses/1.0/", "commercialUsage": "corporation"}}});
    let t = terms(&doc(json!({"extensions": new}))).unwrap();
    assert!(t.by.contains("A, B, licence https://vrm.dev/") && t.limits.contains("Read the licence"), "{}", t.limits);
    assert!(terms(&doc(json!({}))).is_none());
}
