use crate::Instance;
use skald_work::{each, gather};
use std::{
    collections::{BTreeMap, HashSet},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
};

#[derive(Default)]
pub(crate) struct Once {
    last: Option<(u32, usize)>,
    all: HashSet<(u32, usize)>,
}
impl Once {
    pub fn is_new(&mut self, mesh: u32, paint: &Arc<BTreeMap<String, String>>) -> bool {
        let who = (mesh, Arc::as_ptr(paint) as usize);
        if self.last == Some(who) {
            return false;
        }
        self.last = Some(who);
        self.all.insert(who)
    }
}

const GRAIN: usize = 1024;

pub(crate) fn any(things: &[Instance], on: impl Fn(&Instance) -> bool + Sync) -> bool {
    let found = AtomicBool::new(false);
    each(things.len().div_ceil(GRAIN), 1, |k| {
        if !found.load(Relaxed) && things[k * GRAIN..].iter().take(GRAIN).any(&on) {
            found.store(true, Relaxed);
        }
    });
    found.into_inner()
}
pub(crate) fn painted(things: &[Instance]) -> Vec<&Instance> {
    gather(things.len(), GRAIN, |r, out| {
        let mut last = None;
        for i in &things[r] {
            let who = i.paint.as_ref().map(|p| (i.mesh, Arc::as_ptr(p) as usize));
            if who.is_some() && last != who {
                last = who;
                out.push(i);
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_same_look_is_new_only_once() {
        let (a, b) = (Arc::new(BTreeMap::new()), Arc::new(BTreeMap::new()));
        let mut o = Once::default();
        let all = [(1, &a), (1, &a), (2, &a), (1, &b), (1, &a), (1, &b)];
        assert_eq!(all.map(|(m, p)| o.is_new(m, p)), [true, false, true, true, false, false]);
    }
    #[test]
    fn a_row_of_equally_painted_things_is_one_look() {
        let (a, b) = (Some(Arc::new(BTreeMap::new())), Some(Arc::new(BTreeMap::new())));
        let of = |(id, mesh, paint): (u32, u32, &Option<_>)| Instance {
            id,
            paint: paint.clone(),
            ..Instance::new(mesh, glam::Mat4::IDENTITY)
        };
        let all = [(1, 4, &None), (2, 4, &None), (3, 4, &a), (4, 4, &a), (5, 4, &b), (6, 5, &b), (7, 4, &None)].map(of);
        assert_eq!(painted(&all).iter().map(|i| i.id).collect::<Vec<_>>(), [3, 5, 6]);
        let many: Vec<_> = (0..5000).map(|k| of((k, k, if k > 4000 { &a } else { &None }))).collect();
        assert_eq!(painted(&many).iter().map(|i| i.id).collect::<Vec<_>>(), (4001..5000).collect::<Vec<_>>());
    }
    #[test]
    fn one_among_many_is_found_wherever_it_is() {
        let mut many: Vec<_> = (0..5000).map(|k| Instance::new(k, glam::Mat4::IDENTITY)).collect();
        for k in [0, 1023, 1024, 4999] {
            assert!(any(&many, |i| i.mesh == k) && !any(&many[..k as usize], |i| i.mesh == k));
        }
        many.clear();
        assert!(!any(&many, |_| true));
    }
}
