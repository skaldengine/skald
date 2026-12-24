//! Dateien des Spiels, die der Import neu schreibt, solange niemand von Hand daran war. Daran erinnert er sich mit einer
//! Prüfsumme in der ersten Zeile.
use anyhow::Result;
use std::path::Path;

const HEAD: &str = "# Written by `skald import`, check ";

/// Prüfsumme (FNV-1a). Zeilenenden zählen nicht, die ändert auch Git
pub fn sum(text: &str) -> String {
    let bytes = text.bytes().filter(|b| *b != b'\r');
    let h = bytes.fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    format!("{h:016x}")
}
/// Hat seit dem letzten Import jemand etwas geändert?
fn changed(old: &str) -> bool {
    let Some((first, rest)) = old.split_once('\n') else { return !old.is_empty() };
    first.strip_prefix(HEAD).and_then(|f| f.get(..16)).is_none_or(|s| s != sum(rest))
}
/// `own`: Weg im Spiel, `what`: wie es in der Ausgabe heißt. `false`: Jemand hat die Datei geändert, sie bleibt
pub fn write(dir: &Path, own: &str, what: &str, text: &str) -> Result<bool> {
    let (p, sum) = (dir.join(own), sum(text));
    let new = format!("{HEAD}{sum}. The next import replaces it, unless you change anything here\n{text}");
    if p.exists() {
        let old = std::fs::read_to_string(&p)?;
        if changed(&old) {
            return Ok(false);
        }
        // Wer nichts Neues schreibt, lässt auch das laufende Spiel in Ruhe
        if old.replace("\r\n", "\n") == new {
            return Ok(true);
        }
    }
    skald_edit::write(&p, &new)?;
    println!("  {what} {own}");
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_change_by_hand_is_noticed() {
        let things = "\n[[entity]]\nname = \"a\"\n";
        let old = format!("{HEAD}{}. More\n{things}", sum(things));
        assert!(!changed(&old) && !changed(&old.replace('\n', "\r\n")) && !changed(""));
        assert!(changed(&old.replace("\"a\"", "\"b\"")) && changed(things) && changed("# mine"));
    }
}
