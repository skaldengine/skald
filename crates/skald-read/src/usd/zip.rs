//! Das Archiv `.usdz`: ein gewöhnliches Zip, in dem nichts gepackt ist, damit man es ohne Umweg lesen kann.
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;

const BROKEN: &str = "the archive is damaged. Download or export it again";

pub struct Zip {
    b: Vec<u8>,
    /// Name → Anfang und Länge
    files: BTreeMap<String, (usize, usize)>,
    /// Die Datei, die zuerst darin steht. Mit ihr fängt alles an
    pub first: String,
}
fn two(b: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_le_bytes([*b.get(at)?, *b.get(at + 1)?]) as usize)
}
fn four(b: &[u8], at: usize) -> Option<usize> {
    Some(two(b, at)? | (two(b, at + 2)? << 16))
}
impl Zip {
    pub fn open(b: Vec<u8>) -> Result<Self> {
        // Das Verzeichnis steht am Ende, dahinter höchstens eine Bemerkung
        let from = b.len().saturating_sub(66_000);
        let end = (from..b.len().saturating_sub(21)).rev().find(|i| b[*i..].starts_with(b"PK\x05\x06"));
        let end = end.context(BROKEN)?;
        let (n, mut at) = (two(&b, end + 10).context(BROKEN)?, four(&b, end + 16).context(BROKEN)?);
        let (mut files, mut first) = (BTreeMap::new(), (usize::MAX, String::new()));
        for _ in 0..n {
            let get = |k: usize| four(&b, at + k).context(BROKEN);
            let (how, long, start) = (two(&b, at + 10).context(BROKEN)?, get(24)?, get(42)?);
            let after = [28, 30, 32].map(|k| two(&b, at + k).unwrap_or(0));
            let name = b.get(at + 46..at + 46 + after[0]).context(BROKEN)?;
            let name = String::from_utf8_lossy(name).replace('\\', "/");
            at += 46 + after.iter().sum::<usize>();
            if name.ends_with('/') {
                continue;
            }
            ensure!(how == 0, "'{name}' is compressed, which a .usdz must not be. Pack it again with usdzip");
            let own = start + 30 + two(&b, start + 26).context(BROKEN)? + two(&b, start + 28).context(BROKEN)?;
            ensure!(own + long <= b.len(), BROKEN);
            if start < first.0 && [".usdc", ".usda", ".usd"].iter().any(|e| name.to_lowercase().ends_with(e)) {
                first = (start, name.clone());
            }
            files.insert(name, (own, long));
        }
        ensure!(!first.1.is_empty(), "there is no .usdc or .usda inside");
        Ok(Self { b, files, first: first.1 })
    }
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        let (at, long) = *self.files.get(name)?;
        self.b.get(at..at + long)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    /// Ein Archiv ohne Prüfsummen, die hier niemand ansieht
    pub fn pack(files: &[(&str, &[u8])]) -> Vec<u8> {
        let (mut out, mut list): (Vec<u8>, Vec<u8>) = (vec![], vec![]);
        for (name, data) in files {
            let at = out.len() as u32;
            let long = (data.len() as u32).to_le_bytes();
            let name_long = (name.len() as u16).to_le_bytes();
            out.extend(b"PK\x03\x04");
            out.extend([0; 14]);
            out.extend([long, long].concat());
            out.extend([name_long, [0; 2]].concat());
            out.extend(name.as_bytes());
            out.extend(*data);
            list.extend(b"PK\x01\x02");
            list.extend([0; 16]);
            list.extend([long, long].concat());
            list.extend(name_long);
            list.extend([0; 12]);
            list.extend(at.to_le_bytes());
            list.extend(name.as_bytes());
        }
        let (at, n) = (out.len() as u32, (files.len() as u16).to_le_bytes());
        out.extend(&list);
        out.extend(b"PK\x05\x06");
        out.extend([0; 4]);
        out.extend([n, n].concat());
        out.extend((list.len() as u32).to_le_bytes());
        out.extend(at.to_le_bytes());
        out.extend([0; 2]);
        out
    }
    #[test]
    fn files_come_out_as_they_went_in() {
        let b = pack(&[("a.png", b"pic"), ("b/c.usda", b"#usda 1.0"), ("d.usda", b"x")]);
        let z = Zip::open(b.clone()).unwrap();
        assert_eq!((z.first.as_str(), z.get("a.png")), ("b/c.usda", Some(&b"pic"[..])));
        assert_eq!(z.get("b/c.usda"), Some(&b"#usda 1.0"[..]));
        assert!(z.get("c.usda").is_none());
        assert!(Zip::open(b[..b.len() / 2].to_vec()).is_err());
        let mut packed = b;
        let at = packed.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
        packed[at + 10] = 8;
        assert!(format!("{:#}", Zip::open(packed).err().unwrap()).contains("compressed"));
    }
}
