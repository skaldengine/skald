use super::{Actions, Bits, PULLS};
use anyhow::{Context, Result, bail};
use glam::Vec2;
use std::sync::Arc;

pub const SEATS: [&str; 6] = ["keys", "keys2", "pad1", "pad2", "pad3", "pad4"];
pub(super) const MARK: &str = " | ";

pub type Seats = Option<Arc<[Seat; SEATS.len()]>>;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seat {
    pub here: bool,
    pub mv: Vec2,
    pub look: Vec2,
    pub down: Bits,
    pub pull: [f32; PULLS],
    pub steer: Option<f32>,
    pub steer_turn: Option<[f32; 2]>,
}
impl Seat {
    pub fn index(name: &str) -> Option<usize> {
        SEATS.iter().position(|s| *s == name)
    }
}
pub(super) fn steering(steer: Option<f32>, turn: Option<[f32; 2]>) -> String {
    let steer = steer.map_or(String::new(), |s| format!(" steer={s}"));
    steer + &turn.map_or(String::new(), |[at, range]| format!(" turn={at};{range}"))
}
pub(super) fn turned(v: &str) -> Option<[f32; 2]> {
    let (at, range) = v.split_once(';')?;
    Some([at.parse().ok()?, range.parse().ok()?])
}
pub(super) fn write(seats: &Seats, acts: &Actions) -> String {
    let Some(all) = seats else { return String::new() };
    let mut out = String::new();
    for (n, s) in SEATS.iter().zip(all.iter()).filter(|(_, s)| s.here) {
        out += &format!("{MARK}{n} {} {} {} {}", s.mv.x, s.mv.y, s.look.x, s.look.y);
        for (k, p) in s.pull.iter().enumerate().filter(|p| *p.1 != 0.0) {
            out += &format!(" pull{k}={p}");
        }
        out += &steering(s.steer, s.steer_turn);
        for (_, a) in acts.list.iter().enumerate().filter(|(k, _)| s.down >> k & 1 != 0) {
            out += &format!(" {}", a.name);
        }
    }
    if out.is_empty() { format!("{MARK}none") } else { out }
}
pub(super) fn read(text: &str, acts: &Actions, at: &str) -> Result<Seats> {
    if text.is_empty() {
        return Ok(None);
    }
    let mut all = [Seat::default(); SEATS.len()];
    for part in text.split(MARK).filter(|p| p.trim() != "none") {
        let w: Vec<_> = part.split_whitespace().collect();
        let k = w.first().and_then(|n| Seat::index(n)).with_context(|| format!("{at}: '{part}' is not a device"))?;
        let num =
            |i: usize| w.get(i).and_then(|x| x.parse::<f32>().ok()).with_context(|| format!("{at}: expected a number"));
        let s = &mut all[k];
        (s.here, s.mv, s.look) = (true, Vec2::new(num(1)?, num(2)?), Vec2::new(num(3)?, num(4)?));
        for x in &w[5..] {
            match x.split_once('=') {
                None => s.down |= acts.bit(x).with_context(|| at.to_string())?,
                Some(("steer", v)) => s.steer = Some(v.parse().with_context(|| format!("{at}: expected a number"))?),
                Some(("turn", v)) => {
                    s.steer_turn = Some(turned(v).with_context(|| format!("{at}: expected two numbers"))?);
                }
                Some((n, v)) => {
                    let p = n.strip_prefix("pull").and_then(|k| s.pull.get_mut(k.parse::<usize>().ok()?));
                    let (Some(p), Ok(v)) = (p, v.parse()) else { bail!("{at}: '{x}' is unknown") };
                    *p = v;
                }
            }
        }
    }
    Ok(Some(Arc::new(all)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn devices_survive_a_recording() {
        let acts = Actions::builtin();
        let mut all = [Seat::default(); SEATS.len()];
        all[0] = Seat { here: true, mv: Vec2::new(0.5, -1.0), down: 5, ..Default::default() };
        all[3] = Seat { here: true, look: Vec2::new(2.0, 0.25), pull: [0.0, 0.5, 0.0, 0.0], ..Default::default() };
        (all[3].steer, all[3].steer_turn) = (Some(-0.25), Some([-67.5, 900.0]));
        for seats in [Some(Arc::new(all)), Some(Arc::new([Seat::default(); SEATS.len()])), None] {
            let text = write(&seats, &acts);
            assert_eq!(read(text.strip_prefix(MARK).unwrap_or(""), &acts, "x:1").unwrap(), seats);
        }
        assert!(read("lamp 0 0 0 0", &acts, "x:1").is_err());
    }
}
