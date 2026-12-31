use super::{Format, Plane, Texture, pack};
use crate::room::with_room;
use anyhow::{Result, ensure};
use glam::{Vec2, Vec3};
use rayon::prelude::*;
use std::path::{Path, PathBuf};

const NEEDED: [&str; 3] = ["norm", "orm", "height"];
const EXTRA: [&str; 2] = ["alpha", "mask"];
const NEEDS: u64 = 58;
const NEEDS_SMALL: u64 = 40;

pub fn cook_set(dir: &Path, name: &str) -> Result<[Texture; 3]> {
    cook_set_to(dir, name, u32::MAX)
}
pub fn set_size(dir: &Path, name: &str) -> Result<u32> {
    let [w, h] = Plane::size(&dir.join(format!("{name}_base.png")))?;
    Ok(w.max(h) as u32)
}
pub fn set_flaws(dir: &Path, name: &str) -> Vec<String> {
    let f = |k: &str| dir.join(format!("{name}_{k}.png"));
    let size = match Plane::size(&f("base")) {
        Ok(s) => s,
        Err(e) => return vec![format!("{e:#}")],
    };
    let ([w, h], [a, b]) = (size, size.map(usize::next_power_of_two));
    let mut all = vec![];
    if [a, b] != size {
        all.push(format!(
            "{} is {w}×{h}, but each edge has to be a power of two. Save all pictures of the set with {a}×{b}",
            f("base").display()
        ));
    }
    for k in NEEDED.into_iter().chain(EXTRA.into_iter().filter(|k| f(k).exists())) {
        let at = f(k);
        if !at.exists() {
            let at = at.display();
            all.push(format!("{at} is missing. Save it there with {a}×{b}, as large as {name}_base.png"));
            continue;
        }
        match Plane::size(&at) {
            Ok(s) if s == size => {}
            Ok([x, y]) => all.push(format!(
                "{} is {x}×{y}, the colour {name}_base.png is {w}×{h}. All pictures of a set need the same size, \
                 save this one with {a}×{b}",
                at.display()
            )),
            Err(e) => all.push(format!("{e:#}")),
        }
    }
    all
}
pub fn cook_set_to(dir: &Path, name: &str, top: u32) -> Result<[Texture; 3]> {
    let flaws = set_flaws(dir, name);
    ensure!(flaws.is_empty(), "{}", flaws.join("\n"));
    let f = |k: &str| dir.join(format!("{name}_{k}.png"));
    let [w, h] = Plane::size(&f("base"))?;
    let needs = if w.max(h) > top as usize { NEEDS_SMALL } else { NEEDS };
    with_room(w as u64 * h as u64 * needs, || cook(&f, top))
}
fn cook(f: &(impl Fn(&str) -> PathBuf + Sync), top: u32) -> Result<[Texture; 3]> {
    let cut = f("alpha").exists();
    let chain = |p: Plane, shown: &[Vec<f32>]| {
        if shown.is_empty() { p.chain_to(top) } else { p.chain_of_shown(top, shown) }
    };
    let shown;
    let color = {
        let base = Plane::load_with(&f("base"), true, &f(if cut { "alpha" } else { "height" }))?;
        let (mean, wide) = (base.mean(), base.w);
        let full = if cut { cover(&base, 0.5) } else { 0.0 };
        shown = if cut { base.shown() } else { vec![] };
        let mut all = chain(base, &shown);
        if cut {
            let from = (all[0].w == wide) as usize;
            keep_cover(&mut all[from..], full);
        }
        pack(all, Format::Bc7Srgb, mean)?
    };
    let mask = f("mask");
    let orm = if mask.exists() { Plane::load_with(&f("orm"), false, &mask)? } else { Plane::load(&f("orm"), false)? };
    let mean = orm.mean();
    let mut orms = chain(orm, &shown);
    let mut norm = Plane::load(&f("norm"), false)?;
    norm.each(to_vector);
    let mut vectors = chain(norm, &shown);
    orms.iter_mut().zip(&vectors).for_each(|(o, v)| roughen(o, v));
    vectors.iter_mut().for_each(|v| v.each(to_color));
    let normal = pack(vectors, Format::Bc5, [0.5, 0.5, 1.0, 0.0])?;
    Ok([color, normal, pack(orms, Format::Bc7, mean)?])
}
pub(crate) fn pack_set(color: Plane, orm: Plane) -> Result<[Texture; 3]> {
    let (w, h, means) = (color.w, color.h, [color.mean(), orm.mean()]);
    let flat = Plane { w, h, px: vec![[0.5, 0.5, 0.0, 0.0]; w * h] };
    Ok([
        pack(color.chain(), Format::Bc7Srgb, means[0])?,
        pack(flat.chain(), Format::Bc5, [0.5, 0.5, 1.0, 0.0])?,
        pack(orm.chain(), Format::Bc7, means[1])?,
    ])
}

fn to_vector(p: &mut [f32; 4]) {
    let e = Vec2::new(p[0], p[1]) * 2.0 - 1.0;
    let z = (1.0 - e.length_squared()).max(0.0).sqrt();
    *p = [e.x, e.y, z, 0.0];
}
fn to_color(n: &mut [f32; 4]) {
    let m = Vec3::new(n[0], n[1], n[2]).normalize_or(Vec3::Z);
    *n = [m.x * 0.5 + 0.5, m.y * 0.5 + 0.5, 0.0, 0.0];
}

