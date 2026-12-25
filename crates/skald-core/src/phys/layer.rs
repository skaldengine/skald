use super::Phys;
use crate::scene::{ColliderDesc, PhysicsDesc};
use anyhow::{Result, ensure};
use rapier3d::prelude::*;
use std::collections::BTreeMap;

pub(super) const FIXED: Group = Group::GROUP_1;
pub(super) const SOIL: Group = Group::GROUP_2;
pub(super) const LIGHT: Group = Group::GROUP_3;
pub(super) const FEEL: Group = Group::GROUP_4;
pub(super) const HEAVY: Group = Group::GROUP_5;
pub(super) const MAN: Group = Group::GROUP_6;
pub(super) const LIMB: Group = Group::GROUP_7;
pub(super) const SCRAP: Group = Group::GROUP_8;
pub(super) const RAY: Group = Group::GROUP_9;
pub(super) const CAR: Group = Group::GROUP_10;
pub(super) const BARRIER: Group = Group::GROUP_11;
pub(super) const LOOSE: Group = LIGHT.union(HEAVY);
pub(super) const FIRM: Group = HEAVY.union(CAR);
pub(super) const DECK: InteractionGroups =
    InteractionGroups { memberships: FIXED, filter: FEEL.union(RAY), test_mode: InteractionTestMode::And };
pub const HEFT: f32 = 25.0;
const OWN: u32 = 16;

pub(super) const EARTH: u16 = 1;
pub(super) const FLESH: u16 = 2;

