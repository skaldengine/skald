use super::{
    sowing::{Near, TRIED},
    *,
};
use crate::{land::tests::valley, noise::hash};
use std::cell::Cell;

const WOOD: &str = r#"
[[plant]]
name = "oak"
models = ["a", "b"]
spacing = 9
share = 0.7
scale = [0.7, 1.4]
clump = 0.4
[[plant]]
name = "fir"
models = ["a"]
spacing = 7
share = 0.8
shy = { oak = 4 }
[[plant]]
name = "birch"
models = ["a"]
spacing = 6.5
share = 0.8
shy = { oak = 3, fir = 3.5 }
[[plant]]
name = "ash"
models = ["a"]
spacing = 6
shy = { oak = 3, fir = 3, birch = 2.5 }
where = { slope = [0, 30] }
[[plant]]
name = "elm"
models = ["a"]
spacing = 5
shy = { oak = 3, fir = 3, birch = 2.5, ash = 2.5 }
[[plant]]
name = "fern"
models = ["c"]
spacing = 2
of = "elm"
within = [0.8, 4]
shy = { ash = 2, birch = 2 }
[[plant]]
name = "low"
models = ["d"]
spacing = 5
scale = [0.3, 0.5]
of = "oak"
within = [1, 9]
[[plant]]
name = "moss"
models = ["e"]
spacing = 1.5
of = "low"
within = [0.2, 6]
shy = { fern = 1 }
[[plant]]
name = "stone"
models = ["f"]
spacing = 3
shy = { moss = 0.4, low = 2, oak = 1 }
"#;
thread_local! {
    static OLD: Cell<usize> = const { Cell::new(0) };
}
fn wood() -> (Land, Flora) {
    let mut l = valley();
    l.desc.biome.push(toml::from_str("file = \"wood\"").unwrap());
    let f = Flora::new(&l, |_| Ok(WOOD.into())).unwrap();
    l.plant(&f);
    (l, f)
}
fn kind_of(f: &Flora, land: &Land, k: usize, lo: Vec2, hi: Vec2) -> Vec<Spot> {
    let kind = &f.kinds[k];
    let step = kind.desc.spacing;
    let (a, b) = ((lo / step).floor().as_ivec2() - 1, (hi / step).floor().as_ivec2() + 1);
    let grow = |far: f32| (lo - step - far, hi + step + far);
    let parents = kind.of.map(|o| {
        let far = kind.desc.within[1] * f.kinds[o].desc.scale[1];
        Near::new(kind_of(f, land, o, grow(far).0, grow(far).1), far.max(0.5))
    });
    if parents.as_ref().is_some_and(|p| p.cells.is_empty()) {
        return vec![];
    }
    let shy: Vec<Near> =
        kind.shy.iter().map(|(o, d)| Near::new(kind_of(f, land, *o, grow(*d).0, grow(*d).1), d.max(0.5))).collect();
    let n = (b - a + 1).as_uvec2();
    OLD.with(|t| t.set(t.get() + (n.x * n.y) as usize));
    let all: Vec<Option<Spot>> = (0..n.x * n.y)
        .map(|q| {
            let (i, j) = (a.x + (q % n.x) as i32, a.y + (q / n.x) as i32);
            let mut dice = hash(i, j, kind.seed);
            let p = (Vec2::new(i as f32, j as f32) + 0.06 + Vec2::new(next(&mut dice), next(&mut dice)) * 0.88) * step;
            let want = next(&mut dice);
            if want >= kind.share || kind.area.place(p) * kind.mask.place(p) <= 0.0 {
                return None;
            }
            let mut close = 1.0;
            if let Some(o) = &parents {
                let (d, [from, to]) = (o.nearest(p), kind.desc.within);
                if d < from || d > to {
                    return None;
                }
                close -= 0.75 * ((d - from) / (to - from).max(0.01)).powf(1.5);
            }
            if shy.iter().zip(&kind.shy).any(|(n, (_, far))| n.nearest(p) < *far) {
                return None;
            }
            let mut facts = land.quick(p);
            let den = kind.desc.inside.then(|| land.den(p)).flatten().filter(|y| *y < facts.height + 0.3);
            if let Some(floor) = den {
                (facts.height, facts.slope, facts.light) = (floor, 0.0, facts.light * 0.3);
            }
            let chance = f.chance(land, k, p, &facts, 1.0) * close;
            if want >= chance {
                return None;
            }
            let scale = kind.stature(p, third(dice), chance);
            (den.is_some() || f.free(land, k, p, facts.height, scale)).then_some(Spot {
                p,
                dice,
                rank: hash(i, j, kind.seed ^ 0x77),
                scale,
                den,
            })
        })
        .collect();
    let gap = step * kind.close();
    let mut out = vec![];
    for (q, s) in all.iter().enumerate() {
        let Some(s) = s else { continue };
        let (i, j) = ((q as u32 % n.x) as i32, (q as u32 / n.x) as i32);
        if s.p.cmplt(lo).any() || s.p.cmpge(hi).any() {
            continue;
        }
        let beaten = (-1..=1).flat_map(|y| (-1..=1).map(move |x| (i + x, j + y))).any(|(x, y)| {
            let inside = x >= 0 && y >= 0 && x < n.x as i32 && y < n.y as i32 && (x, y) != (i, j);
            inside
                && all[(y as u32 * n.x) as usize + x as usize]
                    .is_some_and(|o| o.rank > s.rank && o.p.distance_squared(s.p) < gap * gap)
        });
        if !beaten {
            out.push(*s);
        }
    }
    out
}

