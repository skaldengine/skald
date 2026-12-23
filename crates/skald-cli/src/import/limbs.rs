//! Aus den Knochennamen anderer Programme die Glieder erkennen, die Skald kennt. Modelle und Bewegungen fragen hier.
//! Kennt Mixamo, Unreal, CMU, Rokoko, VRM, Rigify, Auto-Rig Pro, Biped, Daz, Character Creator, SMPL und Skelette, die
//! nach Gelenken heißen (Knie statt Unterschenkel).
use skald_asset::motion::Human as H;

/// Wörter, die nur zum Programm gehören
const NOISE: [&str; 29] = [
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
    "torso",
    "m",
    "avg",
    "bn",
    "sk",
    "human",
    "root",
    "stretch",
    "bend",
    "x",
    "skin",
];
/// Ohne diese Gelenke ist es kein Mensch
const NEEDED: [usize; 13] = [
    H::HEAD,
    H::ARM[0],
    H::ARM[1],
    H::FORE[0],
    H::FORE[1],
    H::HAND[0],
    H::HAND[1],
    H::LEG[0],
    H::LEG[1],
    H::SHIN[0],
    H::SHIN[1],
    H::FOOT[0],
    H::FOOT[1],
];

/// Seite und Kern eines Namens: "mixamorig:LeftUpLeg" ist (links, "upleg"). Nummern trennen, zählen aber nicht
fn split(s: &str) -> (Option<usize>, String) {
    let (mut side, mut core, mut last) = (None, String::new(), ' ');
    let mut words: Vec<String> = vec![];
    for c in s.chars() {
        if c.is_ascii_alphabetic() {
            if !last.is_ascii_alphabetic() || c.is_uppercase() && last.is_lowercase() {
                words.push(String::new());
            }
            words.last_mut().unwrap().push(c.to_ascii_lowercase());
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
/// Zu jedem Namen das Gelenk des gemeinsamen Skeletts. Eines kann mehrmals vorkommen, das erste gilt
pub fn slots(names: &[String]) -> Vec<Option<usize>> {
    let parts: Vec<(Option<usize>, String)> = names.iter().map(|n| split(n)).collect();
    let has = |w: &[&str]| parts.iter().any(|p| p.0.is_some() && w.contains(&p.1.as_str()));
    // Nach Gelenken benannt? Dann ist die Schulter der Oberarm und der Fuß die Zehe
    let joints = has(&["knee"]) || has(&["elbow"]);
    let shoulder_is_arm = joints && !has(&["arm", "upperarm", "uparm"]);
    let leg_is_thigh = has(&["knee"]) && !has(&["upleg", "upperleg", "thigh", "hip"]);
    let foot_is_toe = has(&["ankle"]) && has(&["foot"]) && !has(&["toe", "toes", "ball"]);
    let slot = |(side, core): &(Option<usize>, String)| {
        let Some(k) = *side else { return (core == "head").then_some(H::HEAD) };
        Some(match core.as_str() {
            "shoulder" if shoulder_is_arm => H::ARM[k],
            "shoulder" | "clavicle" | "collar" | "clav" | "collarbone" => H::CLAV[k],
            "arm" | "upperarm" | "uparm" | "shldr" => H::ARM[k],
            "forearm" | "lowerarm" | "lowarm" | "elbow" | "fore" => H::FORE[k],
            "hand" | "wrist" | "palm" | "fist" => H::HAND[k],
            "fingers" | "fingerbase" | "handmiddle" | "middle" | "fmiddle" | "middleproximal" => H::FINGERS[k],
            "hip" if joints => H::LEG[k],
            "upleg" | "upperleg" | "thigh" => H::LEG[k],
            "leg" if leg_is_thigh => H::LEG[k],
            "leg" | "lowerleg" | "lowleg" | "shin" | "calf" | "knee" => H::SHIN[k],
            "foot" if foot_is_toe => H::TOE[k],
            "foot" | "ankle" => H::FOOT[k],
            "toe" | "toes" | "ball" => H::TOE[k],
            _ => return None,
        })
    };
    parts.iter().map(slot).collect()
}
/// Linkes und rechtes Auge, nicht Lid, Braue oder das Ziel des Blicks
pub fn eyes(names: &[String]) -> [Option<usize>; 2] {
    let eye = |n: &String, k: usize| {
        let (side, core) = split(n);
        side == Some(k) && ["eye", "eyeball"].iter().any(|e| core.ends_with(e))
    };
    [0, 1].map(|k| names.iter().position(|n| eye(n, k)))
}
/// Rigify nennt auch den Kopf „spine": Fehlt ein Kopf, ist es das oberste Glied von Wirbelsäule und Hals
pub fn crown(names: &[String], parent: &[i32], slots: &[Option<usize>]) -> Option<usize> {
    let depth = |i: usize| std::iter::successors(Some(i), |i| usize::try_from(parent[*i]).ok()).count();
    let spine = |i: &usize| {
        let (side, core) = split(&names[*i]);
        side.is_none() && slots[*i].is_none() && ["spine", "neck"].contains(&core.as_str())
    };
    (0..names.len()).filter(spine).max_by_key(|i| depth(*i))
}
/// Was zu einem Menschen fehlt. Leer auch, wenn fast nichts erkannt ist: Dann ist es keiner
pub fn missing(slots: &[Option<usize>]) -> Vec<usize> {
    let v: Vec<usize> = NEEDED.into_iter().filter(|n| !slots.contains(&Some(*n))).collect();
    if v.len() > NEEDED.len() / 2 { vec![] } else { v }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limb_names() {
        for (n, want) in [
            ("mixamorig:LeftUpLeg", Some(H::LEG[0])),
            ("mixamorigLeftLeg", Some(H::SHIN[0])),
            ("LeftForeArm", Some(H::FORE[0])),
            ("upperarm_r", Some(H::ARM[1])),
            ("calf_l", Some(H::SHIN[0])),
            ("DEF-forearm.R", Some(H::FORE[1])),
            ("J_Bip_L_UpperLeg", Some(H::LEG[0])),
            ("Bip01 R Hand", Some(H::HAND[1])),
            ("CC_Base_L_Calf", Some(H::SHIN[0])),
            ("lShldrBend", Some(H::ARM[0])),
            ("rThighBend", Some(H::LEG[1])),
            ("thigh_stretch.l", Some(H::LEG[0])),
            ("Head", Some(H::HEAD)),
            ("mixamorig:RightToeBase", Some(H::TOE[1])),
            ("LeftHandIndex1", None),
            ("upperarm_twist_01_l", None),
            ("ik_hand_l", None),
            ("HeadTop_End", None),
            ("arm", None),
            ("leg_front_l", None),
        ] {
            assert_eq!(slots(&[n.to_string()]), [want], "{n}");
        }
    }
    #[test]
    fn names_of_joints_change_their_meaning() {
        let v = ["Shoulder_L", "Elbow_L", "Hip_L", "Knee_L", "Ankle_L", "Foot_L"].map(String::from);
        let want = [H::ARM, H::FORE, H::LEG, H::SHIN, H::FOOT, H::TOE].map(|s| Some(s[0]));
        assert_eq!(slots(&v), want);
    }
    #[test]
    fn the_last_spine_is_the_head() {
        let v = ["DEF-spine", "DEF-spine.001", "DEF-spine.006", "DEF-hand.L"].map(String::from);
        assert_eq!(crown(&v, &[-1, 0, 1, 1], &slots(&v)), Some(2));
    }
}
