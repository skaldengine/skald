//! Bytes als Text, denn ein Spielstand ist JSON.
use anyhow::{Result, bail};
use skald_work::gather;

const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
/// So viele Bytes schreibt ein Kern am Stück, ein Vielfaches von 3
const PART: usize = 3 << 15;

/// Je drei Bytes vier Zeichen, ohne Füllzeichen am Ende
pub(crate) fn text(b: &[u8]) -> String {
    let out = gather(b.len().div_ceil(PART), 1, |some, out: &mut Vec<u8>| {
        for c in b[some.start * PART..b.len().min(some.end * PART)].chunks(3) {
            let v = c.iter().fold(0_u32, |v, b| v << 8 | *b as u32) << (8 * (3 - c.len()));
            out.extend((0..=c.len()).map(|k| SIGNS[(v >> (18 - 6 * k) & 63) as usize]));
        }
    });
    String::from_utf8(out).expect("only plain letters")
}
pub(crate) fn bytes(t: &str) -> Result<Vec<u8>> {
    let mut back = [255_u8; 256];
    SIGNS.iter().enumerate().for_each(|(k, s)| back[*s as usize] = k as u8);
    let mut out = Vec::with_capacity(t.len() / 4 * 3 + 3);
    for c in t.as_bytes().chunks(4) {
        let mut v = 0_u32;
        for s in c {
            match back[*s as usize] {
                255 => bail!("the saved data is damaged"),
                k => v = v << 6 | k as u32,
            }
        }
        v <<= 6 * (4 - c.len());
        out.extend_from_slice(&v.to_be_bytes()[1..c.len().max(1)]);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn there_and_back() {
        for n in (0..9_usize).chain([super::PART - 1, super::PART * 2, super::PART * 2 + 1]) {
            let b: Vec<u8> = (0..n).map(|k| (k * 77 + 250) as u8).collect();
            assert_eq!(super::bytes(&super::text(&b)).unwrap(), b);
        }
        assert!(super::bytes("a!bc").is_err());
    }
}
