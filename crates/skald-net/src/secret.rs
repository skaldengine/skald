//! Schlüssel und alles, was mit ihnen gerechnet wird. Die Verfahren kommen aus geprüften Bibliotheken: Noise aus
//! `snow`, BLAKE2s aus RustCrypto. Hier steht nur, wofür wir sie benutzen.
use argon2::{Algorithm, Argon2, Params, Version};
use blake2::{
    Blake2sMac,
    digest::{KeyInit, Mac, consts::U16},
};

pub type Key = [u8; 32];
/// Server zeigt seinen Schlüssel, das Passwort steckt mit drin
pub const PATTERN: &str = "Noise_NXpsk2_25519_ChaChaPoly_BLAKE2s";
/// Kennzeichen am Ende jedes verschlüsselten Pakets
pub const TAG: usize = 16;

pub fn random<const N: usize>() -> [u8; N] {
    let mut b = [0; N];
    // Ohne Zufall des Betriebssystems gibt es keine sichere Verbindung, dann lieber gar keine
    getrandom::fill(&mut b).expect("the operating system has no random numbers");
    b
}
/// Prüfwert, den nur berechnen kann, wer `key` kennt. `what` trennt die Anwendungen
pub fn seal(key: &Key, what: &[u8], parts: &[&[u8]]) -> [u8; 16] {
    let mut m = <Blake2sMac<U16> as KeyInit>::new_from_slice(key).expect("32 bytes are a valid key");
    for p in [what].iter().chain(parts) {
        m.update(&(p.len() as u32).to_le_bytes());
        m.update(p);
    }
    m.finalize().into_bytes().into()
}
/// Aus zweien einen, den nur berechnen kann, wer beide kennt
pub fn mix(a: &Key, b: &Key) -> Key {
    let mut k = [0; 32];
    k[..16].copy_from_slice(&seal(a, b"mix left", &[b]));
    k[16..].copy_from_slice(&seal(a, b"mix right", &[b]));
    k
}
pub fn handed(secret: &[u8; 16], heir: &Key) -> [u8; 16] {
    seal(heir, b"handed on", &[secret])
}
/// In immer gleicher Zeit vergleichen
pub fn same(a: &[u8; 16], b: &[u8; 16]) -> bool {
    a.iter().zip(b).fold(0, |s, (a, b)| s | (a ^ b)) == 0
}
/// Aus einem Text einen Schlüssel machen. Ein kurzes Passwort bleibt dabei ein kurzes Passwort
pub fn from_text(what: &str, text: &str) -> Key {
    let zero = [0; 32];
    let (mut a, mut b) = (seal(&zero, b"left", &[what.as_bytes(), text.as_bytes()]), [0; 16]);
    // Viele Runden, damit Durchprobieren teuer wird
    for _ in 0..20_000 {
        b = seal(&zero, &a, &[&b, text.as_bytes()]);
        a = seal(&zero, &b, &[&a, what.as_bytes()]);
    }
    let mut k = zero;
    k[..16].copy_from_slice(&a);
    k[16..].copy_from_slice(&b);
    k
}
const MEMORY: u32 = 64 << 10;
const PASSES: u32 = 3;
pub fn from_password(text: &str, server: &Key) -> Key {
    let cost = Params::new(MEMORY, PASSES, 1, Some(32)).expect("the numbers are within the limits of Argon2");
    let mut k = [0; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, cost)
        .hash_password_into(text.as_bytes(), server, &mut k)
        .expect("there is not enough memory for the password");
    k
}
/// Schlüsselpaar eines Servers
#[derive(Clone)]
pub struct Pair {
    pub private: Key,
    pub public: Key,
}
impl Pair {
    pub fn new() -> Self {
        let k = builder(&[]).generate_keypair().expect("the operating system has no random numbers");
        let mut p = Self { private: [0; 32], public: [0; 32] };
        p.private.copy_from_slice(&k.private);
        p.public.copy_from_slice(&k.public);
        p
    }
}
impl Default for Pair {
    fn default() -> Self {
        Self::new()
    }
}
fn builder(_: &[u8]) -> snow::Builder<'static> {
    snow::Builder::new(PATTERN.parse().expect("the pattern is written correctly"))
}
/// Beide Seiten müssen dasselbe `about` kennen, sonst kommt keine Verbindung zustande
pub fn begin(about: &[u8], psk: &Key, own: Option<&Pair>) -> Result<snow::HandshakeState, snow::Error> {
    let b = builder(about).prologue(about)?.psk(2, psk)?;
    match own {
        Some(p) => b.local_private_key(&p.private)?.build_responder(),
        None => b.build_initiator(),
    }
}
pub(crate) const LETTERS: &[u8; 32] = b"abcdefghijkmnpqrstuvwxyz23456789";
/// Schlüssel als Text zum Weitergeben, ohne Zeichen, die man verwechselt
pub fn spell(k: &[u8]) -> String {
    let (mut out, mut acc, mut n) = (String::new(), 0u32, 0);
    for b in k {
        acc = acc << 8 | *b as u32;
        n += 8;
        while n >= 5 {
            n -= 5;
            out.push(LETTERS[(acc >> n & 31) as usize] as char);
        }
    }
    if n > 0 {
        out.push(LETTERS[(acc << (5 - n) & 31) as usize] as char);
    }
    out
}
pub fn unspell(t: &str) -> Option<Vec<u8>> {
    let (mut out, mut acc, mut n) = (vec![], 0u32, 0);
    for c in t.bytes() {
        let v = LETTERS.iter().position(|l| *l == c.to_ascii_lowercase())?;
        acc = (acc << 5 | v as u32) & 0xffff;
        n += 5;
        if n >= 8 {
            n -= 8;
            out.push((acc >> n) as u8);
        }
    }
    Some(out)
}
pub fn unspell_key(t: &str) -> Option<Key> {
    unspell(t)?.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys_can_be_written_down() {
        let k = Pair::new().public;
        assert_eq!((unspell_key(&spell(&k)), spell(&k).len()), (Some(k), 52));
        assert_eq!((unspell_key("abc"), unspell("0")), (None, None));
    }
    #[test]
    fn seals_depend_on_everything() {
        let k = from_text("a", "b");
        let s = seal(&k, b"x", &[b"ab", b"c"]);
        assert!(same(&s, &seal(&k, b"x", &[b"ab", b"c"])));
        assert!(!same(&s, &seal(&k, b"x", &[b"a", b"bc"])) && !same(&s, &seal(&k, b"y", &[b"ab", b"c"])));
        assert_ne!(from_text("a", "b"), from_text("a", "c"));
        assert!(mix(&k, &[1; 32]) != mix(&k, &[2; 32]) && mix(&k, &[1; 32]) != mix(&[1; 32], &k));
    }
}
