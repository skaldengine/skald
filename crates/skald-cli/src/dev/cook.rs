//! Modelle und Texturen nebenher aufbereiten, das Spiel läuft so lange weiter.
use super::files::Art;
use anyhow::Result;
use skald_asset::{Model, Texture};
use skald_core::assets::Cooker;
use std::{
    fmt,
    sync::mpsc::{Receiver, Sender, channel},
};

pub enum Cooked {
    Model(String, Result<Box<Model>>),
    Set(String, Result<Box<[Texture; 3]>>),
}
impl fmt::Display for Cooked {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Cooked::Model(n, _) => write!(f, "model {n}"),
            Cooked::Set(n, _) => write!(f, "texture {n}"),
        }
    }
}

pub struct Kitchen {
    tx: Sender<Cooked>,
    rx: Receiver<Cooked>,
    busy: usize,
}
impl Kitchen {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Self { tx, rx, busy: 0 }
    }
    pub fn start(&mut self, art: Art, c: Cooker) {
        self.busy += 1;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let done = match art {
                Art::Model(n) => {
                    let r = c.mesh(&n).map(Box::new);
                    Cooked::Model(n, r)
                }
                Art::Set(n) => {
                    let r = c.set(&n).map(Box::new);
                    Cooked::Set(n, r)
                }
            };
            tx.send(done)
        });
    }
    pub fn is_idle(&self) -> bool {
        self.busy == 0
    }
    /// Alles abholen, was inzwischen fertig ist
    pub fn take(&mut self) -> Vec<Cooked> {
        let done: Vec<Cooked> = self.rx.try_iter().collect();
        self.busy -= done.len();
        done
    }
}
