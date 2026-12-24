//! `skald.pack`: die kleine Datei neben dem Programm, die ein fertiges Spiel beschreibt.
//! Steckt das Spiel im Programm selbst, steht dasselbe an dessen Ende.
use crate::pack::read_at;
use anyhow::{Context, Result, anyhow, ensure};
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Write, path::Path};

pub const MANIFEST: &str = "skald.pack";
/// Letzte Bytes eines Programms mit eingebautem Paket. Davor stehen die Längen von Paket und Beschreibung.
const SEAL: &[u8; 8] = b"SKALDEXE";

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Manifest {
    /// Name des Spiels, sein Ordner unter `games/`
    pub game: String,
    /// Der Bau ist noch nicht fertig oder wurde abgebrochen
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub building: bool,
    /// Ein Server aus `skald build --server`: Bilder und Klänge fehlen, das Programm öffnet nie ein Fenster
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub server: bool,
    /// Pakete in der Reihenfolge, in der sie gelten. Leer: lose Dateien
    pub packs: Vec<PackId>,
    /// Was der Bau sonst noch in den Ordner gelegt hat. Nur das darf der nächste löschen
    pub files: Vec<String>,
}
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct PackId {
    pub file: String,
    /// Prüfsumme seines Verzeichnisses: erkennt eine Datei aus einem anderen Bau
    pub id: String,
}
impl Manifest {
    /// `None` ohne `skald.pack` in diesem Ordner
    pub fn read(root: &Path) -> Result<Option<Self>> {
        let p = root.join(MANIFEST);
        if !p.is_file() {
            return Ok(None);
        }
        let b = std::fs::read(&p).with_context(|| format!("{MANIFEST} cannot be read"))?;
        serde_json::from_slice(&b)
            .map(Some)
            .map_err(|e| anyhow!("{MANIFEST} is damaged ({e}). Copy all files of the game again."))
    }
    pub fn write(&self, root: &Path) -> Result<()> {
        let p = root.join(MANIFEST);
        std::fs::write(&p, serde_json::to_vec(self)?).with_context(|| format!("could not write {}", p.display()))
    }
}

/// Paket am Ende dieses Programms: sein Beginn und die Beschreibung des Spiels
pub fn own_pack(exe: &Path) -> Result<Option<(u64, Manifest)>> {
    let f = File::open(exe).with_context(|| format!("{} cannot be read", exe.display()))?;
    let size = f.metadata()?.len();
    let mut b = [0; 24];
    if size < 24 || read_at(&f, &mut b, size - 24).is_err() || &b[16..] != SEAL {
        return Ok(None);
    }
    let n = |i: usize| u64::from_le_bytes(b[i..i + 8].try_into().unwrap());
    let base = n(0).checked_add(n(8)).and_then(|l| size.checked_sub(24 + l));
    let base = base.with_context(|| format!("{} is damaged. Copy it again.", exe.display()))?;
    let mut j = vec![0; n(8) as usize];
    read_at(&f, &mut j, size - 24 - n(8))?;
    Ok(Some((base, serde_json::from_slice(&j)?)))
}
/// Das Paket ab `base` am Ende dieses Programms abschließen
pub fn seal(exe: &Path, base: u64, m: &Manifest) -> Result<()> {
    let mut f = File::options().append(true).open(exe)?;
    let (end, j) = (f.metadata()?.len(), serde_json::to_vec(m)?);
    ensure!(end > base, "the pack is empty");
    f.write_all(&[&j[..], &(end - base).to_le_bytes(), &(j.len() as u64).to_le_bytes(), SEAL].concat())?;
    Ok(())
}
