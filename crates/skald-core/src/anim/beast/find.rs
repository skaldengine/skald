use anyhow::{Context, Result, ensure};
use glam::Vec3;

#[derive(Clone, Copy)]
pub struct Tree<'a> {
    pub names: &'a [String],
    pub parent: &'a [i32],
    pub bind: &'a [Vec3],
}
#[derive(Clone, Debug, PartialEq)]
pub struct FoundLeg {
    pub girdle: Option<usize>,
    pub bones: Vec<usize>,
}
#[derive(Clone, Debug, Default)]
pub struct Found {
    pub legs: Vec<FoundLeg>,
    pub spine: Vec<usize>,
    pub neck: Vec<usize>,
    pub head: Option<usize>,
    pub jaw: Option<usize>,
    pub ears: Vec<usize>,
    pub tail: Vec<usize>,
    pub spared: bool,
}

pub(super) fn says(name: &str, words: &[&str]) -> bool {
    let n = name.to_lowercase();
    words.iter().any(|w| n.contains(w))
}

impl Tree<'_> {
    pub fn len(&self) -> usize {
        self.bind.len()
    }
    pub fn up(&self, b: usize) -> Vec<usize> {
        let mut v = vec![b];
        while let Some(p) = self.parent[*v.last().unwrap()].try_into().ok().filter(|p: &usize| *p < self.len()) {
            v.push(p);
        }
        v
    }
    pub fn below(&self, b: usize, top: usize) -> bool {
        self.up(b).contains(&top)
    }
    pub fn kids(&self, b: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.len()).filter(move |k| self.parent[*k] == b as i32)
    }
    pub fn path(&self, a: usize, b: usize) -> Option<Vec<usize>> {
        let (ua, ub) = (self.up(a), self.up(b));
        let top = *ua.iter().find(|x| ub.contains(x))?;
        let mut v: Vec<usize> = ua.iter().copied().take_while(|x| *x != top).collect();
        v.push(top);
        v.extend(ub.iter().rev().skip_while(|x| **x != top).skip(1));
        Some(v)
    }
    fn named(&self, words: &[&str], not: &[&str]) -> Option<usize> {
        (0..self.len()).find(|b| says(&self.names[*b], words) && !says(&self.names[*b], not))
    }
    fn branch(&self, b: usize) -> Vec<usize> {
        let mut v = vec![b];
        let deep = |k: &usize| (0..self.len()).filter(|c| self.below(*c, *k)).count();
        while let Some(k) = self.kids(*v.last().unwrap()).max_by_key(deep) {
            v.push(k);
        }
        v
    }

    pub fn find(&self, enough: usize) -> Result<Found> {
        let (mut legs, spared) = self.legs(enough);
        ensure!(
            legs.len() >= 2,
            "no legs found: at least two limbs with 2 or 3 bones and a foot near y = 0 are needed. Name them in \
             [beast] legs = [{{ bones = [\"thigh\", \"shin\", \"foot\"] }}, …]. Bones: {:?}",
            self.names
        );
        let z = |l: &FoundLeg| self.bind[l.bones[0]].z;
        let x = |l: &FoundLeg| self.bind[*l.bones.last().unwrap()].x;
        legs.sort_by(|a, b| z(a).total_cmp(&z(b)));
        for pair in legs.chunks_mut(2) {
            pair.sort_by(|a, b| x(a).total_cmp(&x(b)));
        }
        let hold = |l: &FoundLeg| self.parent[l.girdle.unwrap_or(l.bones[0])] as usize;
        let (front, rear) = (hold(&legs[0]), hold(legs.last().unwrap()));
        let mut spine = self.path(rear, front).context("the legs do not hang on one spine")?;
        let mut taken: Vec<usize> = spine.clone();
        taken.extend(legs.iter().flat_map(|l| l.bones.iter().chain(&l.girdle)));

        let free = |b: &usize| !taken.iter().any(|t| self.below(*b, *t) && !spine.contains(t)) && !taken.contains(b);
        let head = self.named(&["head", "skull"], &["headband", "end", "top"]).filter(free).or_else(|| {
            let ahead = |b: &usize| -self.bind[*b].z + self.bind[*b].y;
            let far = (0..self.len()).filter(free).max_by(|a, b| ahead(a).total_cmp(&ahead(b)))?;
            let hold = Some(self.parent[far].max(0) as usize).filter(|h| free(h) && self.kids(*h).count() > 1);
            (self.bind[far].z < self.bind[front].z).then_some(hold.unwrap_or(far))
        });
        let mut neck = head.and_then(|h| self.path(*spine.last().unwrap(), h)).map_or(vec![], |p| {
            p.into_iter().filter(|b| !spine.contains(b) && Some(*b) != head).collect::<Vec<usize>>()
        });
        let tail = self.named(&["tail"], &["hair"]).filter(free).or_else(|| {
            let back = |b: &usize| self.bind[*b].z;
            let mut roots = (0..self.len()).filter(free).filter(|b| spine.contains(&(self.parent[*b].max(0) as usize)));
            roots.find(|b| self.branch(*b).len() > 2 && back(self.branch(*b).last().unwrap()) > self.bind[rear].z)
        });
        if spine.len() == 1 && neck.len() > 1 {
            let long = neck.iter().position(|b| says(&self.names[*b], &["neck"])).unwrap_or(neck.len() / 2);
            spine.extend(neck.drain(..long.max(1)));
        }
        let of_head = |words: &[&str]| -> Vec<usize> {
            let list = (0..self.len()).filter(|b| head.is_some_and(|h| h != *b && self.below(*b, h)));
            list.filter(|b| says(&self.names[*b], words)).collect()
        };
        let ears = of_head(&["ear"]);
        let ears = ears.iter().copied().filter(|e| !ears.contains(&(self.parent[*e].max(0) as usize))).collect();
        Ok(Found {
            tail: tail.map_or(vec![], |t| self.branch(t)),
            jaw: of_head(&["jaw", "mandib"]).first().copied(),
            ears,
            legs,
            spine,
            neck,
            head,
            spared,
        })
    }
}
