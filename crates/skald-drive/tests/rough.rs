//! Was ein Auto aushalten muss: 300 km/h, Kerbs, Sprünge, Hänge, und jeder Lauf ist gleich.
use glam::{Quat, Vec3};
use skald_drive::{Air, Car, CarDesc, Ground, Pedals, Spot, Surfaces, car::Help, desc::PRESETS};
use std::sync::Arc;

const DT: f32 = 1.0 / 60.0;
/// Boden aus einer Formel
struct Hills(fn(f32, f32) -> f32);
impl Ground for Hills {
    fn cast(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Spot> {
        let mut dist = 0.0;
        let mut normal = Vec3::Y;
        for _ in 0..4 {
            let p = from + dir * dist;
            let (y, d) = ((self.0)(p.x, p.z), 0.02);
            let gx = ((self.0)(p.x + d, p.z) - (self.0)(p.x - d, p.z)) / (2.0 * d);
            let gz = ((self.0)(p.x, p.z + d) - (self.0)(p.x, p.z - d)) / (2.0 * d);
            normal = Vec3::new(-gx, 1.0, -gz).normalize();
            let lean = normal.dot(dir);
            if lean > -0.05 {
                return None;
            }
            dist += (Vec3::new(p.x, y, p.z) - p).dot(normal) / lean;
        }
        // An einer Kante springt die Suche hin und her: Nur was wirklich am Boden endet, trifft ihn
        let p = from + dir * dist;
        let on = (p.y - (self.0)(p.x, p.z)).abs() < 0.05;
        (on && (0.0..=max).contains(&dist)).then_some(Spot {
            dist,
            normal,
            surface: 0,
            grip: 1.0,
            wet: 0.0,
            even: false,
            who: 0,
            vel: Vec3::ZERO,
        })
    }
}
fn car(name: &str, y: f32, kmh: f32) -> Car {
    let (d, t) = CarDesc::preset(name).unwrap();
    let mut c = Car::new(Arc::new(d), &t, Vec3::Y * y, Quat::IDENTITY);
    c.help = Help::level(0.0);
    c.place(Vec3::Y * y, Quat::IDENTITY, kmh / 3.6);
    c
}
fn run(
    c: &mut Car,
    g: &dyn Ground,
    seconds: f32,
    mut pedals: impl FnMut(f32, &Car) -> Pedals,
    mut look: impl FnMut(&Car),
) {
    let all = Surfaces::default();
    for k in 0..(seconds / DT) as usize {
        c.pedals = pedals(k as f32 * DT, c);
        c.step(DT, g, &all, &Air::default());
        assert!(c.origin().is_finite() && c.s.spin.is_finite(), "{} after {} s", c.desc.title, k as f32 * DT);
        look(c);
    }
}
/// Nicht jedes fährt `kmh`
fn pace(name: &str, kmh: f32) -> f32 {
    let most = match name {
        "kart" | "truck" => 90.0,
        "tank" => 55.0,
        "bicycle" => 40.0,
        _ => f32::MAX,
    };
    kmh.min(most)
}
fn all() -> impl Iterator<Item = &'static str> {
    PRESETS.iter().map(|p| p.0)
}

