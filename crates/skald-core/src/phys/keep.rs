//! Den Stand aller Körper festhalten und zurückholen, damit ein Spiel ein paar Schritte zurückspulen kann.
use super::{Contact, Moved, Moving, Phys, cart::Cart, flesh::Flesh, heap::Heap, hull::Hull, joined::Joined, joint};
use crate::apace::{CROWD, Later, both};
use glam::Vec3;
use rapier3d::prelude::*;
use std::collections::{BTreeMap, HashMap};

/// Stand in einem Augenblick. Rechnet man von hier aus weiter, kommt immer dasselbe heraus. Nicht dabei sind die Formen
/// der Modelle, die sich nie ändern, und was Wasser noch neu abtasten muss: Es spult nicht mit zurück, erfährt aber, wo
/// es noch einmal nachsehen muss.
#[derive(Clone)]
pub struct Kept {
    heavy: Later<Heavy>,
    joints: ImpulseJointSet,
    chains: MultibodyJointSet,
    soft: SoftBodySet,
    bodies: BTreeMap<u32, RigidBodyHandle>,
    fixed: HashMap<u32, ColliderHandle>,
    soil: BTreeMap<(i32, i32), ColliderHandle>,
    soil_most: usize,
    float_turn: u32,
    hulls: BTreeMap<u32, Hull>,
    adrift: BTreeMap<(u32, u32), Hull>,
    ties: joint::Joints,
    apart: joint::Apart,
    joined: Joined,
    men: BTreeMap<u32, RigidBodyHandle>,
    limbs: BTreeMap<(u32, usize), RigidBodyHandle>,
    others: usize,
    carts: Vec<Cart>,
    ruins: BTreeMap<u32, RigidBodyHandle>,
    heaps: BTreeMap<(u32, u32), Heap>,
    flesh: BTreeMap<u32, Flesh>,
    shaken: Vec<(Vec3, Vec3)>,
    /// Was das Netz der Wege noch nicht weiß
    stirred: Option<Vec<Moving>>,
    heard: Vec<Contact>,
    moved: Vec<Moved>,
    rolled: Vec<Moved>,
    span: f32,
    gravity: Vec3,
    told: u64,
}
/// So viele Änderungen an Festem bleiben gemerkt, weit mehr als in ein paar Schritten geschehen
const PAST: usize = 4096;
/// Was mit der Zahl der Körper wächst: etwa 4 kB je Körper
struct Heavy {
    islands: IslandManager,
    broad: BroadPhaseBvh,
    narrow: NarrowPhase,
    all: RigidBodySet,
    shapes: ColliderSet,
}
impl Heavy {
    fn of(
        islands: &IslandManager,
        broad: &BroadPhaseBvh,
        narrow: &NarrowPhase,
        all: &RigidBodySet,
        shapes: &ColliderSet,
    ) -> Self {
        let many = all.len() > CROWD;
        let index = || (islands.clone(), broad.clone());
        let ((narrow, all), (shapes, (islands, broad))) =
            both(many, || both(many, || narrow.clone(), || all.clone()), || both(many, || shapes.clone(), index));
        Self { islands, broad, narrow, all, shapes }
    }
}
impl Clone for Heavy {
    fn clone(&self) -> Self {
        Self::of(&self.islands, &self.broad, &self.narrow, &self.all, &self.shapes)
    }
}
impl Phys {
    /// Ab hier wird vielleicht zurückgespult: Jedes Bild muss auch beim zweiten Mal auf das letzte Bit gleich ausgehen
    pub fn begin_round(&mut self) {
        self.again = true;
    }
    /// Rapier behält die Reihenfolge, in der es Gelenke löst, solange sie noch geht, und die hängt von früher ab. Wer
    /// zurückspult, hat kein Früher: Er stellt sie in jedem Bild neu auf. Eine Nummer, die es nicht gibt, genügt dafür
    pub(super) fn forget_order(&mut self) {
        if self.again {
            let _ = self.w.impulse_joints.get_unknown_gen_mut(u32::MAX);
        }
    }
    /// Etwas Festes kam, ging oder zog um: Wasser, Wege und was darauf steht, sehen dort nach
    pub(super) fn mark(&mut self, id: u32, low: Vec3, high: Vec3) {
        self.touched.push((low, high));
        self.shaken.push((low, high));
        if let Some(s) = &mut self.stirred {
            s.push((id, low, high));
        }
        if self.again {
            if self.past.len() == PAST {
                self.past.pop_front();
            }
            self.past.push_back((id, low, high));
            self.told += 1;
        }
    }
    /// Was sich seit `told` änderte, ist nun doch nicht geschehen: Wer nicht mit zurückspult, sieht noch einmal nach
    fn untell(&mut self, told: u64) {
        let new = (self.told.saturating_sub(told) as usize).min(self.past.len());
        let mut all: BTreeMap<u32, (Vec3, Vec3)> = BTreeMap::new();
        for (id, low, high) in self.past.range(self.past.len() - new..) {
            let b = all.entry(*id).or_insert((*low, *high));
            *b = (b.0.min(*low), b.1.max(*high));
        }
        self.touched.extend(all.values());
    }
    pub fn keep(&self) -> Kept {
        let w = &self.w;
        Kept {
            heavy: Later::new(
                w.bodies.len() > CROWD,
                Heavy::of(&w.islands, &w.broad_phase, &w.narrow_phase, &w.bodies, &w.colliders),
            ),
            joints: w.impulse_joints.clone(),
            chains: w.multibody_joints.clone(),
            soft: w.soft_bodies.clone(),
            bodies: self.bodies.clone(),
            fixed: self.fixed.clone(),
            soil: self.soil.clone(),
            soil_most: self.soil_most,
            float_turn: self.float_turn,
            hulls: self.hulls.clone(),
            adrift: self.adrift.clone(),
            ties: self.joints.clone(),
            apart: self.apart.clone(),
            joined: self.joined.clone(),
            men: self.men.clone(),
            limbs: self.limbs.clone(),
            others: self.others,
            carts: self.carts.clone(),
            ruins: self.ruins.clone(),
            heaps: self.heaps.clone(),
            flesh: self.flesh.clone(),
            shaken: self.shaken.clone(),
            stirred: self.stirred.clone(),
            heard: self.heard.clone(),
            moved: self.moved.clone(),
            rolled: self.rolled.clone(),
            span: self.span,
            gravity: self.rules.gravity,
            told: self.told,
        }
    }
    /// Zurück zu einem gemerkten Stand. Er bleibt erhalten und lässt sich mehrmals holen
    pub fn go_back(&mut self, k: &Kept) {
        let (k, w) = (k.clone(), &mut self.w);
        let mut h = k.heavy;
        std::mem::swap(&mut w.islands, &mut h.islands);
        std::mem::swap(&mut w.broad_phase, &mut h.broad);
        std::mem::swap(&mut w.narrow_phase, &mut h.narrow);
        std::mem::swap(&mut w.bodies, &mut h.all);
        std::mem::swap(&mut w.colliders, &mut h.shapes);
        w.soft_bodies = k.soft;
        (w.impulse_joints, w.multibody_joints) = (k.joints, k.chains);
        (self.bodies, self.fixed, self.soil, self.hulls) = (k.bodies, k.fixed, k.soil, k.hulls);
        (self.adrift, self.joints, self.apart, self.carts) = (k.adrift, k.ties, k.apart, k.carts);
        (self.joined, self.float_turn) = (k.joined, k.float_turn);
        (self.men, self.limbs, self.others) = (k.men, k.limbs, k.others);
        (self.ruins, self.heaps, self.soil_most) = (k.ruins, k.heaps, k.soil_most);
        (self.flesh, self.heard) = (k.flesh, k.heard);
        (self.moved, self.rolled, self.span) = (k.moved, k.rolled, k.span);
        (self.rules.gravity, self.shaken, self.stirred) = (k.gravity, k.shaken, k.stirred);
        self.dozing.clear();
        // Was der Löser und die Suche nach schnellen Körpern sich gemerkt haben, gehört zu dem, was nun nie geschah
        let pool = w.thread_pool();
        w.physics_pipeline = PhysicsPipeline::new();
        w.set_thread_pool(pool);
        w.ccd_solver = CCDSolver::new();
        self.untell(k.told);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        phys::{joint::End, tests::boxed},
        scene::{ColliderDesc, JointDesc},
    };
    use glam::Quat;
    fn places(p: &Phys) -> Vec<[u32; 13]> {
        let all = p.bodies.values().map(|h| {
            let b = &p.w.bodies[*h];
            let (t, r, v, w) = (b.translation(), b.rotation(), b.linvel(), b.angvel());
            [t.x, t.y, t.z, r.x, r.y, r.z, r.w, v.x, v.y, v.z, w.x, w.y, w.z].map(f32::to_bits)
        });
        all.collect()
    }
    fn run(p: &mut Phys, n: usize) {
        (0..n).for_each(|_| p.step(1.0 / 60.0, |_, _, _| {}));
    }
    #[test]
    fn the_same_steps_from_a_kept_state_give_the_same_bits() {
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::NEG_Y, Vec3::new(20.0, 1.0, 20.0));
        let d = ColliderDesc { shape: "box".into(), size: vec![0.2, 0.25, 0.3], ..Default::default() };
        for i in 0..60u32 {
            let at = Vec3::new((i % 4) as f32 * 0.5, 0.4 + (i / 4) as f32 * 0.6, (i % 3) as f32 * 0.35);
            p.dynamic(10 + i, &d, "", at, Quat::from_rotation_y(i as f32), Vec3::ONE, 12.0).unwrap();
        }
        run(&mut p, 40);
        let kept = p.keep();
        run(&mut p, 90);
        let first = places(&p);
        for _ in 0..2 {
            p.go_back(&kept);
            assert!(places(&p) != first);
            run(&mut p, 90);
            assert!(places(&p) == first, "going back changes what happens next");
        }
    }
    #[test]
    fn water_looks_again_where_something_solid_came_back_and_paths_go_back_too() {
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::ZERO, Vec3::ONE);
        boxed(&mut p, 2, Vec3::X * 9.0, Vec3::ONE);
        p.begin_round();
        p.listen();
        boxed(&mut p, 4, Vec3::X * 40.0, Vec3::ONE);
        let kept = p.keep();
        p.remove(1);
        boxed(&mut p, 3, Vec3::X * 20.0, Vec3::ONE);
        assert_eq!(p.take_touched().len(), 3);
        p.touched.clear();
        p.go_back(&kept);
        let told: Vec<u32> = p.take_touched().iter().map(|t| t.0).collect();
        assert_eq!((told, p.touched.len()), (vec![4], 2));
        // Beim nächsten Mal ist seitdem nichts geschehen
        let kept = p.keep();
        p.touched.clear();
        p.go_back(&kept);
        assert!(p.touched.is_empty() && p.take_touched().is_empty());
        assert!(p.rock(1).is_some() && p.rock(3).is_none());
    }
    /// Ketten, die in einen Haufen fallen. Was nach dem Festhalten geschah, darf keine Spur hinterlassen: Dort reißt ein
    /// Gelenk, ein Körper verschwindet und einer kommt dazu
    #[test]
    fn chains_go_on_the_same_whatever_happened_in_between() {
        let mut p = Phys::default();
        p.begin_round();
        boxed(&mut p, 1, Vec3::NEG_Y, Vec3::new(20.0, 1.0, 20.0));
        let d = ColliderDesc { shape: "box".into(), size: vec![0.1, 0.18, 0.1], ..Default::default() };
        let link =
            JointDesc { kind: "ball".into(), at: Vec3::Y * 0.2, to: Some(Vec3::NEG_Y * 0.2), ..Default::default() };
        let mut ties = vec![];
        for chain in 0..12u32 {
            let at = |k: u32| Vec3::new((chain % 4) as f32 * 0.35, 3.0 - k as f32 * 0.4, (chain / 4) as f32 * 0.35);
            for k in 0..6 {
                let id = 10 + chain * 6 + k;
                p.dynamic(id, &d, "", at(k), Quat::IDENTITY, Vec3::ONE, 3.0).unwrap();
                if k > 0 {
                    let (a, b) = (End { id, bone: None }, End { id: id - 1, bone: None });
                    ties.push(p.join(&link, a, (at(k), Quat::IDENTITY), b, (at(k - 1), Quat::IDENTITY)));
                }
            }
        }
        run(&mut p, 50);
        let kept = p.keep();
        run(&mut p, 120);
        let first = places(&p);
        for back in 0..3 {
            p.go_back(&kept);
            if back < 2 {
                p.unjoin(ties[7]);
                p.remove(20);
                p.dynamic(500, &d, "", Vec3::new(0.4, 4.0, 0.3), Quat::IDENTITY, Vec3::ONE, 9.0).unwrap();
                run(&mut p, 5 + back * 40);
                p.go_back(&kept);
            }
            run(&mut p, 120);
            assert!(places(&p) == first, "round {back}: going back changes what happens next");
        }
    }
}
