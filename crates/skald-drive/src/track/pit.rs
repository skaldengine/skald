//! Die Boxengasse: ein Streifen neben der Straße, auf dem man langsam fährt, und Stände, vor denen man hält.
use super::{
    desc::Side,
    road::{Place, Road},
};
use crate::smooth;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct PitDesc {
    /// Hier gilt das Tempo, Meter entlang der Straße
    pub from: f32,
    pub to: f32,
    pub side: Side,
    /// Meter vom Rand der Straße bis zur Mitte der Gasse und bis zur Mitte der Stände
    pub lane: f32,
    pub stand: f32,
    pub stands: u32,
    /// m/s
    pub speed: f32,
    /// Auf so vielen Metern davor und danach wechselt man hinüber
    pub blend: f32,
}
impl Default for PitDesc {
    fn default() -> Self {
        let (from, to, side) = (0.0, 0.0, Side::Right);
        Self { from, to, side, lane: 5.0, stand: 9.0, stands: 12, speed: 22.0, blend: 70.0 }
    }
}
impl PitDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(self.to > self.from + 30.0, "pit.to has to lie at least 30 m behind pit.from");
        ensure!(self.side != Side::Both, "pit.side is \"left\" or \"right\"");
        ensure!(self.stand > self.lane && self.lane > 0.0, "pit.stand has to be farther from the road than pit.lane");
        ensure!(self.stands > 0 && self.speed > 1.0, "pit.stands and pit.speed have to be above 0");
        Ok(())
    }
}
/// Die Gasse in Fahrtrichtung: Anfang und Länge, rechts oder links
#[derive(Clone, Copy, Debug)]
pub struct Pit {
    pub from: f32,
    pub len: f32,
    side: f32,
    lane: f32,
    stand: f32,
    stands: u32,
    pub speed: f32,
    blend: f32,
    /// Meter von der Mitte der Straße bis zur Gasse
    across: f32,
}
/// Engste Krümmung eines weichen Wechsels um `wide` Meter auf `long` Metern
fn bow(wide: f32, long: f32) -> f32 {
    6.0 * wide / long.max(1.0).powi(2)
}
/// So weit vor und nach dem Stand biegt man ein und aus
const TURN: f32 = 16.0;
/// So weit daneben zählt noch als „vor dem Stand“
const NEAR: f32 = 3.2;