fn before(f: &Flora, land: &Land, lo: Vec2, hi: Vec2) -> Vec<Plant> {
    let mut out = vec![];
    for (k, kind) in f.kinds.iter().enumerate() {
        for s in kind_of(f, land, k, lo, hi) {
            let c = (s.p / kind.desc.spacing).floor();
            out.push(f.grow(land, k, &s, id(k, c.x as i32, c.y as i32)));
        }
    }
    out
}
fn bits(all: &[Plant]) -> Vec<(u64, u16, [u32; 9])> {
    let one = |p: &Plant| {
        let [x, y, z] = p.pos.to_array();
        let all = [x, y, z, p.yaw, p.scale, p.girth, p.hue, p.lean.x, p.lean.y];
        (p.id, p.model, all.map(f32::to_bits))
    };
    all.iter().map(one).collect()
}
fn now(f: &Flora, land: &Land, lo: Vec2, hi: Vec2) -> Vec<Plant> {
    f.plants(land, lo, hi, 0.0, &HashSet::new())
}
#[test]
fn every_kind_worked_out_once_grows_the_same_plants() {
    let (l, f) = wood();
    let steady: Vec<bool> = f.kinds.iter().map(|k| k.steady).collect();
    assert_eq!(steady, [true, true, true, true, true, true, true, false, false], "small parents ask too near");
    let mut seen = vec![0; f.kinds.len()];
    let mut same = |lo: Vec2, hi: Vec2| {
        let (new, old) = (now(&f, &l, lo, hi), before(&f, &l, lo, hi));
        assert_eq!(bits(&new), bits(&old), "from {lo} to {hi}");
        new.iter().for_each(|p| seen[p.kind as usize] += 1);
        new
    };
    let mut all = vec![];
    for (x, z) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
        let lo = Vec2::new(x as f32, z as f32) * 64.0;
        all.extend(same(lo, lo + 64.0));
    }
    same(Vec2::new(-17.3, 5.9), Vec2::new(23.1, 31.7));
    let steady: Vec<&Plant> = all.iter().filter(|p| steady[p.kind as usize]).collect();
    for p in steady.iter().step_by(steady.len() / 12) {
        let at = Vec2::new(p.pos.x, p.pos.z);
        let from = same(at, at + 16.0);
        assert!(from.iter().any(|q| q.id == p.id), "the lower edge belongs to the piece");
        assert!(same(at - 16.0, at).iter().all(|q| q.id != p.id), "the upper edge does not");
    }
    assert!(seen.iter().all(|n| *n > 5), "{seen:?}");
}
#[test]
fn a_piece_is_the_same_on_every_thread_and_in_any_order() {
    let (l, f) = wood();
    let piece = |k: usize| {
        let lo = Vec2::new((k % 3) as f32, (k / 3) as f32) * 32.0 - 48.0;
        bits(&now(&f, &l, lo, lo + 32.0))
    };
    let alone: Vec<_> = (0..9).map(piece).collect();
    std::thread::scope(|s| {
        let turned = |t: usize| (0..9).map(move |k| (k * 2 + t * 5) % 9);
        let all: Vec<_> =
            (0..3).map(|t| s.spawn(move || turned(t).map(|k| (k, piece(k))).collect::<Vec<_>>())).collect();
        for (k, plants) in all.into_iter().flat_map(|h| h.join().unwrap()) {
            assert_eq!(plants, alone[k], "piece {k}");
        }
    });
}
#[test]
fn kinds_that_name_each_other_do_not_multiply() {
    let (l, f) = wood();
    let (lo, hi) = (Vec2::splat(-64.0), Vec2::splat(64.0));
    let tall = |k: &Kind| ["oak", "fir", "birch", "ash", "elm", "fern"].contains(&k.desc.name.as_str());
    let tried = |c: &'static std::thread::LocalKey<Cell<usize>>, work: &dyn Fn()| {
        c.set(0);
        work();
        c.get()
    };
    let new = tried(&TRIED, &|| drop(f.some(&l, lo, hi, &tall, &HashSet::new())));
    let old = tried(&OLD, &|| (0..6).for_each(|k| drop(kind_of(&f, &l, k, lo, hi))));
    let once: f32 = f.kinds[..6].iter().map(|k| ((hi.x - lo.x) / k.desc.spacing + 3.0).powi(2)).sum();
    assert!((new as f32) < once * 1.6, "{new} places, {once} if nobody asked for more");
    assert!(new * 3 < old, "{new} places instead of {old}");
}
