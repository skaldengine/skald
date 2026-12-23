//! Eintrittskarten: Wer den Schlüssel hat, darf sie ausstellen, etwa ein eigener Anmeldeserver. Jede gilt einmal und
//! nur kurze Zeit.
use crate::{
    bits::{Reader, Writer},
    secret::{Key, random, same, seal, spell, unspell},
};

#[derive(Clone, Debug, PartialEq)]
pub struct Pass {
    /// Sekunden seit 1970
    pub until: u64,
    pub name: String,
    /// Für das Spiel, zum Beispiel eine Nummer aus der eigenen Datenbank
    pub note: String,
    pub once: u64,
}
/// Eine Karte ausstellen
pub fn stamp(key: &Key, name: &str, note: &str, until: u64) -> String {
    let mut w = Writer::new();
    w.long(until);
    w.long(u64::from_le_bytes(random()));
    w.text(name);
    w.text(note);
    let b = w.done();
    let mut all = seal(key, b"pass", &[&b]).to_vec();
    all.extend(b);
    spell(&all)
}
impl Pass {
    /// `None`: gefälscht, abgelaufen oder keine Karte
    pub fn read(text: &str, key: &Key, now: u64) -> Option<Self> {
        let all = unspell(text.trim())?;
        let (mark, b) = all.split_at_checked(16)?;
        let mut r = Reader::new(b);
        let (until, once) = (r.long().ok()?, r.long().ok()?);
        let p = Self { until, once, name: r.text(super::NAME).ok()?, note: r.text(128).ok()? };
        // `spell` füllt mit höchstens einem halben Byte auf, das hier wieder wegfällt
        let len = (128 + 8 * (p.name.len() + p.note.len()) + widths(&p)).div_ceil(8);
        let ok = same(&seal(key, b"pass", &[b.get(..len)?]), mark.try_into().ok()?);
        (ok && until > now).then_some(p)
    }
}
fn widths(p: &Pass) -> usize {
    let mut w = Writer::new();
    w.small(p.name.len() as u32);
    w.small(p.note.len() as u32);
    w.count()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn passes_are_checked() {
        let k = crate::secret::from_text("a", "b");
        for name in ["Ada", "Ödön", ""] {
            let t = stamp(&k, name, "id 77", 1000);
            let p = Pass::read(&t, &k, 999).unwrap();
            assert_eq!((&p.name[..], &p.note[..]), (name, "id 77"));
            assert_eq!((Pass::read(&t, &k, 1000), Pass::read(&t, &[1; 32], 1)), (None, None));
            for i in 0..t.len() - 1 {
                let mut b = t.clone().into_bytes();
                b[i] = if b[i] == b'a' { b'b' } else { b'a' };
                assert_eq!(Pass::read(std::str::from_utf8(&b).unwrap(), &k, 1), None, "{i}");
            }
        }
    }
}
