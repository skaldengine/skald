use super::{
    bare, found,
    make::{Bench, Part},
    ways::{EACH, FIRST, NEW, RESCUES, Shaders, Way},
};
use crate::{Attach, Gpu, ImageDesc, gpu_location_readback, vk};
use anyhow::{Context, Result, bail, ensure};
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
};

const SIDE: u32 = 64;

pub fn run(words: &str, folder: &Path, validate: bool) -> Result<()> {
    let words: Vec<&str> = words.split(' ').collect();
    let nr = |i: usize| words.get(i).and_then(|w| w.parse::<usize>().ok()).unwrap_or(0);
    let gpu = Gpu::new(None, validate, &mut [])?;
    match words[0] {
        "card" => {
            let version = unsafe { gpu.instance.get_physical_device_properties(gpu.phys) }.api_version;
            let (major, minor) = (vk::api_version_major(version), vk::api_version_minor(version));
            let patch = vk::api_version_patch(version);
            println!("card {}, driver {}, Vulkan {major}.{minor}.{patch}", gpu.limits.name, gpu.limits.driver);
            for l in unsafe { gpu.entry.enumerate_instance_layer_properties() }.unwrap_or_default() {
                println!("layer {}", l.layer_name_as_c_str().unwrap_or_default().to_string_lossy());
            }
        }
        "first" => one(&gpu, FIRST[nr(1)], folder)?,
        "old" => one(&gpu, EACH[nr(1)], folder)?,
        "new" => one(&gpu, Way { sorted: true, ..EACH[nr(1)] }, folder)?,
        "all" => every(&gpu, Way { sorted: words[1] == "new", ..FIRST[NEW] }, folder, nr(2))?,
        "rescue" => {
            let all = found::all(folder);
            let f = all.get(nr(2)).context("there is no such shader")?;
            Bench::new(&gpu, RESCUES[nr(1)])?.build(&f.parts, &f.colors)?;
        }
        "threads" => threads(&gpu, folder)?,
        "picture" => picture(&gpu, folder)?,
        _ => {}
    }
    for m in gpu.messages.0.lock().iter() {
        println!("said {}", m.replace('\n', " "));
    }
    Ok(())
}
fn one(gpu: &Gpu, way: Way, folder: &Path) -> Result<()> {
    use vk::ShaderStageFlags as S;
    let bare = |stage| Part { stage, code: bare::shader(stage), entry: c"main".into() };
    let ours = |name| found::part(name, folder).context("the shaders of the editor are not beside this program");
    let parts = match way.shaders {
        Shaders::Editor => vec![ours("editor_ui_vs")?, ours("editor_ui_fs")?],
        Shaders::Bare => vec![bare(S::VERTEX), bare(S::FRAGMENT)],
        Shaders::OnlyCorners => vec![ours("editor_ui_vs")?, bare(S::FRAGMENT)],
        Shaders::OnlyColors => vec![bare(S::VERTEX), ours("editor_ui_fs")?],
        Shaders::NothingAhead => vec![ours("editor_pass_vs")?, bare(S::FRAGMENT)],
        Shaders::Compute => vec![bare(S::COMPUTE)],
    };
    Bench::new(gpu, way)?.build(&parts, &[way.format])?;
    Ok(())
}
fn every(gpu: &Gpu, way: Way, folder: &Path, from: usize) -> Result<()> {
    let bench = Bench::new(gpu, way)?;
    for (i, f) in found::all(folder).iter().enumerate().skip(from) {
        println!("begin {i} {}", f.name);
        let t = Instant::now();
        match bench.build(&f.parts, &f.colors) {
            Ok(_) => println!("end {i} {:.3}", t.elapsed().as_secs_f32()),
            Err(e) => println!("bad {i} {e:#}"),
        }
    }
    Ok(())
}
fn threads(gpu: &Gpu, folder: &Path) -> Result<()> {
    let bench = Bench::new(gpu, FIRST[NEW])?;
    let all = found::all(folder);
    let next = AtomicUsize::new(0);
    let hand = || -> Result<()> {
        while let Some(f) = all.get(next.fetch_add(1, Ordering::Relaxed)) {
            bench.build(&f.parts, &f.colors).with_context(|| f.name.clone())?;
        }
        Ok(())
    };
    std::thread::scope(|s| {
        let hands: Vec<_> = (0..8).map(|_| s.spawn(hand)).collect();
        hands.into_iter().try_for_each(|h| h.join().unwrap_or_else(|_| bail!("a thread broke")))
    })?;
    ensure!(bench.stored()? > 0, "the pipeline cache is empty");
    Ok(())
}
fn picture(gpu: &Arc<Gpu>, folder: &Path) -> Result<()> {
    #[repr(C)]
    #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
    struct Corner {
        at: [f32; 2],
        uv: [f32; 2],
        color: u32,
    }
    #[repr(C)]
    #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
    struct Push {
        corners: u64,
        order: u64,
        size: [f32; 2],
        tex: u32,
        pad: u32,
    }
    let format = vk::Format::R8G8B8A8_UNORM;
    let parts = ["editor_ui_vs", "editor_ui_fs"].map(|n| found::part(n, folder));
    let parts: Vec<Part> = parts.into_iter().flatten().collect();
    ensure!(parts.len() == 2, "the shaders of the editor are not beside this program");
    let pipe = Bench::new(gpu, FIRST[NEW])?.build(&parts, &[format])?;
    let white = gpu.image(&ImageDesc::d2("white", format, 1, 1))?;
    gpu.fill_image(&white, &[255; 4], &[0])?;
    let target = gpu.image(&ImageDesc::d2("target", format, SIDE, SIDE).color())?;
    let out = gpu.buffer("out", (SIDE * SIDE * 4) as u64, gpu_location_readback())?;
    let far = SIDE as f32;
    let corners = [[0.0, 0.0], [far, 0.0], [0.0, far]].map(|at| Corner { at, uv: [0.5; 2], color: 0xff00_80ff });
    let cmd = gpu.begin()?;
    cmd.rebind();
    cmd.sampled(&[&white]);
    cmd.render(&[Attach { img: &target, clear: Some([0.0, 0.0, 0.0, 1.0]) }], None, |cmd| {
        let (corners, order) = (cmd.data(&corners), cmd.data(&[0u32, 1, 2]));
        cmd.bind(pipe, &Push { corners, order, size: [far; 2], tex: white.tex, pad: 0 });
        cmd.draw(3, 1);
    });
    cmd.copy_to_buffer(&target, &out);
    gpu.submit(cmd, None)?;
    gpu.wait_submitted()?;
    let at = |x: u32, y: u32| {
        let i = ((y * SIDE + x) * 4) as usize;
        out.read()[i..i + 4].to_vec()
    };
    let (inside, outside) = (at(8, 8), at(60, 60));
    ensure!(
        inside == [255, 128, 0, 255] && outside == [0, 0, 0, 255],
        "the picture is wrong: {inside:?} inside, {outside:?} outside"
    );
    Ok(())
}
