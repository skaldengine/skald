//! Eine Datei mit einem Spielstand: Kopf, Inhalt, Prüfsumme. Sie wird erst am Ende umbenannt, und die Fassung davor
//! bleibt daneben: Bricht der Strom ab, gilt sie.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, value::RawValue};
use std::path::{Path, PathBuf};

/// Was die Auswahl eines Spielstands zeigt
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Head {
    pub slot: String,
    /// Name, den das Skript vergibt, zum Beispiel der Ort
    pub name: String,
    pub scene: String,
    /// Gespielte Sekunden
    pub played: f64,
    /// Zeitpunkt in Sekunden seit 1970
    pub when: u64,
    /// Der wievielte Spielstand dieses Spiels. Entscheidet bei gleicher Zeit, welcher neuer ist
    pub count: u64,
    pub version: u32,
    /// Fassung des Spiels, die ihn geschrieben hat. Nur eine Auskunft, geprüft wird `version`
    pub game_version: String,
    /// Von selbst entstanden
    pub auto: bool,
    /// Freie Angaben des Skripts
    pub info: Value,
    /// Bild daneben, nur der Dateiname
    pub picture: Option<String>,
}
pub type Store = Map<String, Value>;
#[derive(Clone, Default)]
pub struct Slot {
    pub head: Head,
    pub store: Store,
}
/// Aufbau der Datei. 2: Wer reitet, sitzt nach dem Laden wieder auf seinem Tier. Ältere werden weiter gelesen
const FORMAT: u32 = 2;
#[derive(Serialize, Deserialize)]
struct File<'a> {
    /// `FORMAT`
    skald: u32,
    sum: String,
    head: Head,
    #[serde(borrow)]
    store: &'a RawValue,
}
fn sum(t: &str) -> String {
    let h = t.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    format!("{h:016x}")
}
pub fn pack(s: &Slot) -> Result<String> {
    pack_raw(&s.head, &serde_json::value::to_raw_value(&s.store)?)
}
/// Der Inhalt ist schon Text
pub fn pack_raw(head: &Head, store: &RawValue) -> Result<String> {
    Ok(serde_json::to_string(&File { skald: FORMAT, sum: sum(store.get()), head: head.clone(), store })?)
}
pub fn unpack(t: &str) -> Result<Slot> {
    let f: File = serde_json::from_str(t)?;
    ensure!((1..=FORMAT).contains(&f.skald), "written by a newer version of the engine");
    ensure!(f.sum == sum(f.store.get()), "the checksum does not match, the file is damaged");
    Ok(Slot { head: f.head, store: serde_json::from_str(f.store.get())? })
}
pub fn backup(p: &Path) -> PathBuf {
    p.with_extension("bak")
}
/// Datei lesen, ist sie beschädigt, die Fassung davor
pub fn read(p: &Path) -> Result<Slot> {
    let one = |p: &Path| unpack(&std::fs::read_to_string(p)?);
    one(p).or_else(|e| {
        let old = one(&backup(p)).with_context(|| format!("{}: {e:#}, and there is no good copy", p.display()))?;
        log::warn!("{}: {e:#}. Using the version before it.", p.display());
        Ok(old)
    })
}
pub fn write(p: &Path, t: &str) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = p.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(t.as_bytes())?;
    f.sync_all()?;
    drop(f);
    match std::fs::read(p) {
        Ok(old) if std::str::from_utf8(&old).is_ok_and(|t| unpack(t).is_ok()) => {
            skald_files::replace(p, &backup(p))?;
        }
        Ok(old) => {
            let kept = skald_files::keep_copy(p, &old)?;
            log::warn!("{} could not be read and is kept as {}", p.display(), kept.display());
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    skald_files::replace(&tmp, p)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn files_of_older_versions_are_read_and_newer_ones_refused() {
        let s = Slot { head: Head::default(), store: Map::from_iter([("gold".to_string(), Value::from(3))]) };
        let t = pack(&s).unwrap();
        let of = |n: u32| t.replace(&format!("\"skald\":{FORMAT}"), &format!("\"skald\":{n}"));
        assert_eq!([1, FORMAT].map(|n| unpack(&of(n)).unwrap().store["gold"].clone()), [3, 3].map(Value::from));
        assert!(unpack(&of(FORMAT + 1)).is_err_and(|e| e.to_string().contains("newer")));
    }
    #[test]
    fn a_file_of_a_newer_version_is_kept() {
        let d = std::env::temp_dir().join(format!("skald_newer_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (p, t) = (d.join("one.save"), pack(&Slot::default()).unwrap());
        let newer = t.replace(&format!("\"skald\":{FORMAT}"), &format!("\"skald\":{}", FORMAT + 1));
        std::fs::write(&p, &newer).unwrap();
        write(&p, &t).unwrap();
        write(&p, &t).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), t);
        assert_eq!(std::fs::read_to_string(d.join("one.kept")).unwrap(), newer);
        assert!(backup(&p).exists() && !d.join("one.kept2").exists());
        std::fs::remove_dir_all(d).unwrap();
    }
}
