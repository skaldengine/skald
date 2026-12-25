use super::{
    Stage,
    spot::{Stand, like},
};
use crate::{Value, project::Project};
use anyhow::{Result, ensure};

pub(crate) struct Chance {
    pub turn: f64,
    pub scale: f64,
    pub seed: u64,
}

impl Project {
    pub(crate) fn vary_objects(&mut self, stage: &Stage, what: &Value, by: &Chance) -> Result<()> {
        ensure!(by.turn != 0.0 || by.scale != 0.0, "say what may differ: --turn 180, --scale 0.2 or both");
        ensure!(
            (0.0..1.0).contains(&by.scale),
            "scale has to be from 0 to below 1, 0.2 means up to 20 % smaller or larger"
        );
        let (outline, hits) = self.opened(stage, what)?;
        self.call(&format!("Vary {}", outline.told(&hits)));
        for entry in hits.iter().map(|i| &outline.all[*i]) {
            let full = self.full(entry);
            let mut stand = Stand::of(&full);
            let [turn, size] = chances(entry.shown(), by.seed);
            let flat = full.own.get("rot").is_some_and(Value::is_number);
            let angle = if flat { &mut stand.deg.z } else { &mut stand.deg.x };
            *angle = ((*angle + by.turn * turn) * 10.0).round() / 10.0;
            stand.scale *= 1.0 + by.scale * size;
            let changed = [("rot", by.turn != 0.0), ("scale", by.scale != 0.0)];
            for (key, value) in stand.values() {
                if changed.contains(&(key, true)) {
                    self.set_key(stage, entry, key, like(full.own.get(key), value), false)?;
                }
            }
        }
        Ok(())
    }
}
fn chances(path: &str, seed: u64) -> [f64; 2] {
    let start =
        path.bytes().fold(0xcbf2_9ce4_8422_2325 ^ seed, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    [1, 2].map(|n: u64| {
        let mut z = start.wrapping_add(n.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    })
}

#[test]
fn chances_are_even_and_repeat() {
    let all: Vec<[f64; 2]> = (0..2000).map(|n| chances(&format!("tree_{n}"), 7)).collect();
    assert!(all.iter().flatten().all(|c| (-1.0..1.0).contains(c)));
    for k in 0..2 {
        assert!((all.iter().map(|c| c[k]).sum::<f64>() / 2000.0).abs() < 0.05);
    }
    assert_eq!(chances("tree_3", 7), all[3]);
    assert_ne!(chances("tree_3", 8), all[3]);
}
