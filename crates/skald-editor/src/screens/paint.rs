use super::shapes::{self, Ink};
use glam::{Mat3, Vec2, Vec3};
use rayon::prelude::*;
use skald_render::{UiFrame, UiItem};

#[derive(Clone, Copy)]
pub struct Leaf<'a> {
    pub px: &'a [u8],
    pub offsets: &'a [u64],
    pub size: [u32; 2],
    pub bytes: usize,
}
impl Leaf<'_> {
    pub fn at<const N: usize>(&self, uv: Vec2, level: usize) -> [f32; N] {
        let from = self.offsets.get(level).map_or(0, |o| *o as usize);
        let [w, h] = self.size.map(|s| (s >> level).max(1));
        let (x, y) = ((uv.x * w as f32 - 0.5).max(0.0), (uv.y * h as f32 - 0.5).max(0.0));
        let (i, j, p, q) = (x as u32, y as u32, x.fract(), y.fract());
        let of = |x: u32, y: u32| from + (y.min(h - 1) as usize * w as usize + x.min(w - 1) as usize) * self.bytes;
        let corners = [
            (of(i, j), (1.0 - p) * (1.0 - q)),
            (of(i + 1, j), p * (1.0 - q)),
            (of(i, j + 1), (1.0 - p) * q),
            (of(i + 1, j + 1), p * q),
        ];
        let one = |o: usize| self.px.get(o).map_or(0.0, |v| f32::from(*v) / 255.0);
        corners.iter().fold([0.0; N], |s, (o, k)| std::array::from_fn(|c| s[c] + one(o + c) * k))
    }
    fn level(&self, step: Vec2) -> usize {
        let texels = (step * Vec2::new(self.size[0] as f32, self.size[1] as f32)).abs().max_element();
        let level = texels.max(1.0).log2().round() as usize;
        level.min(self.offsets.len().saturating_sub(1))
    }
}

