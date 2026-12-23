//! Hände und Waffen, die einem Ding folgen: Kiste tragen, Gegner packen, auf einen Kopf zielen.
use super::{Entity, World};
use glam::{Quat, Vec3};

/// Was dem Ding folgt
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tied {
    /// 0 = links, 1 = rechts
    Hand(usize),
    Aim,
}
#[derive(Clone, Copy, Debug)]
pub struct Tie {
    pub what: Tied,
    pub to: u32,
    /// Knochen des Dings statt seiner Mitte
    pub bone: Option<usize>,
    pub at: Vec3,
    pub rot: Option<Quat>,
    /// Anderes Ende einer Stange, in denselben Achsen wie `at`
    pub bar: Option<Vec3>,
}

impl Entity {
    /// Ort und Drehung einer Stelle an diesem Ding. Knochen stehen noch im letzten Bild, der Weg seither kommt dazu.
    pub fn spot_on(&self, bone: Option<usize>, at: Vec3) -> (Quat, Vec3) {
        let bone = bone.and_then(|b| self.char.as_ref()?.anim.global.get(b));
        let (q, p) = bone.map_or((self.rot, self.pos), |(q, p)| (*q, *p + self.pos - self.prev.w_axis.truncate()));
        (q, p + q * at)
    }
    /// Wohin man bei diesem Ding schaut und zielt
    pub fn mark(&self) -> Vec3 {
        let head = self.char.as_ref().and_then(|c| c.anim.head_pos());
        head.map_or(self.pos, |p| p + self.pos - self.prev.w_axis.truncate())
    }
}
impl World {
    /// Ziele dieser Figuren nachführen, nachdem alle gegangen sind
    pub(crate) fn follow_ties(&mut self, who: impl Iterator<Item = usize>) {
        for i in who {
            let ties = match &mut self.entities[i].char {
                Some(c) if !c.ties.is_empty() => std::mem::take(&mut c.ties),
                _ => continue,
            };
            let mut kept = vec![];
            for t in ties {
                let place = self.get(t.to).map(|e| match t.what {
                    Tied::Aim => (Quat::IDENTITY, e.mark() + e.rot * t.at),
                    Tied::Hand(_) => e.spot_on(t.bone, t.at),
                });
                let anim = &mut self.entities[i].char.as_mut().unwrap().anim;
                let there = match (t.what, place) {
                    (Tied::Hand(k), Some((q, p))) => {
                        let bar = t.bar.map(|b| p + q * (b - t.at));
                        anim.motion().lead(k, p, t.rot.map(|r| q * r), bar)
                    }
                    (Tied::Aim, Some((_, p))) => anim.aim_on(p),
                    // Das Ding ist weg
                    (Tied::Hand(k), None) => {
                        anim.motion().reach(k, None, 0.2);
                        false
                    }
                    (Tied::Aim, None) => {
                        anim.drop_aim(0.2);
                        false
                    }
                };
                if there {
                    kept.push(t);
                }
            }
            self.entities[i].char.as_mut().unwrap().ties = kept;
        }
    }
}
