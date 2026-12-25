//! Fassungen aus drei Zahlen und die Frage, ob eine zu dem passt, was jemand verlangt.
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub [u32; 3]);

/// Was verlangt wird: eine bis drei Zahlen. Die erste muss gleich sein, der Rest mindestens so groß. Solange die
/// erste 0 ist, zählt die zweite wie sie
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wish(Vec<u32>);

fn numbers(s: &str) -> Option<Vec<u32>> {
    let plain = |p: &str| p.bytes().all(|b| b.is_ascii_digit()) && (p.len() == 1 || !p.starts_with('0'));
    let v: Option<Vec<u32>> = s.split('.').map(|p| p.parse().ok().filter(|_| plain(p))).collect();
    v.filter(|v| (1..=3).contains(&v.len()))
}
impl Version {
    pub fn of(s: &str) -> Option<Self> {
        <[u32; 3]>::try_from(numbers(s)?).ok().map(Self)
    }
}
impl Wish {
    pub fn of(s: &str) -> Option<Self> {
        numbers(s).map(Self)
    }
    pub fn floor(&self) -> Version {
        let at = |i: usize| self.0.get(i).copied().unwrap_or_default();
        Version([at(0), at(1), at(2)])
    }
    pub fn overlaps(&self, other: &Self) -> bool {
        let both = self.floor().max(other.floor());
        self.takes(both) && other.takes(both)
    }
    pub fn takes(&self, v: Version) -> bool {
        let w = self.floor().0;
        // "0" allein nimmt alles vor 1.0
        let fixed = if w[0] == 0 && self.0.len() > 1 { 2 } else { 1 };
        w[..fixed] == v.0[..fixed] && v.0[..] >= w[..]
    }
}
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0[0], self.0[1], self.0[2])
    }
}
impl fmt::Display for Wish {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0.iter().map(u32::to_string).collect::<Vec<_>>().join("."))
    }
}
impl Serialize for Version {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}
impl Serialize for Wish {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}
impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Self::of(&s).ok_or_else(|| D::Error::custom(format!("'{s}' is not a version, write three numbers: \"1.2.0\"")))
    }
}
impl<'de> Deserialize<'de> for Wish {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Self::of(&s)
            .ok_or_else(|| D::Error::custom(format!("'{s}' is not a version, write one to three numbers: \"1.2\"")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn takes(w: &str, v: &str) -> bool {
        Wish::of(w).unwrap().takes(Version::of(v).unwrap())
    }
    #[test]
    fn a_wish_accepts_what_works_the_same() {
        assert!(["1.2.0", "1.2.7", "1.9.0"].iter().all(|v| takes("1.2", v)));
        assert!(!["1.1.9", "2.0.0", "0.2.0"].iter().any(|v| takes("1.2", v)));
        assert!(takes("1", "1.0.0") && takes("1.2.3", "1.2.3") && !takes("1.2.3", "1.2.2"));
        assert!(takes("0.1", "0.1.4") && !takes("0.1", "0.2.0") && takes("0", "0.7.1"));
        for bad in ["01.2", "+1.2", "1.-2", " 1", "1.2.3.4", "1.", "4294967296"] {
            assert!(Wish::of(bad).is_none(), "{bad}");
        }
        assert!(Wish::of("1.x").is_none() && Version::of("1.2").is_none() && Wish::of("").is_none());
    }
    #[test]
    fn two_wishes_overlap_if_one_version_suits_both() {
        let overlap = |a: &str, b: &str| {
            let (a, b) = (Wish::of(a).unwrap(), Wish::of(b).unwrap());
            assert_eq!(a.overlaps(&b), b.overlaps(&a));
            a.overlaps(&b)
        };
        assert!(overlap("1", "1.4.2") && overlap("1.2", "1.9") && overlap("0", "0.3") && overlap("0.3", "0.3.7"));
        assert!(!overlap("1", "2") && !overlap("0.3", "0.4") && !overlap("0", "1") && !overlap("0.3", "1.3"));
    }
}
