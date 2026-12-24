use super::{pieces, sweep::strokes};
use crate::{
    Land, LandDesc, Sources,
    land::{Use, tests::valley},
};
use glam::{Vec3, Vec3Swizzles};

fn land(t: &str) -> Land {
    let d = LandDesc::parse(&[("a".into(), format!("size = 512\ngrid = 2\nbase = 10\n{t}"))]).unwrap();
    Land::new(d, &Sources { read: &|_| anyhow::bail!("none"), keep: None }).unwrap()
}
#[test]
fn pieces_meet_and_cut_where_asked() {
    let p = pieces(0.0, 130.0, &[60.0, 129.8]);
    assert!(p.windows(2).all(|w| w[0][1] == w[1][0]) && p.iter().any(|p| p[0] == 60.0));
    assert_eq!((p[0][0], p.last().unwrap()[1]), (0.0, 130.0));
    assert_eq!(pieces(0.0, 0.6, &[0.3]), [[0.0, 0.6]]);
}
#[test]
fn a_road_lies_on_what_you_walk_on() {
    let l = valley();
    let all = l.sheets();
    let road: Vec<_> = all.iter().filter(|s| s.name.starts_with("road_road")).collect();
    assert!(road.len() > 10 && road.iter().all(|s| s.material == "asphalt"));
    let line = l.line("road").unwrap();
    for s in road.iter().filter(|s| !s.solid) {
        for p in s.points.iter().step_by(7).filter(|p| p.uv.x > 0.01 && p.uv.x < 0.99) {
            let at = p.pos + s.origin;
            let near = line.way.nearest(at.xz()).s;
            if line.bridges.iter().any(|b| near > b[0] - 3.0 && near < b[1] + 3.0) {
                continue;
            }
            let h = l.height(at.xz(), 0.25, Use::Walk);
            assert!((h - at.y).abs() < 0.03, "{h} {at}");
            // Gezeichneter Boden schaut nirgends durch
            assert!(l.height(at.xz(), 0.25, Use::Draw) < at.y + 0.01);
            assert!(p.normal.y > 0.9);
        }
    }
    // Wo der Bach darunter durchfließt, trägt eine Brücke
    if !line.bridges.is_empty() {
        assert!(all.iter().any(|s| s.name.starts_with("road_bridge") && s.solid));
        assert!(road.iter().any(|s| s.solid));
    }
}
/// Eine Kante quer über die Fahrbahn wirft Autos um und hält sie fest
#[test]
fn nothing_stands_across_a_bridge() {
    let l = valley();
    let line = l.line("road").unwrap();
    for s in l.sheets().iter().filter(|s| s.name.starts_with("road_bridge")) {
        for t in &s.tris {
            let [a, b, c] = t.map(|i| s.points[i as usize].pos + s.origin);
            for p in [(a + b) * 0.5, (b + c) * 0.5, (c + a) * 0.5, (a + b + c) / 3.0] {
                let near = line.way.nearest(p.xz());
                let deck = line.way.at(near.s);
                assert!(near.away > deck.width * 0.5 - 0.1 || p.y < deck.pos.y + 0.15, "{p} at {} m", near.s);
            }
        }
    }
}
#[test]
fn faces_of_a_wall_point_outwards() {
    let l = land("[[spline]]\nname = \"w\"\nkind = \"wall\"\nmaterial = \"stone\"\nrows = \"0 0\\n0 -60\"");
    let all = l.sheets();
    assert_eq!(all.len(), 2);
    for s in &all {
        assert!(s.solid);
        for t in &s.tris {
            let [a, b, c] = t.map(|i| s.points[i as usize]);
            let n = (b.pos - a.pos).cross(c.pos - a.pos).normalize();
            assert!(n.dot(a.normal) > 0.5, "{n} {}", a.normal);
            let mid = (a.pos + b.pos + c.pos) / 3.0 + s.origin;
            // Weg von der Mittellinie, oder nach oben
            let away = Vec3::new(mid.x, 0.0, 0.0).normalize_or(Vec3::Y);
            assert!(n.dot(away) > 0.5 || n.y > 0.5 || n.z.abs() > 0.5, "{n} {mid}");
        }
    }
}
#[test]
fn cables_hang_and_posts_stand() {
    let l = land(
        "[[spline]]\nname = \"c\"\nkind = \"cable\"\nmaterial = \"steel\"\nlift = 6\nsag = 1.5\n\
         rows = \"0 0\\n40 0\\n80 0\"\n[[spline.place]]\nmodel = \"bird\"\nevery = 20",
    );
    let w = &l.line("c").unwrap().way;
    let y = |x: f32| w.at(w.nearest(glam::Vec2::new(x, 0.0)).s).pos.y;
    assert!((y(0.0) - 16.0).abs() < 0.05 && (y(40.0) - 16.0).abs() < 0.05, "{} {}", y(0.0), y(40.0));
    assert!((y(20.0) - 14.5).abs() < 0.05, "{}", y(20.0));
    let line = l.line("c").unwrap();
    let all = l.along(line, &line.desc.place[0]);
    assert_eq!(all.len(), 5);
    // Nach Osten blicken heißt −90 Grad
    assert!((all[1].yaw + 90.0).abs() < 0.5, "{:?}", all[1]);
}
#[test]
fn wires_hang_from_pole_to_pole() {
    let l = land(
        "[[spline]]\nname = \"p\"\nrows = \"0 0\\n80 0\"\n[[spline.place]]\nmodel = \"mast\"\nevery = 40\n\
         wires = { at = [[-1, 7, 0], [1, 7, 0]], sag = 1.5, material = \"steel\" }",
    );
    let all: Vec<_> = l.sheets().into_iter().filter(|s| s.name.starts_with("p_wire")).collect();
    assert_eq!(all.len(), 2);
    let pos: Vec<_> = all[0].points.iter().map(|p| p.pos + all[0].origin).collect();
    let (lo, hi) = pos.iter().fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p.y), m.1.max(p.y)));
    assert!((lo - 15.5).abs() < 0.05 && (hi - 17.0).abs() < 0.05, "{lo} {hi}");
    // Quer zur Linie, die nach Osten läuft
    assert!(pos.iter().all(|p| (p.z.abs() - 1.0).abs() < 0.03));
}
#[test]
fn corners_become_edges() {
    let s = strokes(&[[-1.0, 0.0], [-1.0, 2.0], [1.0, 2.0], [1.0, 0.0]], 1.0);
    assert_eq!(s.len(), 3);
    // Andersherum aufgeschrieben ist es derselbe Körper
    let t = strokes(&[[1.0, 0.0], [1.0, 2.0], [-1.0, 2.0], [-1.0, 0.0]], 1.0);
    assert_eq!((s[0][0].x, t[0][0].x), (-1.0, -1.0));
}
#[test]
fn a_dry_wall_has_single_stones_and_an_uneven_top() {
    let l =
        land("[[spline]]\nname = \"w\"\nkind = \"wall\"\nmaterial = \"stone\"\nstones = 0.3\nrows = \"0 0\\n0 -60\"");
    let all = l.sheets();
    let (body, seen): (Vec<_>, Vec<_>) = all.iter().partition(|s| s.solid);
    assert_eq!((body.len(), seen.len()), (2, 2));
    assert!(body.iter().all(|s| s.hidden) && seen.iter().all(|s| !s.hidden));
    let mut top = [f32::MIN; 120];
    for s in &seen {
        assert!((1000..4000).contains(&(s.tris.len() / 30)), "{} triangles in 30 m", s.tris.len());
        // An der Ecke eines Steins steht mancher schmale Zipfel etwas schräger, als die Normalen sagen
        let mut askew = 0;
        for t in &s.tris {
            let [a, b, c] = t.map(|i| s.points[i as usize]);
            let n = (b.pos - a.pos).cross(c.pos - a.pos);
            askew += usize::from(n.dot(a.normal + b.normal + c.normal) < -1e-6);
        }
        assert!(askew * 100 < s.tris.len(), "{askew} of {} triangles look inwards", s.tris.len());
        for p in &s.points {
            assert!(p.pos.is_finite() && (p.normal.length() - 1.0).abs() < 1e-3);
            let at = p.pos + s.origin;
            assert!(at.x.abs() < 0.45 && at.z < 0.2 && at.z > -60.2, "{at}");
            let k = ((-at.z * 2.0).max(0.0) as usize).min(119);
            top[k] = top[k].max(at.y);
        }
    }
    let (low, high) = top.iter().fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(*y), h.max(*y)));
    assert!(high - low > 0.05 && high - low < 0.6, "from {low} to {high}");
}
