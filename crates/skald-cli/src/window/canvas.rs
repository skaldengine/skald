use anyhow::{Context, Result};
use skald_asset::Texture;
use skald_core::{assets::Assets, files};
use skald_render::{Sheet, UiItem};

pub struct Glyphs {
    data: Vec<u8>,
    size: [u32; 2],
}
impl Glyphs {
    pub fn load(a: &Assets) -> Result<Option<Self>> {
        let png = a.cook.source("font.png");
        if files::exists(&png) {
            let i = image::load_from_memory(&files::read(&png)?).context("font.png")?.to_luma8();
            return Ok(Some(Self { size: i.dimensions().into(), data: i.into_raw() }));
        }
        let t = Texture::load(&a.cook.cooked.join("font.skt")).ok();
        Ok(t.map(|t| Self { size: [t.size[0], t.size[1]], data: t.data }))
    }
}
struct Look<'a> {
    px: &'a [u8],
    size: [u32; 2],
    n: usize,
}
impl Look<'_> {
    fn at<const N: usize>(&self, u: f32, v: f32) -> [f32; N] {
        let [w, h] = self.size;
        let (x, y) = ((u * w as f32 - 0.5).max(0.0), (v * h as f32 - 0.5).max(0.0));
        let (i, j, p, q) = (x as u32, y as u32, x.fract(), y.fract());
        let of = |x: u32, y: u32| (y.min(h - 1) as usize * w as usize + x.min(w - 1) as usize) * self.n;
        let all = [(of(i, j), (1.0 - p) * (1.0 - q)), (of(i + 1, j), p * (1.0 - q))];
        let all = all.into_iter().chain([(of(i, j + 1), (1.0 - p) * q), (of(i + 1, j + 1), p * q)]);
        all.fold([0.0; N], |s, (o, k)| std::array::from_fn(|c| s[c] + self.px[o + c] as f32 / 255.0 * k))
    }
    fn letter(&self, u: f32, v: f32, i: &UiItem) -> f32 {
        let w = (i.radius * 0.7).clamp(1e-4, (0.5 - i.edge - i.param).max(0.05));
        smooth(0.5 - w, 0.5 + w, self.at::<1>(u, v)[0] + i.param)
    }
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub struct Canvas {
    pub size: [u32; 2],
    pub px: Vec<u8>,
    pub glyphs: Option<Glyphs>,
}
impl Canvas {
    pub fn paint(&mut self, i: &UiItem, sheet: Option<&Sheet>) {
        let lock = sheet.map(|s| (s, s.lock()));
        let look = match (i.kind, &self.glyphs, &lock) {
            (1, Some(g), _) => Look { px: &g.data, size: g.size, n: 1 },
            (4 | 5, _, Some((s, l))) => Look { px: &l.px, size: s.size, n: s.bytes as usize },
            (1 | 4 | 5, ..) => return,
            _ => Look { px: &[], size: [1; 2], n: 0 },
        };
        let ([w, h], r, uv) = (self.size, i.rect, i.uv);
        let step = [(uv[2] - uv[0]) / r[2], (uv[3] - uv[1]) / r[3]];
        let (x0, y0) = (r[0].floor().max(0.0) as u32, r[1].floor().max(0.0) as u32);
        let (x1, y1) = (((r[0] + r[2]).ceil().max(0.0) as u32).min(w), ((r[1] + r[3]).ceil().max(0.0) as u32).min(h));
        for y in y0..y1 {
            for x in x0..x1 {
                let (p, q) = (x as f32 + 0.5 - r[0], y as f32 + 0.5 - r[1]);
                let (u, v) = (uv[0] + p.clamp(0.0, r[2]) * step[0], uv[1] + q.clamp(0.0, r[3]) * step[1]);
                let mut c = i.color;
                match i.kind {
                    1 | 4 => c[3] *= look.letter(u, v, i),
                    5 => {
                        let t = look.at::<4>(u, v);
                        (0..4).for_each(|k| c[k] *= t[k]);
                    }
                    _ => c[3] *= edge(p, r[2]) * edge(q, r[3]),
                }
                let o = ((y * w + x) * 4) as usize;
                for k in 0..3 {
                    self.px[o + k] = (self.px[o + k] as f32 * (1.0 - c[3]) + c[k] * 255.0 * c[3] + 0.5) as u8;
                }
            }
        }
    }
    pub fn fade(&mut self, k: f32) {
        let f = (k * k * (3.0 - 2.0 * k) * 256.0) as u32;
        self.px.iter_mut().for_each(|p| *p = (*p as u32 * f >> 8) as u8);
    }
}
fn edge(at: f32, n: f32) -> f32 {
    (at + 0.5).min(n - at + 0.5).clamp(0.0, 1.0)
}

