//! Sinus, Potenz und Verwandte, die auf jedem Rechner dieselben Bits ergeben. Die der Standardbibliothek kommen vom
//! Betriebssystem und weichen im letzten Bit voneinander ab. Rechnen mehrere Programme dieselbe Stadt, genügt das, damit
//! sie auseinanderlaufen. Hier stehen nur +, −, ·, / und Runden in f64, die überall gleich sind.
use glam::Vec2;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, LN_2, SQRT_2};

/// Rest nach ganzen Viertelkreisen und deren Zahl. Zwei Stücke von π/2, damit auch große Winkel genau bleiben
#[inline(always)]
fn quarter(x: f32) -> (f64, i64) {
    const A: f64 = 1.570_796_310_901_641_8;
    const B: f64 = 1.589_325_477_352_819_7e-8;
    let x = x as f64;
    let n = (x / FRAC_PI_2 + 0.5).floor();
    (x - n * A - n * B, n as i64)
}
#[inline(always)]
fn sine(x: f64) -> f64 {
    let z = x * x;
    let hi = -0.000_198_393_348_360_966_32 + z * 0.000_002_718_311_493_989_822;
    x + x * z * (-0.166_666_666_416_265_24 + z * (0.008_333_329_385_889_463 + z * hi))
}
#[inline(always)]
fn cosine(x: f64) -> f64 {
    let z = x * x;
    let hi = -0.001_388_676_377_460_993 + z * 0.000_024_390_448_796_277_41;
    1.0 + z * (-0.499_999_997_251_031 + z * (0.041_666_623_323_739_06 + z * hi))
}
/// Sinus und Kosinus, Winkel im Bogenmaß. Unendlich ergibt keine Zahl
#[inline(always)]
pub fn sin_cos(x: f32) -> (f32, f32) {
    let (r, n) = quarter(x);
    let (s, c) = (sine(r), cosine(r));
    let (s, c) = match n & 3 {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    };
    (s as f32, c as f32)
}
#[inline(always)]
pub fn sin(x: f32) -> f32 {
    sin_cos(x).0
}
#[inline(always)]
pub fn cos(x: f32) -> f32 {
    sin_cos(x).1
}
/// Wie `Vec2::from_angle`
#[inline(always)]
pub fn dir(x: f32) -> Vec2 {
    let (s, c) = sin_cos(x);
    Vec2::new(c, s)
}
/// e hoch x. Der Exponent kommt ins Bitmuster, der Rest bis ln 2 / 2 aus der Reihe
#[inline(always)]
fn exp64(x: f64) -> f64 {
    let x = x.clamp(-700.0, 700.0);
    let n = (x / LN_2 + 0.5).floor();
    let r = x - n * LN_2;
    let mut sum = 1.0;
    let mut k = 12.0;
    while k > 0.0 {
        sum = 1.0 + sum * r / k;
        k -= 1.0;
    }
    sum * f64::from_bits(((1023 + n as i64) as u64) << 52)
}
/// Natürlicher Logarithmus einer Zahl über null, die in f64 nicht denormal ist: also jeder f32
#[inline(always)]
fn ln64(x: f64) -> f64 {
    let bits = x.to_bits();
    let mut e = (bits >> 52) as i64 - 1023;
    let mut m = f64::from_bits(bits & 0x000f_ffff_ffff_ffff | 1023 << 52);
    if m > SQRT_2 {
        (m, e) = (m * 0.5, e + 1);
    }
    let s = (m - 1.0) / (m + 1.0);
    let z = s * s;
    let mut sum = 0.0;
    let mut k = 17.0;
    while k > 0.0 {
        sum = sum * z + 1.0 / k;
        k -= 2.0;
    }
    2.0 * s * sum + e as f64 * LN_2
}
#[inline(always)]
pub fn exp(x: f32) -> f32 {
    exp64(x as f64) as f32
}
#[inline(always)]
pub fn ln(x: f32) -> f32 {
    if x > 0.0 && x < f32::INFINITY {
        ln64(x as f64) as f32
    } else if x == 0.0 {
        f32::NEG_INFINITY
    } else if x > 0.0 {
        x
    } else {
        f32::NAN
    }
}
/// `a` hoch `b`, `a` nicht unter null
#[inline(always)]
pub fn pow(a: f32, b: f32) -> f32 {
    if b == 0.0 || a == 1.0 {
        1.0
    } else if a > 0.0 && a < f32::INFINITY {
        exp64(b as f64 * ln64(a as f64)) as f32
    } else if a == 0.0 {
        if b > 0.0 { 0.0 } else { f32::INFINITY }
    } else if a > 0.0 {
        if b > 0.0 { a } else { 0.0 }
    } else {
        f32::NAN
    }
}
/// `a` hoch einer ganzen Zahl
pub fn powi(a: f32, n: u32) -> f32 {
    let (mut out, mut a, mut n) = (1.0f64, a as f64, n);
    while n > 0 {
        if n & 1 == 1 {
            out *= a;
        }
        (a, n) = (a * a, n >> 1);
    }
    out as f32
}
/// Arkustangens von 0 bis 1
#[inline(always)]
fn atan64(t: f64) -> f64 {
    // Über tan(π/8) um 45° zurück, dann reicht die Reihe
    let (t, add) = if t > SQRT_2 - 1.0 { ((t - 1.0) / (t + 1.0), FRAC_PI_4) } else { (t, 0.0) };
    let z = -t * t;
    let mut sum = 0.0;
    let mut k = 23.0;
    while k > 0.0 {
        sum = sum * z + 1.0 / k;
        k -= 2.0;
    }
    t * sum + add
}
/// Winkel von (x, y), wie `y.atan2(x)`. Beide null ergibt null
#[inline(always)]
pub fn atan2(y: f32, x: f32) -> f32 {
    let (a, b) = (y.abs() as f64, x.abs() as f64);
    let long = a.max(b);
    if long == 0.0 {
        return 0.0;
    }
    let t = atan64(a.min(b) / long);
    let t = if a > b { FRAC_PI_2 - t } else { t };
    let t = if x < 0.0 { std::f64::consts::PI - t } else { t };
    (if y < 0.0 { -t } else { t }) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32, what: &str) {
        assert!((a - b).abs() <= b.abs().max(1e-3) * 4e-7, "{what}: {a} instead of {b}");
    }
    #[test]
    fn as_good_as_the_library() {
        for k in -4000..4000 {
            let x = k as f32 * 0.0137;
            near(sin(x), x.sin(), "sin");
            near(cos(x), x.cos(), "cos");
            near(exp(x), x.exp(), "exp");
            let y = (k * 7919 % 1000) as f32 * 0.1 - 30.0;
            near(atan2(x, y), x.atan2(y), "atan2");
            near(atan2(x, 0.0), x.atan2(0.0), "atan2 upright");
            if k > 0 {
                near(ln(x), x.ln(), "ln");
                near(pow(x, y * 0.05), x.powf(y * 0.05), "pow");
            }
        }
        near(powi(0.93, 11), 0.93f32.powi(11), "powi");
        near(dir(2.0).x, 2.0f32.cos(), "dir");
    }
    #[test]
    fn edges() {
        assert_eq!((exp(0.0), exp(-900.0), exp(200.0)), (1.0, 0.0, f32::INFINITY));
        assert_eq!((ln(1.0), ln(0.0)), (0.0, f32::NEG_INFINITY));
        assert_eq!((pow(0.0, 2.0), pow(0.0, 0.0), pow(2.0, 3.0), pow(4.0, 0.5)), (0.0, 1.0, 8.0, 2.0));
        assert_eq!((powi(3.0, 0), powi(0.0, 5), atan2(0.0, 0.0), atan2(0.0, 1.0)), (1.0, 0.0, 0.0, 0.0));
        assert!(ln(-1.0).is_nan() && sin(f32::INFINITY).is_nan() && exp(f32::NAN).is_nan());
    }
    /// Feste Bits: Ändert sich eines davon, laufen alte Programme und neue im Netz auseinander
    #[test]
    fn the_same_bits_on_every_machine() {
        assert_eq!(sin(1.0).to_bits(), 0x3f57_6aa4);
        assert_eq!(cos(1.0).to_bits(), 0x3f0a_5140);
        assert_eq!(exp(1.0).to_bits(), 0x402d_f854);
        assert_eq!(ln(10.0).to_bits(), 0x4013_5d8e);
        assert_eq!(atan2(1.0, 1.0).to_bits(), 0x3f49_0fdb);
    }
}
