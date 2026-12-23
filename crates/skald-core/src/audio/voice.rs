//! Sprachaufnahmen: immer nur eine, von der Platte gestreamt, damit keine Zeile beim Entpacken bremst.
use super::{Audio, bus::Bus, db, tween};
use crate::files;
use kira::{
    Panning,
    sound::{
        FromFileError,
        streaming::{StreamingSoundData, StreamingSoundHandle},
    },
};
use std::{io::Cursor, path::Path};

pub(super) type Voice = StreamingSoundHandle<FromFileError>;

impl Audio {
    pub(super) fn speak(&mut self, file: &Path, vol: f32, pan: f32) {
        self.hush();
        let data = files::read(file).map_err(|e| e.to_string());
        let data = data.and_then(|b| StreamingSoundData::from_cursor(Cursor::new(b)).map_err(|e| e.to_string()));
        match data {
            Ok(d) => {
                self.voice = self.buses.all[Bus::Voice as usize].play(d.volume(db(vol)).panning(Panning(pan))).ok()
            }
            Err(e) => log::warn!("{}: {e}", file.display()),
        }
    }
    pub(super) fn hush(&mut self) {
        if let Some(mut v) = self.voice.take() {
            v.stop(tween(0.12));
        }
    }
}