#[derive(Clone)]
pub struct Rules {
    pub gravity: glam::Vec3,
    pub steps: u32,
    pub iterations: usize,
    layers: BTreeMap<String, (Group, Group)>,
    kinds: Vec<String>,
}
impl Default for Rules {
    fn default() -> Self {
        let d = PhysicsDesc::default();
        let kinds = ["", "earth", "flesh"].map(String::from).to_vec();
        Self { gravity: d.gravity, steps: d.steps, iterations: d.iterations, layers: BTreeMap::new(), kinds }
    }
}
impl Rules {
    pub fn new(d: &PhysicsDesc) -> Result<Self> {
        ensure!(d.layers.len() <= OWN as usize, "physics: more than {OWN} layers are not possible");
        let mut r = Self { gravity: d.gravity, steps: d.steps, iterations: d.iterations, ..Default::default() };
        let own = |n: &str| d.layers.keys().position(|k| k == n).map(|i| Group::from_bits_retain(1 << (16 + i)));
        for (name, with) in &d.layers {
            let mut g = RAY;
            for w in with {
                g |= match &w[..] {
                    "fixed" => FIXED,
                    "soil" => SOIL,
                    "loose" => LOOSE | CAR,
                    "limbs" => LIMB,
                    "debris" => SCRAP,
                    "characters" => FEEL | MAN,
                    x => own(x).ok_or_else(|| {
                        anyhow::anyhow!(
                            "physics.layers.{name}: unknown layer '{x}'. Allowed: fixed, soil, loose, limbs, debris, \
                             characters and the layers of this scene"
                        )
                    })?,
                };
            }
            r.layers.insert(name.clone(), (own(name).unwrap_or(FIXED), g));
        }
        Ok(r)
    }
    pub fn kind(&mut self, name: &str) -> u16 {
        let at = self.kinds.iter().position(|k| k == name).unwrap_or_else(|| {
            self.kinds.push(name.into());
            self.kinds.len() - 1
        });
        at as u16
    }
    pub fn kind_name(&self, k: u16) -> &str {
        self.kinds.get(k as usize).map_or("", |s| s)
    }
    pub(super) fn groups(&self, layer: &str, base: Group) -> Result<InteractionGroups> {
        if layer.is_empty() {
            return Ok(group(base, Group::ALL));
        }
        let (own, with) = self.layers.get(layer).ok_or_else(|| {
            anyhow::anyhow!("unknown collider layer '{layer}'. Add it to [physics] layers in the scene file")
        })?;
        Ok(group(base | *own, *with))
    }
}
pub(super) fn group(own: Group, with: Group) -> InteractionGroups {
    InteractionGroups::new(own, with, InteractionTestMode::And)
}
pub(super) fn stay(old: InteractionGroups, new: InteractionGroups) -> InteractionGroups {
    let own = Group::from_bits_retain(old.memberships.bits() >> 16 << 16);
    if own.is_empty() { new } else { group(new.memberships | own, old.filter & new.filter) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tag {
    pub id: u32,
    pub part: u32,
    pub kind: u16,
}
impl Tag {
    pub fn new(id: u32, part: u32, kind: u16) -> Self {
        Self { id, part, kind }
    }
    pub(super) fn pack(self) -> u128 {
        self.id as u128 | (self.part as u128) << 32 | (self.kind as u128) << 64
    }
    pub(super) fn of(d: u128) -> Self {
        Self { id: d as u32, part: (d >> 32) as u32, kind: (d >> 64) as u16 }
    }
}

impl Phys {
    pub(super) fn dress(
        &mut self,
        b: ColliderBuilder,
        d: &ColliderDesc,
        id: u32,
        base: Group,
    ) -> Result<ColliderBuilder> {
        let groups = self.rules.groups(&d.layer, base)?;
        Ok(self.coat(b, d, id, base).collision_groups(groups))
    }
    pub(super) fn coat(&mut self, b: ColliderBuilder, d: &ColliderDesc, id: u32, base: Group) -> ColliderBuilder {
        let kind = self.rules.kind(&d.material);
        b.user_data(Tag::new(id, 0, kind).pack())
            .friction(d.friction.unwrap_or(0.8))
            .restitution(d.bounce.unwrap_or(if base == FIXED { 0.0 } else { 0.18 }))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        super::{NewClump, Shells},
        *,
    };
    use glam::{Quat, Vec3};
    use skald_asset::shatter::{Shard, Shards};
    #[test]
    fn tags_survive_packing() {
        let t = Tag::new(4_000_000_000, 77, 9);
        assert_eq!(Tag::of(t.pack()), t);
    }
    #[test]
    fn unknown_layers_are_errors() {
        let mut d = PhysicsDesc::default();
        d.layers.insert("ghost".into(), vec!["fixed".into(), "ghots".into()]);
        assert!(Rules::new(&d).is_err());
        d.layers.insert("ghost".into(), vec!["fixed".into(), "ghost".into()]);
        let r = Rules::new(&d).unwrap();
        let g = r.groups("ghost", LIGHT).unwrap();
        assert!(!g.test(group(HEAVY, Group::ALL)) && g.test(group(FIXED, Group::ALL)) && g.test(g));
        assert!(r.groups("fog", LIGHT).is_err());
    }
    #[test]
    fn what_breaks_off_stays_in_the_layer_of_its_thing() {
        let layers = [("ghost".to_string(), vec!["fixed".to_string()])].into_iter().collect();
        let mut p = Phys::new(Rules::new(&PhysicsDesc { layers, ..Default::default() }).unwrap());
        let hull: Vec<_> = (0..8).map(|k| Vec3::new((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32)).collect();
        let s = Shards { pieces: vec![Shard { hull, volume: 1.0, ..Default::default() }; 2], ..Default::default() };
        let (shells, chips) = (Shells::new(&s), [(0, Vec3::ZERO, 90.0), (1, Vec3::X, 90.0)]);
        let (at, scale) = ((Vec3::ZERO, Quat::IDENTITY), Vec3::ONE);
        let mut stops = |id: u32, layer: &str| {
            let (vel, spin) = (Vec3::ZERO, Vec3::ZERO);
            let new = NewClump {
                id,
                at,
                vel,
                spin,
                fixed: true,
                chips: &chips,
                shells: &shells,
                scale,
                kind: 0,
                layer,
                kinds: &[],
            };
            let (h, own) = p.add_clump(&new);
            p.split_clump(h, &own[1..], id);
            let feel = |c: &ColliderHandle| p.w.colliders[*c].collision_groups().test(group(FEEL, Group::ALL));
            [feel(&own[0]), feel(&own[1])]
        };
        assert_eq!(stops(5, ""), [true; 2]);
        assert_eq!(stops(6, "ghost"), [false; 2], "a figure that walks through the whole thing bumps into its rubble");
    }
}