fn roughen(orm: &mut Plane, vectors: &Plane) {
    orm.px.par_iter_mut().zip(&vectors.px).for_each(|(o, n)| {
        let len = Vec3::new(n[0], n[1], n[2]).length().clamp(1e-3, 1.0);
        let kappa_inv = (1.0 - len * len) / (len * (3.0 - len * len));
        let a = o[1] * o[1];
        o[1] = (a * a + 2.0 * kappa_inv.min(0.3)).min(1.0).powf(0.25);
    });
}

fn cover(p: &Plane, limit: f32) -> f32 {
    p.px.par_iter().filter(|c| c[3] > limit).count() as f32 / p.px.len() as f32
}

fn keep_cover(mips: &mut [Plane], full: f32) {
    for p in mips {
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..10 {
            let mid = (lo + hi) * 0.5;
            if cover(p, mid) > full { lo = mid } else { hi = mid }
        }
        let k = 0.5 / hi.max(0.05);
        p.px.par_iter_mut().for_each(|c| c[3] = (c[3] * k).min(1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::make::save_png;
    #[test]
    fn small_levels_are_the_same_as_in_the_whole_set() {
        let dir = std::env::temp_dir().join(format!("skald_small_levels_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let n = 64usize;
        for (k, name) in ["base", "height", "norm", "orm", "alpha", "mask"].into_iter().enumerate() {
            let px: Vec<u8> = (0..n * n * 3).map(|i| ((i * (7 + k) + i / n * 31) % 256) as u8).collect();
            save_png(&dir.join(format!("x_{name}.png")), n as u32, n as u32, 3, &px).unwrap();
        }
        let (all, small) = (cook_set(&dir, "x").unwrap(), cook_set_to(&dir, "x", 16).unwrap());
        assert_eq!(set_size(&dir, "x").unwrap(), 64);
        for (k, (a, b)) in all.iter().zip(&small).enumerate() {
            assert_eq!((b.size, a.offsets.len()), ([16, 16, 1], b.offsets.len() + 2), "{k}");
            assert_eq!((&a.data[a.offsets[2] as usize..], a.mean), (&b.data[..], b.mean), "{k}");
        }
        std::fs::remove_dir_all(&dir).ok();
    }
    #[test]
    fn what_is_cut_out_leaves_no_colour_in_the_small_levels() {
        let n = 64;
        let leaf = |i: usize| (i % n) % 16 < 5 && i / n % 32 < 25;
        let color = |i| if leaf(i) { [0.2, 0.5, 0.1, 1.0] } else { [0.0; 4] };
        let base = Plane { w: n, h: n, px: (0..n * n).map(color).collect() };
        let shown = base.shown();
        let (dark, right) = (base.clone().chain(), base.chain_of_shown(u32::MAX, &shown));
        assert_eq!((dark.len(), dark[0].px == right[0].px), (right.len(), true));
        for (d, r) in dark.iter().zip(&right).skip(1) {
            assert_eq!((d.w, d.h), (r.w, r.h));
            for (d, r) in d.px.iter().zip(&r.px) {
                assert_eq!(d[3], r[3]);
                assert!(r[3] < 0.02 || (r[1] - 0.5).abs() < 0.03, "{r:?} instead of {d:?}");
            }
        }
        assert!(dark.last().unwrap().px[0][1] < 0.2);
    }
    #[test]
    fn pictures_that_do_not_fit_together_are_all_named_before_one_is_cooked() {
        let dir = std::env::temp_dir().join(format!("skald_flaws_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let put = |k: &str, w: u32| {
            save_png(&dir.join(format!("x_{k}.png")), w, 32, 3, &vec![128; (w * 32 * 3) as usize]).unwrap();
        };
        [("base", 32), ("norm", 16), ("orm", 32), ("mask", 8)].into_iter().for_each(|(k, w)| put(k, w));
        let all = set_flaws(&dir, "x");
        assert_eq!(all.len(), 3, "{all:?}");
        for (says, what) in all.iter().zip([
            "x_norm.png is 16×32, the colour x_base.png is 32×32",
            "x_height.png is missing. Save it there with 32×32",
            "x_mask.png is 8×32, the colour x_base.png is 32×32",
        ]) {
            assert!(says.contains(what), "{says}");
        }
        assert_eq!(cook_set(&dir, "x").unwrap_err().to_string(), all.join("\n"));
        ["norm", "height", "mask"].into_iter().for_each(|k| put(k, 32));
        assert_eq!(set_flaws(&dir, "x"), Vec::<String>::new());
        ["base", "norm", "orm", "height", "mask"].into_iter().for_each(|k| put(k, 33));
        let all = set_flaws(&dir, "x");
        assert!(all.len() == 1 && all[0].ends_with("Save all pictures of the set with 64×32"), "{all:?}");
        std::fs::write(dir.join("x_orm.png"), "no picture").unwrap();
        assert!(set_flaws(&dir, "x")[1].contains("x_orm.png cannot be read"));
        std::fs::remove_dir_all(&dir).ok();
    }
}
