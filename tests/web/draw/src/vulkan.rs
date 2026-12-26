use crate::engine::Img;
use anyhow::{Context, Result};
use skald_asset::Format;
use skald_gpu::{Gpu, ShaderPaths, vk};
use skald_render::{Libraries, Renderer};
use std::path::Path;
use web_draw::tape::Tape;

pub fn draw(home: &Path, tape: &Path, to: &Path, pictures: &[usize]) -> Result<()> {
    let mut libs = Libraries::find(home);
    let gpu = Gpu::new(None, false, &mut libs.guests())?;
    libs.keep();
    println!("{} through Vulkan", gpu.limits.name);
    let spirv = home.join("cache/web/spirv");
    let mut r = Renderer::new(
        &gpu,
        ShaderPaths {
            own: Default::default(),
            src: home.join("shaders"),
            ready: home.join("spirv"),
            driver: spirv.join("pipelines.bin"),
            spirv,
            slangc: home.join("tools/slang/bin/slangc"),
        },
    )?;
    let tape = Tape::read(std::fs::read(tape)?)?;
    let ([w, h], px) = &tape.font;
    let font = skald_asset::Texture {
        version: 0,
        format: Format::R8,
        size: [*w, *h, 1],
        offsets: vec![0],
        mean: [0.0; 4],
        data: px.clone(),
    };
    r.font = r.res.texture("font", &font)?;
    r.res.commit()?;
    for &n in pictures {
        let view = tape.view(n)?;
        r.render(&view, tape.out, None)?;
        gpu.wait_submitted()?;
        let picture = r.picture().context("nothing was drawn")?;
        assert_eq!(picture.format, vk::Format::R8G8B8A8_UNORM);
        let (w, h, px) = r.capture()?;
        Img { w, h, px }.save(&to.join(format!("{n}.png")))?;
    }
    gpu.wait_idle();
    Ok(())
}
