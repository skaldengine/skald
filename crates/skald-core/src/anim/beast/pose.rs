//! Haltung eines Tiers in einer Animation: Abweichungen von dem, was Gang und Boden vorgeben. Alles null = nichts
//! geändert, deshalb passt jede Animation zu jeder Gangart und jedem Tier.
use super::plan::Plan;
use crate::anim::{
    clip::{Clip, ClipSet, EventDesc, Key},
    clip_file::{easing, events, part, sorted},
    motion::Libs,
    pose::Pose,
};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::Arc};

/// Winkel in Grad als [drehen, heben, rollen], Längen in Hüfthöhen
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BeastPose {
    /// Ganzer Körper
    pub shift: Vec3,
    pub turn: Vec3,
    /// Hinterhand und Vorhand: Verschiebung und Drehung
    pub hips: Vec3,
    pub hips_rot: Vec3,
    pub chest: Vec3,
    pub chest_rot: Vec3,
    pub neck: Vec3,
    pub head: Vec3,
    pub jaw: f32,
    /// −1 angelegt, 0 entspannt, 1 gespitzt
    pub ears: f32,
    /// [drehen, heben]
    pub tail: Vec3,
    /// Füße gegenüber ihrer Ruhelage: vorne links, vorne rechts, hinten links, hinten rechts
    pub feet: [Vec3; 4],
    /// 1 = Füße hängen am Körper statt am Boden zu stehen: aufbäumen, liegen, springen
    pub loose: f32,
    /// 1 = Füße folgen `feet` sofort, statt zu treten. Zum Scharren, Zuschlagen mit der Pfote
    pub exact: f32,
}
impl BeastPose {
    pub fn lerp(&self, b: &Self, t: f32) -> Self {
        let f = |a: f32, b: f32| a + (b - a) * t;
        Self {
            shift: self.shift.lerp(b.shift, t),
            turn: self.turn.lerp(b.turn, t),
            hips: self.hips.lerp(b.hips, t),
            hips_rot: self.hips_rot.lerp(b.hips_rot, t),
            chest: self.chest.lerp(b.chest, t),
            chest_rot: self.chest_rot.lerp(b.chest_rot, t),
            neck: self.neck.lerp(b.neck, t),
            head: self.head.lerp(b.head, t),
            jaw: f(self.jaw, b.jaw),
            ears: f(self.ears, b.ears),
            tail: self.tail.lerp(b.tail, t),
            feet: [0, 1, 2, 3].map(|k| self.feet[k].lerp(b.feet[k], t)),
            loose: f(self.loose, b.loose),
            exact: f(self.exact, b.exact),
        }
    }
    /// Verschiebung für ein Bein: bei mehr als vier folgt die erste Reihe den vorderen, der Rest den hinteren
    pub fn foot(&self, p: &Plan, k: usize) -> Vec3 {
        self.feet[(p.legs[k].row > 0) as usize * 2 + p.legs[k].right as usize]
    }
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, deny_unknown_fields)]
struct BeastKey {
    t: f32,
    ease: Option<String>,
    shift: Option<Vec3>,
    turn: Option<Vec3>,
    hips: Option<Vec3>,
    hips_rot: Option<Vec3>,
    chest: Option<Vec3>,
    chest_rot: Option<Vec3>,
    neck: Option<Vec3>,
    head: Option<Vec3>,
    jaw: Option<f32>,
    ears: Option<f32>,
    tail: Option<[f32; 2]>,
    foot_fl: Option<Vec3>,
    foot_fr: Option<Vec3>,
    foot_hl: Option<Vec3>,
    foot_hr: Option<Vec3>,
    loose: Option<f32>,
    exact: Option<f32>,
    r#move: Option<[f32; 2]>,
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
struct BeastClip {
    #[serde(default)]
    r#loop: bool,
    /// Ausgangspose, Standard: neutral
    base: Option<String>,
    /// Das Tier läuft dabei weiter: heulen im Gehen, im Lauf zuschnappen
    #[serde(default)]
    upper: bool,
    #[serde(default)]
    key: Vec<BeastKey>,
    /// Statt der Haltungen eine Aufnahme für genau dieses Skelett: "bibliothek/name"
    motion: Option<String>,
    /// Ausschnitt der Aufnahme in Sekunden
    from: Option<f32>,
    to: Option<f32>,
    /// Als Gangart: m/s, falls die Füße es nicht verraten
    speed: Option<f32>,
    #[serde(default)]
    event: Vec<EventDesc>,
}
impl BeastKey {
    fn apply(&self, p: &mut BeastPose) {
        let vecs = [
            (self.shift, &mut p.shift),
            (self.turn, &mut p.turn),
            (self.hips, &mut p.hips),
            (self.hips_rot, &mut p.hips_rot),
            (self.chest, &mut p.chest),
            (self.chest_rot, &mut p.chest_rot),
            (self.neck, &mut p.neck),
            (self.head, &mut p.head),
            (self.tail.map(|t| Vec3::new(t[0], t[1], 0.0)), &mut p.tail),
        ];
        for (new, old) in vecs {
            *old = new.unwrap_or(*old);
        }
        for (new, old) in [self.foot_fl, self.foot_fr, self.foot_hl, self.foot_hr].into_iter().zip(&mut p.feet) {
            *old = new.unwrap_or(*old);
        }
        for (new, old) in
            [(self.jaw, &mut p.jaw), (self.ears, &mut p.ears), (self.loose, &mut p.loose), (self.exact, &mut p.exact)]
        {
            *old = new.unwrap_or(*old);
        }
    }
}
impl BeastClip {
    /// Ein Stück einer Aufnahme
    fn cut(&self, name: &str, motion: &str, libs: &Libs) -> Result<Clip> {
        ensure!(self.key.is_empty() && self.base.is_none(), "has a motion, so it cannot have keys or a base");
        ensure!(self.speed.is_none_or(|v| v > 0.0), "speed is in m/s and must be higher than 0");
        let mut b = libs.clip(motion)?;
        let whole = part(&mut b, self.from, self.to)?;
        Ok(Clip {
            name: name.into(),
            looped: self.r#loop || (b.take.looped && whole),
            upper: self.upper,
            len: b.len(),
            keys: vec![],
            events: events(&b, self.event.clone())?,
            speed: self.speed,
            bones: Some(b),
            ..Clip::empty()
        })
    }
    fn build(&self, name: &str, base: BeastPose) -> Result<Clip> {
        ensure!(self.from.or(self.to).or(self.speed).is_none(), "from, to and speed need a motion");
        ensure!(!self.key.is_empty(), "needs at least one [[{name}.key]] or a motion");
        let (mut pose, mut mv, mut keys, mut beast) = (base, Vec3::ZERO, vec![], vec![]);
        for (i, k) in self.key.iter().enumerate() {
            ensure!(i == 0 || k.t > self.key[i - 1].t, "times must ascend (key {} at t = {})", i + 1, k.t);
            k.apply(&mut pose);
            if let Some([right, front]) = k.r#move {
                mv = Vec3::new(right, 0.0, -front);
            }
            keys.push(Key { t: k.t, ease: easing(k.ease.as_deref())?, pose: Pose::default(), mv });
            beast.push(pose);
        }
        let len = keys.last().unwrap().t.max(1e-3);
        let events = sorted(self.event.clone(), len)?;
        Ok(Clip {
            name: name.into(),
            looped: self.r#loop,
            upper: self.upper,
            len,
            keys,
            events,
            beast,
            ..Clip::empty()
        })
    }
}

