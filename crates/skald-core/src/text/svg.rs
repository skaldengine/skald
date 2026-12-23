//! Zeichen aus Pfaden, wie sie in SVG-Dateien im Attribut `d` stehen: `M12 2 L22 22 H2 Z`.
use super::outline::Outline;
use anyhow::{Result, bail};
use glam::Vec2;
use skrifa::PathSink;

/// Pfad lesen. `size`: Kante des Kastens, in dem er gezeichnet ist, `px`: Kante auf dem Bogen. y zeigt danach nach oben
pub fn outline(d: &str, size: f32, px: f32) -> Result<Outline> {
    let mut o = Outline::default();
    let k = px / size;
    let put = |p: Vec2| (p.x * k, (size - p.y) * k);
    let (mut at, mut first, mut last) = (Vec2::ZERO, Vec2::ZERO, Vec2::ZERO);
    let mut w = Words { s: d.as_bytes(), i: 0 };
    let mut cmd = b' ';
    let mut before = b' ';
    loop {
        match w.letter() {
            Some(c) => cmd = c,
            None if w.done() => break,
            None if cmd == b'M' => cmd = b'L',
            None if cmd == b'm' => cmd = b'l',
            None => {}
        }
        let base = if cmd.is_ascii_lowercase() { at } else { Vec2::ZERO };
        let kind = cmd.to_ascii_uppercase();
        // Spiegelpunkt für S und T, nur nach einer Kurve gleicher Art
        let mirror = |a: &[u8]| if a.contains(&before) { at * 2.0 - last } else { at };
        match kind {
            b'M' => {
                at = base + w.point()?;
                first = at;
                let p = put(at);
                o.move_to(p.0, p.1);
            }
            b'L' | b'H' | b'V' => {
                at = match kind {
                    b'L' => base + w.point()?,
                    b'H' => Vec2::new(base.x + w.number()?, at.y),
                    _ => Vec2::new(at.x, base.y + w.number()?),
                };
                let p = put(at);
                o.line_to(p.0, p.1);
            }
            b'C' | b'S' => {
                let a = if kind == b'C' { base + w.point()? } else { mirror(b"CS") };
                last = base + w.point()?;
                at = base + w.point()?;
                let (a, b, p) = (put(a), put(last), put(at));
                o.curve_to(a.0, a.1, b.0, b.1, p.0, p.1);
            }
            b'Q' | b'T' => {
                last = if kind == b'Q' { base + w.point()? } else { mirror(b"QT") };
                at = base + w.point()?;
                let (a, p) = (put(last), put(at));
                o.quad_to(a.0, a.1, p.0, p.1);
            }
            b'A' => {
                let (r, turn) = (w.point()?, w.number()?.to_radians());
                let (large, sweep) = (w.flag()?, w.flag()?);
                let to = base + w.point()?;
                arc(at, to, r, turn, large, sweep, |p| {
                    let p = put(p);
                    o.line_to(p.0, p.1);
                });
                at = to;
            }
            b'Z' => {
                o.close();
                at = first;
            }
            c => bail!("'{}' is not a path command", c as char),
        }
        before = kind;
        if kind == b'Z' && !w.done() && !w.next_is_letter() {
            bail!("a number follows Z");
        }
    }
    Ok(o)
}
/// Ellipsenbogen nach der Vorschrift der SVG-Beschreibung, Anhang B.2.4
fn arc(a: Vec2, b: Vec2, r: Vec2, turn: f32, large: bool, sweep: bool, mut to: impl FnMut(Vec2)) {
    let mut r = r.abs();
    if r.min_element() < 1e-4 || a == b {
        return to(b);
    }
    let (rot, back) = (Vec2::from_angle(turn), Vec2::from_angle(-turn));
    let p = back.rotate((a - b) * 0.5);
    let over = (p / r).length_squared();
    r *= over.max(1.0).sqrt();
    let (rr, pp) = (r * r, p * p);
    let under = rr.x * pp.y + rr.y * pp.x;
    let k = ((rr.x * rr.y - under) / under).max(0.0).sqrt() * if large == sweep { -1.0 } else { 1.0 };
    let c = Vec2::new(r.x * p.y / r.y, -r.y * p.x / r.x) * k;
    let mid = rot.rotate(c) + (a + b) * 0.5;
    let (u, v) = ((p - c) / r, (-p - c) / r);
    let start = u.y.atan2(u.x);
    let mut d = v.y.atan2(v.x) - start;
    let full = std::f32::consts::TAU;
    d += if sweep && d < 0.0 {
        full
    } else if !sweep && d > 0.0 {
        -full
    } else {
        0.0
    };
    let n = (d.abs() * 8.0).ceil().max(1.0) as u32;
    (1..n).for_each(|i| to(mid + rot.rotate(Vec2::from_angle(start + d * i as f32 / n as f32) * r)));
    to(b);
}
struct Words<'a> {
    s: &'a [u8],
    i: usize,
}
impl Words<'_> {
    fn skip(&mut self) {
        while self.s.get(self.i).is_some_and(|c| c.is_ascii_whitespace() || *c == b',') {
            self.i += 1;
        }
    }
    fn done(&mut self) -> bool {
        self.skip();
        self.i >= self.s.len()
    }
    fn next_is_letter(&mut self) -> bool {
        self.skip();
        self.s.get(self.i).is_some_and(|c| c.is_ascii_alphabetic())
    }
    fn letter(&mut self) -> Option<u8> {
        self.next_is_letter().then(|| {
            self.i += 1;
            self.s[self.i - 1]
        })
    }
    fn number(&mut self) -> Result<f32> {
        self.skip();
        let from = self.i;
        let (mut dot, mut exp) = (false, false);
        while let Some(c) = self.s.get(self.i) {
            let begin = self.i == from || matches!(self.s[self.i - 1], b'e' | b'E');
            match c {
                b'0'..=b'9' => {}
                b'+' | b'-' if begin => {}
                b'.' if !dot && !exp => dot = true,
                b'e' | b'E' if !exp && self.i > from => exp = true,
                _ => break,
            }
            self.i += 1;
        }
        let t = std::str::from_utf8(&self.s[from..self.i])?;
        t.parse().map_err(|_| anyhow::anyhow!("a number is missing at character {}", from + 1))
    }
    fn point(&mut self) -> Result<Vec2> {
        Ok(Vec2::new(self.number()?, self.number()?))
    }
    /// Schalter eines Bogens. Sie dürfen ohne Abstand stehen: `a4 4 0 012 2`
    fn flag(&mut self) -> Result<bool> {
        self.skip();
        self.i += 1;
        match self.s.get(self.i - 1) {
            Some(b'0') => Ok(false),
            Some(b'1') => Ok(true),
            _ => bail!("an arc needs 0 or 1 at character {}", self.i),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn circle_from_two_arcs() {
        let f = outline("M2 12a10 10 0 1 0 20 0a10 10 0 1020 0z", 24.0, 48.0);
        assert!(f.is_ok());
        let f = outline("M2,12 a10 10 0 1 0 20 0 a10 10 0 1 0-20 0z", 24.0, 48.0).unwrap().field(4.0).unwrap();
        let at = |x: f32, y: f32| f.px[(f.y - y) as usize * f.w as usize + (x - f.x) as usize];
        assert_eq!((at(24.0, 24.0), at(5.0, 5.0)), (255, 0));
    }
    #[test]
    fn tells_what_is_wrong() {
        assert!(outline("M1 1 X", 24.0, 48.0).is_err());
        assert!(outline("M1", 24.0, 48.0).is_err());
    }
}
