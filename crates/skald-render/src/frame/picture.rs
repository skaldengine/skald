use anyhow::Result;
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Menus, vk};
use std::ops::Deref;

pub struct Picture {
    drawn: Image,
    made: Option<Image>,
}
impl Deref for Picture {
    type Target = Image;
    fn deref(&self) -> &Image {
        &self.drawn
    }
}
impl Picture {
    pub fn new(gpu: &Gpu, name: &str, format: vk::Format, [w, h]: [u32; 2]) -> Result<Self> {
        let d = || ImageDesc::d2(name, format, w, h);
        if gpu.menus() == Menus::Rich {
            return Ok(Self { drawn: gpu.image(&d().storage().color())?, made: None });
        }
        Ok(Self { drawn: gpu.image(&d().color())?, made: Some(gpu.image(&d().storage())?) })
    }
    pub fn compute(&self) -> &Image {
        self.made.as_ref().unwrap_or(&self.drawn)
    }
    pub fn fetch(&self, cmd: &Cmd) -> &Image {
        if let Some(made) = &self.made {
            cmd.blit(&self.drawn, made);
        }
        self.compute()
    }
    pub fn done(&self, cmd: &Cmd) {
        if let Some(made) = &self.made {
            cmd.blit(made, &self.drawn);
        }
    }
}
