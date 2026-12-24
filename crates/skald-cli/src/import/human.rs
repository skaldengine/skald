//! Ein menschliches Skelett auf die Namen und den Aufbau bringen, die Gang und Posen brauchen.
use super::{
    limbs::{crown, eyes, slots},
    skeleton::Joint,
    slug,
};
use skald_asset::motion::{Human as H, Skeleton};
use std::collections::{BTreeMap, BTreeSet};

/// Arme und Beine, von oben nach unten
const CHAINS: [[usize; 3]; 4] = [
    [H::ARM[0], H::FORE[0], H::HAND[0]],
    [H::ARM[1], H::FORE[1], H::HAND[1]],
    [H::LEG[0], H::SHIN[0], H::FOOT[0]],
    [H::LEG[1], H::SHIN[1], H::FOOT[1]],
];
/// Gelenk der Datei zu jedem der 23 Gelenke
type At = [Option<usize>; H::COUNT];
/// Fehlendes Gelenk zwischen zwei vorhandenen
struct Gap {
    slot: usize,
    child: usize,
    parent: usize,
    /// Wie weit vom Eltern- zum Kindgelenk, 0..1
    t: f32,
}
/// Was gefunden wurde: vorhandene Gelenke und die Lücken
struct Plan {
    at: At,
    gaps: Vec<Gap>,
}