#[test]
fn straight_at_three_hundred() {
    let mut c = car("gt", 0.0, 300.0);
    let (mut high, mut low) = (0.0f32, 9.0f32);
    // Ein kurzer Ruck am Lenkrad klingt ab
    let steer = |t: f32, _: &Car| Pedals {
        throttle: 1.0,
        steer: if (1.0..1.15).contains(&t) { 0.05 } else { 0.0 },
        ..Default::default()
    };
    run(&mut c, &Hills(|_, _| 0.0), 8.0, steer, |c| {
        (high, low) = (high.max(c.origin().y), low.min(c.origin().y));
    });
    assert!(c.speed() * 3.6 > 290.0, "{}", c.speed() * 3.6);
    assert!(c.s.spin.length() < 0.02, "still turning: {}", c.s.spin);
    assert!(high - low < 0.06, "it jumps: {low} to {high}");
}
#[test]
fn over_kerbs_without_a_somersault() {
    // Rippen von 4,5 cm unter den rechten Rädern
    let ribs = Hills(|x, z| if x > 0.3 { 0.045 * (0.5 + 0.5 * (z * 12.6).sin()) } else { 0.0 });
    for name in all() {
        let speed = pace(name, 160.0);
        let mut c = car(name, 0.0, speed);
        let mut worst = 1.0f32;
        run(
            &mut c,
            &ribs,
            3.0,
            |_, _| Pedals { throttle: 0.4, ..Default::default() },
            |c| {
                worst = worst.min((c.s.rot * Vec3::Y).y);
            },
        );
        assert!(worst > 0.98, "{name} leans to {worst}");
        assert!(c.speed() * 3.6 > speed * 0.7, "{name} is slowed to {}", c.speed() * 3.6);
    }
}
#[test]
fn lands_on_its_wheels() {
    // Schanze: 1,2 m auf 14 m, dann nichts
    let jump = Hills(|_, z| if (-54.0..-40.0).contains(&z) { (-40.0 - z) / 14.0 * 1.2 } else { 0.0 });
    for name in all() {
        let mut c = car(name, 0.0, pace(name, 85.0));
        let (mut air, mut nose, mut tilt) = (0.0f32, [0.0f32; 2], 0.0f32);
        let look = |c: &Car| {
            air = air.max(c.s.air);
            let up = (c.s.rot * Vec3::NEG_Z).y.clamp(-1.0, 1.0).asin().to_degrees();
            nose = [nose[0].min(up), nose[1].max(up)];
            tilt = tilt.max((c.s.rot * Vec3::X).y.abs());
        };
        run(&mut c, &jump, 9.0, |_, _| Pedals::default(), look);
        println!("{name}: {air:.2} s in the air, nose from {:.0} to {:.0} degrees, tilt {tilt:.2}", nose[0], nose[1]);
        assert!(air > 0.15, "{name} never left the ground: {air}");
        assert!((c.s.rot * Vec3::Y).y > 0.99, "{name} ends on its side");
        assert!(c.origin().y.abs() < 0.12, "{name} does not come to rest: {}", c.origin().y);
    }
}
#[test]
fn stands_on_a_slope() {
    let slope = Hills(|_, z| -z * 0.18);
    for name in all() {
        let mut c = car(name, 0.0, 0.0);
        c.place(Vec3::ZERO, Quat::from_rotation_x(0.18f32.atan()), 0.0);
        // Sonst legt die Automatik im Stand den Rückwärtsgang ein
        c.auto = false;
        run(&mut c, &slope, 2.0, |_, _| Pedals { brake: 1.0, ..Default::default() }, |_| ());
        let from = c.origin();
        run(&mut c, &slope, 10.0, |_, _| Pedals { brake: 1.0, ..Default::default() }, |_| ());
        let crept = c.origin().distance(from);
        assert!(crept < 0.05, "{name} creeps {crept} m in 10 s");
    }
}
#[test]
fn the_same_every_time() {
    let ground = Hills(|x, z| (x * 0.2).sin() * 0.1 + (z * 0.13).sin() * 0.2);
    let go = |frames: &[f32]| {
        let mut c = car("rally", 0.5, 60.0);
        let all = Surfaces::default();
        for (k, dt) in frames.iter().enumerate() {
            c.pedals = Pedals { throttle: 0.8, steer: (k as f32 * 0.03).sin() * 0.6, ..Default::default() };
            c.step(*dt, &ground, &all, &Air::default());
        }
        c
    };
    let (a, b) = (go(&[DT; 600]), go(&[DT; 600]));
    assert_eq!(a.s, b.s);
    // Was gespeichert und zurückgeholt wird, fährt genauso weiter
    let mut c = go(&[DT; 300]);
    let kept = c.s.clone();
    let all = Surfaces::default();
    let on = |c: &mut Car| (0..120).for_each(|_| c.step(DT, &ground, &all, &Air::default()));
    on(&mut c);
    let mut d = car("rally", 0.5, 0.0);
    (d.s, d.pedals, d.help) = (kept, c.pedals, c.help);
    on(&mut d);
    assert!(c.origin().distance(d.origin()) < 1e-4, "{} and {}", c.origin(), d.origin());
}
