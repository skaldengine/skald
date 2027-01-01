use crate::bits::{Bad, Got, Reader, Writer};
use std::collections::VecDeque;

const UNIT: f32 = 16384.0;
const FULL: f32 = 32000.0;
pub(super) const MANY: usize = 60;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Press {
    pub n: u32,
    pub dt: u16,
    pub mv: [i8; 2],
    pub look: [i16; 2],
    pub yaw: u16,
    pub pitch: i16,
    pub down: u128,
    pub pull: [u8; 4],
    pub wheel: i8,
    pub pad: bool,
    pub steer: Option<i16>,
    pub turn: Option<[i16; 2]>,
    pub seen: u32,
}
impl Press {
    pub fn secs(&self) -> f32 {
        self.dt as f32 / UNIT
    }
    pub fn units(secs: f32) -> u16 {
        (secs * UNIT).round().clamp(1.0, 0.1 * UNIT) as u16
    }
    pub fn hold(&mut self, steer: Option<f32>, turn: Option<[f32; 2]>) {
        let part = |v: f32, k: f32| (v * k).round().clamp(-FULL, FULL) as i16;
        (self.steer, self.turn) = (steer.map(|s| part(s, FULL)), turn.map(|t| t.map(|v| part(v, 10.0))));
    }
    pub fn held(&self) -> (Option<f32>, Option<[f32; 2]>) {
        (self.steer.map(|s| s as f32 / FULL), self.turn.map(|t| t.map(|v| v as f32 / 10.0)))
    }
    fn keys(&self) -> ([u8; 4], i8, bool) {
        (self.pull, self.wheel, self.pad)
    }
    pub(crate) fn write(&self, w: &mut Writer, old: &Self) {
        let on = |w: &mut Writer, b: bool| {
            w.bit(b);
            b
        };
        if on(w, self.dt.abs_diff(old.dt) > 0) {
            w.put(self.dt as u32, 11);
        }
        if on(w, self.mv != old.mv) {
            self.mv.iter().for_each(|m| w.put(*m as u32, 8));
        }
        if on(w, self.look != old.look) {
            self.look.iter().for_each(|m| w.signed(*m as i32));
        }
        if on(w, (self.yaw, self.pitch) != (old.yaw, old.pitch)) {
            w.signed(self.yaw.wrapping_sub(old.yaw) as i16 as i32);
            w.signed(self.pitch as i32 - old.pitch as i32);
        }
        if on(w, self.down != old.down) {
            let d = self.down ^ old.down;
            w.small(d.count_ones());
            (0..128).filter(|k| d >> k & 1 == 1).for_each(|k| w.put(k, 7));
        }
        let (keys, held) = (self.keys() != old.keys(), (self.steer, self.turn) != (old.steer, old.turn));
        if on(w, keys || held) {
            if on(w, keys) {
                self.pull.iter().for_each(|p| w.put(*p as u32, 8));
                w.put(self.wheel as u32, 8);
                w.bit(self.pad);
            }
            if on(w, held) {
                w.bit(self.steer.is_some());
                self.steer.iter().for_each(|s| w.put(*s as u16 as u32, 16));
                w.bit(self.turn.is_some());
                self.turn.iter().flatten().for_each(|t| w.put(*t as u16 as u32, 16));
            }
        }
        w.signed(self.seen.wrapping_sub(old.seen) as i32);
    }
    pub(crate) fn read(r: &mut Reader, old: &Self) -> Got<Self> {
        let mut p = Self { n: old.n + 1, ..*old };
        if r.bit()? {
            p.dt = r.get(11)? as u16;
        }
        if r.bit()? {
            p.mv = [r.get(8)? as i8, r.get(8)? as i8];
        }
        if r.bit()? {
            let mut one = || i16::try_from(r.signed()?).map_err(|_| Bad("look"));
            p.look = [one()?, one()?];
        }
        if r.bit()? {
            p.yaw = p.yaw.wrapping_add(r.signed()? as u16);
            let pitch = (old.pitch as i32).wrapping_add(r.signed()?);
            p.pitch = i16::try_from(pitch).map_err(|_| Bad("pitch"))?;
        }
        if r.bit()? {
            let n = r.small()?;
            if n > 128 {
                return Err(Bad("buttons"));
            }
            for _ in 0..n {
                p.down ^= 1 << r.get(7)?;
            }
        }
        if r.bit()? {
            if r.bit()? {
                for b in &mut p.pull {
                    *b = r.get(8)? as u8;
                }
                (p.wheel, p.pad) = (r.get(8)? as i8, r.bit()?);
            }
            if r.bit()? {
                p.steer = if r.bit()? { Some(r.get(16)? as u16 as i16) } else { None };
                p.turn = if r.bit()? { Some([r.get(16)? as u16 as i16, r.get(16)? as u16 as i16]) } else { None };
            }
        }
        p.seen = old.seen.wrapping_add(r.signed()? as u32);
        let far = p.pitch.unsigned_abs() > 9000;
        let wild = p.steer.into_iter().chain(p.turn.into_iter().flatten()).any(|v| v.unsigned_abs() > FULL as u16);
        if wild || p.dt == 0 || p.dt as f32 > 0.1 * UNIT + 1.0 || p.mv.contains(&i8::MIN) || far {
            return Err(Bad("input"));
        }
        Ok(p)
    }
}
pub fn write_presses(w: &mut Writer, list: &VecDeque<Press>) {
    let n = list.len().min(MANY);
    w.put(n as u32, 6);
    let mut old = Press::default();
    for (k, p) in list.range(list.len() - n..).enumerate() {
        if k == 0 {
            w.put(p.n, 32);
        }
        p.write(w, &old);
        old = *p;
    }
}
pub fn read_presses(r: &mut Reader) -> Got<Vec<Press>> {
    let n = r.get(6)?;
    if n == 0 {
        return Ok(vec![]);
    }
    let first = r.get(32)?.checked_sub(1).filter(|n| *n < u32::MAX / 2).ok_or(Bad("input"))?;
    let mut old = Press { n: first, ..Default::default() };
    (0..n)
        .map(|_| {
            old = Press::read(r, &old)?;
            Ok(old)
        })
        .collect()
}
#[derive(Default)]
pub struct Queue {
    list: VecDeque<Press>,
    pub done: Press,
    bank: f32,
    step: f32,
    spent: f32,
    pub idle: f32,
    pub denied: u32,
    count: u32,
}
const SAVED: f32 = 0.15;
const MOST: u32 = 32;
impl Queue {
    pub fn push(&mut self, all: Vec<Press>) {
        let last = self.list.back().map_or(self.done.n, |p| p.n);
        self.list.extend(all.into_iter().filter(|p| p.n > last));
        while self.list.len() > 2 * MANY {
            self.list.pop_front();
            self.denied += 1;
        }
    }
    pub fn earn(&mut self, dt: f32) {
        self.bank = (self.bank + dt).min(SAVED);
        (self.step, self.spent, self.count) = (dt, 0.0, 0);
        self.idle += dt;
    }
    pub fn pop(&mut self) -> Option<Press> {
        let p = *self.list.front().filter(|_| self.count < MOST)?;
        if self.bank * 1.01 + 0.002 < p.secs() {
            if self.list.iter().map(Press::secs).sum::<f32>() > 0.3 {
                self.list.pop_front();
                self.denied += 1;
            }
            return None;
        }
        let waiting: f32 = self.list.iter().map(Press::secs).sum();
        if self.spent > 0.0 && self.spent + p.secs() > self.step * 1.7 && waiting < 0.1 {
            return None;
        }
        self.count += 1;
        self.spent += p.secs();
        self.bank -= p.secs();
        self.idle = 0.0;
        self.done = p;
        self.list.pop_front()
    }
    pub fn restart(&mut self) {
        *self = Self { done: Press { n: 0, ..self.done }, idle: self.idle, ..Default::default() };
    }
    pub fn waiting(&self) -> usize {
        self.list.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_steering_wheel_arrives_as_it_was_held() {
        let mut list = VecDeque::new();
        let held = [(None, None), (Some(0.25), Some([112.5, 900.0])), (Some(-1.0), None), (None, None)];
        for (k, (steer, turn)) in held.into_iter().enumerate() {
            let mut p = Press { n: k as u32 + 1, dt: 100, pull: [k as u8 / 2; 4], ..Default::default() };
            p.hold(steer, turn);
            list.push_back(p);
        }
        let mut w = Writer::new();
        write_presses(&mut w, &list);
        let b = w.done();
        let got = read_presses(&mut Reader::new(&b)).unwrap();
        assert_eq!(got, list.into_iter().collect::<Vec<_>>());
        assert_eq!(got.iter().map(Press::held).collect::<Vec<_>>(), held);
    }
    #[test]
    fn nobody_looks_further_than_straight_up() {
        let one = |pitch: i16| {
            let mut w = Writer::new();
            write_presses(&mut w, &VecDeque::from([Press { n: 1, dt: 100, pitch, ..Default::default() }]));
            let b = w.done();
            read_presses(&mut Reader::new(&b)).is_ok()
        };
        assert!(one(9000) && one(-9000) && !one(9001) && !one(i16::MIN));
    }
    fn ten_seconds(come: impl Fn(u32) -> u32) -> (f32, u32) {
        let (mut q, mut n, mut secs) = (Queue::default(), 0, 0.0);
        for step in 0..600 {
            let mut all = vec![];
            for _ in 0..come(step) {
                n += 1;
                all.push(Press { n, dt: Press::units(1.0 / 60.0), ..Default::default() });
            }
            q.push(all);
            q.earn(1.0 / 60.0);
            while let Some(p) = q.pop() {
                secs += p.secs();
            }
        }
        (secs, q.denied)
    }
    #[test]
    fn a_clock_twice_as_fast_gains_nothing() {
        let (secs, denied) = ten_seconds(|_| 2);
        assert!(secs < 10.3, "{secs} s");
        assert!(denied > 500, "{denied} refused");
    }
    #[test]
    fn a_line_that_stops_and_starts_loses_nothing() {
        let (secs, denied) = ten_seconds(|step| if step % 9 == 8 { 9 } else { 0 });
        assert!(secs > 9.5, "{secs} s");
        assert_eq!(denied, 0);
    }
}