pub struct Paper<'a> {
    pub from: [i32; 2],
    pub size: [u32; 2],
    pub items: &'a [UiItem],
    pub frames: &'a [UiFrame],
    pub sheets: Vec<Leaf<'a>>,
    pub letters: Option<Leaf<'a>>,
}
struct Job<'a> {
    item: &'a UiItem,
    back: Mat3,
    clip: Option<[f32; 4]>,
    alpha: f32,
    span: [usize; 4],
    ink: Ink<'a>,
}
impl<'a> Paper<'a> {
    fn job(&self, item: &'a UiItem) -> Option<Job<'a>> {
        let [x, y, w, h] = item.rect;
        let leaf = match item.kind {
            1 => Some(self.letters?),
            4 | 5 => {
                let sheet = self.sheets.get((item.sheet as usize).checked_sub(1)?)?;
                Some(*sheet).filter(|s| s.bytes == if item.kind == 4 { 1 } else { 4 })
            }
            _ => None,
        };
        if matches!(item.kind, 1 | 4 | 5) && leaf.is_none() || item.kind == 8 || w <= 0.0 || h <= 0.0 {
            return None;
        }
        let frame = (item.frame as usize).checked_sub(1).and_then(|f| self.frames.get(f));
        let shift = Mat3::from_translation(-Vec2::new(self.from[0] as f32, self.from[1] as f32));
        let m = shift * frame.map_or(Mat3::IDENTITY, |f| Mat3::from_cols_array_2d(&f.m).transpose());
        let size = m.determinant().abs();
        let alpha = frame.map_or(1.0, |f| f.alpha);
        if size < 1e-9 || !size.is_finite() || alpha <= 0.0 {
            return None;
        }
        let pad = if matches!(item.kind, 1 | 4) { 0.0 } else { item.soft + 1.0 };
        let corners = [(x - pad, y - pad), (x + w + pad, y - pad), (x - pad, y + h + pad), (x + w + pad, y + h + pad)];
        let corners = corners.map(|(x, y)| m.transform_point2(Vec2::new(x, y)));
        let low = corners.iter().copied().fold(Vec2::MAX, Vec2::min).floor();
        let high = corners.iter().copied().fold(Vec2::MIN, Vec2::max).ceil();
        let cut = |v: f32, to: u32| v.clamp(0.0, to as f32) as usize;
        let [wide, tall] = self.size;
        let span = [cut(low.x, wide), cut(low.y, tall), cut(high.x, wide), cut(high.y, tall)];
        if span[0] >= span[2] || span[1] >= span[3] {
            return None;
        }
        let pixel = size.sqrt().recip();
        let uv = Vec2::new(item.uv[2] - item.uv[0], item.uv[3] - item.uv[1]) / Vec2::new(w, h) * pixel;
        let level = leaf.map_or(0, |l| if item.kind == 5 { l.level(uv) } else { 0 });
        let ink = Ink { leaf, level, pixel, step: uv, pad };
        Some(Job { item, back: m.inverse(), clip: frame.map(|f| f.clip), alpha, span, ink })
    }
    pub fn over(&self, back: [f32; 3]) -> Vec<u8> {
        let jobs: Vec<Job> = self.items.iter().filter_map(|i| self.job(i)).collect();
        let wide = self.size[0] as usize;
        let mut out = vec![255; wide * self.size[1] as usize * 4];
        if wide == 0 {
            return out;
        }
        out.par_chunks_exact_mut(wide * 4).enumerate().for_each(|(y, bytes)| {
            let mut row = vec![back; wide];
            for j in jobs.iter().filter(|j| (j.span[1]..j.span[3]).contains(&y)) {
                j.line(y, &mut row);
            }
            for (to, from) in bytes.chunks_exact_mut(4).zip(&row) {
                (0..3).for_each(|c| to[c] = (from[c].clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            }
        });
        out
    }
}
impl Job<'_> {
    fn line(&self, y: usize, row: &mut [[f32; 3]]) {
        let corner = Vec2::new(self.item.rect[0], self.item.rect[1]);
        for (x, to) in row.iter_mut().enumerate().take(self.span[2]).skip(self.span[0]) {
            let at = (self.back * Vec3::new(x as f32 + 0.5, y as f32 + 0.5, 1.0)).truncate();
            let out = |c: [f32; 4]| at.x < c[0] || at.y < c[1] || at.x > c[2] || at.y > c[3];
            if self.clip.is_some_and(out) {
                continue;
            }
            let Some(ink) = shapes::ink(self.item, at - corner, &self.ink) else { continue };
            let under = 1.0 - ink[3] * self.alpha;
            (0..3).for_each(|c| to[c] = to[c] * under + ink[c] * self.alpha);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
    fn item(kind: u32, rect: [f32; 4], color: [f32; 4]) -> UiItem {
        UiItem { kind, rect, color, color2: color, uv: [0.0, 0.0, 1.0, 1.0], ..Default::default() }
    }
    fn paint(items: &[UiItem], frames: &[UiFrame], sheets: Vec<Leaf>, from: [i32; 2]) -> Vec<[u8; 3]> {
        let paper = Paper { from, size: [8, 8], items, frames, sheets, letters: None };
        paper.over([0.0; 3]).chunks_exact(4).map(|p| [p[0], p[1], p[2]]).collect()
    }

    #[test]
    fn a_box_fills_its_place_and_nothing_else() {
        let all = paint(&[item(7, [2.0, 2.0, 4.0, 4.0], RED)], &[], vec![], [0, 0]);
        assert_eq!((all[3 * 8 + 3], all[0], all[7 * 8 + 7]), ([255, 0, 0], [0; 3], [0; 3]));
        let all = paint(&[item(7, [2.0, 2.0, 4.0, 4.0], RED)], &[], vec![], [2, 2]);
        assert_eq!((all[8 + 1], all[6 * 8 + 6]), ([255, 0, 0], [0; 3]));
    }
    #[test]
    fn a_frame_moves_fades_and_cuts() {
        let m = [[1.0, 0.0, 4.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let frame = UiFrame { m, alpha: 0.5, hide: 0.0, pad: 0.0, clip: [0.0, 0.0, 4.0, 2.0] };
        let one = UiItem { frame: 1, ..item(0, [-4.0, -4.0, 16.0, 16.0], RED) };
        let all = paint(&[one], &[frame], vec![], [0, 0]);
        assert_eq!((all[8 + 5], all[8 + 2], all[4 * 8 + 5]), ([128, 0, 0], [0; 3], [0; 3]));
    }
    #[test]
    fn a_picture_is_tinted_and_a_letter_has_an_edge() {
        let px = [255, 255, 255, 255];
        let white = Leaf { px: &px, offsets: &[0], size: [1, 1], bytes: 4 };
        let tinted = UiItem { sheet: 1, ..item(5, [0.0, 0.0, 8.0, 8.0], [0.0, 1.0, 0.0, 1.0]) };
        assert_eq!(paint(&[tinted], &[], vec![white], [0, 0])[4 * 8 + 4], [0, 255, 0]);
        let px = [255, 255, 0, 0];
        let half = Leaf { px: &px, offsets: &[0], size: [4, 1], bytes: 1 };
        let letter = UiItem { sheet: 1, ..item(4, [0.0, 0.0, 8.0, 8.0], RED) };
        let all = paint(&[letter], &[], vec![half], [0, 0]);
        assert_eq!((all[4 * 8 + 1], all[4 * 8 + 6]), ([255, 0, 0], [0; 3]));
    }
}
