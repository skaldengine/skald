//! Texturen und Textursätze laden, ersetzen und wieder von der Karte nehmen.
use super::Resources;
use anyhow::Result;
use skald_asset::{Format, Texture};
use skald_gpu::{ImageDesc, vk};

/// Ein geladener Textursatz: [Farbe+Höhe, Normale, ORM+Maske] plus Mittelwerte.
#[derive(Clone, Copy, Debug)]
pub struct TexSet {
    pub ids: [u32; 3],
    pub mean: [f32; 3],
    pub mean_rough: f32,
    pub mean_metal: f32,
}

impl Resources {
    pub fn texture(&mut self, name: &str, t: &Texture) -> Result<u32> {
        let mut d =
            ImageDesc::d3(name, vk_format(t.format), t.size[0], t.size[1], t.size[2]).mips(t.offsets.len() as u32);
        d.usage &= !vk::ImageUsageFlags::TRANSFER_SRC;
        let img = self.gpu.image(&d)?;
        self.gpu.fill_image(&img, &t.data, &t.offsets)?;
        let id = img.tex;
        self.images.push(img);
        Ok(id)
    }
    /// Bilder mit aufeinanderfolgenden Nummern, Rückgabe: die erste.
    pub fn sequence(&mut self, name: &str, t: impl ExactSizeIterator<Item = Texture>) -> Result<u32> {
        let first = self.gpu.reserve_images(t.len() as u32);
        for (i, t) in t.enumerate() {
            self.texture(name, &t)?;
            self.gpu.fixed_image(self.images.last().unwrap(), first + i as u32);
        }
        Ok(first)
    }
    /// Textursatz laden oder im Dev-Modus ersetzen.
    pub fn set(&mut self, name: &str, t: &[Texture; 3]) -> Result<()> {
        let mut ids = [0; 3];
        for (i, k) in t.iter().enumerate() {
            ids[i] = self.texture(&format!("{name}[{i}]"), k)?;
        }
        let new = TexSet {
            ids,
            mean: [t[0].mean[0], t[0].mean[1], t[0].mean[2]],
            mean_rough: t[2].mean[1],
            mean_metal: t[2].mean[2],
        };
        if let Some(old) = self.sets.insert(name.into(), new) {
            self.drop_images(old.ids);
        }
        Ok(())
    }
    /// Textursatz von der Karte nehmen. Materialien, die ihn nennen, zeigen bis zum nächsten Laden einen anderen.
    pub fn drop_set(&mut self, name: &str) {
        if let Some(s) = self.sets.remove(name) {
            self.drop_images(s.ids);
        }
        self.dirty = true;
    }
    fn drop_images(&mut self, ids: [u32; 3]) {
        for id in ids {
            if let Some(i) = self.images.iter().position(|i| i.tex == id) {
                let img = self.images.swap_remove(i);
                self.gpu.destroy_image(img);
            }
        }
    }
}

fn vk_format(f: Format) -> vk::Format {
    match f {
        Format::Bc7Srgb => vk::Format::BC7_SRGB_BLOCK,
        Format::Bc7 => vk::Format::BC7_UNORM_BLOCK,
        Format::Bc5 => vk::Format::BC5_UNORM_BLOCK,
        Format::Bc4 => vk::Format::BC4_UNORM_BLOCK,
        Format::Rgba16f => vk::Format::R16G16B16A16_SFLOAT,
        Format::R8 => vk::Format::R8_UNORM,
        Format::Rg8 => vk::Format::R8G8_UNORM,
        Format::Bc6h => vk::Format::BC6H_UFLOAT_BLOCK,
    }
}
