//! Dasselbe wie `mod.rs` für ein Programm ohne das Merkmal `device`, etwa einen Server: Es gibt nie ein Ausgabegerät.
use crate::mixer::{Mixer, Report, Speakers};
use anyhow::{Result, bail};
use std::{
    convert::Infallible,
    sync::{Arc, Mutex},
};

pub struct Device(Infallible);

impl Device {
    pub fn open(_: Arc<Mutex<Mixer>>, _: Arc<Mutex<Report>>, _: Option<Speakers>, _: String) -> Result<Self> {
        bail!("this program was built without sound devices")
    }
    pub fn name(&self) -> String {
        match self.0 {}
    }
    pub fn now(&self) -> Speakers {
        match self.0 {}
    }
    pub fn move_to(&self, _: &str) {
        match self.0 {}
    }
    pub fn want(&self, _: Option<Speakers>) {
        match self.0 {}
    }
}
pub fn names() -> Vec<String> {
    vec![]
}
