//! Der Code eines Raums: zwölf Zeichen, die man vorlesen kann.
use crate::secret::{Key, LETTERS, from_text, random, seal};
use std::fmt;

/// `room` kennt auch der Vermittler. `secret` kennt nur, wer den Code hat: Es steckt im Handschlag, deshalb kann sich
/// niemand als der Gastgeber ausgeben und auch der Vermittler nicht mitlesen
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Code {
    pub room: u32,
    pub secret: u32,
}
const ROOM: u32 = 25;
const SECRET: u32 = 30;
/// Zeichen: Raum, Geheimnis und eines, an dem sich ein Tippfehler verrät
const LONG: usize = 12;

impl Code {
    pub fn new() -> Self {
        let n = u64::from_le_bytes(random());
        Self { room: n as u32 & ((1 << ROOM) - 1), secret: (n >> 32) as u32 & ((1 << SECRET) - 1) }
    }
    fn whole(self) -> u64 {
        (self.room as u64) << SECRET | self.secret as u64
    }
    fn check(n: u64) -> u64 {
        seal(&[0; 32], b"code", &[&n.to_le_bytes()])[0] as u64 & 31
    }
    /// `None`: kein Code. `Some(None)`: Es sollte einer sein, aber ein Zeichen stimmt nicht
    pub fn read(t: &str) -> Option<Option<Self>> {
        let t = t.trim();
        let parts: Vec<_> = t.split(['-', ' ']).collect();
        // Mit Strichen genau so, wie er angezeigt wird. Sonst wäre auch der Name mancher Rechner einer
        let shape = match &parts[..] {
            [all] => all.len() == LONG,
            all => all.len() == 3 && all.iter().all(|p| p.len() == 4),
        };
        let all = parts.concat();
        if !shape || !all.bytes().all(|c| c.is_ascii_alphanumeric()) {
            return None;
        }
        // Ohne Striche könnte es auch ein Rechner sein, der so heißt
        let wrong = (parts.len() > 1).then_some(None);
        let mut n = 0u64;
        for c in all.bytes() {
            let c = match c.to_ascii_lowercase() {
                // So liest sich ein großes I
                b'l' | b'1' => b'i',
                c => c,
            };
            match LETTERS.iter().position(|l| *l == c) {
                Some(v) => n = n << 5 | v as u64,
                None => return wrong,
            }
        }
        let whole = n >> 5;
        let c = Self { room: (whole >> SECRET) as u32, secret: whole as u32 & ((1 << SECRET) - 1) };
        if Self::check(whole) == n & 31 { Some(Some(c)) } else { wrong }
    }
    /// Kommt mit in den Handschlag. Dauert absichtlich einige Millisekunden, damit Durchprobieren teuer ist
    pub fn key(self) -> Key {
        from_text("skald room", &self.whole().to_string())
    }
}
impl Default for Code {
    fn default() -> Self {
        Self::new()
    }
}
/// Daran erkennt der Vermittler, dass jemand den ganzen Code kennt, ohne ihn selbst zu erfahren
pub(super) fn gate(key: &Key) -> [u8; 16] {
    seal(key, b"gate", &[])
}
impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let n = self.whole() << 5 | Self::check(self.whole());
        for k in 0..LONG {
            if k > 0 && k % 4 == 0 {
                f.write_str("-")?;
            }
            let c = LETTERS[(n >> (5 * (LONG - 1 - k)) & 31) as usize];
            write!(f, "{}", c.to_ascii_uppercase() as char)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_code_can_be_read_aloud() {
        for c in (0..200).map(|_| Code::new()) {
            let t = c.to_string();
            assert_eq!((t.len(), Code::read(&t)), (14, Some(Some(c))), "{t}");
            for t in [t.to_lowercase(), t.replace('-', " "), t.replace('-', ""), format!(" {} ", t.replace('I', "1"))] {
                assert_eq!(Code::read(&t), Some(Some(c)), "{t}");
            }
        }
    }
    #[test]
    fn a_typing_error_is_noticed_and_an_address_is_none() {
        let t = Code { room: 12345, secret: 99_999_999 }.to_string();
        let wrong = (0..t.len()).filter(|k| t.as_bytes()[*k] != b'-').filter(|k| {
            let mut b = t.clone().into_bytes();
            b[*k] = if b[*k] == b'A' { b'B' } else { b'A' };
            Code::read(std::str::from_utf8(&b).unwrap()) != Some(None)
        });
        // Eines von 32 Zeichen passt zufällig auch zu einem falschen Code
        assert!(wrong.count() <= 3);
        for t in [
            "",
            "localhost",
            "127.0.0.1",
            "10.0.0.2:7461",
            "mein-rechner",
            "192.168.1.10",
            "my.server.org",
            "abcd-efgh",
        ] {
            assert_eq!(Code::read(t), None, "{t}");
        }
        assert_eq!(Code::read("ABCD-EFGH-IJK0"), Some(None));
    }
    #[test]
    fn the_key_depends_on_the_whole_code() {
        let k = |room, secret| Code { room, secret }.key();
        assert!(k(1, 2) != k(2, 2) && k(1, 2) != k(1, 3) && gate(&k(1, 2)) != gate(&k(1, 3)));
    }
}
