//! Alle, die je in dieser Welt waren: was sie besitzen, wo sie zuletzt standen, was sie dürfen.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use skald_net::{
    door::{Bar, Folk, Who, today},
    secret::{spell, unspell},
};
use std::collections::{BTreeMap, BTreeSet};

/// Was jemand anordnen darf
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Rank {
    #[default]
    Player,
    /// Darf andere hinauswerfen, sperren und die Tür schließen
    Helper,
    /// Darf alles
    Host,
}
impl Rank {
    const ALL: [Rank; 3] = [Rank::Player, Rank::Helper, Rank::Host];
    pub fn name(self) -> &'static str {
        ["player", "helper", "host"][self as usize]
    }
    /// Aus zwei Bits eines Fremden
    pub fn of(n: u32) -> Self {
        Self::ALL.get(n as usize).copied().unwrap_or_default()
    }
}
/// Wo jemand stand
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Spot {
    pub scene: String,
    pub pos: [f32; 3],
    /// Grad
    pub yaw: f32,
}
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Ban {
    /// Sekunden seit 1970, 0 = für immer
    pub until: u64,
    pub why: String,
    /// Wer ihn aussprach
    pub by: String,
    /// Anschlüsse, von denen er kam, als Nummern, die nur dieser Server versteht
    pub houses: Vec<String>,
}
impl Ban {
    pub fn bar(&self) -> Bar {
        Bar { until: self.until, why: self.why.clone() }
    }
    pub fn doors(&self) -> Vec<Who> {
        self.houses.iter().filter_map(|h| unspell(h)?.try_into().ok()).collect()
    }
}
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Person {
    pub name: String,
    /// Zum ersten und zum letzten Mal da, Sekunden seit 1970
    pub first: u64,
    pub last: u64,
    /// Sekunden in dieser Welt, alle Besuche zusammen
    pub played: f64,
    pub rank: Rank,
    pub ban: Option<Ban>,
    pub place: Option<Spot>,
    /// `p.kept` der Skripte
    pub kept: Value,
    /// Fassung der Spielstände, aus der das stammt
    #[serde(skip)]
    pub version: u32,
}
#[derive(Default)]
pub struct People {
    all: BTreeMap<Who, Person>,
    /// Anders als auf der Platte
    dirty: BTreeSet<Who>,
}
impl People {
    pub fn new(all: BTreeMap<Who, Person>) -> Self {
        Self { all, dirty: BTreeSet::new() }
    }
    pub fn get(&self, who: &Who) -> Option<&Person> {
        self.all.get(who)
    }
    pub fn iter(&self) -> impl Iterator<Item = (&Who, &Person)> {
        self.all.iter()
    }
    pub fn len(&self) -> usize {
        self.all.len()
    }
    /// Er kommt herein. Wer neu ist, wird von jetzt an gekannt
    pub fn meet(&mut self, who: Who, name: &str) -> &Person {
        let now = today();
        self.note(who, |p| {
            if p.first == 0 {
                (p.first, p.version) = (now, u32::MAX);
            }
            (p.last, p.name) = (now, name.into());
        });
        self.all.entry(who).or_default()
    }
    /// Etwas an ihm ändern
    pub fn note(&mut self, who: Who, f: impl FnOnce(&mut Person)) {
        let p = self.all.entry(who).or_default();
        let old = p.clone();
        f(p);
        if *p != old {
            self.dirty.insert(who);
        }
    }
    /// Alle, deren Datei aus einer älteren Fassung stammt. Sie werden angehoben und neu geschrieben
    pub fn old(&mut self, version: u32) -> impl Iterator<Item = &mut Person> {
        let old: Vec<Who> = self.all.iter().filter(|p| p.1.version < version).map(|p| *p.0).collect();
        self.dirty.extend(old);
        self.all.values_mut().filter(move |p| p.version < version)
    }
    /// Muss noch einmal auf die Platte
    pub fn again(&mut self, who: impl IntoIterator<Item = Who>) {
        self.dirty.extend(who);
    }
    /// Alle, die sich seit dem letzten Mal geändert haben
    pub fn changed(&mut self) -> Vec<(Who, Person)> {
        let all = std::mem::take(&mut self.dirty).into_iter();
        all.filter_map(|w| Some((w, self.all.get(&w)?.clone()))).collect()
    }
    /// Was die Tür von ihnen wissen muss
    pub fn folk(&self) -> Folk {
        let mut f = Folk::default();
        let now = today();
        for (who, p) in &self.all {
            f.know(*who);
            if let Some(b) = p.ban.as_ref().filter(|b| b.bar().holds(now)) {
                f.bar(*who, &b.doors(), b.bar());
            }
        }
        f
    }
    /// Alle mit diesem Namen, sonst alle, deren Schlüssel so beginnt
    pub fn called(&self, name: &str) -> Vec<Who> {
        let low = name.to_lowercase();
        let named: Vec<Who> = self.all.iter().filter(|p| p.1.name.to_lowercase() == low).map(|p| *p.0).collect();
        if !named.is_empty() || name.len() < SHORT {
            return named;
        }
        self.all.keys().filter(|w| spell(*w).starts_with(&low)).copied().collect()
    }
}
/// So viele Zeichen eines Schlüssels unterscheiden Leute, die gleich heißen
pub const SHORT: usize = 6;

pub fn short(who: &Who) -> String {
    spell(who).chars().take(SHORT + 2).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_what_changed_is_written_and_bans_reach_the_door() {
        let mut p = People::default();
        p.meet([1; 16], "Ada");
        p.meet([2; 16], "Bo");
        assert_eq!((p.changed().len(), p.changed().len()), (2, 0));
        p.note([1; 16], |_| {});
        assert!(p.changed().is_empty());
        p.note([2; 16], |q| q.rank = Rank::Helper);
        assert_eq!(p.changed()[0].1.rank, Rank::Helper);
        p.again([[1; 16]]);
        assert_eq!(p.changed()[0].1.name, "Ada");
        assert_eq!((p.called("ADA"), p.called(&short(&[2; 16]))), (vec![[1; 16]], vec![[2; 16]]));
        assert!(p.called("x").is_empty() && Rank::Host > Rank::Helper && Rank::of(3) == Rank::Player);
    }
}
