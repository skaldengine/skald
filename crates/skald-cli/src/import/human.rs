//! Ein menschliches Skelett auf die Namen und den Aufbau bringen, die Gang und Posen brauchen.
use super::{limbs::limb, skeleton::Joint, slug};
use std::collections::BTreeMap;

/// Arme und Beine, von oben nach unten
const CHAINS: [[&str; 3]; 4] = [
    ["arm_l", "fore_l", "hand_l"],
    ["arm_r", "fore_r", "hand_r"],
    ["leg_l", "shin_l", "foot_l"],
    ["leg_r", "shin_r", "foot_r"],
];
/// Fehlendes Gelenk zwischen zwei vorhandenen
struct Gap {
    name: &'static str,
    child: usize,
    parent: usize,
    /// Wie weit vom Eltern- zum Kindgelenk, 0..1
    t: f32,
}
/// Was gefunden wurde: neue Namen vorhandener Gelenke und die Lücken
struct Plan {
    names: Vec<(usize, &'static str)>,
    gaps: Vec<Gap>,
}

/// Hals, Schlüsselbein und Wirbel werden notfalls ergänzt.
/// Gibt für jedes alte Gelenk die neue Stelle zurück, `None` = kein Mensch, dann bleibt alles, wie es war.
pub fn human(j: &mut Vec<Joint>) -> Option<Vec<usize>> {
    let plan = plan(j)?;
    for (i, b) in j.iter_mut().enumerate() {
        b.name = match plan.names.iter().find(|s| s.0 == i) {
            Some(s) => s.1.into(),
            // Übrige Knochen dürfen den festen Namen nicht in die Quere kommen
            None => format!("x_{}", slug(&b.name)),
        };
    }
    for g in plan.gaps {
        let pos = j[g.parent].pos.lerp(j[g.child].pos, g.t);
        j.push(Joint { name: g.name.into(), parent: g.parent as i32, pos });
        j[g.child].parent = j.len() as i32 - 1;
    }
    Some(sort(j))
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
/// Glieder den Gelenken zuordnen. Sie müssen aneinander hängen, sonst waren die Namen Zufall.
fn find(j: &[Joint]) -> Option<BTreeMap<&'static str, usize>> {
    let mut at = BTreeMap::new();
    for (i, b) in j.iter().enumerate() {
        if let Some(n) = limb(&b.name) {
            at.entry(n).or_insert(i);
        }
    }
    for c in CHAINS {
        let [a, b, c] = c.map(|n| at.get(n).copied());
        if !(up(j, c?).contains(&b?) && up(j, b?).contains(&a?)) {
            return None;
        }
    }
    let foot = |k: usize| limb(&j[k].name).is_some_and(|l| l.starts_with("foot"));
    at.retain(|n, i| !n.starts_with("toe") || up(j, *i).into_iter().any(foot));
    Some(at)
}
fn plan(j: &[Joint]) -> Option<Plan> {
    let at = find(j)?;
    let head = *at.get("head")?;
    let hips = common(j, common(j, at["leg_l"], at["leg_r"])?, head)?;
    let chest = common(j, common(j, at["arm_l"], at["arm_r"])?, head)?;
    // Wirbelsäule von der Hüfte zum Kopf
    let mut line = up(j, head);
    line.truncate(line.iter().position(|i| *i == hips)? + 1);
    line.reverse();
    let c = line.iter().position(|i| *i == chest)?;
    if c == 0 || chest == head {
        return None;
    }
    let mut names: Vec<(usize, &str)> = at.iter().map(|(n, i)| (*i, *n)).collect();
    names.extend([(hips, "hips"), (chest, "chest")]);
    let mut gaps = vec![];
    if c > 1 {
        names.push((line[1], "spine"));
    } else {
        gaps.push(Gap { name: "spine", child: chest, parent: hips, t: 0.5 });
    }
    if line.len() > c + 2 {
        names.push((line[c + 1], "neck"));
    } else {
        gaps.push(Gap { name: "neck", child: head, parent: chest, t: 0.75 });
    }
    for (name, arm) in [("clav_l", at["arm_l"]), ("clav_r", at["arm_r"])] {
        let above = up(j, arm)[1];
        if above == chest {
            gaps.push(Gap { name, child: arm, parent: chest, t: 0.35 });
        } else {
            names.push((above, name));
        }
    }
    Some(Plan { names, gaps })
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
