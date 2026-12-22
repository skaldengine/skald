use crate::Gpu;
use anyhow::{Context, Result, anyhow, ensure};
use ash::vk;
use rayon::prelude::*;
use std::{
    collections::{BTreeSet, HashMap},
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Blend {
    Off,
    /// Farbe ist bereits mit Alpha multipliziert.
    Premul,
    Add,
}

#[derive(Clone, Debug)]
pub enum Kind {
    Compute,
    Graphics {
        colors: Vec<vk::Format>,
        blend: Blend,
        depth: Option<vk::Format>,
        depth_write: bool,
        depth_test: vk::CompareOp,
        cull: vk::CullModeFlags,
    },
}

#[derive(Clone, Debug)]
pub struct PipeDesc {
    pub name: &'static str,
    pub file: &'static str,
    /// (Einstiegspunkt, Stufe)
    pub entries: Vec<(&'static str, vk::ShaderStageFlags)>,
    pub kind: Kind,
}
impl PipeDesc {
    pub fn compute(file: &'static str, entry: &'static str) -> Self {
        Self { name: entry, file, entries: vec![(entry, vk::ShaderStageFlags::COMPUTE)], kind: Kind::Compute }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Pipe(usize);

/// Alle Pipelines der Engine. Werden beim Start komplett gebaut, damit im Spiel nichts ruckelt,
/// und im Dev-Modus bei Shader-Änderungen einzeln ersetzt.
pub struct Pipelines {
    gpu: Arc<Gpu>,
    dir: PathBuf,
    cache: PathBuf,
    slangc: PathBuf,
    descs: Vec<PipeDesc>,
    raw: Vec<(u64, vk::Pipeline)>,
    vk_cache: vk::PipelineCache,
}

impl Pipelines {
    pub fn new(gpu: &Arc<Gpu>, dir: &Path, cache: &Path, slangc: &Path) -> Result<Self> {
        std::fs::create_dir_all(cache)?;
        let blob = std::fs::read(cache.join("pipelines.bin")).unwrap_or_default();
        let vk_cache = unsafe {
            gpu.dev.create_pipeline_cache(&vk::PipelineCacheCreateInfo::default().initial_data(&blob), None)?
        };
        Ok(Self {
            gpu: gpu.clone(),
            dir: dir.into(),
            cache: cache.into(),
            slangc: slangc.into(),
            descs: vec![],
            raw: vec![],
            vk_cache,
        })
    }
    pub fn add(&mut self, d: PipeDesc) -> Pipe {
        self.descs.push(d);
        self.raw.push((0, vk::Pipeline::null()));
        Pipe(self.descs.len() - 1)
    }
    pub fn compute(&mut self, file: &'static str, entry: &'static str) -> Pipe {
        self.add(PipeDesc::compute(file, entry))
    }
    pub fn count(&self) -> usize {
        self.descs.len()
    }
    pub fn get(&self, p: Pipe) -> vk::Pipeline {
        self.raw[p.0].1
    }

    /// Baut alles Neue oder Geänderte. Bei Fehlern bleibt der letzte funktionierende Stand aktiv.
    pub fn refresh(&mut self) -> Result<Vec<&'static str>> {
        let mut hashes = HashMap::new();
        for d in &self.descs {
            if !hashes.contains_key(d.file) {
                hashes.insert(d.file, self.source_hash(d.file)?);
            }
        }
        let todo: Vec<(usize, u64)> = self
            .descs
            .iter()
            .enumerate()
            .filter_map(|(i, d)| (self.raw[i].0 != hashes[d.file]).then_some((i, hashes[d.file])))
            .collect();
        let this = &*self;
        crate::LOAD.begin(1, todo.len());
        let done: Vec<_> = todo
            .par_iter()
            .map(|&(i, h)| {
                let p = this.build(&this.descs[i], h);
                crate::LOAD.step();
                (i, h, p)
            })
            .collect();
        let mut errs = BTreeSet::new();
        let mut names = vec![];
        for (i, h, r) in done {
            match r {
                Ok(p) => {
                    if self.raw[i].1 != vk::Pipeline::null() {
                        self.gpu.destroy_pipeline(self.raw[i].1);
                    }
                    self.raw[i] = (h, p);
                    names.push(self.descs[i].name);
                }
                Err(e) => {
                    errs.insert(format!("{e:#}"));
                }
            }
        }
        if !names.is_empty() {
            unsafe {
                if let Ok(b) = self.gpu.dev.get_pipeline_cache_data(self.vk_cache) {
                    let _ = std::fs::write(self.cache.join("pipelines.bin"), b);
                }
            }
        }
        if errs.is_empty() { Ok(names) } else { Err(anyhow!(errs.into_iter().collect::<Vec<_>>().join("\n"))) }
    }

    fn source_hash(&self, file: &str) -> Result<u64> {
        let mut seen = BTreeSet::new();
        let mut stack = vec![file.to_string()];
        let mut h = std::hash::DefaultHasher::new();
        while let Some(f) = stack.pop() {
            if !seen.insert(f.clone()) {
                continue;
            }
            let src = std::fs::read_to_string(self.dir.join(&f)).with_context(|| format!("shader '{f}' is missing"))?;
            src.hash(&mut h);
            for l in src.lines() {
                if let Some(r) = l.trim().strip_prefix("#include \"") {
                    stack.push(r.trim_end_matches('"').to_string());
                }
            }
        }
        Ok(h.finish() | 1)
    }

    fn spv(&self, file: &str, entry: &str, hash: u64) -> PathBuf {
        self.cache.join(format!("{}_{entry}_{hash:016x}.spv", file.trim_end_matches(".slang")))
    }
    /// Übersetzte Shader zum jetzigen Stand, zum Ausliefern.
    pub fn files(&self) -> Result<Vec<PathBuf>> {
        let mut v = BTreeSet::new();
        for d in &self.descs {
            let h = self.source_hash(d.file)?;
            v.extend(d.entries.iter().map(|(e, _)| self.spv(d.file, e, h)));
        }
        Ok(v.into_iter().collect())
    }
    fn spirv(&self, file: &str, entry: &str, stage: vk::ShaderStageFlags, hash: u64) -> Result<Vec<u32>> {
        let out = self.spv(file, entry, hash);
        if !out.exists() {
            let st = match stage {
                vk::ShaderStageFlags::COMPUTE => "compute",
                vk::ShaderStageFlags::MESH_EXT => "mesh",
                vk::ShaderStageFlags::TASK_EXT => "amplification",
                vk::ShaderStageFlags::VERTEX => "vertex",
                _ => "fragment",
            };
            // Zwei Pipelines können denselben Eintrag gleichzeitig übersetzen, jede schreibt in ihre eigene Datei
            static NR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let tmp = out.with_extension(format!(
                "{}-{}.tmp",
                std::process::id(),
                NR.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            let r = Command::new(&self.slangc)
                .arg(self.dir.join(file))
                .args(["-entry", entry, "-stage", st, "-target", "spirv", "-profile", "spirv_1_6", "-O2"])
                .args(["-matrix-layout-column-major", "-fvk-use-scalar-layout", "-fvk-use-entrypoint-name", "-default-image-format-unknown", "-warnings-disable", "39001,41012,39029,30856,41017"])
                .arg("-I")
                .arg(&self.dir)
                .arg("-o")
                .arg(&tmp)
                .output()
                .with_context(|| format!("The shader compiler slangc could not be started ({}).\nSet it up once with scripts/setup.ps1 (Windows) or scripts/setup.sh (Linux). To use your own slangc, set the environment variable SKALD_SLANGC.", self.slangc.display()))?;
            if !r.status.success() {
                return Err(anyhow!(
                    "{file} [{entry}]\n{}{}",
                    String::from_utf8_lossy(&r.stdout),
                    String::from_utf8_lossy(&r.stderr)
                ));
            }
            if let Err(e) = std::fs::rename(&tmp, &out) {
                std::fs::remove_file(&tmp).ok();
                ensure!(out.exists(), "{} could not be written: {e}", out.display());
            }
        }
        Ok(ash::util::read_spv(&mut std::fs::File::open(out)?)?)
    }

    fn build(&self, d: &PipeDesc, hash: u64) -> Result<vk::Pipeline> {
        unsafe {
            let dev = &self.gpu.dev;
            let mut mods = vec![];
            let mut names = vec![];
            for (e, s) in &d.entries {
                let code = self.spirv(d.file, e, *s, hash)?;
                mods.push(dev.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&code), None)?);
                names.push(std::ffi::CString::new(*e)?);
            }
            let stages: Vec<_> = d
                .entries
                .iter()
                .enumerate()
                .map(|(i, (_, s))| {
                    vk::PipelineShaderStageCreateInfo::default().stage(*s).module(mods[i]).name(&names[i])
                })
                .collect();
            let r = match &d.kind {
                Kind::Compute => dev.create_compute_pipelines(
                    self.vk_cache,
                    &[vk::ComputePipelineCreateInfo::default().stage(stages[0]).layout(self.gpu.layout)],
                    None,
                ),
                Kind::Graphics { colors, blend, depth, depth_write, depth_test, cull } => {
                    let mut ri = vk::PipelineRenderingCreateInfo::default()
                        .color_attachment_formats(colors)
                        .depth_attachment_format(depth.unwrap_or(vk::Format::UNDEFINED));
                    let vi = vk::PipelineVertexInputStateCreateInfo::default();
                    let ia = vk::PipelineInputAssemblyStateCreateInfo::default()
                        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
                    let vp = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
                    let rs = vk::PipelineRasterizationStateCreateInfo::default()
                        .cull_mode(*cull)
                        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
                        .line_width(1.0);
                    let mss = vk::PipelineMultisampleStateCreateInfo::default()
                        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
                    let ds = vk::PipelineDepthStencilStateCreateInfo::default()
                        .depth_test_enable(depth.is_some())
                        .depth_write_enable(*depth_write)
                        .depth_compare_op(*depth_test);
                    let mut b = vk::PipelineColorBlendAttachmentState::default()
                        .color_write_mask(vk::ColorComponentFlags::RGBA);
                    if *blend != Blend::Off {
                        b = b
                            .blend_enable(true)
                            .src_color_blend_factor(vk::BlendFactor::ONE)
                            .src_alpha_blend_factor(vk::BlendFactor::ONE)
                            .dst_color_blend_factor(if *blend == Blend::Add {
                                vk::BlendFactor::ONE
                            } else {
                                vk::BlendFactor::ONE_MINUS_SRC_ALPHA
                            })
                            .dst_alpha_blend_factor(if *blend == Blend::Add {
                                vk::BlendFactor::ONE
                            } else {
                                vk::BlendFactor::ONE_MINUS_SRC_ALPHA
                            });
                    }
                    let bs = vec![b; colors.len()];
                    let cb = vk::PipelineColorBlendStateCreateInfo::default().attachments(&bs);
                    let dy = vk::PipelineDynamicStateCreateInfo::default()
                        .dynamic_states(&[vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR]);
                    let ci = vk::GraphicsPipelineCreateInfo::default()
                        .stages(&stages)
                        .vertex_input_state(&vi)
                        .input_assembly_state(&ia)
                        .viewport_state(&vp)
                        .rasterization_state(&rs)
                        .multisample_state(&mss)
                        .depth_stencil_state(&ds)
                        .color_blend_state(&cb)
                        .dynamic_state(&dy)
                        .layout(self.gpu.layout)
                        .push_next(&mut ri);
                    dev.create_graphics_pipelines(self.vk_cache, &[ci], None)
                }
            };
            for m in mods {
                dev.destroy_shader_module(m, None);
            }
            Ok(r.map_err(|(_, e)| anyhow!("{} [{}]: Pipeline {e:?}", d.file, d.name))?[0])
        }
    }
}
