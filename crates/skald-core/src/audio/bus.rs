//! Spuren, deren Lautstärke der Spieler einzeln wählt, und das Gerät, auf dem alles klingt.
use super::{Audio, Out, db, tween};
use crate::settings::{Pick, Volumes};
use anyhow::{Result, anyhow};
use kira::{
    AudioManager, AudioManagerSettings,
    backend::{
        Backend,
        cpal::{
            CpalBackendSettings,
            cpal::{
                self,
                traits::{DeviceTrait, HostTrait},
            },
        },
    },
    effect::{
        filter::{FilterBuilder, FilterHandle},
        reverb::ReverbBuilder,
    },
    track::{SendTrackBuilder, TrackBuilder, TrackHandle},
};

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
pub(super) struct Buses {
    pub all: [TrackHandle; 5],
    /// Dämpfung von allem, was im Raum klingt
    pub filters: [FilterHandle; 2],
}
/// Geräusche und Umgebung mit Hall und Filter, Musik, Stimmen und Menü ohne beides
pub(super) fn tracks<B: Backend>(m: &mut AudioManager<B>) -> Result<Buses> {
    let hall = m.add_send_track(
        SendTrackBuilder::new().with_effect(ReverbBuilder::new().feedback(0.78).damping(0.55).mix(kira::Mix::WET)),
    )?;
    let mut room = |n: usize| -> Result<_> {
        let mut t = TrackBuilder::new().with_send(&hall, db(0.16)).sound_capacity(n);
        let f = t.add_effect(FilterBuilder::new().cutoff(20000.0));
        Ok((m.add_sub_track(t)?, f))
    };
    let ((fx, a), (around, b)) = (room(96)?, room(64)?);
    let mut dry = |n: usize| m.add_sub_track(TrackBuilder::new().sound_capacity(n));
    Ok(Buses { all: [fx, around, dry(16)?, dry(16)?, dry(16)?], filters: [a, b] })
}
/// Ausgabe auf ein Gerät, "auto" oder unbekannt = das des Betriebssystems
pub(super) fn device(name: &str) -> Result<AudioManager> {
    let backend_settings = CpalBackendSettings { device: find(name), config: None };
    AudioManager::new(AudioManagerSettings { backend_settings, ..Default::default() }).map_err(|e| anyhow!("{e}"))
}
fn list() -> Vec<(String, cpal::Device)> {
    let all = cpal::default_host().output_devices().map(|d| d.collect::<Vec<_>>()).unwrap_or_default();
    all.into_iter().filter_map(|d| Some((d.description().ok()?.name().to_string(), d))).collect()
}
fn find(name: &str) -> Option<cpal::Device> {
    if matches!(name, "" | "auto") {
        return None;
    }
    let d = list().into_iter().find(|d| d.0 == name).map(|d| d.1);
    if d.is_none() {
        log::warn!("The sound output '{name}' is not connected, using the default one");
    }
    d
}
/// Alle Tonausgänge. Dauert ein paar Millisekunden, also nicht mitten im Spiel fragen
pub fn devices() -> Vec<Pick> {
    let mut v = vec![Pick::auto()];
    for (n, _) in list() {
        if !v.iter().any(|p| p.value == n) {
            v.push(Pick::new(&n[..], &n[..]));
        }
    }
    v
}
impl Audio {
    /// Lautstärken des Spielers. `quiet`: das Fenster ist im Hintergrund
    pub fn volumes(&mut self, v: &Volumes, quiet: bool) {
        self.volume(if quiet { 0.0 } else { v.master });
        let all = [v.effects, v.ambience, v.music, v.voice, v.interface];
        for (t, v) in self.buses.all.iter_mut().zip(all) {
            t.set_volume(db(v), tween(0.05));
        }
    }
    /// Auf einem anderen Gerät weiterklingen
    pub fn switch(&mut self, name: &str) -> Result<()> {
        let mut m = device(name)?;
        self.buses = tracks(&mut m)?;
        self.out = Out::Device(m);
        self.muffled = false;
        self.restart_loops();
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
