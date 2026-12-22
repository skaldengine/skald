//! Tonband: Ausgabe ohne Gerät. Der Film holt sich zu jedem Zeitschritt genau die Töne, die dazugehören.
use anyhow::Result;
use kira::{
    AudioManager, AudioManagerSettings,
    backend::{Backend, Renderer},
};
use std::sync::Mutex;

/// Abtastungen je Sekunde und Kanal
pub const RATE: u32 = 48000;

#[derive(Default)]
pub struct Tape(Option<Mutex<Renderer>>);

impl Backend for Tape {
    type Settings = ();
    type Error = std::convert::Infallible;
    fn setup(_: (), _: usize) -> Result<(Self, u32), Self::Error> {
        Ok((Self::default(), RATE))
    }
    fn start(&mut self, r: Renderer) -> Result<(), Self::Error> {
        self.0 = Some(Mutex::new(r));
        Ok(())
    }
}
pub fn manager() -> Result<AudioManager<Tape>> {
    Ok(AudioManager::<Tape>::new(AudioManagerSettings::default())?)
}
/// Die nächsten `n` Abtastungen, links und rechts im Wechsel
pub fn wind(m: &mut AudioManager<Tape>, n: usize) -> Vec<f32> {
    let mut out = vec![0.0; n * 2];
    if let Some(r) = &mut m.backend_mut().0 {
        let r = r.get_mut().unwrap_or_else(|e| e.into_inner());
        r.on_start_processing();
        r.process(&mut out, 2);
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::audio::Audio;
    #[test]
    fn tape_runs_without_a_device() {
        let mut a = Audio::tape(&[]).unwrap();
        let t = a.record(1.0 / 60.0);
        assert_eq!(t.len(), 1600);
        assert!(t.iter().all(|x| x.abs() < 1e-6));
    }
}
