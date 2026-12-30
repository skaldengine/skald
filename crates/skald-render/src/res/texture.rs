use super::{Resources, leaf::Dots};
use anyhow::Result;
use skald_asset::{Format, Texture, volume};
use skald_gpu::{Image, ImageDesc, Loader, vk};

#[derive(Clone, Copy, Debug, Default)]
pub struct TexSet {
    pub ids: [u32; 3],
    pub mean: [f32; 3],
    pub solid: f32,
    pub mean_rough: f32,
    pub mean_metal: f32,
    pub px: u32,
    pub full: u32,
    pub bytes: u64,
    pub slim: bool,
}
pub struct SetImages {
    imgs: [Image; 3],
    set: TexSet,
    dots: Option<Dots>,
}
impl SetImages {
    pub fn ready(l: &mut Loader, name: &str, t: &[Texture; 3], full: u32) -> Result<Self> {
        let mut one = |i: usize| l.image(&desc(&format!("{name}[{i}]"), &t[i]), &t[i].data, &t[i].offsets);
        let imgs = [one(0)?, one(1)?, one(2)?];
        let set = TexSet::new([0, 1, 2].map(|i: usize| imgs[i].tex), t, full);
        Ok(Self { imgs, set, dots: Dots::of(&t[0]) })
    }
}
impl TexSet {
    fn new(ids: [u32; 3], t: &[Texture; 3], full: u32) -> Self {
        Self {
            ids,
            mean: [t[0].mean[0], t[0].mean[1], t[0].mean[2]],
            solid: t[0].mean[3],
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
    pub fn sequence(&mut self, name: &str, t: impl ExactSizeIterator<Item = Texture>) -> Result<u32> {
        let first = self.gpu.reserve_images(t.len() as u32)?;
        for (i, t) in t.enumerate() {
            self.texture(name, &t)?;
            self.gpu.fixed_image(self.images.last().unwrap(), first + i as u32);
        }
        Ok(first)
    }
    pub fn set(&mut self, name: &str, t: &[Texture; 3]) -> Result<()> {
        let mut ids = [0; 3];
        for (i, k) in t.iter().enumerate() {
            ids[i] = self.texture(&format!("{name}[{i}]"), k)?;
        }
        self.enter(name, TexSet::new(ids, t, t[0].size[0].max(t[0].size[1])), Dots::of(&t[0]))
    }
    pub(super) fn smooth_set(&mut self) -> Result<TexSet> {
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
    pub fn put_set(&mut self, name: &str, s: SetImages) -> Result<()> {
        self.images.extend(s.imgs);
        self.enter(name, s.set, s.dots)
    }
    fn enter(&mut self, name: &str, new: TexSet, dots: Option<Dots>) -> Result<()> {
        match dots {
            Some(s) => drop(self.dots.insert(name.into(), s)),
            None => drop(self.dots.remove(name)),
        }
        let old = self.sets.insert(name.into(), new);
        self.relink(name)?;
        if let Some(old) = old {
            self.drop_images(old.ids);
        }
        Ok(())
    }
    pub fn drop_set(&mut self, name: &str) {
        self.dots.remove(name);
        if let Some(s) = self.sets.remove(name) {
            self.drop_images(s.ids);
        }
    }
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
