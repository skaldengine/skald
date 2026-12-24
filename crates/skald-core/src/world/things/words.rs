//! Dinge nach einem Wort finden: Name, Modell oder Tag. Skripte fragen das in jedem Bild, manche für jede Figur, und
//! meistens trägt es kaum eines von tausenden. Daher steht zu jedem Ding eine Zahl bereit, in der jedes seiner Worte zwei
//! Bits setzt: Fehlt eines davon, trägt es das Wort sicher nicht. Nur wo beide stehen, muss man das Ding selbst ansehen.
use super::{Entity, NAMED, NOW, Things};

/// Erst wer so oft gefragt hat, bekommt diese Zahlen: Für einzelne Fragen lohnen sie sich nicht
const OFTEN: u32 = 16;

#[derive(Default)]
pub(super) struct Words {
    signs: Option<Vec<u64>>,
    asked: u32,
}
/// Das leere Wort setzt nichts: Nach ihm wird überall nachgesehen
fn sign(word: &str) -> u64 {
    if word.is_empty() {
        return 0;
    }
    let h = word.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    let h = h.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    (1u64 << (h >> 58)) | (1u64 << ((h >> 52) & 63))
}
fn sign_of(e: &Entity) -> u64 {
    e.tags.iter().fold(sign(&e.name) | sign(&e.model), |s, t| s | sign(t))
}
impl Words {
    pub fn push(&mut self, e: &Entity) {
        if let Some(s) = &mut self.signs {
            s.push(sign_of(e));
        }
    }
    /// Das Ding an dieser Stelle war angefasst, seine Worte können andere sein
    pub fn renew(&mut self, i: usize, e: &Entity) {
        if let Some(s) = &mut self.signs {
            s[i] = sign_of(e);
        }
    }
    /// Von Stelle `from` rückt es nach vorn auf `to`
    pub fn shift(&mut self, from: usize, to: usize) {
        if let Some(s) = &mut self.signs {
            s[to] = s[from];
        }
    }
    pub fn remove(&mut self, i: usize) {
        if let Some(s) = &mut self.signs {
            s.remove(i);
        }
    }
    pub fn truncate(&mut self, n: usize) {
        if let Some(s) = &mut self.signs {
            s.truncate(n);
        }
    }
}
impl Things {
    /// Vor [`Self::called`], wenn ein Skript fragt: Tut es das oft, geht es ab dann schnell
    pub(crate) fn asked(&mut self) {
        if self.words.signs.is_none() {
            self.words.asked += 1;
            if self.words.asked > OFTEN {
                self.words.signs = Some(self.all.iter().map(sign_of).collect());
            }
        }
    }
    /// Das erste mit diesem Namen. Gibt es die Zahlen schon, sieht es kaum ein anderes Ding an
    pub(crate) fn named(&self, name: &str) -> Option<&Entity> {
        let (want, signs) = (sign(name), self.words.signs.as_deref());
        let may = move |i: &usize| signs.is_none_or(|s| s[*i] & want == want || self.mark[*i] & NOW != 0);
        self.places(NAMED).filter(may).map(|i| &self.all[i]).find(|e| e.name == name)
    }
    /// Der Reihe nach alle, die dieses Wort tragen könnten. Wer fragt, muss selbst noch nachsehen
    pub(crate) fn called<'a>(&'a self, word: &str) -> impl Iterator<Item = &'a Entity> + use<'a> {
        let (want, signs) = (sign(word), self.words.signs.as_deref());
        // Was in diesem Bild jemand angefasst hat, heißt vielleicht schon anders
        let may = move |i: usize| signs.is_none_or(|s| s[i] & want == want || self.mark[i] & NOW != 0);
        self.all.iter().enumerate().filter(move |(i, _)| may(*i)).map(|(_, e)| e)
    }
}
