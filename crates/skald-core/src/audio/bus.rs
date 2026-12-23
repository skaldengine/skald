//! Busse, deren Lautstärke der Spieler einzeln wählt, und das Gerät, auf dem alles klingt.
use super::Audio;
use crate::settings::{Pick, Volumes};
use anyhow::Result;

/// Wohin ein Klang gehört
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bus {
    Effects,
    Ambience,
    Music,
    Voice,
    Interface,
}
impl Bus {
    /// So heißt er in `sound.toml`
    pub fn name(self) -> &'static str {
        match self {
            Self::Effects => "effects",
            Self::Ambience => "ambience",
            Self::Music => "music",
            Self::Voice => "voice",
            Self::Interface => "interface",
        }
    }
    /// Musik, Stimmen und Menü erkennt man am Anfang des Namens oder Schlüssels, was sonst dauernd klingt, ist
    /// Umgebung
    pub fn of(key: &str, name: &str, looped: bool) -> Self {
        let starts = |p: [&str; 2]| p.iter().any(|p| key.starts_with(p) || name.starts_with(p));
        match () {
            _ if key.starts_with("music:") => Self::Music,
            _ if starts(["voice:", "voice_"]) => Self::Voice,
            _ if starts(["ui:", "ui_"]) => Self::Interface,
            _ if looped => Self::Ambience,
            _ => Self::Effects,
        }
    }
}
/// Name für den Mischer, leer = das Gerät des Betriebssystems
pub(super) fn plain(device: &str) -> &str {
    if device == "auto" { "" } else { device }
}
/// Alle Tonausgänge. Dauert ein paar Millisekunden, also nicht mitten im Spiel fragen
pub fn devices() -> Vec<Pick> {
    let all = skald_sound::devices().into_iter().map(|n| Pick::new(&n[..], &n[..]));
    std::iter::once(Pick::auto()).chain(all).collect()
}
/// Alle Mikrofone. Ohne eine Wahl des Spielers bleibt es aus
pub fn microphones() -> Vec<Pick> {
    let all = skald_sound::talk::names().into_iter().map(|n| Pick::new(&n[..], &n[..]));
    [Pick::off(), Pick::auto()].into_iter().chain(all).collect()
}
impl Audio {
    /// Lautstärken des Spielers. `quiet`: das Fenster ist im Hintergrund
    pub fn volumes(&mut self, v: &Volumes, quiet: bool) {
        self.volume(if quiet { 0.0 } else { v.master });
        let all = [
            (Bus::Effects, v.effects),
            (Bus::Ambience, v.ambience),
            (Bus::Music, v.music),
            (Bus::Voice, v.voice),
            (Bus::Interface, v.interface),
        ];
        all.into_iter().for_each(|(b, v)| self.blend.own(b.name(), v));
    }
    /// Auf einem anderen Gerät weiterklingen
    pub fn switch(&mut self, name: &str) -> Result<()> {
        self.board.set_device(plain(name));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Bus::{self, *};
    #[test]
    fn sounds_find_their_bus() {
        let all = [
            (("music:cave", "cave", true), Music),
            (("wind", "wind_gorge", true), Ambience),
            (("", "step_snow", false), Effects),
            (("", "voice_eldr_1", false), Voice),
            (("ui:hum", "hum", true), Interface),
        ];
        assert!(all.iter().all(|((k, n, l), b)| Bus::of(k, n, *l) == *b));
    }
}
