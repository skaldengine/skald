use crate::{
    engine::{Engine, Eye, Img, measure::measure},
    views,
};
use anyhow::Result;
use glam::Vec3;
use skald_core::files::Workspace;

const HEAD: &str = "picture            error   detail  sharp flicker    cut moving    light denoise    total";

pub fn truth(root: &Workspace, game: &str, frames: u32, only: Option<&str>, validate: bool) -> Result<()> {
    let mut e = Engine::headless(root, game, None, [1280, 720], validate)?;
    let all = views::some(&e.a, only)?;
    let dir = root.join("cache/compare/reference");
    let mut sum = [0.0; 9];
    println!("{HEAD}");
    for p in &all {
        let (got, eye) = p.shoot(&mut e)?;
        let next = e.settle(&eye, 1, false)?;
        let times = measure(&mut e, &eye, 20)?;
        e.r.quality.reference = true;
        let good = e.settle(&eye, frames, false);
        e.r.quality.reference = false;
        let good = good?;
        let cut = e.settle(&eye, 5, true)?;
        let moving = slide(&mut e, &eye)?;
        for (n, i) in [("", &got), ("_cut", &cut), ("_moving", &moving), ("_reference", &good)] {
            i.save(&dir.join(format!("{}{n}.png", p.name)))?;
        }
        let ms = |part: &str| times.passes.iter().filter(|x| x.0 == part).map(|x| x.1).sum::<f32>();
        let [a, b, n, c, m] = [&got, &good, &next, &cut, &moving].map(Gray::of);
        let (fine, true_fine) = (a.fine(), b.fine());
        let row = [
            a.error(&b),
            fine.error(&true_fine),
            fine.size() / true_fine.size().max(1e-4),
            a.error(&n),
            c.error(&b),
            m.error(&b),
            ms("light"),
            ms("denoise"),
            times.total,
        ];
        println!("{}", line(&p.name, &row));
        sum.iter_mut().zip(row).for_each(|(s, v)| *s += v / all.len() as f32);
    }
    println!("{}", line("average", &sum));
    println!("Pictures: {}", dir.display());
    Ok(())
}
fn line(name: &str, v: &[f32; 9]) -> String {
    let [error, detail, sharp, flicker, cut, moving, light, denoise, total] = v;
    format!(
        "{name:<16} {error:7.2} {detail:8.2} {sharp:6.2} {flicker:7.2} {cut:6.2} {moving:6.2} {light:8.2} \
         {denoise:7.2} {total:8.2}"
    )
}
fn slide(e: &mut Engine, eye: &Eye) -> Result<Img> {
    let home = e.game.world.borrow().cam;
    let (pos, target) = (eye.pos.unwrap_or(home.pos), eye.target.unwrap_or(home.target));
    let step = (target - pos).cross(Vec3::Y).normalize_or_zero() * 0.04;
    for i in (0..30).rev().chain([0]) {
        let by = step * i as f32;
        {
            let mut w = e.game.world.borrow_mut();
            (w.cam.pos, w.cam.target) = (home.pos + by, home.target + by);
        }
        e.draw(None, &Eye { pos: eye.pos.map(|p| p + by), target: eye.target.map(|p| p + by), ..*eye })?;
    }
    e.capture()
}

struct Gray {
    w: usize,
    v: Vec<f32>,
}
impl Gray {
    fn of(i: &Img) -> Self {
        let luma = |c: &[u8]| c[0] as f32 * 0.2126 + c[1] as f32 * 0.7152 + c[2] as f32 * 0.0722;
        Self { w: i.w as usize, v: i.px.chunks_exact(4).map(luma).collect() }
    }
    fn fine(&self) -> Self {
        let (w, h) = (self.w, self.v.len() / self.w);
        let mut v = vec![0.0; self.v.len()];
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let row = |y: usize| self.v[y * w + x - 1..=y * w + x + 1].iter().sum::<f32>();
                v[y * w + x] = self.v[y * w + x] - (row(y - 1) + row(y) + row(y + 1)) / 9.0;
            }
        }
        Self { w, v }
    }
    fn size(&self) -> f32 {
        (self.v.iter().map(|v| v * v).sum::<f32>() / self.v.len() as f32).sqrt()
    }
    fn error(&self, b: &Self) -> f32 {
        Self { w: self.w, v: self.v.iter().zip(&b.v).map(|(a, b)| a - b).collect() }.size()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soft_pictures_have_less_detail() {
        let board = |a: u8| {
            let px = (0..256u32).flat_map(|i| [if (i / 16 + i) % 2 == 0 { 128 - a } else { 128 + a }; 4]).collect();
            Gray::of(&Img { w: 16, h: 16, px })
        };
        let (sharp, soft) = (board(40), board(10));
        assert!((soft.fine().size() / sharp.fine().size() - 0.25).abs() < 0.01);
        assert!((soft.error(&sharp) - 30.0).abs() < 0.01 && sharp.error(&sharp) == 0.0);
    }
    #[test]
    fn the_columns_stand_below_their_names() {
        let row = line("gate", &[1.0; 9]);
        let ends = |t: &str| {
            let b = t.as_bytes();
            (1..=b.len()).filter(|i| b[i - 1] != b' ' && b.get(*i).is_none_or(|c| *c == b' ')).collect::<Vec<_>>()
        };
        assert_eq!(ends(HEAD)[1..], ends(&row)[1..]);
    }
}
