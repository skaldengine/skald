//! Aus den Knochennamen anderer Programme die Glieder erkennen, die Skald kennt.

/// Teile eines Namens in Kleinbuchstaben: "mixamorig:LeftUpLeg" wird zu left, up, leg
fn words(s: &str) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    let mut last = ' ';
    for c in s.chars() {
        if c.is_ascii_alphabetic() {
            if !last.is_ascii_alphabetic() || c.is_uppercase() && last.is_lowercase() {
                o.push(String::new());
            }
            o.last_mut().unwrap().push(c.to_ascii_lowercase());
        }
        last = c;
    }
    o
}
/// Skald-Name eines Glieds. Kennt Mixamo, Unreal, Rigify, Biped, VRM und die üblichen freien Figuren.
pub fn limb(name: &str) -> Option<&'static str> {
    let (mut side, mut core) = (None, String::new());
    for w in words(name) {
        match w.as_str() {
            "l" | "left" => side = Some(0),
            "r" | "right" => side = Some(1),
            "mixamorig" | "bip" | "j" | "def" | "cc" | "base" | "bone" | "armature" | "valvebiped" | "rig"
            | "character" | "b" | "c" | "jnt" | "joint" | "skeleton" | "torso" => {}
            _ => core += &w,
        }
    }
    let k = match core.as_str() {
        "head" => return Some("head"),
        "arm" | "upperarm" | "uparm" => ["arm_l", "arm_r"],
        "forearm" | "lowerarm" | "lowarm" => ["fore_l", "fore_r"],
        "hand" | "wrist" | "palm" | "fist" => ["hand_l", "hand_r"],
        "upleg" | "upperleg" | "thigh" => ["leg_l", "leg_r"],
        "leg" | "lowerleg" | "lowleg" | "shin" | "calf" => ["shin_l", "shin_r"],
        "foot" | "ankle" => ["foot_l", "foot_r"],
        "toe" | "toes" | "ball" => ["toe_l", "toe_r"],
        _ => return None,
    };
    side.map(|s| k[s])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limb_names() {
        for (n, want) in [
            ("mixamorig:LeftUpLeg", Some("leg_l")),
            ("mixamorigLeftLeg", Some("shin_l")),
            ("LeftForeArm", Some("fore_l")),
            ("upperarm_r", Some("arm_r")),
            ("calf_l", Some("shin_l")),
            ("DEF-forearm.R", Some("fore_r")),
            ("J_Bip_L_UpperLeg", Some("leg_l")),
            ("Bip01 R Hand", Some("hand_r")),
            ("Head", Some("head")),
            ("mixamorig:RightToeBase", Some("toe_r")),
            ("LeftHandIndex1", None),
            ("upperarm_twist_01_l", None),
            ("HeadTop_End", None),
            ("arm", None),
            ("leg_front_l", None),
        ] {
            assert_eq!(limb(n), want, "{n}");
        }
    }
}
