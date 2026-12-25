use super::{
    flow::Work,
    grid::{Grid, WALL},
    *,
};
use crate::phys::tests::boxed;
use skald_render::SimDesc;

const DT: f32 = 1.0 / 60.0;

/// Flacher Trog mit Wänden ringsum
fn trough(nx: usize, nz: usize, cell: f32) -> Grid {
    let mut g = Grid::new(Vec2::ZERO, [nx, nz], cell);
    for j in 1..nz - 1 {
        for i in 1..nx - 1 {
            g.bed[j * nx + i] = 0.0;
        }
    }
    g
}
fn run(g: &mut Grid, seconds: f32, dt: f32) {
    let mut w = Work::new(g.nx * g.nz, g.nz);
    for _ in 0..(seconds / dt) as usize {
        w.scan(g, (0, g.nx), (0, g.nz));
        w.step(g, dt, 0.0);
    }
}
#[test]
fn dam_break_front_has_the_right_speed_and_loses_nothing() {
    let mut g = trough(400, 6, 0.1);
    for j in 1..5 {
        for i in 1..399 {
            g.h[j * 400 + i] = if i < 150 { 1.0 } else { 0.1 };
        }
    }
    let before = g.volume();
    run(&mut g, 2.5, 0.005);
    assert!((g.volume() - before).abs() < before * 1e-4);
    // Welle auf 0,1 m Wasser vor einem Damm von 1 m: Der Schwall läuft nach Stoker 0,396 m hoch und 3,11 m/s schnell
    let row = |i: usize| g.h[2 * 400 + i];
    let front = (150..398).rfind(|i| row(*i) > 0.25).unwrap() as f32 * 0.1 - 15.0;
    assert!((front / 2.5 - 3.11).abs() < 0.2, "{}", front / 2.5);
    let middle = row(150 + (front * 0.7 / 0.1) as usize);
    assert!((middle - 0.396).abs() < 0.04, "{middle}");
}
#[test]
fn still_water_stays_still_over_a_rough_bed() {
    let mut g = trough(60, 40, 0.25);
    for (k, b) in g.bed.iter_mut().enumerate().filter(|b| *b.1 < WALL) {
        *b = ((k * 7919) % 13) as f32 * 0.1;
        g.h[k] = (0.85 - *b).max(0.0);
    }
    let before = g.h.clone();
    run(&mut g, 5.0, DT);
    let most = g.h.iter().zip(&before).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(most < 1e-4, "{most}");
}
fn desc(size: [f32; 2], cell: f32) -> WaterDesc {
    WaterDesc { size, sim: Some(SimDesc { cell, ..Default::default() }), ..Default::default() }
}
fn pools(d: WaterDesc, phys: &mut Phys) -> (Pools, Arc<WaterSet>) {
    phys.step(DT, |_, _, _| {});
    let set = Arc::new(WaterSet::new(&[d]));
    let mut p = Pools::default();
    p.begin(&set, phys, None);
    (p, set)
}
/// Zwei Kammern, dazwischen ein Tor. Gibt die Stände links und rechts zurück
fn lock(p: &Pools, set: &WaterSet) -> (f32, f32) {
    let y = |x: f32| p.at(set, Vec3::new(x, 0.5, 0.0)).map_or(0.0, |s| s.1.y);
    (y(-4.0), y(4.0))
}
#[test]
fn a_lifted_gate_lets_the_water_through_until_both_sides_are_level() {
    let mut phys = Phys::default();
    boxed(&mut phys, 1, Vec3::new(0.0, 1.5, 0.0), Vec3::new(0.3, 1.5, 9.0));
    boxed(&mut phys, 2, Vec3::new(0.0, -0.5, 0.0), Vec3::new(20.0, 0.5, 20.0));
    let d = WaterDesc { pos: Vec3::ZERO, fill: vec![Vec3::new(-4.0, 2.0, 0.0)], ..desc([16.0, 8.0], 0.25) };
    let (mut p, set) = pools(d, &mut phys);
    assert_eq!(lock(&p, &set), (2.0, 0.0));
    let before = p.list[0].basin.as_ref().unwrap().g.volume();
    let gate = crate::scene::ColliderDesc {
        shape: "box".into(),
        size: vec![0.3, 1.5, 9.0],
        offset: Vec3::ZERO,
        ..Default::default()
    };
    let mut run = |p: &mut Pools, y: f32, n: usize| {
        phys.place(1, &gate, "", Vec3::new(0.0, y, 0.0), glam::Quat::IDENTITY, Vec3::ONE);
        for _ in 0..n {
            p.step(&set, &mut phys, None, DT, 0.0, Vec3::ZERO);
            phys.step(DT, |_, _, _| {});
        }
    };
    run(&mut p, 1.5, 60);
    assert_eq!(lock(&p, &set), (2.0, 0.0));
    // Einen Spalt breit offen: Es strömt, aber langsam
    run(&mut p, 1.8, 60);
    let (a, b) = lock(&p, &set);
    assert!(a < 1.98 && a > 1.5 && b > 0.05 && b < 0.6, "{a} {b}");
    run(&mut p, 9.0, 60 * 40);
    // Es schwappt noch lange hin und her, im Mittel steht es gleich hoch
    let (mut a, mut b) = (0.0, 0.0);
    for _ in 0..60 {
        run(&mut p, 9.0, 15);
        let (l, r) = lock(&p, &set);
        (a, b) = (a + l / 60.0, b + r / 60.0);
    }
    assert!((a - b).abs() < 0.03 && (a - 1.0).abs() < 0.1, "{a} {b}");
    let after = p.list[0].basin.as_ref().unwrap().g.volume();
    assert!((after - before).abs() < before * 0.01, "{before} {after}");
}
#[test]
fn springs_fill_and_the_tide_comes_in() {
    let mut phys = Phys::default();
    let d = WaterDesc {
        pos: Vec3::ZERO,
        springs: vec![skald_render::SpringDesc { name: "zu".into(), rate: 2.0, ..Default::default() }],
        ..desc([10.0, 10.0], 0.25)
    };
    let (mut p, set) = pools(d, &mut phys);
    for _ in 0..600 {
        p.step(&set, &mut phys, None, DT, 0.0, Vec3::ZERO);
    }
    let v = p.list[0].basin.as_ref().unwrap().g.volume();
    assert!((v - 20.0).abs() < 0.2, "{v}");

    let mut d = desc([60.0, 60.0], 0.5);
    d.sim.as_mut().unwrap().size = Some([40.0, 40.0]);
    d.pos.y = 0.5;
    let (mut p, set) = pools(d, &mut phys);
    p.list[0].tide(1.5, 5.0);
    for _ in 0..60 * 20 {
        p.step(&set, &mut phys, None, DT, 0.0, Vec3::ZERO);
    }
    let y = p.at(&set, Vec3::ZERO).unwrap().1.y;
    assert!((y - 1.5).abs() < 0.05, "{y}");
    assert_eq!(p.at(&set, Vec3::new(28.0, 0.0, 0.0)).unwrap().1.y, 1.5);
}
#[test]
fn waters_lie_above_each_other() {
    let mut phys = Phys::default();
    boxed(&mut phys, 1, Vec3::new(0.0, 5.0, 0.0), Vec3::new(9.0, 0.2, 9.0));
    phys.step(DT, |_, _, _| {});
    let low = WaterDesc { pos: Vec3::Y, bottom: Some(-1.0), top: Some(4.5), ..desc([10.0, 10.0], 0.25) };
    let high = WaterDesc { pos: Vec3::Y * 6.0, bottom: Some(5.0), top: Some(9.0), ..desc([10.0, 10.0], 0.25) };
    let set = Arc::new(WaterSet::new(&[low, high]));
    let mut p = Pools::default();
    p.begin(&set, &mut phys, None);
    let y = |y: f32| p.at(&set, Vec3::new(0.0, y, 0.0)).unwrap();
    assert_eq!((y(0.5).1.y, y(5.5).1.y), (1.0, 6.0));
    assert!((y(5.5).1.depth - 0.8).abs() < 1e-3 && (y(0.2).1.depth - 1.0).abs() < 1e-3);
}
/// Kisten und ein Boot in einem kleinen Becken. Gibt größte Unruhe und verlorenes Wasser in den letzten Sekunden zurück
fn harbour(seconds: usize) -> (f32, f64) {
    let mut phys = Phys::default();
    let d = WaterDesc { pos: Vec3::Y * 2.0, ..desc([14.0, 10.0], 0.25) };
    for (k, m) in [230.0, 190.0, 280.0].into_iter().enumerate() {
        let c = crate::scene::ColliderDesc {
            shape: "box".into(),
            size: vec![0.43; 3],
            offset: Vec3::ZERO,
            ..Default::default()
        };
        let at = Vec3::new(k as f32 * 2.1 - 5.0, 2.4, 1.5);
        phys.dynamic(10 + k as u32, &c, "", at, glam::Quat::IDENTITY, Vec3::ONE, m).unwrap();
    }
    let boat = crate::phys::BoatDesc { size: [5.2, 1.75, 0.8], mass: 700.0, ..Default::default() };
    phys.launch(20, &boat, Vec3::new(2.0, 2.3, -2.0), glam::Quat::from_rotation_y(1.2), 1.0).unwrap();
    let (mut p, set) = pools(d, &mut phys);
    let before = p.list[0].basin.as_ref().unwrap().g.volume();
    let mut rough = 0.0f32;
    for k in 0..seconds * 60 {
        p.step(&set, &mut phys, None, DT, 0.0, Vec3::ZERO);
        let mut out = crate::phys::Wake::default();
        let mut reach = p.take_reach(None, &[], false);
        phys.float(DT, &mut reach, &|at| p.at(&set, at).map(|s| s.1), &mut out);
        p.give_reach(reach);
        p.pushes.append(&mut out.pushes);
        phys.step(DT, |_, _, _| {});
        if k > (seconds - 5) * 60 {
            let g = &p.list[0].basin.as_ref().unwrap().g;
            let wet = |k: &usize| g.h[*k] > 0.0;
            let mid =
                (0..g.h.len()).filter(wet).map(|k| g.level(k)).sum::<f32>() / (0..g.h.len()).filter(wet).count() as f32;
            rough = (0..g.h.len()).filter(wet).fold(rough, |m, k| m.max((g.level(k) - mid).abs()));
        }
    }
    let after = p.list[0].basin.as_ref().unwrap().g.volume();
    (rough, after - before)
}
#[test]
fn floating_things_come_to_rest_and_lose_no_water() {
    // 1,4 Tonnen verdrängen 1,4 Kubikmeter. Ein Teil davon lag schon am Anfang im Wasser
    let (rough, more) = harbour(40);
    assert!(rough < 0.035 && more > 0.8 && more < 1.4, "{rough} {more}");
}
#[test]
fn swell_is_everywhere_from_the_first_moment() {
    let mut phys = Phys::default();
    let mut d = desc([200.0, 200.0], 0.5);
    d.pos.y = 5.0;
    d.sim.as_mut().unwrap().size = Some([100.0, 100.0]);
    d.swell = Some(skald_render::SwellDesc { height: 1.0, ..Default::default() });
    let (mut p, set) = pools(d, &mut phys);
    p.step(&set, &mut phys, None, DT, 0.0, Vec3::ZERO);
    let y = |k: i32| p.at(&set, Vec3::new(k as f32, 5.0, 0.0)).unwrap().1.y;
    let (low, high) = (-25..25).map(y).fold((9.0f32, 0.0f32), |a, y| (a.0.min(y), a.1.max(y)));
    assert!(high - low > 0.3 && high - low < 2.5, "{low} {high}");
}
#[test]
fn the_water_of_a_land_moves_along_with_its_level_and_ends_at_its_shore() {
    // Im Westen des Rechtecks See, im Osten eine Senke, die trocken bleibt
    let v = (0..21 * 21).map(|k| (k % 21) as f32 * 5.0 - 50.0).collect();
    let shore = Some(Arc::new(skald_render::Shore { lo: Vec2::splat(-50.0), step: 5.0, cols: 21, v }));
    let lake = |x: f32| WaterDesc {
        name: "tarn".into(),
        pos: Vec3::new(x, 4.0, 0.0),
        size: [80.0, 80.0],
        shore: shore.clone(),
        land: true,
        ..Default::default()
    };
    let mut phys = Phys::default();
    let (mut p, set) = pools(lake(0.0), &mut phys);
    assert!(p.at(&set, Vec3::new(-20.0, 0.0, 0.0)).is_some() && p.at(&set, Vec3::new(30.0, 0.0, 0.0)).is_none());
    assert!(p.among(&set, Vec3::new(-20.0, 0.0, 0.0), |d| !d.land).is_none());
    p.find("tarn").unwrap().tide(5.0, 0.0);
    let set = Arc::new(WaterSet::new(&[lake(-5.0)]));
    p.follow(&set);
    assert_eq!(p.at(&set, Vec3::new(-20.0, 0.0, 0.0)).unwrap().1.y, 5.0);
    assert_eq!(p.list[0].lift, 1.0);
}
#[test]
fn calm_water_shows_the_same_cells_again() {
    let mut phys = Phys::default();
    let mut d = desc([10.0, 10.0], 0.25);
    d.pos.y = 1.0;
    let (mut p, set) = pools(d, &mut phys);
    let mut step = |p: &mut Pools| p.step(&set, &mut phys, None, DT, 0.0, Vec3::ZERO);
    let cells = |p: &Pools| p.tide(Vec2::ZERO).unwrap().list[0].cells.clone().unwrap().list;
    let a = cells(&p);
    assert!(Arc::ptr_eq(&a, &cells(&p)), "two cameras of one picture share them");
    step(&mut p);
    assert!(!Arc::ptr_eq(&a, &cells(&p)), "it was still awake");
    (0..100).for_each(|_| step(&mut p));
    let a = cells(&p);
    step(&mut p);
    assert!(Arc::ptr_eq(&a, &cells(&p)));
    p.pushes.push(Push { pos: Vec3::Y, radius: 1.0, kick: Vec2::X * 500.0, volume: 0.0 });
    step(&mut p);
    assert!(!Arc::ptr_eq(&a, &cells(&p)));
}
