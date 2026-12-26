use super::{Entity, NAMED, NOW, Things};
use crate::world::last;

const OFTEN: u32 = 16;

#[derive(Default)]
pub(super) struct Words {
    signs: Option<Vec<u64>>,
    asked: u32,
}
fn sign(word: &str) -> u64 {
    if word.is_empty() {
        return 0;
    }
    let h = word.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    let h = h.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    (1u64 << (h >> 58)) | (1u64 << ((h >> 52) & 63))
}
fn sign_of(e: &Entity) -> u64 {
    e.tags.iter().fold(sign(&e.name) | sign(last(&e.name)) | sign(&e.model), |s, t| s | sign(t))
}
impl Words {
    pub fn push(&mut self, e: &Entity) {
        if let Some(s) = &mut self.signs {
            s.push(sign_of(e));
        }
    }
    pub fn renew(&mut self, i: usize, e: &Entity) {
        if let Some(s) = &mut self.signs {
            s[i] = sign_of(e);
        }
    }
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
    pub(crate) fn asked(&mut self) {
        if self.words.signs.is_none() {
            self.words.asked += 1;
            if self.words.asked > OFTEN {
                self.words.signs = Some(self.all.iter().map(sign_of).collect());
            }
        }
    }
    pub(crate) fn named(&self, name: &str) -> Option<&Entity> {
        if name.is_empty() {
            return None;
        }
        let Some(signs) = &self.words.signs else { return self.of(NAMED).find(|e| e.name == name) };
        let want = sign(name);
        let may = signs.iter().zip(&self.mark).map(|(s, m)| s & want == want || m & NOW != 0);
        may.zip(&self.all).find(|(may, e)| *may && e.name == name).map(|(_, e)| e)
    }
    pub(crate) fn called<'a>(&'a self, word: &str) -> impl Iterator<Item = &'a Entity> + use<'a> {
        let (wants, signs) = ([sign(word), sign(last(word))], self.words.signs.as_deref());
        let fits = move |s: u64| wants.iter().any(|want| s & want == *want);
        let may = move |i: usize| signs.is_none_or(|s| fits(s[i]) || self.mark[i] & NOW != 0);
        self.all.iter().enumerate().filter(move |(i, _)| may(*i)).map(|(_, e)| e)
    }
}
