//! Wie schnell es auf dem Weg zum nächsten Schlüssel geht. Dasselbe rechnet `lua/cutscene/ease.luau` im Spiel.
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Pace {
    #[default]
    Smooth,
    Linear,
    /// Langsam los
    In,
    /// Langsam an
    Out,
    /// Bis zum Schlüssel bleibt alles, wie es ist
    Hold,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(try_from = "Raw")]
pub enum Ease {
    Pace(Pace),
    /// Kurve mit zwei Griffen: x1, y1, x2, y2. x ist die Zeit, y der Weg
    Curve([f32; 4]),
}
#[derive(Deserialize)]
#[serde(untagged, expecting = "ease must be smooth, linear, in, out, hold or four numbers")]
enum Raw {
    Pace(Pace),
    Curve([f32; 4]),
}
impl TryFrom<Raw> for Ease {
    type Error = &'static str;
    fn try_from(r: Raw) -> Result<Self, Self::Error> {
        match r {
            Raw::Pace(p) => Ok(Self::Pace(p)),
            Raw::Curve(c) if (0.0..=1.0).contains(&c[0]) && (0.0..=1.0).contains(&c[2]) => Ok(Self::Curve(c)),
            Raw::Curve(_) => Err("the first and the third number of ease are times, they must be between 0 and 1"),
        }
    }
}
impl Default for Ease {
    fn default() -> Self {
        Self::Pace(Pace::Smooth)
    }
}
impl Ease {
    /// Anteil des Wegs nach dem Anteil `k` der Zeit
    pub fn at(self, k: f32) -> f32 {
        let k = k.clamp(0.0, 1.0);
        match self {
            Self::Pace(Pace::Smooth) => k * k * (3.0 - 2.0 * k),
            Self::Pace(Pace::Linear) => k,
            Self::Pace(Pace::In) => k * k,
            Self::Pace(Pace::Out) => k * (2.0 - k),
            Self::Pace(Pace::Hold) => f32::from(k >= 1.0),
            Self::Curve(_) if k <= 0.0 || k >= 1.0 => k,
            Self::Curve(c) => {
                let at = |p: f32, q: f32, s: f32| {
                    let r = 1.0 - s;
                    3.0 * r * r * s * p + 3.0 * r * s * s * q + s * s * s
                };
                let (mut lo, mut hi) = (0.0, 1.0);
                for _ in 0..20 {
                    let m = (lo + hi) / 2.0;
                    if at(c[0], c[2], m) < k { lo = m } else { hi = m }
                }
                at(c[1], c[3], (lo + hi) / 2.0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_ease_starts_and_arrives() {
        let all = [Pace::Smooth, Pace::Linear, Pace::In, Pace::Out, Pace::Hold].map(Ease::Pace);
        for e in all.into_iter().chain([Ease::Curve([0.4, 0.0, 0.6, 1.0]), Ease::Curve([0.0, 0.0, 1.0, 1.0])]) {
            assert_eq!((e.at(0.0), e.at(1.0)), (0.0, 1.0), "{e:?}");
        }
        // Griffe auf der Diagonale sind eine Gerade
        let line = Ease::Curve([1.0 / 3.0, 1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0]);
        assert!((line.at(0.3) - 0.3).abs() < 1e-3, "{}", line.at(0.3));
        // Über das Ziel hinaus und zurück
        assert!(Ease::Curve([0.3, 0.0, 0.6, 1.6]).at(0.8) > 1.0);
        assert_eq!(Ease::Pace(Pace::Hold).at(0.99), 0.0);
    }
}
