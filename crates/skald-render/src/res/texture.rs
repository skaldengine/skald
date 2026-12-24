//! Texturen und Textursätze laden, ersetzen und wieder von der Karte nehmen.
use super::Resources;
use anyhow::Result;
use skald_asset::{Format, Texture, volume};
use skald_gpu::{Image, ImageDesc, Loader, vk};

/// Ein geladener Textursatz: [Farbe+Höhe, Normale, ORM+Maske] plus Mittelwerte.
#[derive(Clone, Copy, Debug, Default)]
pub struct TexSet {
    pub ids: [u32; 3],
    pub mean: [f32; 3],
    pub mean_rough: f32,
    pub mean_metal: f32,
    /// Kante der feinsten geladenen Stufe und des ganzen Bildes in Punkten
    pub px: u32,
    pub full: u32,
    /// Platz auf der Karte
    pub bytes: u64,
    /// Rauheit, Metall und Verdeckung sind nur halb so breit wie die Farbe, weil der Speicher knapp ist
    pub slim: bool,
}
/// Ein Textursatz, den ein Hintergrund-Thread fertig auf die Karte gebracht hat
pub struct SetImages {
    imgs: [Image; 3],
    set: TexSet,
}
impl SetImages {
    /// `full`: Kante des ganzen Bildes, `t` darf weniger feine Stufen haben
    pub fn ready(l: &mut Loader, name: &str, t: &[Texture; 3], full: u32) -> Result<Self> {
        let mut one = |i: usize| l.image(&desc(&format!("{name}[{i}]"), &t[i]), &t[i].data, &t[i].offsets);
        let imgs = [one(0)?, one(1)?, one(2)?];
        let set = TexSet::new([0, 1, 2].map(|i: usize| imgs[i].tex), t, full);
        Ok(Self { imgs, set })
    }
}
impl TexSet {
    fn new(ids: [u32; 3], t: &[Texture; 3], full: u32) -> Self {
        Self {
            ids,
            mean: [t[0].mean[0], t[0].mean[1], t[0].mean[2]],
            mean_rough: t[2].mean[1],
            mean_metal: t[2].mean[2],
            px: t[0].size[0].max(t[0].size[1]),
            full,
            bytes: t.iter().map(|t| t.data.len() as u64).sum(),
            slim: t[2].size[0] < t[0].size[0],
        }
    }
}
fn desc<'a>(name: &'a str, t: &Texture) -> ImageDesc<'a> {
    let mut d = ImageDesc::d3(name, vk_format(t.format), t.size[0], t.size[1], t.size[2]).mips(t.offsets.len() as u32);
    d.usage &= !vk::ImageUsageFlags::TRANSFER_SRC;
    d
}

impl Resources {
    pub fn texture(&mut self, name: &str, t: &Texture) -> Result<u32> {
        let img = self.gpu.image(&desc(name, t))?;
        self.gpu.fill_image(&img, &t.data, &t.offsets)?;
        let id = img.tex;
        self.images.push(img);
        Ok(id)
    }
    /// Bilder mit aufeinanderfolgenden Nummern, Rückgabe: die erste.
    pub fn sequence(&mut self, name: &str, t: impl ExactSizeIterator<Item = Texture>) -> Result<u32> {
        let first = self.gpu.reserve_images(t.len() as u32)?;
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
        self.enter(name, TexSet::new(ids, t, t[0].size[0].max(t[0].size[1])))
    }
    /// Ein Satz aus einzelnen Bildpunkten, an dem nur die Werte des Materials etwas ändern
    pub(super) fn smooth_set(&mut self) -> Result<TexSet> {
        // Halbe Genauigkeit: 0x3c00 ist 1, 0x3800 ist 0,5
        const ONE: u16 = 0x3c00;
        const HALF: u16 = 0x3800;
        let one = |v: [u16; 4], mean: [f32; 4]| Texture {
            mean,
            ..volume([1; 3], Format::Rgba16f, v.iter().flat_map(|v| v.to_le_bytes()).collect())
        };
        let t = [
            one([ONE, ONE, ONE, HALF], [1.0, 1.0, 1.0, 0.5]),
            one([HALF, HALF, ONE, ONE], [0.5, 0.5, 1.0, 1.0]),
            one([ONE; 4], [1.0; 4]),
        ];
        let mut ids = [0; 3];
        for (id, t) in ids.iter_mut().zip(&t) {
            *id = self.texture("smooth", t)?;
        }
        Ok(TexSet::new(ids, &t, 1))
    }
    /// Fertigen Textursatz einsetzen, der alte gleichen Namens geht.
    pub fn put_set(&mut self, name: &str, s: SetImages) -> Result<()> {
        self.images.extend(s.imgs);
        self.enter(name, s.set)
    }
    fn enter(&mut self, name: &str, new: TexSet) -> Result<()> {
        let old = self.sets.insert(name.into(), new);
        self.relink(name)?;
        if let Some(old) = old {
            self.drop_images(old.ids);
        }
        Ok(())
    }
    /// Textursatz von der Karte nehmen. Materialien, die ihn nennen, zeigen bis zum nächsten Laden einen anderen.
    pub fn drop_set(&mut self, name: &str) {
        if let Some(s) = self.sets.remove(name) {
            self.drop_images(s.ids);
        }
    }
    /// Einzelne Textur von der Karte nehmen
    pub fn drop_texture(&mut self, id: u32) {
        self.drop_images([id; 3]);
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
