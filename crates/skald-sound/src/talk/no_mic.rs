//! Dasselbe wie `mic.rs` für ein Programm ohne das Merkmal `device`: Es gibt nie ein Mikrofon.
use super::FRAME;
use anyhow::{Result, bail};
use std::convert::Infallible;

pub struct Mic(Infallible);

impl Mic {
    pub fn open(_: &str) -> Result<Self> {
        bail!("this program was built without a microphone")
    }
    pub fn listen(&mut self, _: bool) {
        match self.0 {}
    }
    pub fn is_lost(&self) -> bool {
        match self.0 {}
    }
    pub fn frame(&mut self) -> Option<[f32; FRAME]> {
        match self.0 {}
    }
}
pub fn names() -> Vec<String> {
    vec![]
}
