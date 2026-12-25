//! `SKALD_COLD=1`: so starten, als hätte diese Karte das Spiel noch nie gesehen. Das eigene Gedächtnis bleibt zu, und jeder
//! Shader trägt eine Nummer, die es nur in diesem Lauf gibt. Der Treiber hebt nämlich selbst auf, was er schon kennt, und
//! dessen Speicher gehört allen Programmen: Den leert niemand für eine Messung.
use std::{sync::OnceLock, time::SystemTime};

struct Cold {
    nr: u32,
    /// Nur Dateien, deren Name so beginnt. Leer: alle
    only: Vec<String>,
}
fn cold() -> Option<&'static Cold> {
    static COLD: OnceLock<Option<Cold>> = OnceLock::new();
    let make = || {
        let v = std::env::var("SKALD_COLD").ok().filter(|v| !v.is_empty() && v != "0")?;
        let only = if v == "1" { vec![] } else { v.split(',').map(|s| s.trim().to_string()).collect() };
        Some(Cold { nr: SystemTime::UNIX_EPOCH.elapsed().map_or(1, |t| t.as_millis() as u32), only })
    };
    COLD.get_or_init(make).as_ref()
}
/// Wird gerade ein erster Start gemessen?
pub(super) fn measuring() -> bool {
    cold().is_some()
}
/// Gilt das Gedächtnis von früher?
pub(super) fn forgets() -> bool {
    cold().is_some_and(|c| c.only.is_empty())
}
/// Die Nummer für diese Datei, `None` im Alltag
pub(super) fn number(file: &str) -> Option<u32> {
    let c = cold()?;
    (c.only.is_empty() || c.only.iter().any(|o| file.starts_with(o))).then_some(c.nr)
}

const HEAD: usize = 5;
const TYPE_INT: u32 = 21;
const CONSTANT: u32 = 43;

/// Eine Konstante mehr, die niemand liest: für die Karte dasselbe Programm, für den Treiber ein neues
pub(super) fn stamp(code: &mut Vec<u32>, nr: u32) {
    let mut at = HEAD;
    while at < code.len() {
        let (op, words) = (code[at] & 0xffff, (code[at] >> 16) as usize);
        if words == 0 {
            return;
        }
        // OpTypeInt <Name> 32 <Vorzeichen>
        if op == TYPE_INT && code.get(at + 2) == Some(&32) {
            let (kind, name) = (code[at + 1], code[3]);
            code[3] += 1;
            code.splice(at + words..at + words, [4 << 16 | CONSTANT, kind, name, nr]);
            return;
        }
        at += words;
    }
}

#[test]
fn a_stamp_adds_one_constant_behind_the_type_it_needs() {
    let int = [4 << 16 | TYPE_INT, 7, 32, 0];
    let mut code =
        [vec![0x0723_0203, 0x1_0600, 0, 9, 0], vec![2 << 16 | 19, 3], int.to_vec(), vec![1 << 16 | 56]].concat();
    stamp(&mut code, 5);
    assert_eq!(code[3], 10);
    assert_eq!(code[7..], [int.to_vec(), vec![4 << 16 | CONSTANT, 7, 9, 5], vec![1 << 16 | 56]].concat());
    let mut none = vec![0x0723_0203, 0x1_0600, 0, 9, 0];
    stamp(&mut none, 5);
    assert_eq!(none.len(), HEAD);
}