/// Animationen für Tiere lesen. Gleiches Format wie für Menschen, mit anderen Schlüsseln
pub fn parse(text: &str, file: &str, libs: &Libs) -> Result<ClipSet> {
    let all: BTreeMap<String, BeastClip> = toml::from_str(text).with_context(|| format!("error in {file}"))?;
    let mut out = BTreeMap::new();
    for (name, c) in &all {
        let what = || format!("{file}, animation '{name}'");
        if let Some(m) = &c.motion {
            out.insert(name.clone(), Arc::new(c.cut(name, m, libs).with_context(what)?));
            continue;
        }
        // Die erste Haltung der Kette von Ausgangsposen, höchstens so lang, wie es Animationen gibt
        let (mut chain, mut at) = (vec![], c);
        while let Some(b) = &at.base {
            at = all.get(b).with_context(|| format!("{}: base '{b}' is missing", what()))?;
            ensure!(chain.len() < all.len(), "{}: the base refers to itself", what());
            ensure!(at.motion.is_none(), "{}: the base '{b}' is a motion and has no keys", what());
            chain.push(at);
        }
        let mut base = BeastPose::default();
        chain.iter().rev().filter_map(|c| c.key.first()).for_each(|k| k.apply(&mut base));
        let clip = c.build(name, base).with_context(what)?;
        out.insert(name.clone(), Arc::new(clip));
    }
    Ok(ClipSet(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn beast_clips_inherit_and_report_errors() {
        let s = parse(
            "[a]\nkey=[{t=0.0, jaw=10.0},{t=1.0, neck=[0,30,0]}]\n[b]\nbase=\"a\"\nkey=[{t=0.5, ears=-1.0}]",
            "t.toml",
            &Libs::default(),
        )
        .unwrap();
        assert_eq!((s.0["b"].beast[0].jaw, s.0["b"].beast[0].ears), (10.0, -1.0));
        assert!((s.0["a"].sample_beast(0.5).neck.y - 15.0).abs() < 1e-4);
        let e = |t: &str| format!("{:#}", parse(t, "t.toml", &Libs::default()).err().unwrap());
        assert!(e("[a]\nbase=\"a\"\nkey=[{t=0.0}]").contains("itself"));
        assert!(e("[a]\nkey=[{t=0.0, hand_l=[0,0,0]}]").contains("hand_l"));
        assert!(e("[a]\nkey=[{t=0.0}]\nspeed=2.0").contains("need a motion"));
        assert!(e("[a]\nmotion=\"wolf/run\"\nkey=[{t=0.0}]").contains("cannot have keys"));
        assert!(e("[a]\nmotion=\"wolf/run\"").contains("wolf.skmo is missing"));
    }
}
