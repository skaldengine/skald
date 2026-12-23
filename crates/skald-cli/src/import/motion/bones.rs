//! Fremde Knochennamen den 23 Gelenken des gemeinsamen Skeletts zuordnen. Kennt Mixamo, Unreal, CMU, Rokoko, VRM,
//! Rigify, Biped, SMPL und Skelette, die nach Gelenken heißen (Knie statt Unterschenkel). Rest: `bones` von Hand.
use super::source::Source;
use anyhow::{Context, Result, ensure};
use skald_asset::motion::{Human as H, Skeleton};
use std::collections::BTreeMap;

pub type Bones = [Option<usize>; H::COUNT];

/// Wörter, die nur zum Programm gehören
const NOISE: [&str; 24] = [
    "mixamorig",
    "bip",
    "biped",
    "j",
    "def",
    "org",
    "cc",
    "base",
    "bone",
    "armature",
    "valvebiped",
    "rig",
    "character",
    "b",
    "c",
    "jnt",
    "joint",
    "skeleton",
    "m",
    "avg",
    "bn",
    "sk",
    "human",
    "root",
];
/// Seite und Kern eines Namens: "mixamorig:LeftUpLeg" ist (links, "upleg")
fn split(s: &str) -> (Option<usize>, String) {
    let (mut side, mut core, mut last) = (None, String::new(), ' ');
    let mut words: Vec<String> = vec![];
    for c in s.chars() {
        if c.is_ascii_alphabetic() {
            if !last.is_ascii_alphabetic() || c.is_uppercase() && last.is_lowercase() {
                words.push(String::new());
            }
            words.last_mut().unwrap().push(c.to_ascii_lowercase());
        } else if c.is_ascii_digit() && last.is_ascii_alphabetic() {
            // Nummern trennen, zählen aber nicht: Spine1
            words.push(String::new());
        }
        last = c;
    }
    for w in words {
        match w.as_str() {
            "l" | "left" => side = Some(0),
            "r" | "right" => side = Some(1),
            w if NOISE.contains(&w) => {}
            _ => core += &w,
        }
    }
    (side, core)
}
/// Alle Gelenke finden. `own`: Skald-Name → Name in der Datei, geht vor
pub fn find(s: &Source, own: &BTreeMap<String, String>) -> Result<Bones> {
    let parts: Vec<(Option<usize>, String)> = s.names.iter().map(|n| split(n)).collect();
    let has = |w: &[&str]| parts.iter().any(|p| p.0.is_some() && w.contains(&p.1.as_str()));
    // Nach Gelenken benannt? Dann ist die Schulter der Oberarm und der Fuß die Zehe
    let joints = has(&["knee"]) || has(&["elbow"]);
    let shoulder_is_arm = joints && !has(&["arm", "upperarm", "uparm"]);
    let leg_is_thigh = has(&["knee"]) && !has(&["upleg", "upperleg", "thigh", "hip"]);
    let foot_is_toe = has(&["ankle"]) && has(&["foot"]) && !has(&["toe", "toes", "ball"]);
    let mut at: Bones = [None; H::COUNT];
    for (i, (side, core)) in parts.iter().enumerate() {
        let slot = match (core.as_str(), side) {
            ("head", None) => H::HEAD,
            (c, Some(k)) => match c {
                "shoulder" if shoulder_is_arm => H::ARM[*k],
                "shoulder" | "clavicle" | "collar" | "clav" | "collarbone" => H::CLAV[*k],
                "arm" | "upperarm" | "uparm" => H::ARM[*k],
                "forearm" | "lowerarm" | "lowarm" | "elbow" | "fore" => H::FORE[*k],
                "hand" | "wrist" | "palm" | "fist" => H::HAND[*k],
                "fingers" | "fingerbase" | "handmiddle" | "middle" | "fmiddle" | "middleproximal" => H::FINGERS[*k],
                "hip" if joints => H::LEG[*k],
                "upleg" | "upperleg" | "thigh" => H::LEG[*k],
                "leg" if leg_is_thigh => H::LEG[*k],
                "leg" | "lowerleg" | "lowleg" | "shin" | "calf" | "knee" => H::SHIN[*k],
                "foot" if foot_is_toe => H::TOE[*k],
                "foot" | "ankle" => H::FOOT[*k],
                "toe" | "toes" | "ball" | "toebase" => H::TOE[*k],
                _ => continue,
            },
            _ => continue,
        };
        at[slot] = at[slot].or(Some(i));
    }
    let skel = Skeleton::human();
    let mut fixed = [false; H::COUNT];
    for (bone, name) in own {
        let k = skel.find(bone).with_context(|| {
            format!("bones: '{bone}' is not a bone of the common skeleton. Available: {}", skel.names.join(", "))
        })?;
        (at[k], fixed[k]) = (Some(s.find(name)?), true);
    }
    for k in [H::HEAD, H::LEG[0], H::LEG[1], H::SHIN[0], H::SHIN[1], H::FOOT[0], H::FOOT[1]] {
        need(s, &skel, &at, k)?;
    }
    for k in H::ARM.into_iter().chain(H::FORE).chain(H::HAND) {
        need(s, &skel, &at, k)?;
    }
    trunk(s, &mut at, &fixed)?;
    Ok(at)
}
fn need(s: &Source, skel: &Skeleton, at: &Bones, k: usize) -> Result<()> {
    let n = &skel.names[k];
    ensure!(
        at[k].is_some(),
        "the bone '{n}' was not recognised. Name it under [bones], for example {n} = \"{}\". The file has: {}",
        s.names.last().map_or("…", |n| n),
        s.names.join(", ")
    );
    Ok(())
}
/// Rumpf aus dem Aufbau: Die Beine treffen sich in der Hüfte, die Arme in der Brust
fn trunk(s: &Source, at: &mut Bones, fixed: &[bool; H::COUNT]) -> Result<()> {
    let up = |mut i: usize| {
        let mut v = vec![i];
        while s.parent[i] >= 0 {
            i = s.parent[i] as usize;
            v.push(i);
        }
        v
    };
    let common = |a: usize, b: usize| {
        let u = up(b);
        up(a).into_iter().find(|i| u.contains(i)).context("arms, legs and head do not hang together")
    };
    let g = |k: usize| at[k].unwrap();
    let head = g(H::HEAD);
    let hips = common(common(g(H::LEG[0]), g(H::LEG[1]))?, head)?;
    let chest = common(common(g(H::ARM[0]), g(H::ARM[1]))?, head)?;
    let mut line = up(head);
    line.truncate(line.iter().position(|i| *i == hips).context("the head does not hang on the hips")? + 1);
    line.reverse();
    let c = line.iter().position(|i| *i == chest).context("the arms do not hang on the spine")?;
    ensure!(c > 0 && chest != head, "hips, chest and head must be three different bones");
    // Die mittlere Wirbelsäule: das Gelenk, das der Höhe unseres eigenen am nächsten kommt
    let high = |i: usize| s.rest[i].1.distance(s.rest[hips].1);
    let whole = high(chest).max(1e-6);
    let spine = line[1..c].iter().copied().min_by(|a, b| {
        let far = |i: usize| (high(i) / whole - 0.4).abs();
        far(*a).total_cmp(&far(*b))
    });
    let neck = line[c + 1..line.len() - 1].iter().copied().find(|i| s.rest[*i].1.distance(s.rest[chest].1) > 1e-3);
    let neck = neck.or(line.get(c + 1).copied().filter(|i| *i != head));
    let mut put = |k: usize, v: Option<usize>| {
        if !fixed[k] {
            at[k] = v;
        }
    };
    put(H::HIPS, Some(hips));
    put(H::CHEST, Some(chest));
    put(H::SPINE, spine);
    put(H::NECK, neck);
    for k in 0..2 {
        if at[H::CLAV[k]].is_none() {
            let above = up(at[H::ARM[k]].unwrap())[1];
            at[H::CLAV[k]] = (above != chest).then_some(above);
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Quat, Vec3};
    /// Kette aus Namen, `>` hängt an den vorigen, `(…)` verzweigt
    fn source(t: &[(&str, i32)]) -> Source {
        let at = |i: usize| (Quat::IDENTITY, Vec3::Y * i as f32);
        Source {
            names: t.iter().map(|t| t.0.into()).collect(),
            parent: t.iter().map(|t| t.1).collect(),
            rate: 30.0,
            rest: (0..t.len()).map(at).collect(),
            frames: vec![],
        }
    }
    fn check(body: [&str; 5], limb: [&str; 7]) {
        let mut t: Vec<(String, i32)> = body.iter().enumerate().map(|(i, n)| (n.to_string(), i as i32 - 1)).collect();
        for s in ["L", "R"] {
            for (i, n) in limb.iter().enumerate() {
                let n = n.replace('#', s).replace("@", if s == "L" { "Left" } else { "Right" });
                let up = match i {
                    0 => 2,
                    4 => 0,
                    _ => t.len() as i32 - 1,
                };
                t.push((n, up));
            }
        }
        let t: Vec<(&str, i32)> = t.iter().map(|t| (t.0.as_str(), t.1)).collect();
        let b = find(&source(&t), &BTreeMap::new()).unwrap();
        assert_eq!(b[..5], [Some(0), Some(1), Some(2), Some(3), Some(4)], "{body:?}");
        for k in 0..2 {
            let want = [H::CLAV, H::ARM, H::FORE, H::HAND, H::LEG, H::SHIN, H::FOOT].map(|s| b[s[k]]);
            assert_eq!(want, std::array::from_fn(|i| Some(5 + 7 * k + i)), "{limb:?}");
        }
    }
    #[test]
    fn known_skeletons() {
        let m = "mixamorig:";
        check(
            [
                &format!("{m}Hips"),
                &format!("{m}Spine"),
                &format!("{m}Spine2"),
                &format!("{m}Neck"),
                &format!("{m}Head"),
            ],
            ["@Shoulder", "@Arm", "@ForeArm", "@Hand", "@UpLeg", "@Leg", "@Foot"]
                .map(|n| format!("{m}{n}"))
                .each_ref()
                .map(|n| n.as_str()),
        );
        check(
            ["pelvis", "spine_01", "spine_03", "neck_01", "head"],
            ["clavicle_#", "upperarm_#", "lowerarm_#", "hand_#", "thigh_#", "calf_#", "foot_#"],
        );
        check(
            ["Hips", "Chest", "Chest4", "Neck", "Head"],
            ["@Collar", "@Shoulder", "@Elbow", "@Wrist", "@Hip", "@Knee", "@Ankle"],
        );
        check(
            ["J_Bip_C_Hips", "J_Bip_C_Spine", "J_Bip_C_Chest", "J_Bip_C_Neck", "J_Bip_C_Head"],
            [
                "J_Bip_#_Shoulder",
                "J_Bip_#_UpperArm",
                "J_Bip_#_LowerArm",
                "J_Bip_#_Hand",
                "J_Bip_#_UpperLeg",
                "J_Bip_#_LowerLeg",
                "J_Bip_#_Foot",
            ],
        );
        check(
            ["Hips", "Spine1", "Spine4", "Neck", "Head"],
            ["@Shoulder", "@Arm", "@ForeArm", "@Hand", "@Thigh", "@Shin", "@Foot"],
        );
        check(
            ["COG", "spine_00", "spine_03", "neck", "head"],
            ["#_shoulder", "#_arm", "#_elbow", "#_wrist", "#_leg", "#_knee", "#_ankle"],
        );
    }
}
