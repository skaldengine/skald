use super::find::{FoundLeg, Tree, says};
use std::cmp::Reverse;

const SHARES: [f32; 3] = [0.2, 0.15, 0.10];
const HELPERS: [&str; 7] = ["help", "twist", "roll", "corr", "musc", "jiggle", "driver"];

impl Tree<'_> {
    pub(super) fn legs(&self, enough: usize) -> (Vec<FoundLeg>, bool) {
        let sets = SHARES.map(|s| self.feet(s));
        let on = |feet: &[usize]| -> Vec<FoundLeg> { feet.iter().filter_map(|f| self.leg(*f, feet)).collect() };
        let plain = on(sets.iter().max_by_key(|f| f.len()).unwrap());
        if plain.len() >= enough {
            return (plain, false);
        }
        let bare = sets.iter().map(|f| on(&self.without_helpers(f))).max_by_key(Vec::len).unwrap();
        if bare.len() > plain.len() { (bare, true) } else { (plain, false) }
    }
    fn top(&self) -> f32 {
        self.bind.iter().map(|p| p.y).fold(0.0, f32::max)
    }
    fn feet(&self, share: f32) -> Vec<usize> {
        let most = self.top() * share;
        let low = |b: usize| (0..self.len()).all(|k| !self.below(k, b) || self.bind[k].y < most);
        let ends = (0..self.len()).filter(|b| low(*b) && self.parent[*b] >= 0 && !low(self.parent[*b] as usize));
        ends.filter(|b| !self.up(*b).iter().any(|k| says(&self.names[*k], &["tail"]))).collect()
    }
    fn leg(&self, foot: usize, feet: &[usize]) -> Option<FoundLeg> {
        let shared = |b: &usize| feet.iter().any(|f| *f != foot && self.below(*f, *b));
        let mut bones: Vec<usize> = self.up(foot).into_iter().take_while(|b| !shared(b)).collect();
        bones.reverse();
        let shoulder = |b: usize| says(&self.names[b], &["scap", "clav", "shoulder", "girdle", "collar"]);
        let girdle = (bones.len() > 4 || (bones.len() == 4 && shoulder(bones[0]))).then(|| bones.remove(0));
        (3..=4).contains(&bones.len()).then_some(FoundLeg { girdle, bones })
    }
    fn without_helpers(&self, feet: &[usize]) -> Vec<usize> {
        let under = |b: usize| feet.iter().copied().filter(move |f| self.below(*f, b));
        let main = |f: &usize| {
            let limb = self.up(*f).into_iter().skip(1).filter(|b| self.on_one_side(*b, feet)).last();
            limb.is_none_or(|b| under(b).max_by_key(|f| self.weight(*f)) == Some(*f))
        };
        feet.iter().copied().filter(main).collect()
    }
    fn on_one_side(&self, b: usize, feet: &[usize]) -> bool {
        let (top, deep) = (self.top(), self.up(b).len());
        let twin = |k: usize| {
            let d = (self.bind[k] - self.bind[b]).abs();
            d.x > 0.02 * top && d.y.max(d.z) < 0.03 * top && self.up(k).len() == deep
        };
        (0..self.len()).any(|k| twin(k) && feet.iter().any(|f| self.below(*f, k)))
    }
    fn weight(&self, foot: usize) -> (usize, bool, i32, Reverse<usize>) {
        let deep = (0..self.len()).filter(|k| self.below(*k, foot)).map(|k| self.up(k).len()).max().unwrap_or(0);
        let long = self.bind[foot].distance(self.bind[self.parent[foot] as usize]);
        (deep, !says(&self.names[foot], &HELPERS), (long / (0.1 * self.top())) as i32, Reverse(foot))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        find::{FoundLeg, Tree},
        tests::{List, bird, four},
    };
    use glam::Vec3;
    fn legs(v: &List, enough: usize) -> (Vec<FoundLeg>, bool) {
        let names: Vec<String> = v.iter().map(|b| b.0.clone()).collect();
        let (parent, bind): (Vec<i32>, Vec<Vec3>) = v.iter().map(|b| (b.1, b.2)).unzip();
        Tree { names: &names, parent: &parent, bind: &bind }.legs(enough)
    }
    fn with(mut v: List, all: &[(&str, [f32; 3])]) -> List {
        for (s, x) in [("l", -1.0), ("r", 1.0)] {
            for (k, (up, at)) in all.iter().enumerate() {
                let p = v.iter().position(|b| b.0 == *up || b.0 == format!("{up}_{s}")).unwrap();
                v.push((format!("extra{k}_{s}"), p as i32, Vec3::new(at[0] * x, at[1], at[2])));
            }
        }
        v
    }
    #[test]
    fn bones_beside_a_foot_are_no_legs() {
        let (plain, spared) = legs(&four(1.0), 4);
        assert!(plain.len() == 4 && !spared);
        let more = [("radius", [0.12, 0.04, -0.46]), ("ribs", [0.12, 0.06, -0.4]), ("tibia", [0.11, 0.03, 0.5])];
        assert_eq!(legs(&with(four(1.0), &more), 4), (plain, true));
        let (plain, _) = legs(&bird(), 2);
        let bird = with(bird(), &[("shin", [0.1, 0.02, 0.0])]);
        assert_eq!(legs(&bird, 2), (plain, true));
    }
}
