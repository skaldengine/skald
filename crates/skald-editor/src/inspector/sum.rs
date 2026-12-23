//! Rechnen im Zahlenfeld: `*2`, `+0.5`, `-=1`, `x/3 + 1`. `5..10` verteilt zufällig, `0->10` in gleichen Schritten.
use crate::dice::Dice;

/// Eine Zahl und sonst nichts. Mit einem Plus davor wird gerechnet
pub fn plain(t: &str, unit: &str) -> Option<f64> {
    number(&clean(t, unit))
}
/// Neuer Wert je Ding, `None`: nicht zu verstehen
pub fn apply(t: &str, unit: &str, vals: &[f64], seed: u64) -> Option<Vec<f64>> {
    let t = clean(t, unit);
    if let Some(v) = number(&t) {
        return Some(vec![v; vals.len()]);
    }
    if let Some((a, b)) = t.split_once("..") {
        let mut dice = Dice::new(seed);
        let one = |v: &f64| {
            let (a, b) = (eval(a, *v)?, eval(b, *v)?);
            Some(neat(a + (b - a) * dice.f() as f64, b - a))
        };
        return vals.iter().map(one).collect();
    }
    if let Some((a, b)) = t.split_once("->") {
        let last = vals.len().max(2) as f64 - 1.0;
        let one = |(k, v): (usize, &f64)| {
            let (a, b) = (eval(a, *v)?, eval(b, *v)?);
            Some(a + (b - a) * k as f64 / last)
        };
        return vals.iter().enumerate().map(one).collect();
    }
    let with = ["+=", "-=", "*=", "/=", "+", "*", "/"].iter().find_map(|o| Some((&o[..1], t.strip_prefix(o)?)));
    let one = |v: &f64| {
        let new = match with {
            None => eval(&t, *v)?,
            Some((op, rest)) => {
                let r = eval(rest, *v)?;
                match op {
                    "+" => v + r,
                    "-" => v - r,
                    "*" => v * r,
                    _ => v / r,
                }
            }
        };
        Some(new).filter(|v| v.is_finite())
    };
    vals.iter().map(one).collect()
}
fn clean(t: &str, unit: &str) -> String {
    let t = t.trim().to_lowercase().replace(',', ".");
    let unit = unit.trim().to_lowercase();
    if unit.is_empty() { t } else { t.replace(&unit, "").trim().into() }
}
fn number(t: &str) -> Option<f64> {
    t.parse().ok().filter(|v: &f64| v.is_finite() && !t.starts_with('+'))
}
/// Drei Stellen feiner als die Spanne, mehr liest niemand
fn neat(v: f64, span: f64) -> f64 {
    let step = 10f64.powf(span.abs().max(1e-6).log10().floor() - 3.0);
    (v / step).round() * step
}
fn eval(t: &str, x: f64) -> Option<f64> {
    let mut r = Read { t: t.as_bytes(), at: 0, x };
    let v = r.sum()?;
    (r.peek().is_none() && v.is_finite()).then_some(v)
}
struct Read<'a> {
    t: &'a [u8],
    at: usize,
    /// Der alte Wert
    x: f64,
}
impl Read<'_> {
    fn peek(&mut self) -> Option<u8> {
        while self.t.get(self.at) == Some(&b' ') {
            self.at += 1;
        }
        self.t.get(self.at).copied()
    }
    fn eat(&mut self, c: u8) -> bool {
        let is = self.peek() == Some(c);
        self.at += is as usize;
        is
    }
    fn sum(&mut self) -> Option<f64> {
        let mut v = self.product()?;
        loop {
            if self.eat(b'+') {
                v += self.product()?;
            } else if self.eat(b'-') {
                v -= self.product()?;
            } else {
                return Some(v);
            }
        }
    }
    fn product(&mut self) -> Option<f64> {
        let mut v = self.one()?;
        loop {
            if self.eat(b'*') {
                v *= self.one()?;
            } else if self.eat(b'/') {
                v /= self.one()?;
            } else {
                return Some(v);
            }
        }
    }
    fn one(&mut self) -> Option<f64> {
        if self.eat(b'-') {
            return Some(-self.one()?);
        }
        if self.eat(b'(') {
            let v = self.sum()?;
            return self.eat(b')').then_some(v);
        }
        if self.eat(b'x') {
            return Some(self.x);
        }
        self.peek()?;
        let from = self.at;
        while let Some(c) = self.t.get(self.at) {
            // `1e-3` ist eine einzige Zahl
            let power = self.at > from && matches!(c, b'+' | b'-') && self.t[self.at - 1] == b'e';
            if !(c.is_ascii_digit() || matches!(c, b'.' | b'e') || power) {
                break;
            }
            self.at += 1;
        }
        std::str::from_utf8(&self.t[from..self.at]).ok()?.parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_field_can_reckon() {
        let on = |t: &str| apply(t, " m", &[2.0, 4.0], 1);
        assert_eq!(on("3,5 m"), Some(vec![3.5, 3.5]));
        assert_eq!(on("-1"), Some(vec![-1.0, -1.0]));
        assert_eq!(on("*1.5"), Some(vec![3.0, 6.0]));
        assert_eq!(on("+ 1"), Some(vec![3.0, 5.0]));
        assert_eq!(on("-=0.5"), Some(vec![1.5, 3.5]));
        assert_eq!(on("(x - 1) * 2 + 1e-1"), Some(vec![2.1, 6.1]));
        assert_eq!(on("6/4"), Some(vec![1.5, 1.5]));
        assert_eq!(on("10->20"), Some(vec![10.0, 20.0]));
        for t in ["", "—", "abc", "2*", "(1", "/0", "1 2", "inf"] {
            assert_eq!(on(t), None, "{t}");
        }
    }
    #[test]
    fn a_range_scatters() {
        let v = apply("0.8..1.2", "", &[1.0; 200], 7).unwrap();
        assert!(v.iter().all(|x| (0.8..=1.2).contains(x)));
        assert!(v.iter().any(|x| *x < 0.85) && v.iter().any(|x| *x > 1.15));
        assert_eq!(plain("+3", ""), None);
        assert_eq!(plain("3 m", " m"), Some(3.0));
    }
}
