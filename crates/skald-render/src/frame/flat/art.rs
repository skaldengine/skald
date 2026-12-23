//! Bilder für 2D auf der Karte: kommen, wenn eine Szene sie zeigt, und gehen, wenn lange keine sie braucht.
use super::NONE;
use crate::{Art, Levels};
use anyhow::Result;
use skald_gpu::{Cmd, Image, ImageDesc, vk};
use std::{collections::HashMap, sync::Arc};

struct Here {
    color: Image,
    normal: Option<Image>,
    glow: Option<Image>,
    /// Zuletzt gebraucht in diesem Bild
    used: u64,
}
#[derive(Default)]
pub struct Gallery {
    here: HashMap<u64, Here>,
}
/// So viele Bilder lang bleibt etwas ungenutzt liegen
const KEEP: u64 = 1200;

impl Gallery {
    /// Nummern von Farbe, Normalen und Leuchten je Bild der Liste
    pub fn fetch(&mut self, cmd: &Cmd, list: &[Arc<Art>], n: u64) -> Result<Vec<[u32; 3]>> {
        let mut out = Vec::with_capacity(list.len());
        for a in list {
            if !self.here.contains_key(&a.id) {
                let srgb = vk::Format::R8G8B8A8_SRGB;
                let put = |l: &Levels, f| load(cmd, &a.name, a.size, l, f);
                let color = put(&a.color, srgb)?;
                let normal = a.normal.as_ref().map(|l| put(l, vk::Format::R8G8B8A8_UNORM)).transpose()?;
                let glow = a.glow.as_ref().map(|l| put(l, srgb)).transpose()?;
                self.here.insert(a.id, Here { color, normal, glow, used: n });
            }
            let h = self.here.get_mut(&a.id).unwrap();
            h.used = n;
            let tex = |i: &Option<Image>| i.as_ref().map_or(NONE, |i| i.tex);
            out.push([h.color.tex, tex(&h.normal), tex(&h.glow)]);
        }
        if self.here.len() > list.len() {
            self.sweep(n);
        }
        Ok(out)
    }
    /// Freigeben, was lange keiner brauchte. Auch für Bilder `n`, die gar nichts zeigen
    pub fn sweep(&mut self, n: u64) {
        self.here.retain(|_, h| n < h.used + KEEP);
    }
}
fn load(cmd: &Cmd, name: &str, s: [u32; 2], l: &Levels, f: vk::Format) -> Result<Image> {
    let i = cmd.gpu.image(&ImageDesc::d2(&format!("sprite {name}"), f, s[0], s[1]).mips(l.offsets.len() as u32))?;
    cmd.gpu.fill_image(&i, &l.px, &l.offsets)?;
    cmd.sampled(&[&i]);
    Ok(i)
}
