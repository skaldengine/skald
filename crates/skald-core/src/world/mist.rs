use super::{Entity, World, things::MISTY};
use crate::scene::{EntityDesc, MistDesc};
use anyhow::{Result, ensure};
use glam::Vec3;
use skald_render::MistGpu;

const MOST: usize = 32;
const WHOLE: usize = 24;

impl World {
    pub(super) fn mists(&self, eye: Vec3) -> Vec<MistGpu> {
        let rows = self.places().flat_map(|s| &s.mist).map(MistDesc::gpu);
        let carried = self.entities.of(MISTY).filter(|e| e.is_drawn()).filter_map(carried);
        nearest(rows.chain(carried).collect(), eye)
    }
    pub(crate) fn check_mist(&self, d: &EntityDesc) -> Result<()> {
        ensure!(d.mist.is_none() || !self.is_flat(), "mist belongs to 3D scenes, this one has a [canvas] and is flat");
        Ok(())
    }
}
fn carried(e: &Entity) -> Option<MistGpu> {
    let m = e.mist.as_ref().filter(|m| m.density > 0.0 || m.dust > 0.0)?;
    Some(m.gpu_on(e.pos, e.rot))
}
fn far(m: &MistGpu, eye: Vec3) -> f32 {
    let way = eye - Vec3::from(m.pos);
    let out = [m.x, m.y, m.z].map(|axis| {
        let axis = Vec3::from(axis);
        (axis.dot(way).abs() - 1.0) / axis.length()
    });
    let out = Vec3::from(out);
    out.max(Vec3::ZERO).length() + out.max_element().min(0.0)
}
fn nearest(all: Vec<MistGpu>, eye: Vec3) -> Vec<MistGpu> {
    if all.len() <= MOST {
        return all;
    }
    let mut all: Vec<(f32, MistGpu)> = all.into_iter().map(|m| (far(&m, eye), m)).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (whole, gone) = (all[WHOLE - 1].0, all[MOST].0);
    all.truncate(MOST);
    let faded = |(far, m): (f32, MistGpu)| {
        let k = if far <= whole { 1.0 } else { (gone - far) / (gone - whole) };
        MistGpu { density: m.density * k, dust: m.dust * k, ..m }
    };
    all.into_iter().map(faded).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(n: usize) -> Vec<MistGpu> {
        let one = |k: usize| MistDesc { pos: Vec3::X * 20.0 * k as f32, density: 0.2, dust: 1.0, ..Default::default() };
        (0..n).map(|k| one(k).gpu()).collect()
    }
    fn at(all: &[MistGpu], x: f32) -> f32 {
        all.iter().find(|m| m.pos[0] == x).map_or(0.0, |m| m.density)
    }
    #[test]
    fn up_to_32_stay_as_they_are() {
        let all = nearest(row(32), Vec3::X * 900.0);
        let same = |(k, m): (usize, &MistGpu)| (m.pos[0], m.density, m.dust) == (20.0 * k as f32, 0.2, 1.0);
        assert!(all.len() == 32 && all.iter().enumerate().all(same));
    }
    #[test]
    fn of_more_the_nearest_stay_and_the_last_ones_fade() {
        let all = nearest(row(60), Vec3::X * 1180.0);
        assert!(all.len() == 32 && all.iter().all(|m| m.pos[0] >= 28.0 * 20.0));
        assert_eq!(all.iter().filter(|m| m.density == 0.2 && m.dust == 1.0).count(), 24);
        assert!(at(&all, 28.0 * 20.0) < 0.03, "{}", at(&all, 28.0 * 20.0));
    }
    #[test]
    fn none_jumps_while_the_camera_goes_past() {
        let all = row(60);
        let mut old = nearest(all.clone(), Vec3::ZERO);
        for k in 1..12000 {
            let new = nearest(all.clone(), Vec3::X * 0.1 * k as f32);
            for m in &all {
                let (a, b) = (at(&old, m.pos[0]), at(&new, m.pos[0]));
                assert!((a - b).abs() < 0.2 * 0.02, "{} at {k}: {a} {b}", m.pos[0]);
            }
            old = new;
        }
    }
    #[test]
    fn one_around_the_camera_is_nearer_than_one_beside_it() {
        let wide = MistDesc { pos: Vec3::X * 810.0, size: Vec3::splat(1000.0), density: 0.01, ..Default::default() };
        let all = [row(60), vec![wide.gpu()]].concat();
        assert_eq!(at(&nearest(all, Vec3::ZERO), 810.0), 0.01);
    }
    #[test]
    fn many_at_one_place_do_not_all_vanish() {
        let all = nearest(vec![MistDesc::default().gpu(); 50], Vec3::ZERO);
        assert!(all.len() == 32 && all.iter().all(|m| m.density == 0.15));
    }
}
