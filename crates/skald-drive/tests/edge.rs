use skald_drive::{
    Surfaces,
    track::{Road, TrackDesc, line, mesh},
};
use std::collections::BTreeMap;

const POINTS: &str = "columns = \"x z y width bank\"\npoints = \"\"\"\n0 0 0\n0 -200 2\n30 -260 3 11 3\n120 -280 6\n\
                      200 -220 9\n190 -100 6 12 -2\n140 -40 2\n160 60 0\n90 110 -1\n20 80 0\n\"\"\"\n";
const KERBS: &str = "[[kerb]]\nfrom = \"auto\"\n[[kerb]]\nfrom = 40.37\nto = 71.9\nkind = \"flat\"\n\
                     [[kerb]]\nfrom = 90.6\nto = 91.4\nside = \"left\"\nkind = \"sausage\"\n\
                     [[patch]]\nfrom = 60\nto = 130\nside = \"left\"\nwidth = 5\n";

type Point = [u32; 3];
struct Edge {
    x: f32,
    s: f32,
    y: f32,
}

fn bits(p: glam::Vec3) -> Point {
    p.to_array().map(|x| (x + 0.0).to_bits())
}
fn look(text: &str) -> [usize; 2] {
    let all = Surfaces::default();
    let r = Road::new(&TrackDesc::parse(text).unwrap(), &all, &|_, _| 0.0).unwrap();
    let built = mesh::build(&r, &line::best(&r, 1.2), &|_, _| 0.0);
    let road = built.iter().find(|p| p.slot == "road").unwrap();
    let edge = |i: usize| Edge { x: road.uv[i].x, s: road.uv[i].y, y: road.pos[i].y };
    let known: BTreeMap<[u32; 2], Edge> = (0..road.pos.len())
        .map(|i| {
            let [x, _, z] = bits(road.pos[i]);
            ([x, z], edge(i))
        })
        .collect();
    let at = |p: Point| known.get(&[p[0], p[2]]);

    let mut sides: BTreeMap<(Point, Point), usize> = BTreeMap::new();
    let verge = |slot: &str| slot == "verge" || slot.starts_with("surface:");
    for p in built.iter().filter(|p| ["road", "line"].contains(&p.slot.as_str()) || verge(&p.slot)) {
        for t in p.index.chunks_exact(3) {
            let t = [t[0], t[1], t[2]].map(|i| bits(p.pos[i as usize]));
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                assert_ne!(a, b, "a triangle of '{}' has two corners at one place", p.slot);
                *sides.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
    }
    for ((a, b), n) in &sides {
        let (Some(a), Some(b)) = (at(*a), at(*b)) else { continue };
        let end = !r.desc.closed && a.s == b.s && (a.s <= 0.0 || a.s >= r.len);
        let place = format!("{} m, {} m from the middle, to {} m, {} m", a.s, a.x, b.s, b.x);
        assert!(*n == 2 || *n == 1 && end, "{n} triangles meet between {place}");
    }

    let mut found = [0; 2];
    for p in built.iter().filter(|p| verge(&p.slot)) {
        for q in &p.pos {
            let Some(e) = at(bits(*q)) else { continue };
            let side = (e.x > 0.0) as usize;
            let under = |by: f32| {
                r.kerbs
                    .iter()
                    .any(|k| k.side == side && k.to - k.from > by * 2.0 && r.within(e.s, k.from + by, k.to - by))
            };
            let drop = e.y - q.y;
            if !under(-0.02) {
                assert_eq!(drop, 0.0, "a step beside the road at {} m, side {side}", e.s);
                found[0] += 1;
            } else if under(0.35) && drop != 0.0 {
                assert!((drop - 0.06).abs() < 1e-3, "{drop} m under a kerb at {} m", e.s);
                found[1] += 1;
            }
        }
    }
    found
}

#[test]
fn the_verge_begins_where_the_road_ends() {
    for head in ["", "closed = false\n", "reverse = true\n"] {
        for lines in ["[lines]\nedge = 0\n", ""] {
            let [level, deep] = look(&format!("{head}{POINTS}{lines}"));
            assert!(level > 500 && deep == 0, "{level} {deep}");
            let [level, deep] = look(&format!("{head}{POINTS}{lines}{KERBS}"));
            assert!(level > 200 && deep > 50, "{level} {deep}");
        }
    }
}