#[test]
fn letters_and_pictures_land_where_they_belong() {
    let mut c = Canvas { size: [8, 4], px: vec![0; 128], glyphs: None };
    let item = |kind, rect, color| UiItem { kind, rect, color, uv: [0.0, 0.0, 1.0, 1.0], ..Default::default() };
    let s = Sheet::empty([4, 1], 1);
    s.put([0, 0, 4, 1], &[255, 255, 0, 0]);
    c.paint(&item(4, [0.0, 0.0, 4.0, 2.0], [1.0; 4]), Some(&s));
    assert!(c.px[0] > 250 && c.px[3 * 4] < 5, "{:?}", &c.px[..16]);
    let red = Sheet::picture([1, 1], vec![255, 0, 0, 255]);
    c.paint(&item(5, [4.0, 2.0, 2.0, 2.0], [0.5, 1.0, 1.0, 1.0]), Some(&red));
    let at = |x: usize, y: usize| &c.px[(y * 8 + x) * 4..][..3];
    assert_eq!((at(4, 2), at(6, 2), at(4, 1)), (&[128u8, 0, 0][..], &[0u8, 0, 0][..], &[0u8, 0, 0][..]));
    c.paint(&item(4, [0.0, 0.0, 8.0, 4.0], [1.0; 4]), None);
    assert_eq!(c.px[7 * 4], 0);
}
#[test]
fn no_stroke_of_a_letter_is_lost_between_two_rows() {
    use skald_core::{
        text::Kit,
        ui::{Font, Text, Ui},
    };
    const N: usize = 48;
    let sheet = image::load_from_memory(include_bytes!("../../../../assets/font.png")).unwrap().to_luma8();
    let glyphs = Some(Glyphs { size: sheet.dimensions().into(), data: sheet.into_raw() });
    let font = Font::parse(include_str!("../../../../assets/font.json")).unwrap();
    let mut ui = Ui::new(std::sync::Arc::new(Kit::bare(font)));
    let mut c = Canvas { size: [N as u32; 2], px: vec![], glyphs };
    let mut ink = |high: u32, size: f32, letter: &str, by: [f32; 2]| {
        ui.begin([high * 16 / 9, high]);
        let k = ui.k;
        ui.text((12.0 + by[0]) / k, (30.0 + by[1]) / k, letter, Text { size, shadow: 0.0, ..Default::default() });
        c.px = vec![0; N * N * 4];
        ui.items.iter().for_each(|i| c.paint(i, None));
        let at = |x: usize, y: usize| c.px[(y * N + x) * 4] as f32 / 255.0;
        let sum = |one: &dyn Fn(usize, usize) -> f32| -> Vec<f32> {
            (0..N).map(|line| (0..N).map(|along| one(line, along)).sum()).collect()
        };
        [sum(&|x, y| at(x, y)), sum(&|y, x| at(x, y))]
    };
    for (high, size) in [768, 900, 1080].into_iter().flat_map(|h| [14.0, 17.0, 19.0, 22.0].map(|s| (h, s))) {
        for letter in ["t", "h", "a", "e", "f", "l", "z"] {
            for way in 0..2 {
                let mut range = [(f32::MAX, 0.0f32); N];
                for step in 0..16 {
                    let by = step as f32 / 8.0;
                    let lines = &ink(high, size, letter, if way == 0 { [0.0, by] } else { [by, 0.0] })[way];
                    range.iter_mut().zip(lines).for_each(|(r, v)| *r = (r.0.min(*v), r.1.max(*v)));
                }
                assert!(range.iter().any(|r| r.1 > 0.4), "{letter} is not there");
                let lost = range.iter().position(|(low, most)| *most > 0.4 && *low < most * 0.5);
                assert_eq!(lost, None, "{letter}, size {size}, screen {high}, way {way}: {range:?}");
            }
        }
    }
}
