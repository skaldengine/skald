//! Ein Bild Weg auf festem Grund: Stufen hinauf und hinunter, an Steilem entlang, abrutschen, fallen, landen.
use crate::{
    phys::{Build, Footing, Ground, Phys},
    world::{Char, Stance},
};
use glam::Vec3;

/// Schneller rutscht niemand, m/s
const SLIP: f32 = 9.0;
/// Über so viele Meter zurück wird gemessen, wie steil ein Aufstieg war
const ROPE: f32 = 0.6;

/// Wer durch Körper hindurchgeht, steigt auf keinen hinauf: So weit über den Füßen trägt ihn trotzdem einer, Meter
const SUNK: f32 = 0.1;

/// Was für eine Figur auf ihrem Weg feststeht
pub(super) struct Mover<'a> {
    pub phys: &'a Phys,
    pub foot: Footing<'a>,
    pub build: Build,
    /// Umriss ohne die Hilfe beim Klettern: Wo er nicht hineinpasst, geht sie auch dann nicht hin
    full: Build,
    /// Höchste Stufe und wie weit es am Boden bergab gehen darf, ohne zu fallen
    pub step: f32,
    /// So hoch über den Füßen beginnt die Suche nach Boden
    rise: f32,
    pub snap: f32,
    /// Kleinstes y der Normale, auf der man stehen kann. Unter −1: überall
    pub flat: f32,
    /// Stößt an Wände
    pub solid: bool,
    /// Größe gegenüber einem Menschen
    pub size: f32,
}

