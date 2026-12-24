//! Verpackung der Daten: Blöcke einer `.glb`, eingebettetes Base64 und Dateinamen mit Prozentzeichen.
use anyhow::{Context, Result, bail, ensure};

/// `.glb`: Kopf, dann Blöcke aus Länge, Art und Daten
pub(super) fn chunks(b: &[u8]) -> Result<(&[u8], Option<&[u8]>)> {
    let u = |at: usize| {
        b.get(at..at + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap())).context("the file is incomplete")
    };
    ensure!(u(4)? == 2, "only glTF 2.0 is supported");
    let (mut at, mut json, mut bin) = (12, None, None);
    while at + 8 <= b.len() {
        let (n, kind) = (u(at)? as usize, u(at + 4)?);
        let d = b.get(at + 8..at + 8 + n).context("the file is incomplete")?;
        match kind {
            0x4E4F_534A if json.is_none() => json = Some(d),
            0x004E_4942 if bin.is_none() => bin = Some(d),
            _ => {}
        }
        at += 8 + n.next_multiple_of(4);
    }
    Ok((json.context("the file contains no JSON")?, bin))
}

pub(super) fn base64(s: &str) -> Result<Vec<u8>> {
    let (mut o, mut acc, mut bits) = (Vec::with_capacity(s.len() * 3 / 4), 0u32, 0);
    for c in s.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => bail!("embedded data is damaged"),
        };
        acc = acc << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            o.push((acc >> bits) as u8);
        }
    }
    Ok(o)
}

/// %20 und Verwandte. Was danach kein UTF-8 ist, schrieb ein altes Programm in Latin-1
pub(super) fn unescape(u: &str) -> String {
    let (b, mut o, mut i) = (u.as_bytes(), vec![], 0);
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| u.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
        o.push(hex.unwrap_or(b[i]));
        i += if hex.is_some() { 3 } else { 1 };
    }
    String::from_utf8(o).unwrap_or_else(|e| e.as_bytes().iter().map(|b| *b as char).collect())
}
