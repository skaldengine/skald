//! Texturen der Oberfläche: Schriftbild und eigene Bilder von egui, dazu fremde Bilder über ihre Nummer.
use super::FORMAT;
use anyhow::Result;
use egui::{TextureId, TexturesDelta, epaint::ImageData};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc};
use std::collections::HashMap;

/// Das Bild des Spiels, egal in welchem Bild des Renderers es gerade liegt
pub const PICTURE: TextureId = TextureId::User(u64::MAX);

/// Das Bild des Studios, siehe [`crate::preview`]
pub const PREVIEW: TextureId = TextureId::User(u64::MAX - 1);
pub const GAME: TextureId = TextureId::User(u64::MAX - 2);

pub type Pictures<'a> = [Option<&'a Image>; 3];

/// Ein Bild des Renderers in der Oberfläche zeigen, `tex` ist [`Image::tex`]
pub fn bindless(tex: u32) -> TextureId {
    TextureId::User(tex as u64)
}

#[derive(Default)]
pub struct Textures {
    own: HashMap<u64, Image>,
}
impl Textures {
    /// Neues und Geändertes auf die Karte bringen
    pub fn update(&mut self, cmd: &Cmd, d: &TexturesDelta) -> Result<()> {
        for (id, parts) in &d.set {
            let TextureId::Managed(id) = id else { continue };
            for p in parts {
                let ImageData::Color(c) = &p.image;
                let bytes: &[u8] = bytemuck::cast_slice(c.pixels());
                let size = c.resolution().map(|v| v as u32);
                match p.pos {
                    None => {
                        let img = cmd.gpu.image(&ImageDesc::d2("editor texture", FORMAT, size[0], size[1]))?;
                        cmd.gpu.fill_image(&img, bytes, &[0])?;
                        self.own.insert(*id, img).into_iter().for_each(|o| cmd.gpu.destroy_image(o));
                    }
                    Some(at) => {
                        if let Some(img) = self.own.get(id) {
                            cmd.fill_part(img, bytes, at.map(|v| v as u32), size);
                        }
                    }
                }
            }
        }
        for i in self.own.values() {
            cmd.sampled(&[i]);
        }
        Ok(())
    }
    pub fn number(&self, id: TextureId, p: Pictures) -> Option<u32> {
        match id {
            PICTURE => p[0].map(|p| p.tex),
            GAME => p[1].map(|p| p.tex),
            PREVIEW => p[2].map(|p| p.tex),
            TextureId::User(n) => Some(n as u32),
            TextureId::Managed(n) => self.own.get(&n).map(|i| i.tex),
        }
    }
    /// Was dieses Bild noch gebraucht hat, danach nicht mehr
    pub fn free(&mut self, gpu: &Gpu, d: &TexturesDelta) {
        for id in &d.free {
            if let TextureId::Managed(id) = id {
                self.own.remove(id).into_iter().for_each(|i| gpu.destroy_image(i));
            }
        }
    }
    pub fn clear(&mut self, gpu: &Gpu) {
        self.own.drain().for_each(|(_, i)| gpu.destroy_image(i));
    }
}