fn level(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

impl<'a> Mover<'a> {
    /// `s`: Größe der Figur
    pub fn new(phys: &'a Phys, foot: Footing<'a>, b: Build, c: &Char, s: f32) -> Self {
        // Geduckt nicht: Mit so hohen Füßen wäre sie größer als aufrecht und steckte unter jeder niedrigen Decke fest
        let free = c.stance.climb > 0.0 && c.low >= 1.0;
        // Aus einem Loch zieht sie sich an den Händen heraus
        let step = if free { c.desc.height * s * 0.6 } else { c.step(s) };
        let slope = if free { 80.0 } else { c.desc.slope };
        // Ohne Gelände darf auch er Stufen steigen: Dort fiele er sonst durch die Treppe ins Leere
        let rise = if c.solid || foot.void() { step } else { step.min(SUNK * s) };
        Self {
            phys,
            foot: if c.solid || !c.sinks { foot } else { foot.terrain_only() },
            build: Build { foot: step + 0.02, ..b },
            full: b,
            step,
            rise,
            snap: c.step(s) * 1.28,
            flat: if c.solid && !c.frozen { slope.to_radians().cos() } else { -2.0 },
            solid: c.solid,
            size: s,
        }
    }
    /// Ohne die Hilfe, mit der eine Figur gerade aus einem Loch klettert
    pub fn walk_only(&mut self, c: &Char, s: f32) {
        self.step = c.step(s);
        self.rise = self.rise.min(self.step);
        self.build = Build { foot: self.step + 0.02, ..self.full };
        self.flat = if c.solid { c.desc.slope.to_radians().cos() } else { -2.0 };
    }
    /// Boden unter `at`, ab der höchsten Stufe über den Füßen
    pub fn below(&self, at: Vec3, drop: f32) -> Ground {
        self.foot.top(at.x, at.z, at.y + self.rise + 0.02, self.rise + drop + 0.1)
    }
    /// Neigung, die für die Füße zählt. Einzelne steile Flächen auf Geröll und Kanten von Stufen fallen heraus.
    fn tilt(&self, at: Vec3, g: &Ground) -> Vec3 {
        let at = Vec3::new(at.x, g.y, at.z);
        if g.entity == 0 {
            self.foot.terrain_only().wide(at, (0.4 * self.size).max(0.3))
        } else if g.normal.y >= self.flat {
            g.normal
        } else {
            let n = self.foot.wide(at, self.ring());
            if n.y < self.flat { self.brink(at, n).unwrap_or(n) } else { n }
        }
    }
    /// Steil, aber gleich dahinter liegt ebener Grund: eine schräge Kante, auf die man steigt, und keine Wand
    fn brink(&self, at: Vec3, n: Vec3) -> Option<Vec3> {
        let up = -level(n).normalize_or_zero();
        [0.12, 0.24].iter().find_map(|d| {
            let q = at + up * *d * self.size;
            let g = self.foot.solid(q.x, q.z, at.y + self.step * 0.7, self.step * 0.7)?;
            (g.normal.y >= self.flat).then_some(g.normal)
        })
    }
    fn ring(&self) -> f32 {
        (self.build.radius * 0.5).max(0.12)
    }
    /// Spalten zwischen Steinen: Tragen zwei Seiten gegenüber, fällt der Fuß nicht hinein.
    fn span(&self, at: Vec3, g: Ground) -> Ground {
        if !self.foot.near || at.y - g.y < 0.08 * self.size {
            return g;
        }
        let [l, r, b, f] = self.foot.around(at, self.ring(), self.step);
        let low = |a: Ground, b: Ground| if a.y < b.y { a } else { b };
        let (x, z) = (low(l, r), low(b, f));
        let best = if x.y > z.y { x } else { z };
        let holds = best.y > g.y + 0.06 && best.y <= at.y + 0.02;
        if holds { Ground { normal: Vec3::Y, ..best } } else { g }
    }
    /// Kann man von `p` nach `to` treten? Gibt den neuen Ort zurück oder die Richtung, aus der es nicht weitergeht.
    fn tread(&self, st: &Stance, grounded: bool, p: Vec3, to: Vec3) -> Result<Vec3, Vec3> {
        let back = -level(to - p).normalize_or_zero();
        let g = self.below(to, self.snap);
        let at = |y: f32| Vec3::new(to.x, y, to.z);
        if g.y <= p.y {
            let g = if grounded { self.span(to, g) } else { g };
            let y = if grounded && g.y >= p.y - self.snap { g.y } else { p.y };
            let climbs = self.solid && self.full.foot < self.build.foot && self.foot.near;
            let tight = climbs && !self.phys.fits(&self.full, at(y)) && self.phys.fits(&self.full, p);
            return if tight { Err(back) } else { Ok(at(y)) };
        }
        let n = self.tilt(to, &g);
        if n.y < self.flat {
            return Err(level(n).normalize_or(back));
        }
        // Viele kleine Absätze machen aus einer Felswand keine Treppe
        let run = level(to - st.rope).length().min(ROPE * self.size);
        let most = run * (1.0 - self.flat * self.flat).max(0.0).sqrt() / self.flat.max(0.1) + self.step * 1.1;
        if grounded && g.entity != 0 && self.flat > -1.0 && g.y - st.rope.y > most {
            let n = level(self.foot.wide(at(g.y), self.ring()));
            return Err(if n.length() > 0.2 { n.normalize() } else { back });
        }
        // Unter eine niedrige Decke steigt niemand
        let low = self.solid && self.foot.near && g.y - p.y > 0.01 && !self.phys.fits(&self.full, at(g.y));
        if low && self.phys.fits(&self.full, p) {
            return Err(back);
        }
        Ok(at(g.y))
    }
    /// Ein kurzes Stück gehen. Was nicht geht, wird zur Seite abgelenkt.
    fn advance(&self, st: &Stance, grounded: bool, p: Vec3, mut d: Vec3) -> Vec3 {
        for _ in 0..3 {
            let to = if self.solid { self.phys.slide(&self.build, p, d) } else { p + d };
            if (to - p).length_squared() < 1e-10 {
                return p;
            }
            match self.tread(st, grounded, p, to) {
                Ok(to) => return to,
                Err(n) => {
                    let into = d.dot(n);
                    if into > -1e-6 {
                        return p;
                    }
                    d -= n * into * 1.001;
                }
            }
        }
        p
    }
    /// Waagrechter Weg in Stücken, die kürzer sind als eine Stufe tief ist. So überspringt auch Rennen nichts.
    pub fn go(&self, st: &mut Stance, grounded: bool, from: Vec3, mv: Vec3) -> Vec3 {
        let mut p = from;
        let n = ((mv.length() / (self.build.radius * 0.6)).ceil() as usize).clamp(1, 16);
        for _ in 0..n {
            p = self.advance(st, grounded, p, mv / n as f32);
            // Das Seil zieht den Messpunkt nach
            let (d, len) = (p - st.rope, level(p - st.rope).length());
            if len > ROPE * self.size {
                st.rope += d * (1.0 - ROPE * self.size / len);
            }
        }
        p
    }
    /// Senkrecht: springen, fallen, landen, auf Steilem rutschen
    pub fn fall(&self, c: &mut Char, mut p: Vec3, dt: f32) -> Vec3 {
        let st = &mut c.stance;
        c.vy -= c.gravity * dt;
        let mut up = c.vy * dt;
        if c.vy > 0.0 && self.solid && self.foot.near {
            let room = self.phys.headroom(&self.build, p, up);
            if room < up {
                (up, c.vy) = (room, 0.0);
            }
        }
        let g = self.span(p, self.below(p, self.snap - up.min(0.0)));
        let y = p.y + up;
        let held = c.grounded || std::mem::take(&mut st.sliding);
        let touch = y <= g.y || (held && c.vy <= 0.0 && y < g.y + self.snap);
        if !touch || c.vy > 0.0 {
            if std::mem::take(&mut st.stood) {
                // Wer fällt, behält den Schwung dessen, worauf er stand
                st.push += level(st.ride);
                c.vy += st.ride.y.max(0.0);
            }
            if self.solid
                && self.foot.near
                && up < 0.0
                && let Some((d, n)) = self.phys.edge(&self.build, p, -up)
            {
                // Mit dem Leib auf einer Kante: abrutschen. Geht das nicht, trägt sie die Kante
                let side = (1.6 * dt).max(-up * 0.3);
                let to = self.phys.slide(&self.build, p, n * side);
                if to.distance(p) < side * 0.2 {
                    p.y -= d;
                    return self.rest(c, p, dt);
                }
                (p.x, p.z) = (to.x, to.z);
            }
            c.grounded = false;
            st.on = 0;
            p.y = y.max(g.y);
            return p;
        }
        // Der Leib klemmt zwischen zwei Felsen: dort bleibt sie stehen
        let low = Vec3::new(p.x, g.y, p.z);
        if p.y - g.y > 0.01 && self.wedged(p, low) {
            return self.rest(c, p, dt);
        }
        p = low;
        st.normal = g.normal;
        let n = self.tilt(p, &g);
        let down = level(n).normalize_or_zero();
        // Drei Grad Spielraum, damit an der Grenze niemand zwischen Stehen und Rutschen flackert
        let steep = n.y < self.flat - 0.045;
        let ahead = p + down * self.ring();
        if steep && self.below(ahead, self.snap).y < p.y - 0.03 {
            let side = level(n).length();
            st.push = (st.push + down * c.gravity * 0.8 * side * n.y * dt).clamp_length_max(SLIP);
            c.vy = -st.push.length() * side / n.y.max(0.2);
            (c.grounded, st.stood, st.sliding, st.on) = (false, false, true, g.entity);
            return p;
        }
        if !st.stood {
            st.rope = p;
            st.push -= level(self.phys.speed_of(g.entity, p));
        }
        st.push *= (-14.0 * dt).exp();
        (c.grounded, st.stood, st.on, c.vy) = (true, true, g.entity, 0.0);
        p
    }
    fn wedged(&self, p: Vec3, low: Vec3) -> bool {
        self.foot.near && self.solid && !self.phys.fits(&self.full, low) && self.phys.fits(&self.full, p)
    }
    /// Stehen, ohne dass etwas unter den Füßen ist
    fn rest(&self, c: &mut Char, p: Vec3, dt: f32) -> Vec3 {
        let st = &mut c.stance;
        st.push *= (-14.0 * dt).exp();
        (st.normal, st.stood) = (Vec3::Y, true);
        (c.grounded, c.vy) = (true, 0.0);
        p
    }
    /// Mittlere Bodenhöhe um den Ort, an dem der nachhinkende Körper ankommt. Treppen werden so zur Schräge.
    pub fn ahead(&self, p: Vec3, vel: Vec3) -> f32 {
        const APART: f32 = 0.18;
        let way = level(vel).clamp_length_max(8.0);
        let (mid, d) = (p + way * (2.0 / Stance::RATE), way.normalize_or(Vec3::X) * APART * self.size);
        // Von der Mitte nach außen, an Wänden und Abgründen ist Schluss
        let next = |at: Vec3, y: f32| {
            let g = self.foot.top(at.x, at.z, y + self.rise * 1.1, (self.rise + self.step) * 1.1).y;
            if (g - y).abs() <= self.step * 1.1 { g } else { y }
        };
        let half = next(p + (mid - p) * 0.5, p.y);
        let here = next(mid, half);
        let (a, b) = (next(mid + d, here), next(mid - d, here));
        (here + a + b + next(mid + d * 2.0, a) + next(mid - d * 2.0, b)) / 5.0
    }
    /// Steckt sie in einem Loch zwischen Felsen? Sucht zu Fuß einen Weg nach draußen, den weitesten Punkt zuerst.
    pub fn enclosed(&self, st: &Stance, p: Vec3) -> bool {
        const CELL: f32 = 0.4;
        let size = self.size.max(0.3);
        let cell = |q: Vec3| (((q.x - p.x) / CELL / size).round() as i32, ((q.z - p.z) / CELL / size).round() as i32);
        let (mut seen, mut open) = (vec![(0, 0)], vec![p]);
        while let Some(k) = (0..open.len()).max_by(|a, b| far(open[*a], p).total_cmp(&far(open[*b], p))) {
            let from = open.swap_remove(k);
            if far(from, p) > 2.4 * size {
                return false;
            }
            for k in 0..8 {
                let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                let mut st = Stance { rope: from, ..st.clone() };
                let mut to = self.go(&mut st, true, from, Vec3::new(s, 0.0, c) * CELL * size);
                to.y = self.below(to, 4.0 * size).y;
                if !seen.contains(&cell(to)) {
                    seen.push(cell(to));
                    open.push(to);
                }
            }
        }
        true
    }
}
fn far(a: Vec3, b: Vec3) -> f32 {
    level(a - b).length()
}
