//! Welche Cluster gemeinsam durch gröbere ersetzt werden, und wer wessen feinere Fassung ist. Nur ganze Gruppen kommen
//! auf die Karte oder gehen: So schließen Stufen immer aneinander an.
use crate::mesh::{Cluster, foliage::by_place};
use glam::Vec3;
use std::collections::HashMap;

/// Mehr Cluster fasst eine Gruppe nicht, die Wurzeln werden geteilt
const MOST: usize = 32;

pub struct Group {
    /// Ihre Cluster
    pub members: Vec<u32>,
    /// Hülle und Fehler des gröberen Ersatzes
    pub sphere: [f32; 4],
    pub error: f32,
    /// 0 = Wurzel, deren Ersatz es nicht gibt
    pub level: u32,
}
pub struct Groups {
    /// Von grob nach fein, innerhalb einer Stufe liegen Nachbarn beieinander
    pub all: Vec<Group>,
    /// Zu jedem Cluster seine Gruppe
    pub of: Vec<u32>,
    /// Zu jedem Cluster die Gruppe, aus der er vereinfacht wurde
    pub child: Vec<Option<u32>>,
}

fn key(s: &[f32; 4], e: f32) -> [u32; 5] {
    [s[0].to_bits(), s[1].to_bits(), s[2].to_bits(), s[3].to_bits(), e.to_bits()]
}

/// Die Vereinfachung schreibt in Ersatz und Ersetzte dieselbe Hülle und denselben Fehler. Daran finden sie sich wieder.
pub fn groups(clusters: &[Cluster]) -> Groups {
    let mut ids: HashMap<[u32; 5], usize> = HashMap::new();
    let mut all: Vec<Group> = vec![];
    let mut roots: Vec<u32> = vec![];
    for (i, c) in clusters.iter().enumerate() {
        if c.parent_error == f32::MAX {
            roots.push(i as u32);
            continue;
        }
        let g = *ids.entry(key(&c.parent_sphere, c.parent_error)).or_insert_with(|| {
            all.push(Group { members: vec![], sphere: c.parent_sphere, error: c.parent_error, level: 0 });
            all.len() - 1
        });
        all[g].members.push(i as u32);
    }
    let made: Vec<Option<u32>> = clusters
        .iter()
        .map(|c| if c.lod_error > 0.0 { ids.get(&key(&c.lod_sphere, c.lod_error)).map(|g| *g as u32) } else { None })
        .collect();
    let first_root = all.len();
    let mid = |c: &u32| Vec3::from_slice(&clusters[*c as usize].sphere[..3]);
    let at: Vec<Vec3> = roots.iter().map(mid).collect();
    let mut order: Vec<u32> = (0..roots.len() as u32).collect();
    by_place(&mut order, &at);
    for r in order.chunks(MOST) {
        let members = r.iter().map(|i| roots[*i as usize]).collect();
        all.push(Group { members, sphere: [0.0; 4], error: f32::MAX, level: 0 });
    }
    levels(&mut all, first_root, &made);
    sort(all, clusters, &made)
}

/// Eine Gruppe liegt eine Stufe unter der tiefsten, die etwas aus ihr Vereinfachtes enthält.
fn levels(all: &mut [Group], first_root: usize, made: &[Option<u32>]) {
    let mut of = vec![0u32; made.len()];
    for (g, x) in all.iter().enumerate() {
        x.members.iter().for_each(|m| of[*m as usize] = g as u32);
    }
    let mut above: Vec<Vec<u32>> = vec![vec![]; all.len()];
    for (c, g) in made.iter().enumerate() {
        if let Some(g) = g {
            above[*g as usize].push(of[c]);
        }
    }
    // Fehler wachsen nach oben: Was gröber ist, steht in dieser Reihenfolge davor
    let mut order: Vec<usize> = (0..first_root).collect();
    order.sort_by(|a, b| all[*b].error.total_cmp(&all[*a].error).then(a.cmp(b)));
    for g in order {
        all[g].level = above[g].iter().map(|a| all[*a as usize].level).max().unwrap_or(0) + 1;
    }
}

fn sort(all: Vec<Group>, clusters: &[Cluster], made: &[Option<u32>]) -> Groups {
    let at: Vec<Vec3> = all
        .iter()
        .map(|g| {
            let sum: Vec3 = g.members.iter().map(|m| Vec3::from_slice(&clusters[*m as usize].sphere[..3])).sum();
            sum / g.members.len() as f32
        })
        .collect();
    let mut order: Vec<u32> = (0..all.len() as u32).collect();
    order.sort_by_key(|g| all[*g as usize].level);
    for row in order.chunk_by_mut(|a, b| all[*a as usize].level == all[*b as usize].level) {
        by_place(row, &at);
    }
    let mut new = vec![0u32; all.len()];
    order.iter().enumerate().for_each(|(n, o)| new[*o as usize] = n as u32);
    let mut old: Vec<Option<Group>> = all.into_iter().map(Some).collect();
    let all: Vec<Group> = order.iter().map(|o| old[*o as usize].take().unwrap()).collect();
    let mut of = vec![0u32; clusters.len()];
    for (g, x) in all.iter().enumerate() {
        x.members.iter().for_each(|m| of[*m as usize] = g as u32);
    }
    Groups { all, of, child: made.iter().map(|g| g.map(|g| new[g as usize])).collect() }
}
