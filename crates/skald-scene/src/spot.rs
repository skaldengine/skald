//! `[[nav.spot]]`: Ort, an dem jemand etwas tun kann: sitzen, arbeiten, schlafen, reden, Wache stehen
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SpotDesc {
    #[serde(default)]
    pub name: String,
    /// Wofür er gut ist, z. B. "sit"
    pub kind: String,
    pub pos: Vec3,
    #[serde(default)]
    pub yaw: f32,
    /// Animation, solange er benutzt wird
    #[serde(default)]
    pub clip: String,
    /// Einmal davor und einmal danach, z. B. hinsetzen und aufstehen
    #[serde(default)]
    pub begin: String,
    #[serde(default)]
    pub finish: String,
    /// Modell, das er dabei in der Hand hat, und der Knochen dafür
    #[serde(default)]
    pub tool: String,
    #[serde(default = "hand")]
    pub bone: String,
    /// So viele Leute zugleich, im Kreis um den Ort im Abstand `ring`
    #[serde(default = "one")]
    pub places: u32,
    #[serde(default)]
    pub ring: f32,
    /// Sekunden, die jemand bleibt: von, bis
    #[serde(default = "stay")]
    pub stay: [f32; 2],
    /// Nur von dieser Stunde bis zu jener
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open: Option<[f32; 2]>,
    /// Namen, Arten oder Mannschaften, die ihn benutzen dürfen. Leer: alle
    #[serde(default)]
    pub only: Vec<String>,
    /// Er liegt hinter einer Tür, die nicht aufgeht: Wer ihn benutzt, ist so lange nicht zu sehen
    #[serde(default)]
    pub inside: bool,
    #[serde(default)]
    pub tags: Vec<String>,
}
fn one() -> u32 {
    1
}
fn hand() -> String {
    "hand".into()
}
fn stay() -> [f32; 2] {
    [6.0, 16.0]
}
/// Zwei Uhrzeiten, auch über Mitternacht
pub(super) fn clock(h: [f32; 2]) -> bool {
    h.iter().all(|h| (0.0..=24.0).contains(h))
}
impl SpotDesc {
    pub(super) fn check(&self, at: &str) -> Result<()> {
        let name = if self.name.is_empty() { &self.kind } else { &self.name };
        ensure!(self.open.is_none_or(clock), "{at}: open of the spot '{name}' are two times from 0 to 24");
        ensure!(self.stay[0] <= self.stay[1], "{at}: stay of the spot '{name}' has to be [from, to]");
        ensure!(self.places > 0, "{at}: the spot '{name}' needs at least one place");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::NavDesc;
    #[test]
    fn a_spot_says_when_and_for_whom_it_is() {
        let read = |t: &str| {
            let n: NavDesc = toml::from_str(t).unwrap();
            n.check("s").map(|()| n).map_err(|e| e.to_string())
        };
        let n = read("day = 60\n[[spot]]\nkind = \"shop\"\npos = [0, 0, 0]\nopen = [22, 4]\nonly = [\"ada\"]").unwrap();
        assert_eq!((n.spot[0].open, n.spot[0].places, n.day, n.hour), (Some([22.0, 4.0]), 1, 60.0, None));
        let bad = read("[[spot]]\nname = \"bench\"\nkind = \"sit\"\npos = [0, 0, 0]\nopen = [8, 30]");
        assert_eq!(bad.unwrap_err(), "scenes/s.toml, [nav]: open of the spot 'bench' are two times from 0 to 24");
        let bad = read("[[door]]\nname = \"gate\"\nhours = [-1, 4]").unwrap_err();
        assert_eq!(bad, "scenes/s.toml, [nav]: hours of the door 'gate' are two times from 0 to 24");
    }
}
