use glam::{Quat, Vec3};
use skald_drive::{
    Air, Car, CarDesc, Surfaces,
    car::Help,
    desc::TyreDesc,
    pilot::{Mood, Pilot},
    track::{Road, Skill, TrackDesc, line, pace},
};
use std::{f32::consts::PI, sync::Arc};

const DT: f32 = 1.0 / 60.0;
const WING: &str = "preset = 'gt'\nmass = 1450\n[drive]\nlayout = 'all'\n[aero]\ndrag = 0.9\nfront = 1.8\nrear = 2.8\n\
                    [engine]\nlimit = 8600\ntorque = [[1000, 760], [2500, 1180], [5000, 1500], [8600, 1200]]";

fn long_bend(radius: f32) -> Road {
    let mut points = String::new();
    let mut add = |x: f32, z: f32| points.push_str(&format!("{x:.3} {z:.3} 0\n"));
    (0..80).for_each(|k| add(0.0, 800.0 - k as f32 * 10.0));
    let steps = (radius * PI / 10.0) as usize;
    for k in 0..=steps {
        let a = k as f32 / steps as f32 * PI;
        add(radius - radius * a.cos(), -radius * a.sin());
    }
    (1..=40).for_each(|k| add(radius * 2.0, k as f32 * 10.0));
    let text = format!("width = 7\nclosed = false\ncolumns = \"x z y\"\npoints = \"\"\"\n{points}\"\"\"");
    Road::new(&TrackDesc::parse(&text).unwrap(), &Surfaces::default(), &|_, _| 0.0).unwrap()
}
struct Seen {
    out: Option<f32>,
    mean: f32,
    want: f32,
}
fn through(r: &Road, radius: f32, (d, t): &(CarDesc, [TyreDesc; 2]), level: f32) -> Seen {
    let l = line::best(r, d.lane() * 0.5 + 0.35);
    let mood = Mood { level, mistakes: 0.0, ..Default::default() };
    let plan = pace(&l, &Skill::of(d, t, 0.0), mood.use_of_grip(), &|_| 1.0);
    let mut car = Car::new(Arc::new(d.clone()), t, Vec3::ZERO, Quat::IDENTITY);
    car.help = Help::level(0.5);
    let (pos, rot) = r.pose(40.0, l.read(&l.t, 40.0));
    car.place(pos, rot, 40.0);
    let mut pilot = Pilot::new(mood, 3);
    let (from, to) = (830.0 + radius * 0.4, 790.0 + radius * PI - radius * 0.4);
    let (ground, mut sum, mut want, mut n) = (Surfaces::default(), 0.0, 0.0, 0.0f32);
    for _ in 0..(90.0 / DT) as usize {
        car.pedals = pilot.drive(&car, r, &l, &plan, &[], DT);
        car.step(DT, r, &ground, &Air::default());
        let p = r.place(car.origin());
        let Some(p) = p.filter(|p| p.t.abs() < r.at(p.s).half) else {
            return Seen { out: Some(car.origin().z), mean: sum / n.max(1.0), want: want / n.max(1.0) };
        };
        if p.s > to {
            break;
        }
        if p.s > from {
            (sum, want, n) = (sum + car.speed(), want + pilot.want, n + 1.0);
        }
    }
    Seen { out: None, mean: sum / n.max(1.0), want: want / n.max(1.0) }
}
#[test]
fn a_driver_stays_on_the_road_in_a_long_bend() {
    let gt = CarDesc::preset("gt").unwrap();
    let wing = CarDesc::parse(WING, &|_| None).unwrap();
    let mut wrong = vec![];
    for (radius, name, car, least) in
        [(180.0, "gt", &gt, 41.0), (180.0, "wing", &wing, 45.0), (300.0, "gt", &gt, 53.0), (300.0, "wing", &wing, 62.0)]
    {
        let r = long_bend(radius);
        for level in [0.6, 0.8, 0.95, 1.0] {
            let s = through(&r, radius, car, level);
            let line = format!("{name} {radius} m level {level}: {:.1} of {:.1} m/s, left {:?}", s.mean, s.want, s.out);
            println!("{line}");
            if s.out.is_some() || s.mean < least || s.want > s.mean * 1.03 {
                wrong.push(line);
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
