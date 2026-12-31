use super::World;
use glam::{Mat3, Vec3};
use skald_render::{Camera, Part};

pub const MOST: usize = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Layout {
    #[default]
    Auto,
    Columns,
    Rows,
}
impl Layout {
    pub const NAMES: [&str; 3] = ["auto", "columns", "rows"];
    pub fn of(n: &str) -> Option<Self> {
        [Self::Auto, Self::Columns, Self::Rows].into_iter().zip(Self::NAMES).find(|l| l.1 == n).map(|l| l.0)
    }
    pub fn rects(self, n: usize) -> Vec<[f32; 4]> {
        let row = |y: f32, h: f32, k: usize| (0..k).map(move |i| [i as f32 / k as f32, y, 1.0 / k as f32, h]);
        match (self, n) {
            (_, 0 | 1) => vec![[0.0, 0.0, 1.0, 1.0]],
            (Self::Columns, n) | (Self::Auto, n @ 2) => row(0.0, 1.0, n).collect(),
            (Self::Rows, n) => (0..n).map(|i| [0.0, i as f32 / n as f32, 1.0, 1.0 / n as f32]).collect(),
            (Self::Auto, n) => row(0.0, 0.5, n / 2).chain(row(0.5, 0.5, n.div_ceil(2))).collect(),
        }
    }
}
#[derive(Clone, Default)]
pub struct Panes {
    pub more: Vec<(Camera, bool)>,
    pub layout: Layout,
    pub gap: f32,
    pub unseen: Vec<(u32, u8)>,
    pub sheer: Vec<(u32, usize, f32)>,
    pub mirror: Option<[f32; 4]>,
    pub now: usize,
    pub shake: [f32; MOST],
    pub guests: Vec<Vec3>,
    pub follows: bool,
}
impl Panes {
    pub fn count(&self) -> usize {
        self.more.len() + 1
    }
    pub fn hide(&mut self, id: u32, view: usize, on: bool) {
        let bit = 1u8 << view;
        let k = self.unseen.iter().position(|u| u.0 == id).unwrap_or_else(|| {
            self.unseen.push((id, 0));
            self.unseen.len() - 1
        });
        let u = &mut self.unseen[k].1;
        *u = if on { *u | bit } else { *u & !bit };
        self.unseen.retain(|u| u.1 != 0);
    }
    pub fn fade(&mut self, id: u32, view: usize, share: f32) {
        self.hide(id, view, share >= 1.0);
        self.sheer.retain(|s| (s.0, s.1) != (id, view));
        if share > 0.0 && share < 1.0 {
            self.sheer.push((id, view, share));
        }
    }
    pub(crate) fn forget(&mut self, gone: impl Fn(u32) -> bool) {
        self.unseen.retain(|u| !gone(u.0));
        self.sheer.retain(|s| !gone(s.0));
    }
}
pub(crate) struct Veil {
    away: Vec<u32>,
    sheer: Vec<(u32, f32)>,
}
impl Veil {
    pub fn hides(&self, id: u32) -> bool {
        self.away.binary_search(&id).is_ok()
    }
    pub fn share(&self, id: u32) -> f32 {
        self.sheer.binary_search_by_key(&id, |s| s.0).map_or(0.0, |k| self.sheer[k].1)
    }
    pub fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.away.iter().copied().chain(self.sheer.iter().map(|s| s.0))
    }
}
impl World {
    pub(crate) fn hidden_here(&self) -> Vec<u32> {
        let mut all = vec![];
        for (id, _) in self.panes.unseen.iter().filter(|u| u.1 >> self.panes.now & 1 == 1) {
            all.extend(self.with_parts(*id));
        }
        for v in self.garage.iter().flat_map(|g| g.cars.values()).filter(|_| self.panes.count() > 1) {
            let own = v.cabin.unseen_from(self.panes.now, v.make.desc.cabin.clear);
            all.extend(own.flat_map(|t| self.tree.stretch(t)));
        }
        all.sort_unstable();
        all.dedup();
        all
    }
    pub fn leaves_out(&self) -> bool {
        let faded = self.panes.sheer.iter().any(|s| s.1 == self.panes.now);
        faded || !self.hidden_here().is_empty() || self.entities.iter().any(|e| e.unseen)
    }
    pub(crate) fn veil_here(&self) -> Veil {
        let mut sheer = vec![];
        for (id, _, share) in self.panes.sheer.iter().filter(|s| s.1 == self.panes.now) {
            sheer.extend(self.with_parts(*id).into_iter().map(|one| (one, *share)));
        }
        sheer.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
        sheer.dedup_by_key(|s| s.0);
        Veil { away: self.hidden_here(), sheer }
    }
    fn with_parts(&self, id: u32) -> Vec<u32> {
        let mut all = vec![];
        for one in self.tree.stretch(id) {
            all.push(one);
            let parts = self.car(one).into_iter().flat_map(|v| v.things());
            all.extend(parts.flat_map(|t| self.tree.stretch(t)));
        }
        all
    }
    pub fn split(&mut self, n: usize, layout: Layout, gap: f32) {
        let (cam, mirror) = (self.cam, self.panes.mirror.take());
        let seen = mirror.and_then(|_| self.panes.more.pop());
        self.panes.more.resize_with(n.clamp(1, MOST) - 1, || (cam, true));
        if let Some(c) = seen.filter(|_| n < MOST) {
            self.panes.more.push(c);
            self.panes.mirror = mirror;
        }
        (self.panes.layout, self.panes.gap) = (layout, gap);
        self.match_eyes();
    }
    pub fn cam_of(&mut self, k: usize) -> Option<&mut Camera> {
        if k == 0 { Some(&mut self.cam) } else { self.panes.more.get_mut(k - 1).map(|m| &mut m.0) }
    }
    pub(crate) fn eye_of(&self, k: usize) -> &Camera {
        let first = || self.panes.now.checked_sub(1).map_or(&self.cam, |n| &self.panes.more[n].0);
        if k == self.panes.now {
            return &self.cam;
        }
        k.checked_sub(1).and_then(|k| self.panes.more.get(k)).map_or_else(first, |m| &m.0)
    }
    pub fn shake_view(&mut self, k: usize, a: f32) {
        if self.panes.more.is_empty() {
            return self.shake(a);
        }
        if let Some(s) = self.panes.shake.get_mut(k) {
            *s = (*s + a).min(1.4);
        }
    }
    pub(crate) fn calm(&mut self, secs: f32) {
        for s in self.panes.shake.iter_mut().chain([&mut self.shake]) {
            *s = (*s - secs * 1.9).max(0.0);
        }
    }
    pub fn cut_view(&mut self, k: usize) {
        match k {
            0 => self.cut = true,
            k => self.panes.more.get_mut(k - 1).into_iter().for_each(|m| m.1 = true),
        }
    }
    pub fn cut_all(&mut self, on: bool) {
        self.cut = on;
        self.panes.more.iter_mut().for_each(|m| m.1 = on);
    }
    pub fn look_through(&mut self, k: usize) {
        if let Some(m) = k.checked_sub(1).and_then(|k| self.panes.more.get_mut(k)) {
            std::mem::swap(&mut self.cam, &mut m.0);
            std::mem::swap(&mut self.cut, &mut m.1);
            self.panes.now = if self.panes.now == k { 0 } else { k };
        }
        if let Some(p) = &mut self.flat {
            let p = &mut **p;
            k.checked_sub(1).and_then(|k| p.others.get_mut(k)).into_iter().for_each(|o| std::mem::swap(&mut p.eye, o));
        }
    }
    pub fn pane(&self, k: usize) -> [f32; 4] {
        let r = self.panes.rects().get(k).copied().unwrap_or([0.0, 0.0, 1.0, 1.0]);
        [r[0] * self.ui.width, r[1] * 1080.0, r[2].abs() * self.ui.width, r[3] * 1080.0]
    }
    pub fn pane_size(&self, k: usize, out: [u32; 2]) -> [u32; 2] {
        self.panes.rects().get(k).map_or(out, |r| Part::new(*r, out, false).size)
    }
    pub fn pane_at(&self, x: f32, y: f32) -> usize {
        let on = |k: &usize| {
            let [l, t, w, h] = self.pane(*k);
            x >= l && y >= t && x <= l + w && y <= t + h
        };
        (0..self.panes.shown()).find(on).unwrap_or(0)
    }
    pub(crate) fn pane_lines(&mut self) {
        let g = self.panes.gap;
        if self.panes.more.is_empty() || g <= 0.0 {
            return;
        }
        for k in 0..self.panes.shown() {
            let [x, y, w, h] = self.pane(k);
            if x > 1.0 {
                self.ui.rect(x - g * 0.5, y, g, h, [0.0, 0.0, 0.0, 1.0], 0.0, 0.0);
            }
            if y > 1.0 {
                self.ui.rect(x, y - g * 0.5, w, g, [0.0, 0.0, 0.0, 1.0], 0.0, 0.0);
            }
        }
    }
    pub fn pane_fov(&self, k: usize, fov: f32) -> f32 {
        if self.panes.shown() < 2 || self.panes.is_mirror(k) {
            return fov;
        }
        let r = self.pane(k);
        let own = (self.ui.width / 1080.0) / (r[2] / r[3].max(1.0));
        ((fov.to_radians() * 0.5).tan() * own.sqrt().clamp(0.7, 1.4)).atan().to_degrees() * 2.0
    }
    pub(crate) fn cameras(&self) -> impl Iterator<Item = &Camera> {
        std::iter::once(&self.cam).chain(self.panes.more.iter().map(|m| &m.0))
    }
    pub fn eye_near(&self, p: Vec3) -> Vec3 {
        let more = self.panes.more.iter().map(|m| m.0.pos);
        more.fold(self.cam.pos, |a, b| if b.distance_squared(p) < a.distance_squared(p) { b } else { a })
    }
    pub(crate) fn onlooker(&self, p: Vec3) -> Vec3 {
        let near = |a: Vec3, b: &Vec3| if b.distance_squared(p) < a.distance_squared(p) { *b } else { a };
        self.panes.guests.iter().fold(self.eye_near(p), near)
    }
    pub(crate) fn onlookers(&self) -> impl Iterator<Item = Vec3> + '_ {
        let on = !self.blind || self.seen;
        let own = self.cameras().filter(move |_| on).map(|c| c.pos);
        own.chain(self.panes.guests.iter().copied())
    }
    pub(crate) fn other_ears(&self) -> impl Iterator<Item = (Vec3, Mat3)> + '_ {
        let head = |c: &Camera| {
            let back = (c.pos - c.target).normalize_or(Vec3::Z);
            let right = Vec3::Y.cross(back).normalize_or(Vec3::X);
            Mat3::from_cols(right, back.cross(right), back)
        };
        self.panes.more[..self.panes.shown() - 1]
            .iter()
            .map(move |m| (m.0.pos, head(&self.cam) * head(&m.0).transpose()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Assets, scene::SceneDesc};
    #[test]
    fn pictures_fill_the_screen() {
        for l in [Layout::Auto, Layout::Columns, Layout::Rows] {
            for n in 1..=MOST {
                let r = l.rects(n);
                assert_eq!(r.len(), n);
                assert!((r.iter().map(|r| r[2] * r[3]).sum::<f32>() - 1.0).abs() < 1e-5, "{l:?} {n}");
            }
        }
        assert_eq!(Layout::Auto.rects(3)[0], [0.0, 0.0, 1.0, 0.5]);
    }
    #[test]
    fn every_eye_is_found_while_another_one_looks() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        w.split(3, Layout::Auto, 0.0);
        for k in 0..3 {
            w.cam_of(k).unwrap().pos = Vec3::X * k as f32;
        }
        let all = |w: &World| [0, 1, 2].map(|k| w.eye_of(k).pos.x);
        assert_eq!(all(&w), [0.0, 1.0, 2.0]);
        w.look_through(2);
        assert_eq!(all(&w), [0.0, 1.0, 2.0]);
        w.look_through(2);
        assert_eq!(all(&w), [0.0, 1.0, 2.0]);
    }
}