/// Hals, Schlüsselbein und Wirbel werden notfalls ergänzt. `own`: Zuordnung von Hand oder aus der Datei, geht vor.
/// Gibt für jedes alte Gelenk die neue Stelle zurück, `None` = kein Mensch, dann bleibt alles, wie es war.
pub fn human(joints: &mut Vec<Joint>, own: &BTreeMap<usize, usize>) -> Option<Vec<usize>> {
    let mut j = joints.clone();
    let mut at = find(&j, own);
    join(&mut j, &at)?;
    let feet = [at[H::FOOT[0]]?, at[H::FOOT[1]]?];
    for k in H::TOE {
        at[k] = at[k].filter(|i| up(&j, *i).iter().any(|u| feet.contains(u)));
    }
    let plan = plan(&j, at)?;
    let names = Skeleton::human().names;
    let mut seen: BTreeSet<String> = names.iter().cloned().collect();
    // So sucht sie das Gesicht
    let called: Vec<String> = j.iter().map(|b| b.name.clone()).collect();
    let eyes = eyes(&called).map(|e| e.filter(|i| up(&j, *i).into_iter().any(|u| Some(u) == plan.at[H::HEAD])));
    for (i, b) in j.iter_mut().enumerate() {
        // Übrige Knochen dürfen den festen Namen nicht in die Quere kommen
        b.name = match plan.at.iter().position(|a| *a == Some(i)) {
            Some(k) => names[k].clone(),
            None if eyes.contains(&Some(i)) => (if eyes[0] == Some(i) { "eye_l" } else { "eye_r" }).into(),
            None => Some(format!("x_{}", slug(&b.name)))
                .filter(|n| n.len() > 2 && !seen.contains(n))
                .unwrap_or_else(|| format!("x_bone_{i}")),
        };
        seen.insert(b.name.clone());
    }
    for g in plan.gaps {
        let pos = j[g.parent].pos.lerp(j[g.child].pos, g.t);
        j.push(Joint { name: names[g.slot].clone(), parent: g.parent as i32, pos });
        j[g.child].parent = j.len() as i32 - 1;
    }
    let new = sort(&mut j);
    *joints = j;
    Some(new)
}
/// Das Gelenk selbst und alle darüber
fn up(j: &[Joint], mut i: usize) -> Vec<usize> {
    let mut v = vec![i];
    while j[i].parent >= 0 {
        i = j[i].parent as usize;
        v.push(i);
    }
    v
}
/// Nächstes gemeinsames Gelenk darüber
fn common(j: &[Joint], a: usize, b: usize) -> Option<usize> {
    let u = up(j, b);
    up(j, a).into_iter().find(|i| u.contains(i))
}
/// Gelenke an den Namen erkennen
fn find(j: &[Joint], own: &BTreeMap<usize, usize>) -> At {
    let names: Vec<String> = j.iter().map(|b| b.name.clone()).collect();
    let parent: Vec<i32> = j.iter().map(|b| b.parent).collect();
    let slots = slots(&names);
    let mut at: At = [None; H::COUNT];
    for (i, s) in slots.iter().enumerate() {
        if let Some(s) = *s {
            at[s] = at[s].or(Some(i));
        }
    }
    at[H::HEAD] = at[H::HEAD].or_else(|| crown(&names, &parent, &slots));
    // Hat die Hand einzelne Finger, bewegt die Engine jeden für sich. `fingers` ist der Knochen für alle zusammen
    let single = |i: usize| ["index", "ring", "pinky"].iter().any(|f| names[i].to_lowercase().contains(f));
    for k in 0..2 {
        let hand = at[H::HAND[k]];
        if (0..j.len()).any(|i| single(i) && up(j, i).into_iter().any(|u| Some(u) == hand)) {
            at[H::FINGERS[k]] = None;
        }
    }
    own.iter().for_each(|(s, i)| at[*s] = Some(*i));
    at
}
/// Glieder müssen aneinander hängen. Manche Figuren haben die Füße für ihre Steuerung an der Wurzel: Die kommen zurück
/// ans Bein, gezeichnet wird dasselbe
fn join(j: &mut [Joint], at: &At) -> Option<()> {
    for c in CHAINS {
        let c = [at[c[0]]?, at[c[1]]?, at[c[2]]?];
        for (a, b) in [(c[0], c[1]), (c[1], c[2])] {
            if up(j, b).contains(&a) {
                continue;
            }
            // Falsch herum oder zweimal derselbe: Die Namen waren Zufall
            if up(j, a).contains(&b) {
                return None;
            }
            j[b].parent = a as i32;
        }
    }
    Some(())
}
fn plan(j: &[Joint], mut at: At) -> Option<Plan> {
    let head = at[H::HEAD]?;
    let (arm, leg) = (H::ARM.map(|k| at[k]), H::LEG.map(|k| at[k]));
    let hips = at[H::HIPS].or_else(|| common(j, common(j, leg[0]?, leg[1]?)?, head))?;
    let chest = at[H::CHEST].or_else(|| common(j, common(j, arm[0]?, arm[1]?)?, head))?;
    // Wirbelsäule von der Hüfte zum Kopf
    let mut line = up(j, head);
    line.truncate(line.iter().position(|i| *i == hips)? + 1);
    line.reverse();
    let c = line.iter().position(|i| *i == chest)?;
    if c == 0 || chest == head {
        return None;
    }
    (at[H::HIPS], at[H::CHEST]) = (Some(hips), Some(chest));
    let mut gaps = vec![];
    let inside = |i: Option<usize>, v: &[usize]| i.filter(|i| v.contains(i)).or(v.first().copied());
    at[H::SPINE] = inside(at[H::SPINE], &line[1..c]);
    if at[H::SPINE].is_none() {
        gaps.push(Gap { slot: H::SPINE, child: chest, parent: hips, t: 0.5 });
    }
    at[H::NECK] = inside(at[H::NECK], &line[c + 1..line.len() - 1]);
    if at[H::NECK].is_none() {
        gaps.push(Gap { slot: H::NECK, child: head, parent: chest, t: 0.75 });
    }
    for k in 0..2 {
        let arm = arm[k]?;
        // Ein Arm, der an nichts hängt, gehört zu keinem Menschen
        let above = *up(j, arm).get(1)?;
        let clav = (above != chest).then_some(above);
        at[H::CLAV[k]] = clav;
        if clav.is_none() {
            gaps.push(Gap { slot: H::CLAV[k], child: arm, parent: chest, t: 0.35 });
        }
    }
    Some(Plan { at, gaps })
}
/// Ergänzte stehen am Ende, Eltern müssen aber vor Kindern stehen. Rückgabe: neue Stelle jedes Gelenks.
fn sort(j: &mut Vec<Joint>) -> Vec<usize> {
    let mut order: Vec<usize> = vec![];
    while order.len() < j.len() {
        order.extend(
            (0..j.len())
                .filter(|i| !order.contains(i) && (j[*i].parent < 0 || order.contains(&(j[*i].parent as usize))))
                .collect::<Vec<_>>(),
        );
    }
    let new: Vec<usize> = (0..j.len()).map(|i| order.iter().position(|o| *o == i).unwrap()).collect();
    let mut old: Vec<Option<Joint>> = std::mem::take(j).into_iter().map(Some).collect();
    j.extend(order.iter().map(|o| old[*o].take().unwrap()));
    j.iter_mut().filter(|b| b.parent >= 0).for_each(|b| b.parent = new[b.parent as usize] as i32);
    new
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    /// Nach Gelenken benannt, Füße an der Wurzel, einzelne Finger, Namen in einer anderen Schrift
    #[test]
    fn a_skeleton_from_elsewhere() {
        let t = [
            ("Root", -1),
            ("Hips", 0),
            ("Spine_01", 1),
            ("Spine_03", 2),
            ("Neck", 3),
            ("Head", 4),
            ("Shoulder_L", 3),
            ("Elbow_L", 6),
            ("Hand_L", 7),
            ("Index_L", 8),
            ("Shoulder_R", 3),
            ("Elbow_R", 10),
            ("Hand_R", 11),
            ("UpperLeg_L", 1),
            ("LowerLeg_L", 13),
            ("Ankle_L", 0),
            ("UpperLeg_R", 1),
            ("LowerLeg_R", 16),
            ("Ankle_R", 0),
            ("髪", 5),
            ("髪", 5),
            ("J_Adj_L_FaceEye", 5),
            ("EyeLid_R", 5),
        ];
        let old: Vec<Joint> =
            t.iter().map(|(n, p)| Joint { name: n.to_string(), parent: *p, pos: Vec3::ZERO }).collect();
        let mut j = old.clone();
        let new = human(&mut j, &BTreeMap::new()).unwrap();
        let name = |i: usize| j[new[i]].name.as_str();
        assert_eq!([1, 2, 3, 6, 7, 8, 15].map(name), ["hips", "spine", "chest", "arm_l", "fore_l", "hand_l", "foot_l"]);
        assert_eq!([9, 21, 22].map(name), ["x_index_l", "eye_l", "x_eyelid_r"]);
        assert_eq!(j[j[new[15]].parent as usize].name, "shin_l");
        assert!(name(19) != name(20) && j.iter().any(|b| b.name == "clav_r"));
        assert!(j.iter().enumerate().all(|(i, b)| b.parent < i as i32));
        // Von Hand zugeordnet geht vor
        let mut j = old;
        let new = human(&mut j, &BTreeMap::from([(H::SPINE, 2), (H::FORE[0], 7)])).unwrap();
        assert_eq!(j[new[7]].name, "fore_l");
    }
}
