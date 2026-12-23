//! Animationen aus Text: das Format der Dateien in `anims/` und seine Prüfung.
use super::{
    clip::{Clip, ClipSet, Ease, EventDesc, Key},
    math::FWD,
    pose::Pose,
};
use crate::scene::quat_deg;
use anyhow::{Context, Result, bail, ensure};
use glam::Vec3;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::Arc};

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct KeyDesc {
    t: f32,
    /// Verlauf bis hierher: "weich", "rein" (beschleunigt), "raus" (bremst), "linear", "halt"
    ease: Option<String>,
    hips: Option<Vec3>,
    hips_rot: Option<[f32; 3]>,
    spine: Option<[f32; 3]>,
    chest: Option<[f32; 3]>,
    head: Option<[f32; 3]>,
    hand_l: Option<Vec3>,
    hand_r: Option<Vec3>,
    blade: Option<Vec3>,
    blade_l: Option<Vec3>,
    roll: Option<f32>,
    elbow_l: Option<f32>,
    elbow_r: Option<f32>,
    foot_l: Option<[f32; 4]>,
    foot_r: Option<[f32; 4]>,
    knees: Option<[f32; 2]>,
    grip: Option<[f32; 2]>,
    two: Option<f32>,
    exact: Option<f32>,
    /// Zurückgelegter Weg bis hierher: [rechts, vorne] in Metern
    r#move: Option<[f32; 2]>,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ClipDesc {
    #[serde(default)]
    r#loop: bool,
    /// Ausgangspose, Standard: erste Pose der Datei
    base: Option<String>,
    /// Nur Oberkörper: Beine laufen weiter
    #[serde(default)]
    upper: bool,
    key: Vec<KeyDesc>,
    #[serde(default)]
    event: Vec<EventDesc>,
}

impl KeyDesc {
    /// Was der Schlüssel nennt, in die Haltung eintragen. Alles andere bleibt, wie es war.
    fn apply(&self, p: &mut Pose) {
        p.hips = self.hips.unwrap_or(p.hips);
        for (r, q) in [
            (self.hips_rot, &mut p.hips_r),
            (self.spine, &mut p.spine),
            (self.chest, &mut p.chest),
            (self.head, &mut p.head),
        ] {
            *q = r.map_or(*q, quat_deg);
        }
        let hands = [(self.hand_l, self.blade_l, self.elbow_l), (self.hand_r, self.blade, self.elbow_r)];
        for (i, (h, b, e)) in hands.into_iter().enumerate() {
            p.hand[i] = h.unwrap_or(p.hand[i]);
            p.blade[i] = b.map_or(p.blade[i], |b| b.normalize_or(FWD));
            p.elbow[i] = e.unwrap_or(p.elbow[i]);
        }
        p.roll[1] = self.roll.unwrap_or(p.roll[1]);
        for (i, f) in [self.foot_l, self.foot_r].into_iter().enumerate() {
            if let Some([x, y, z, yaw]) = f {
                (p.foot[i], p.foot_yaw[i]) = (Vec3::new(x, y, z), yaw);
            }
        }
        p.knee = self.knees.unwrap_or(p.knee);
        p.grip = self.grip.unwrap_or(p.grip);
        p.two = self.two.unwrap_or(p.two);
        p.exact = self.exact.unwrap_or(p.exact);
    }
}
/// Verlauf nach seinem Namen in der Datei
pub(super) fn easing(name: Option<&str>) -> Result<Ease> {
    Ok(match name {
        None | Some("weich") => Ease::Smooth,
        Some("rein") => Ease::In,
        Some("raus") => Ease::Out,
        Some("linear") => Ease::Linear,
        Some("halt") => Ease::Hold,
        Some(x) => bail!("unknown ease '{x}'. Allowed: weich, rein, raus, linear, halt"),
    })
}

impl ClipDesc {
    /// Haltungen ausrechnen, jede baut auf der vorigen auf, die erste auf `base`.
    fn build(self, name: &str, base: Pose) -> Result<Clip> {
        ensure!(!self.key.is_empty(), "needs at least one [[{name}.key]]");
        let mut pose = base;
        let mut mv = Vec3::ZERO;
        let mut keys = vec![];
        for (i, k) in self.key.iter().enumerate() {
            ensure!(i == 0 || k.t > self.key[i - 1].t, "times must ascend (key {} at t = {})", i + 1, k.t);
            k.apply(&mut pose);
            if let Some([right, front]) = k.r#move {
                mv = Vec3::new(right, 0.0, -front);
            }
            keys.push(Key { t: k.t, ease: easing(k.ease.as_deref())?, pose, mv });
        }
        let len = keys.last().unwrap().t.max(1e-3);
        let mut events = self.event;
        events.sort_by(|a, b| a.t.total_cmp(&b.t));
        if let Some(e) = events.iter().find(|e| e.t > len) {
            bail!("event '{}' is at {} s, but the animation ends at {len} s", e.name, e.t);
        }
        Ok(Clip { name: name.into(), looped: self.r#loop, upper: self.upper, len, keys, events, beast: vec![] })
    }
}

impl ClipSet {
    pub fn parse(text: &str, file: &str) -> Result<Self> {
        let d: BTreeMap<String, ClipDesc> = toml::from_str(text).with_context(|| format!("error in {file}"))?;
        let mut out: BTreeMap<String, Arc<Clip>> = BTreeMap::new();
        // Clips können aufeinander aufbauen: so oft durchgehen, bis alle fertig sind
        let mut left: Vec<_> = d.into_iter().collect();
        while !left.is_empty() {
            let n = left.len();
            let mut wait = vec![];
            for (name, c) in left {
                let base = match &c.base {
                    Some(b) => match out.get(b) {
                        Some(b) => b.keys[0].pose,
                        None => {
                            wait.push((name, c));
                            continue;
                        }
                    },
                    None => Pose::default(),
                };
                let clip = c.build(&name, base).with_context(|| format!("{file}, animation '{name}'"))?;
                out.insert(name, Arc::new(clip));
            }
            if wait.len() == n {
                bail!(
                    "{file}: the base pose is missing or refers to itself for {:?}",
                    wait.iter().map(|w| format!("{} → {}", w.0, w.1.base.as_ref().unwrap())).collect::<Vec<_>>()
                );
            }
            left = wait;
        }
        Ok(Self(out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clips_inherit_and_report_errors() {
        let text = "[a]\nkey=[{t=0.0, two=1.0},{t=1.0, hips=[0,-0.2,0]}]\n\
                    [b]\nbase=\"a\"\nkey=[{t=0.5}]\nevent=[{t=0.1,name=\"x\"}]";
        let s = ClipSet::parse(text, "t").unwrap();
        assert_eq!(s.0["b"].sample(0.0).0.two, 1.0);
        assert!((s.0["a"].sample(0.5).0.hips.y + 0.1).abs() < 1e-5);
        let e = |t: &str| format!("{:#}", ClipSet::parse(t, "t.toml").err().unwrap());
        assert!(e("[a]\nkey=[{t=1.0},{t=0.5}]").contains("ascend"));
        assert!(e("[a]\nbase=\"z\"\nkey=[{t=0.0}]").contains("a → z"));
        assert!(e("[a]\nkey=[{t=0.0, hnd_r=[0,0,0]}]").contains("hnd_r"));
    }
}
