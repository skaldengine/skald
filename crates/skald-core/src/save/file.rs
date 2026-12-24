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
#[derive(Clone)]
pub struct Slot {
    pub head: Head,
    pub store: Store,
}
#[derive(Serialize, Deserialize)]
struct File<'a> {
    /// Aufbau der Datei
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
    Ok(serde_json::to_string(&File { skald: 1, sum: sum(store.get()), head: head.clone(), store })?)
}
pub fn unpack(t: &str) -> Result<Slot> {
    let f: File = serde_json::from_str(t)?;
    ensure!(f.skald == 1, "written by a newer version of the engine");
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
    // Nur einen heilen Stand als Rückhalt behalten
    if std::fs::read_to_string(p).is_ok_and(|t| unpack(&t).is_ok()) {
        skald_files::replace(p, &backup(p))?;
    }
    skald_files::replace(&tmp, p)
}
