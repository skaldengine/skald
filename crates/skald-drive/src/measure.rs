//! Prüffeld: misst ein Auto wie eine Fachzeitschrift. Trocken, eben, mit warmen Reifen, 60 Bilder je Sekunde.
use crate::{Air, Car, CarDesc, G, Pedals, Surfaces, car::Help, desc::TyreDesc, surface::Flat};
use glam::{Quat, Vec3};
use serde::Serialize;
use std::sync::Arc;

const DT: f32 = 1.0 / 60.0;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Sheet {
    pub power_kw: f32,
    pub kg_per_kw: f32,
    /// Sekunden, fehlt, wenn das Auto nicht so schnell wird
    pub to_100: Option<f32>,
    pub to_200: Option<f32>,
    pub quarter_mile: Option<f32>,
    pub top_kmh: f32,
    /// Meter
    pub brake_100: Option<f32>,
    /// g auf dem Kreis von 50 m Halbmesser und bei hohem Tempo
    pub corner: f32,
    pub corner_fast: f32,
    /// Dabei: Neigung in Grad, und wie viel stärker vorn als hinten gelenkt wird (Grad je g, positiv schiebt)
    pub roll: f32,
    pub understeer: f32,
    pub wet_corner: f32,
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct Trace {
    /// (Sekunde, km/h, U/min, Gang)
    pub run: Vec<[f32; 4]>,
    /// Lenkwinkel am Rad in Grad gegen Querbeschleunigung in g
    pub turn: Vec<[f32; 2]>,
}

struct Field {
    car: Car,
    all: Surfaces,
    flat: Flat,
}
impl Field {
    fn new(d: &Arc<CarDesc>, t: &[TyreDesc; 2], help: f32, wet: f32) -> Self {
        let mut car = Car::new(d.clone(), t, Vec3::ZERO, Quat::IDENTITY);
        car.help = Help::level(help);
        Self { car, all: Surfaces::default(), flat: Flat { surface: 0, wet } }
    }
    fn go(&mut self, p: Pedals) {
        self.car.pedals = p;
        self.car.step(DT, &self.flat, &self.all, &Air::default());
    }
    fn kmh(&self) -> f32 {
        self.car.speed() * 3.6
    }
}

pub fn sheet(d: CarDesc, t: &[TyreDesc; 2]) -> (Sheet, Trace) {
    let (watt, _) = d.engine.power();
    let mut s = Sheet { power_kw: watt / 1000.0, kg_per_kw: d.mass / (watt / 1000.0), ..Default::default() };
    let mut trace = Trace::default();
    let d = Arc::new(d);
    launch(&d, t, &mut s, &mut trace);
    brake(&d, t, &mut s);
    // Ein Kart fährt engere Kreise
    let small = if d.wheelbase < 1.6 { 18.0 } else { 50.0 };
    let (g, roll, under) = circle(&d, t, small, 0.0, Some(&mut trace));
    (s.corner, s.roll, s.understeer) = (g, roll, under);
    s.corner_fast = circle(&d, t, 180.0, 0.0, None).0;
    s.wet_corner = circle(&d, t, small, 1.0, None).0;
    (s, trace)
}
fn launch(d: &Arc<CarDesc>, t: &[TyreDesc; 2], s: &mut Sheet, trace: &mut Trace) {
    let mut f = Field::new(d, t, 0.5, 0.0);
    (0..60).for_each(|_| f.go(Pedals { brake: 1.0, throttle: 0.5, ..Default::default() }));
    let from = f.car.origin();
    let mut best = 0.0;
    let mut since = 0.0;
    for k in 0..60 * 120 {
        let (was, time) = (f.kmh(), k as f32 * DT);
        f.go(Pedals { throttle: 1.0, ..Default::default() });
        let now = f.kmh();
        for (mark, out) in [(100.0, &mut s.to_100), (200.0, &mut s.to_200)] {
            if out.is_none() && now >= mark {
                *out = Some(time + DT * (mark - was) / (now - was).max(1e-4));
            }
        }
        if s.quarter_mile.is_none() && f.car.origin().distance(from) >= 402.34 {
            s.quarter_mile = Some(time + DT);
        }
        if k % 6 == 0 {
            trace.run.push([time, now, f.car.rpm(), f.car.s.gear as f32]);
        }
        if now > best + 0.02 {
            (best, since) = (now, 0.0);
        } else {
            since += DT;
        }
        if since > 4.0 {
            break;
        }
    }
    s.top_kmh = best;
}
fn brake(d: &Arc<CarDesc>, t: &[TyreDesc; 2], s: &mut Sheet) {
    let from = 100.0 / 3.6;
    if s.top_kmh < 101.0 {
        return;
    }
    let mut f = Field::new(d, t, 0.5, 0.0);
    f.car.place(Vec3::ZERO, Quat::IDENTITY, from + 1.0);
    while f.kmh() > 100.0 {
        f.go(Pedals::default());
    }
    let start = f.car.origin();
    for _ in 0..1200 {
        f.go(Pedals { brake: 1.0, ..Default::default() });
        if f.kmh() < 0.4 {
            break;
        }
    }
    s.brake_100 = Some(f.car.origin().distance(start));
}
/// Kreis fahren und langsam schneller werden, bis es nicht mehr geht: (g, Neigung, Untersteuern)
fn circle(d: &Arc<CarDesc>, t: &[TyreDesc; 2], radius: f32, wet: f32, mut trace: Option<&mut Trace>) -> (f32, f32, f32) {
    let mut f = Field::new(d, t, 0.0, wet);
    // Ohne Hilfen, damit das Auto misst und nicht die Regelung
    let mut v = (0.35 * G * radius).sqrt();
    f.car.place(Vec3::ZERO, Quat::IDENTITY, v);
    let mid = Vec3::new(radius, 0.0, 0.0);
    let (mut steer, mut sum, mut best, mut roll) = (0.0f32, 0.0, 0.0f32, 0.0);
    let (mut low, mut high) = (None, None);
    let mut smooth = 0.0;
    for k in 0..60 * 60 {
        let out = f.car.origin() - mid;
        let r = (out.x * out.x + out.z * out.z).sqrt();
        let off = r - radius;
        // Auf einen Punkt voraus zielen. Was dafür fehlt, weil die Reifen schräg laufen, lernt `sum`
        let speed = f.car.s.vel.length();
        let far = (speed * 0.55).max(3.0);
        let there = Quat::from_rotation_y(-far / radius) * (out / r * radius) + mid - f.car.origin();
        let way = f.car.s.vel / speed.max(0.1);
        let bend = 2.0 * (way.x * there.z - way.z * there.x) / there.length_squared();
        let real = -f.car.s.spin.y / speed.max(1.0);
        sum = (sum + (bend - real) * DT * 1.6).clamp(-1.5 / radius, 2.5 / radius);
        let want = (d.wheelbase * (bend + sum)).atan() / d.steering.lock.to_radians();
        steer += (want - steer) * 0.35;
        let gas = ((v - speed) * 0.6 + 0.12).clamp(0.0, 1.0);
        f.go(Pedals { steer: steer.clamp(-1.0, 1.0), throttle: gas, ..Default::default() });
        let g = speed * speed / r / G;
        if k % 30 == 0 && std::env::var_os("KREIS").is_some() {
            let o = &f.car.out;
            let w = |q: &dyn Fn(usize) -> f32| (0..4).map(|i| format!("{:7.2}", q(i))).collect::<String>();
            eprintln!(
                "r{radius} t{:5.1} g{g:5.2} off{off:6.2} st{:5.2} gas{gas:4.2} v{speed:5.1} N{} slip{} heat{} trav{} mu{}",
                k as f32 / 60.0, f.car.s.steer, w(&|i| o.wheels[i].load), w(&|i| o.wheels[i].slip),
                w(&|i| f.car.s.wheels[i].heat.skin), w(&|i| f.car.s.wheels[i].travel * 1000.0), w(&|i| f.car.grip[i] / o.wheels[i].load.max(1.0))
            );
        }
        smooth += (g - smooth) * 0.05;
        if k > 180 && (off.abs() < radius * 0.05) {
            v += DT * 0.22;
            let w = &f.car.s.wheels;
            let deg = ((w[0].steer + w[1].steer) * 0.5).to_degrees() - (d.wheelbase / r).atan().to_degrees();
            if let Some(t) = trace.as_deref_mut().filter(|_| k % 12 == 0) {
                t.turn.push([smooth, deg]);
            }
            if smooth > best {
                best = smooth;
                let side = f.car.s.rot * Vec3::X;
                roll = side.y.asin().to_degrees().abs();
            }
            if low.is_none() && smooth > 0.4 {
                low = Some((smooth, deg));
            }
            if smooth > best * 0.98 {
                high = high.filter(|h: &(f32, f32)| h.0 > smooth * 0.8).or(Some((smooth, deg)));
            }
        } else if k > 180 {
            break;
        }
    }
    let under = match (low, high) {
        (Some(a), Some(b)) if b.0 > a.0 + 0.05 => (b.1 - a.1) / (b.0 - a.0),
        _ => 0.0,
    };
    (best, roll, under)
}
