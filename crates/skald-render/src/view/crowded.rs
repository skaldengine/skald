use super::{I_HELD, I_TERRAIN, Instance, MAX_INST, Still, View};
use glam::Vec3;

pub fn nearest(all: &mut Vec<Instance>, eye: Vec3, most: usize) -> Option<Vec<u32>> {
    if all.len() <= most {
        return None;
    }
    let away = |i: &Instance| {
        if i.flags & (I_TERRAIN | I_HELD) != 0 {
            return 0.0;
        }
        i.spot(eye).map_or(i.xform.w_axis.truncate(), |s| s.0).distance_squared(eye)
    };
    let before = |a: &(f32, u32), b: &(f32, u32)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
    let far: Vec<(f32, u32)> = all.iter().map(away).zip(0..).collect();
    let limit = *far.clone().select_nth_unstable_by(most, before).1;
    let mut rows = vec![0; far.len()];
    let kept = far.iter().filter(|d| before(d, &limit).is_lt());
    kept.zip(1..).for_each(|(d, row)| rows[d.1 as usize] = row);
    let mut row = rows.iter();
    all.retain(|_| row.next().is_some_and(|r| *r > 0));
    Some(rows)
}

impl View {
    pub(crate) fn lay(&mut self, ground: Vec<Instance>) {
        let (had, most) = (self.instances.len(), (MAX_INST as usize).saturating_sub(ground.len()));
        if let Some(rows) = nearest(&mut self.instances, self.cam.pos, most) {
            self.left_out += (had - self.instances.len()) as u32;
            self.still = Still::default();
            self.effects.batches.retain_mut(|b| {
                let bound = b.thing > 0;
                if bound {
                    b.thing = rows.get(b.thing as usize - 1).copied().unwrap_or(0);
                }
                !bound || b.thing > 0
            });
        }
        self.instances.extend(ground);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EffectBatch, view::I_LAND};
    use bytemuck::Zeroable;
    use glam::Mat4;

    fn thing(id: u32, x: f32) -> Instance {
        Instance { id, ..Instance::new(0, Mat4::from_translation(Vec3::X * x)) }
    }
    fn tile() -> Instance {
        Instance { flags: I_TERRAIN | I_LAND, ..Instance::new(1, Mat4::from_translation(Vec3::X * 1e4)) }
    }
    #[test]
    fn the_ground_has_its_place_among_too_many_things() {
        let count = MAX_INST;
        let mut v = View { instances: (0..count).map(|k| thing(k, (count - k) as f32)).collect(), ..View::default() };
        let on = |thing| EffectBatch { thing, count: 5, ..Zeroable::zeroed() };
        v.effects.batches = vec![on(0), on(1), on(count)];
        v.lay(vec![tile(); 900]);
        let drawn = crate::frame::things(&v);
        assert_eq!(v.instances.len(), MAX_INST as usize);
        assert_eq!(drawn.iter().filter(|i| i.flags & I_LAND != 0).count(), 900);
        assert!(drawn.iter().all(|i| i.id >= 900 || i.flags & I_LAND != 0), "the farthest things make room");
        assert_eq!(v.left_out, 900);
        let bound: Vec<u32> = v.effects.batches.iter().map(|b| b.thing).collect();
        assert_eq!(bound, [0, count - 900], "an effect stays on its thing or goes with it");
        assert_eq!(drawn[bound[1] as usize - 1].id, count - 1);
    }
    #[test]
    fn few_things_all_stay() {
        let mut v = View { instances: vec![thing(1, 5e4)], ..View::default() };
        v.lay(vec![tile(); 3]);
        assert_eq!((v.instances.len(), v.left_out), (4, 0));
    }
    #[test]
    fn a_figure_counts_where_it_stands() {
        let eye = Vec3::X * 5000.0;
        let hero = Instance { origin: Some((eye, 1.0)), skinned: Some(0), ..thing(9, 0.0) };
        let mut all = vec![thing(1, 4000.0), hero, thing(2, 4990.0)];
        assert_eq!(nearest(&mut all, eye, 2), Some(vec![0, 1, 2]));
        assert_eq!(all.iter().map(|i| i.id).collect::<Vec<_>>(), [9, 2]);
    }
    #[test]
    fn things_at_the_same_distance_do_not_go_together() {
        let mut all = vec![thing(1, 3.0); 10];
        nearest(&mut all, Vec3::ZERO, 7);
        assert_eq!(all.len(), 7);
    }
}