impl Road {
    pub fn pit(&self) -> Option<Pit> {
        let d = self.desc.pit.as_ref()?;
        let (from, side) = if self.desc.reverse { (self.len - d.to, d.side.swap()) } else { (d.from, d.side) };
        let len = d.to - d.from;
        // Hinaus und wieder hinein muss auf den Rest der Runde passen
        let rest = if self.desc.closed { (self.len - len) * 0.45 } else { f32::MAX };
        Some(Pit {
            from: self.wrap(from),
            len,
            side: if side == Side::Left { -1.0 } else { 1.0 },
            lane: d.lane,
            stand: d.stand,
            stands: d.stands,
            speed: d.speed,
            blend: d.blend.min(rest).max(5.0),
            across: self.at(self.wrap(from)).half + d.lane,
        })
    }
    /// Steht oder fährt, wer hier ist, in der Gasse?
    pub fn in_pit(&self, at: Place) -> bool {
        self.pit().is_some_and(|p| {
            let x = p.along(self, at.s);
            (0.0..=p.len).contains(&x) && at.t * p.side > self.at(at.s).half + p.lane * 0.4
        })
    }
}
impl Pit {
    /// Meter hinter dem Anfang, an denen Stand `k` liegt
    pub fn stand(&self, k: u32) -> f32 {
        self.len * (0.5 + (k % self.stands) as f32) / self.stands as f32
    }
    /// Steht, wer hier ist, vor dem Stand `k`?
    pub fn before(&self, x: f32, k: u32) -> bool {
        (self.stand(k) - x).abs() < NEAR
    }
    /// Meter vom Anfang der Gasse bis `s`. Davor und dahinter teilt sich in der Mitte der übrigen Runde, sonst käme auf
    /// einem kurzen Kurs niemand je an ihrem Ende an
    pub fn along(&self, r: &Road, s: f32) -> f32 {
        let x = r.gap(self.from, s);
        if r.desc.closed && x < (self.len - r.len) * 0.5 { x + r.len } else { x }
    }
    /// Hat er sie samt dem Weg zurück hinter sich?
    pub fn past(&self, x: f32) -> bool {
        x > self.len + self.blend
    }
    /// Ist es zum Abbiegen schon zu spät?
    pub fn missed(&self, x: f32) -> bool {
        x > -self.blend * 0.9 && !self.past(x)
    }
    /// Ist er in der Gasse oder auf dem Weg hinein oder hinaus?
    pub fn busy(&self, x: f32) -> bool {
        x > -self.blend && !self.past(x)
    }
    /// Meter quer zur Straße an dieser Stelle auf dem Weg zum Stand `k`. `line`: wo er ohne Halt führe
    pub fn way(&self, r: &Road, s: f32, k: u32, line: f32) -> f32 {
        let (x, half) = (self.along(r, s), r.at(s).half);
        let on = smooth(-self.blend, -4.0, x) * (1.0 - smooth(self.len + 4.0, self.len + self.blend, x));
        let near = 1.0 - smooth(2.0, TURN, (x - self.stand(k)).abs());
        let there = self.side * (half + self.lane + (self.stand - self.lane) * near);
        line + (there - line) * on
    }
    /// Höchstes Tempo. `stop`: Am Stand wird gehalten. `brake`: m/s², die er sicher schafft
    pub fn most(&self, x: f32, k: u32, stop: bool, brake: f32) -> f32 {
        // Hinter der Gasse geht sie ihn nichts mehr an, bis er wieder davor ist
        if self.past(x) {
            return f32::MAX;
        }
        // Tempo `v` in `far` Metern
        let by = |v: f32, far: f32, brake: f32| (v * v + 2.0 * brake * far.max(0.0)).sqrt();
        // Hinüber und zurück so langsam, dass die Reifen den Bogen halten
        let swing = (brake / bow(self.across, self.blend - 4.0)).sqrt();
        let lane = if x < 0.0 {
            by(self.speed, -x - 3.0, brake).min(by(swing, -self.blend - x, brake))
        } else if x <= self.len {
            self.speed.min(by(swing, self.len - x, brake))
        } else {
            swing
        };
        // Dasselbe von der Gasse zum Stand: das letzte Stück sanft, davor so fest wie sonst auch
        let soft = |v: f32, far: f32| by(by(v, far.min(60.0), 3.2), far - 60.0, brake);
        let left = self.stand(k) - x;
        let turn = (brake / bow(self.stand - self.lane, TURN - 2.0)).sqrt();
        // Liegt der Stand schon hinter ihm, kommt er erst nach einer Runde wieder: Bis dahin hält er nirgends
        if stop && left > -NEAR {
            lane.min(soft(0.0, left)).min(soft(turn, left - TURN))
        } else if left.abs() < TURN {
            lane.min(turn)
        } else {
            lane
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Surfaces, track::TrackDesc};
    fn road(more: &str) -> Road {
        let text = format!(
            "points = \"\"\"\n0 0\n0 -300\n200 -300\n200 0\n\"\"\"\n{more}\n[pit]\nfrom = 60\nto = 240\nside = 'left'\nstands = 6"
        );
        Road::new(&TrackDesc::parse(&text).unwrap(), &Surfaces::default(), &|_, _| 0.0).unwrap()
    }
    #[test]
    fn the_way_leads_to_the_stand_and_back() {
        for more in ["", "reverse = true"] {
            let r = road(more);
            let p = r.pit().unwrap();
            let t = |x: f32| p.way(&r, r.wrap(p.from + x), 2, 0.5);
            let sign = if more.is_empty() { -1.0 } else { 1.0 };
            assert!((t(-200.0) - 0.5).abs() < 1e-3 && (t(p.len + 100.0) - 0.5).abs() < 1e-3);
            assert!((t(p.stand(2)) * sign - 14.0).abs() < 0.1, "{}", t(p.stand(2)));
            assert!((t(p.stand(4)) * sign - 10.0).abs() < 0.1, "{}", t(p.stand(4)));
            assert!(p.most(p.stand(2), 2, true, 8.0) < 0.1 && p.most(p.stand(2), 2, false, 8.0) > 5.0);
            // Wer sich erst dahinter entscheidet, fährt die Runde normal zu Ende
            assert!(p.most(p.len + 90.0, 2, true, 8.0) == f32::MAX && p.most(-300.0, 2, true, 8.0) > 50.0);
            assert!(p.most(p.stand(2) + 9.0, 2, true, 8.0) > 5.0);
            assert!(r.in_pit(Place { s: r.wrap(p.from + 50.0), t: sign * 11.0 }));
            assert!(!r.in_pit(Place { s: r.wrap(p.from + 50.0), t: sign * 3.0 }));
        }
    }
    #[test]
    fn a_pit_half_as_long_as_the_lap_has_an_end() {
        let text = "points = \"\"\"\n0 0\n0 -100\n80 -100\n80 0\n\"\"\"\n[pit]\nfrom = 60\nto = 260\nblend = 500";
        let r = Road::new(&TrackDesc::parse(text).unwrap(), &Surfaces::default(), &|_, _| 0.0).unwrap();
        let p = r.pit().unwrap();
        let x = |x: f32| p.along(&r, r.wrap(p.from + x));
        assert!(r.len < 450.0 && (x(199.0) - 199.0).abs() < 0.1 && (x(-9.0) + 9.0).abs() < 0.1, "{}", r.len);
        assert!(p.missed(x(199.0)) && p.missed(x(-9.0)));
        let free = (r.len - p.len) * 0.5;
        assert!(p.past(x(p.len + free - 1.0)) && !p.missed(x(1.0 - free)));
        assert!(r.in_pit(Place { s: r.wrap(p.from + 199.0), t: r.at(r.wrap(p.from + 199.0)).half + 5.0 }));
    }
}
