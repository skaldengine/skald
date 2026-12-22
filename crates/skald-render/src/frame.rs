//! Ein Bild von Anfang bis Ende: welche Schritte in welcher Reihenfolge laufen.
use crate::{
    gpu_types::*,
    res::Resources,
    water::{self, WaterGpu, WaterSet},
};
use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};
use serde::{Deserialize, Serialize};
use skald_asset::Mesh;
use skald_gpu::*;
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
    sync::Arc,
};

/// Stimmung einer Szene. Steht als Text in der Szenendatei und ist live änderbar.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Env {
    /// Himmelsrichtung und Höhe von Sonne oder Mond in Grad
    pub sun_angle: f32,
    pub sun_height: f32,
    pub sun_color: [f32; 3],
    pub sun_strength: f32,
    /// Scheinbare Größe in Grad: größer = weichere Schatten
    pub sun_size: f32,
    pub moon: bool,
    /// Fotografierter Himmel aus `skies/<name>.hdr`, leer = berechneter Himmel. Er liefert auch das Umgebungslicht
    pub sky_image: String,
    /// Himmelsbild um die Hochachse drehen, in Grad
    pub sky_turn: f32,
    pub zenith: [f32; 3],
    pub horizon: [f32; 3],
    pub sky: f32,
    pub clouds: f32,
    pub aurora: f32,
    pub fog: f32,
    pub fog_height: f32,
    /// So weit reicht der Volumennebel mit Lichtstrahlen, in Metern
    pub fog_far: f32,
    pub snowfall: f32,
    pub wind: f32,
    pub exposure: f32,
    pub saturation: f32,
    /// Härte der Tonkurve, 1 = neutral
    pub contrast: f32,
    pub lift: [f32; 3],
    pub vignette: f32,
    /// Automatischer Schnee auf allen Objekten
    pub snow_cover: f32,
}
impl Default for Env {
    fn default() -> Self {
        Self {
            sun_angle: 215.0,
            sun_height: 24.0,
            sun_color: [0.62, 0.76, 1.0],
            sun_strength: 1.5,
            sun_size: 1.2,
            moon: true,
            sky_image: String::new(),
            sky_turn: 0.0,
            zenith: [0.030, 0.060, 0.135],
            horizon: [0.16, 0.24, 0.36],
            sky: 1.0,
            clouds: 0.45,
            aurora: 1.0,
            fog: 0.010,
            fog_height: 5.0,
            fog_far: 70.0,
            snowfall: 0.5,
            wind: 1.0,
            exposure: 1.6,
            saturation: 1.05,
            contrast: 1.0,
            lift: [0.004, 0.006, 0.012],
            vignette: 0.55,
            snow_cover: 0.6,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub pos: Vec3,
    pub target: Vec3,
    /// Vertikaler Blickwinkel in Grad
    pub fov: f32,
    pub roll: f32,
    /// Schärfeebene in Metern, Blende 0 = alles scharf
    pub focus: f32,
    pub aperture: f32,
    /// Bis zu diesem Abstand wird Unbewegtes in der Bildmitte durchsichtig, 0 = aus
    pub see_through: f32,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            pos: Vec3::new(0.0, 2.0, 5.0),
            target: Vec3::ZERO,
            fov: 50.0,
            roll: 0.0,
            focus: 4.0,
            aperture: 0.0,
            see_through: 0.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Instance {
    pub mesh: u32,
    pub xform: Mat4,
    pub prev: Mat4,
    pub skinned: Option<u32>,
    pub flags: u32,
    pub snow: f32,
    pub glow: f32,
    pub variation: f32,
    pub tint: [f32; 4],
    pub lod_bias: f32,
    pub dissolve: f32,
    /// Im Raytracing sichtbar? Kleinkram kostet dort mehr, als man sieht.
    pub rt: bool,
    /// Figuren: Standort und Größe, für Sichtbarkeit und Detailgrad (die Ecken liegen schon in Weltkoordinaten)
    pub origin: Option<(Vec3, f32)>,
    /// Lange Körper ohne feste Haltung (Drachen, Schlangen): Punkte darauf. Der nächste zur Kamera bestimmt den Detailgrad
    pub body: Vec<Vec3>,
    /// Andere Materialien für dieses eine Ding: Name im Netz → Name in materials.toml
    pub paint: Option<Arc<BTreeMap<String, String>>>,
}
impl Instance {
    fn spot(&self, cam: Vec3) -> Option<(Vec3, f32)> {
        let (p, s) = self.origin?;
        Some((
            self.body
                .iter()
                .copied()
                .min_by(|a, b| a.distance_squared(cam).total_cmp(&b.distance_squared(cam)))
                .unwrap_or(p),
            s,
        ))
    }
    pub fn new(mesh: u32, xform: Mat4) -> Self {
        Self {
            mesh,
            xform,
            prev: xform,
            skinned: None,
            flags: 0,
            snow: 0.0,
            glow: 1.0,
            variation: 0.5,
            tint: [1.0, 1.0, 1.0, 0.0],
            lod_bias: 1.0,
            dissolve: 0.0,
            rt: true,
            origin: None,
            body: vec![],
            paint: None,
        }
    }
}
pub const I_TERRAIN: u32 = 1;
pub const I_WIND: u32 = 4;
/// Hat Material, das der Fragment-Shader ausschneidet / alles daran kann Löcher bekommen. Setzt der Renderer selbst
const I_CUT: u32 = 8;
const I_HOLES: u32 = 16;

/// Alles, was ein Bild braucht. Das Spiel füllt es jeden Frame neu.
#[derive(Default)]
pub struct View {
    pub cam: Camera,
    pub env: Env,
    pub time: f32,
    pub dt: f32,
    pub instances: Vec<Instance>,
    pub lights: Vec<LightGpu>,
    pub particles: Vec<Particle>,
    pub ribbons: Vec<RibbonVert>,
    pub stamps: Vec<Stamp>,
    pub ui: Vec<UiItem>,
    /// Ort und Größe, dann Farbe und Hitze
    pub fires: Vec<[f32; 8]>,
    pub mists: Vec<MistGpu>,
    /// Füße und Flügel, denen Pflanzen nachgeben. Die acht nächsten zählen
    pub treads: Vec<Tread>,
    pub water: Arc<WaterSet>,
    /// Störungen der Wasseroberfläche in diesem Bild: x, z, Radius, Stärke
    pub drops: Vec<[f32; 4]>,
    /// 0 = schwarz, 1 = normal
    pub fade: f32,
    /// Harter Schnitt: Zeitverlauf verwerfen
    pub cut: bool,
    pub debug: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Quality {
    /// Renderauflösung im Verhältnis zur Ausgabe
    pub scale: f32,
    /// false: vorberechnetes Umgebungslicht statt Raytracing für Indirektes und Spiegelungen
    pub gi: bool,
    /// Erlaubter Geometriefehler in Pixeln
    pub lod: f32,
    pub sharpen: f32,
}
impl Default for Quality {
    fn default() -> Self {
        Self { scale: 0.67, gi: true, lod: 2.2, sharpen: 0.55 }
    }
}

const FOG: [u32; 3] = [160, 90, 72];
const SKY: [u32; 2] = [512, 256];
const TRAIL: u32 = 2048;
pub const MAX_INST: u32 = 32768;
const F16: vk::Format = vk::Format::R16G16B16A16_SFLOAT;
const D32: vk::Format = vk::Format::D32_SFLOAT;
const GFMT: [vk::Format; 5] = [
    vk::Format::R8G8B8A8_SRGB,
    vk::Format::R16G16B16A16_UNORM,
    vk::Format::R8G8B8A8_UNORM,
    vk::Format::R16G16_SFLOAT,
    vk::Format::B10G11R11_UFLOAT_PACK32,
];

struct Targets {
    res: [u32; 2],
    out: [u32; 2],
    depth: [Image; 2],
    /// Je Pixel das vorderste Dreieck: Platz in der Clusterliste und Nummer darin
    vis: Image,
    albedo: Image,
    normal: [Image; 2],
    material: Image,
    motion: Image,
    emissive: Image,
    hzb: Image,
    noisy: [Image; 3],
    /// Ping-Pong: diffus, Spiegelung, Sonne
    work: [[Image; 3]; 2],
    hist: [[Image; 3]; 2],
    len: [Image; 2],
    hdr: [Image; 2],
    taa: [Image; 2],
    dof: Image,
    bloom: Vec<Image>,
    bloom_up: Vec<Image>,
    ldr: Image,
    /// Nur in Szenen mit Wasser: Tiefe, Strömung, Normale, Lage im Band, Bild ohne Wasser
    water: Option<[Image; 5]>,
}
/// Wellenfelder, Ringe und die Netze der aktuellen Szene
struct Water {
    set: Arc<WaterSet>,
    h0: Buffer,
    work: Vec<[Image; 2]>,
    maps: Vec<[Image; 2]>,
    rings: [Image; 2],
    ring_corner: Vec2,
    fresh: bool,
    verts: Vec<Option<Buffer>>,
    list: Buffer,
    counts: Vec<u32>,
    map: Image,
    flow: Image,
    falls: Buffer,
    falls_n: u32,
    river: River,
}
/// Strömung um Hindernisse, im selben Fenster wie die Wellenringe
struct River {
    ground: [Image; 2],
    at: usize,
    flow: [Image; 2],
    press: [Image; 2],
    hit: [Image; 2],
    spray: Buffer,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RiverPush {
    f: u64,
    falls: u64,
    spray: u64,
    corner: [f32; 2],
    cell: f32,
    dt: f32,
    shift: [f32; 2],
    falls_n: u32,
    fresh: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    flow_map: u32,
    n: u32,
    pad: [f32; 2],
}
const SPRAY: u32 = 14_000;
const RINGS: u32 = 512;
const RING_SIZE: f32 = 40.0;

macro_rules! pipes { ($($n:ident),*) => { #[derive(Clone, Copy)] struct Pipes { $($n: Pipe),* } } }
pipes!(
    reset,
    cull_inst,
    cull_clust,
    cull_again,
    geo,
    geo_cut,
    resolve,
    hzb,
    skin,
    lighting,
    temporal,
    atrous,
    sky,
    fog_light,
    fog_sum,
    composite,
    flakes,
    parts,
    ribbons,
    trails,
    taa,
    down,
    up,
    meter,
    dof,
    post,
    ui,
    spectrum,
    fft,
    ripples,
    water,
    water_shade,
    ground,
    advect,
    divergence,
    relax,
    project,
    spray_step,
    spray
);

/// Platz und Aufwand einer Figur in diesem Bild
struct Skin {
    at: u64,
    count: u32,
    error: f32,
    near: bool,
    build: bool,
    /// Kann im Bild sein. Sonst sind nur die Ecken für das Raytracing berechnet, zeichnen darf man sie nicht.
    seen: bool,
}

pub struct Renderer {
    pub gpu: Arc<Gpu>,
    pub pipelines: Pipelines,
    p: Pipes,
    pub res: Resources,
    pub quality: Quality,
    t: Option<Targets>,
    fog: [Image; 3],
    sky: Image,
    trail: [Image; 2],
    trail_center: Vec2,
    /// Spuren im Schnee beim nächsten Bild vergessen
    pub trail_fresh: bool,
    pub blue_noise: u32,
    pub font: u32,
    /// Erste Textur-Nummer und Anzahl der Feuer-Volumen
    pub fire_tex: (u32, u32),
    _noise: Image,
    lists: Buffer,
    chunks: Buffer,
    visible: Buffer,
    retry: Buffer,
    expo: Buffer,
    stats: [Buffer; FRAMES],
    tlas: Accel,
    scratch: Buffer,
    blas_scratch: Buffer,
    prev_vp: Mat4,
    prev_inv: Mat4,
    prev_cam: Vec3,
    n: u64,
    pub stats_tris: u32,
    pub stats_clusters: u32,
    reset_next: u32,
    water: Option<Water>,
    /// Geladene Himmelsbilder: Name → Nummer, mittleres Licht
    pub skies: HashMap<String, (u32, [f32; 3])>,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct WaterPush {
    f: u64,
    w: u64,
    h0: u64,
    s: u64,
    id: u32,
    count: u32,
    src: u32,
    dst: u32,
    dir: u32,
    patch: f32,
    corner: [f32; 2],
    shift: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GeoPush {
    f: u64,
    l: u64,
    chunks: u64,
    visible: u64,
    retry: u64,
    work: u64,
    hzb: u32,
    hzb_mips: u32,
    hzb_size: [u32; 2],
    phase: u32,
    work_count: u32,
    vis: u32,
    size: [u32; 2],
    dst: [u32; 5],
}
/// Rahmenadresse plus bis zu 26 Nummern: passt für fast alle Rechenschritte.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Ids {
    f: u64,
    v: [u32; 26],
}
fn ids(f: u64, v: &[u32]) -> Ids {
    let mut a = [0; 26];
    a[..v.len()].copy_from_slice(v);
    Ids { f, v: a }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PostPush {
    f: u64,
    src: u32,
    dst: u32,
    aux: u32,
    depth: u32,
    size: [f32; 2],
    src_size: [f32; 2],
    amount: f32,
    mode: u32,
    expo: u64,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SkinPush {
    src: u64,
    skin: u64,
    bones: u64,
    prev: u64,
    dst: u64,
    off: u64,
    count: u32,
    first: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct TrailPush {
    s: u64,
    count: u32,
    src: u32,
    dst: u32,
    n: u32,
    center: [f32; 2],
    shift: [f32; 2],
    size: f32,
    heal: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PartPush {
    f: u64,
    p: u64,
    depth: u32,
    count: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct UiPush {
    items: u64,
    size: [f32; 2],
    font: u32,
    pad: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct HzbPush {
    src: u32,
    dst: u32,
    size: [u32; 2],
    first: u32,
    src_size: [u32; 2],
}

pub fn rows(m: &Mat4) -> [[f32; 4]; 3] {
    let t = m.transpose();
    [t.x_axis.into(), t.y_axis.into(), t.z_axis.into()]
}
fn halton(mut i: u32, b: u32) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= b as f32;
        r += f * (i % b) as f32;
        i /= b;
    }
    r
}

impl Renderer {
    pub fn new(gpu: &Arc<Gpu>, shaders: &Path, cache: &Path, slangc: &Path) -> Result<Self> {
        let mut pl = Pipelines::new(gpu, shaders, cache, slangc)?;
        use vk::ShaderStageFlags as S;
        let gfx = |name,
                   file,
                   entries: Vec<(&'static str, S)>,
                   colors: Vec<vk::Format>,
                   blend,
                   depth: Option<vk::Format>,
                   cull| PipeDesc {
            name,
            file,
            entries,
            kind: Kind::Graphics {
                colors,
                blend,
                depth,
                depth_write: true,
                depth_test: vk::CompareOp::GREATER_OR_EQUAL,
                cull,
            },
        };
        let p = Pipes {
            reset: pl.compute("geometry.slang", "reset"),
            cull_inst: pl.compute("geometry.slang", "cull_instances"),
            cull_clust: pl.compute("geometry.slang", "cull_clusters"),
            cull_again: pl.compute("geometry.slang", "cull_again"),
            geo: pl.add(gfx(
                "geometry",
                "geometry.slang",
                vec![("ms", S::MESH_EXT), ("fs", S::FRAGMENT)],
                vec![vk::Format::R32_UINT],
                Blend::Off,
                Some(D32),
                vk::CullModeFlags::NONE,
            )),
            geo_cut: pl.add(gfx(
                "geometry cut",
                "geometry.slang",
                vec![("ms_cut", S::MESH_EXT), ("fs_cut", S::FRAGMENT)],
                vec![vk::Format::R32_UINT],
                Blend::Off,
                Some(D32),
                vk::CullModeFlags::NONE,
            )),
            resolve: pl.compute("geometry.slang", "resolve"),
            hzb: pl.compute("hzb.slang", "hzb"),
            skin: pl.compute("skin.slang", "skin"),
            lighting: pl.compute("rt.slang", "lighting"),
            temporal: pl.compute("denoise.slang", "temporal"),
            atrous: pl.compute("denoise.slang", "atrous"),
            sky: pl.compute("composite.slang", "sky"),
            fog_light: pl.compute("composite.slang", "fog_light"),
            fog_sum: pl.compute("composite.slang", "fog_sum"),
            composite: pl.compute("composite.slang", "composite"),
            flakes: pl.add(gfx(
                "flakes",
                "particles.slang",
                vec![("flakes_vs", S::VERTEX), ("fs", S::FRAGMENT)],
                vec![F16],
                Blend::Premul,
                None,
                vk::CullModeFlags::NONE,
            )),
            parts: pl.add(gfx(
                "particles",
                "particles.slang",
                vec![("particles_vs", S::VERTEX), ("fs", S::FRAGMENT)],
                vec![F16],
                Blend::Premul,
                None,
                vk::CullModeFlags::NONE,
            )),
            ribbons: pl.add(gfx(
                "ribbons",
                "particles.slang",
                vec![("ribbons_vs", S::VERTEX), ("ribbons_fs", S::FRAGMENT)],
                vec![F16],
                Blend::Premul,
                None,
                vk::CullModeFlags::NONE,
            )),
            trails: pl.compute("trail.slang", "trails"),
            taa: pl.compute("taa.slang", "taa"),
            down: pl.compute("post.slang", "down"),
            up: pl.compute("post.slang", "up"),
            meter: pl.compute("post.slang", "meter"),
            dof: pl.compute("post.slang", "dof"),
            post: pl.compute("post.slang", "final"),
            spectrum: pl.compute("water.slang", "spectrum"),
            fft: pl.compute("water.slang", "fft"),
            ripples: pl.compute("water.slang", "ripples"),
            ground: pl.compute("river.slang", "ground"),
            advect: pl.compute("river.slang", "advect"),
            divergence: pl.compute("river.slang", "divergence"),
            relax: pl.compute("river.slang", "relax"),
            project: pl.compute("river.slang", "project_flow"),
            spray_step: pl.compute("river.slang", "spray_step"),
            spray: pl.add(gfx(
                "spray",
                "river.slang",
                vec![("spray_vs", S::VERTEX), ("spray_fs", S::FRAGMENT)],
                vec![F16],
                Blend::Premul,
                None,
                vk::CullModeFlags::NONE,
            )),
            water: pl.add(gfx(
                "water",
                "water.slang",
                vec![("water_vs", S::VERTEX), ("water_fs", S::FRAGMENT)],
                vec![F16, F16, vk::Format::R32G32B32A32_SFLOAT],
                Blend::Off,
                Some(D32),
                vk::CullModeFlags::NONE,
            )),
            water_shade: pl.compute("water.slang", "shade_water"),
            ui: pl.add(gfx(
                "ui",
                "ui.slang",
                vec![("vs", S::VERTEX), ("fs", S::FRAGMENT)],
                vec![vk::Format::R8G8B8A8_UNORM],
                Blend::Premul,
                None,
                vk::CullModeFlags::NONE,
            )),
        };
        pl.refresh()?;
        // Zufallswürfel für `vnoise` in common.slang, das ihn als Bild 0 erwartet
        let noise = gpu.image(&ImageDesc::d3("noise", vk::Format::R16_UNORM, 64, 64, 64))?;
        let mut x = 0x2545_f491u32;
        let cells: Vec<u8> = (0..64 * 64 * 64)
            .flat_map(|_| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                ((x >> 8) as u16).to_le_bytes()
            })
            .collect();
        gpu.fill_image(&noise, &cells, &[0])?;
        gpu.fixed_image(&noise, 0);
        let mk3 = |n| gpu.image(&ImageDesc::d3(n, F16, FOG[0], FOG[1], FOG[2]).storage());
        let mkt = |n| gpu.image(&ImageDesc::d2(n, vk::Format::R16G16_SFLOAT, TRAIL, TRAIL).storage());
        let tlas = gpu.tlas(MAX_INST)?;
        gpu.bind_tlas(0, &tlas);
        let mut zero = gpu.buffer_with("expo", &[0f32; 4])?;
        std::mem::swap(&mut zero, &mut gpu.buffer_with("expo", &[0f32; 4])?);
        Ok(Self {
            p,
            res: Resources::new(gpu),
            quality: Default::default(),
            t: None,
            fog: [mk3("fog a")?, mk3("fog b")?, mk3("fog sum")?],
            sky: gpu.image(&ImageDesc::d2("sky", F16, SKY[0], SKY[1]).mips(8).storage())?,
            trail: [mkt("trail a")?, mkt("trail b")?],
            trail_center: Vec2::ZERO,
            trail_fresh: true,
            _noise: noise,
            blue_noise: 0,
            font: 0,
            fire_tex: (0, 0),
            lists: gpu.gpu_buffer("lists", 128)?,
            chunks: gpu.gpu_buffer("chunks", 65536 * 8)?,
            visible: gpu.gpu_buffer("visible", 524288 * 8)?,
            retry: gpu.gpu_buffer("retry", 524288 * 8)?,
            expo: zero,
            stats: [(); FRAMES].map(|_| gpu.buffer("stats", 128, gpu_location_readback()).unwrap()),
            scratch: gpu.gpu_buffer("tlas scratch", tlas.scratch + 256)?,
            blas_scratch: gpu.gpu_buffer("blas scratch", 64 << 20)?,
            tlas,
            prev_vp: Mat4::IDENTITY,
            prev_inv: Mat4::IDENTITY,
            prev_cam: Vec3::ZERO,
            n: 0,
            stats_tris: 0,
            stats_clusters: 0,
            reset_next: 1,
            water: None,
            skies: HashMap::new(),
            pipelines: pl,
            gpu: gpu.clone(),
        })
    }

    fn targets(&mut self, out: [u32; 2], wet: bool) -> Result<()> {
        let s = self.quality.scale.clamp(0.33, 1.0);
        let res = [((out[0] as f32 * s) as u32).next_multiple_of(8), ((out[1] as f32 * s) as u32).next_multiple_of(4)];
        if self.t.as_ref().is_some_and(|t| t.res == res && t.out == out && t.water.is_some() == wet) {
            return Ok(());
        }
        self.gpu.wait_idle();
        let mut keep = None;
        if let Some(t) = self.t.take() {
            let [d0, d1] = t.depth;
            let [n0, n1] = t.normal;
            let mut all = vec![d0, d1, n0, n1, t.vis, t.albedo, t.material, t.motion, t.emissive, t.hzb];
            all.extend(t.noisy);
            all.extend(t.work.into_iter().flatten());
            all.extend(t.hist.into_iter().flatten());
            all.extend(t.len);
            all.extend(t.hdr);
            all.extend(t.water.into_iter().flatten());
            if t.out == out {
                keep = Some((t.taa, t.dof, t.bloom, t.bloom_up, t.ldr));
            } else {
                all.extend([t.dof, t.ldr]);
                all.extend(t.taa);
                all.extend(t.bloom);
                all.extend(t.bloom_up);
            }
            all.into_iter().for_each(|i| self.gpu.destroy_image(i));
        }
        let g = &self.gpu;
        let [w, h] = res;
        let col = |n: &str, i: usize| {
            g.image(&if i == 3 {
                ImageDesc::d2(n, GFMT[i], w, h).color().storage()
            } else {
                ImageDesc::d2(n, GFMT[i], w, h).storage()
            })
        };
        let sto = |n: &str, f| g.image(&ImageDesc::d2(n, f, w, h).storage());
        let trio =
            |n: &str| -> Result<[Image; 3]> { Ok([sto(n, F16)?, sto(n, F16)?, sto(n, vk::Format::R16G16_SFLOAT)?]) };
        let pw = |v: u32| if v.is_power_of_two() { v } else { v.next_power_of_two() / 2 };
        let (hw, hh) = (pw(w), pw(h));
        let mips = hw.max(hh).ilog2() + 1;
        self.reset_next = if keep.is_some() && self.reset_next != 1 { 2 } else { 1 };
        let (taa, dof, bloom, bloom_up, ldr) = match keep {
            Some(k) => k,
            None => {
                let mut bloom = vec![];
                let mut bloom_up = vec![];
                let (mut bw, mut bh) = (out[0] / 2, out[1] / 2);
                for _ in 0..6 {
                    bloom.push(g.image(&ImageDesc::d2("bloom", F16, bw.max(2), bh.max(2)).storage())?);
                    bloom_up.push(g.image(&ImageDesc::d2("bloom up", F16, bw.max(2), bh.max(2)).storage())?);
                    bw /= 2;
                    bh /= 2;
                }
                let full = |n: &str| g.image(&ImageDesc::d2(n, F16, out[0], out[1]).storage());
                (
                    [full("taa")?, full("taa")?],
                    full("dof")?,
                    bloom,
                    bloom_up,
                    g.image(&ImageDesc::d2("ldr", vk::Format::R8G8B8A8_UNORM, out[0], out[1]).storage().color())?,
                )
            }
        };
        self.t = Some(Targets {
            res,
            out,
            depth: [
                g.image(&ImageDesc::d2("depth", D32, w, h).depth())?,
                g.image(&ImageDesc::d2("depth", D32, w, h).depth())?,
            ],
            vis: g.image(&ImageDesc::d2("visibility", vk::Format::R32_UINT, w, h).color())?,
            albedo: col("albedo", 0)?,
            normal: [col("normal", 1)?, col("normal", 1)?],
            material: col("material", 2)?,
            motion: col("motion", 3)?,
            emissive: col("emissive", 4)?,
            hzb: g.image(&ImageDesc::d2("hzb", vk::Format::R32_SFLOAT, hw, hh).mips(mips).storage())?,
            noisy: trio("noisy")?,
            work: [trio("work a")?, trio("work b")?],
            hist: [trio("hist a")?, trio("hist b")?],
            len: [sto("len", vk::Format::R8G8B8A8_UNORM)?, sto("len", vk::Format::R8G8B8A8_UNORM)?],
            hdr: [
                g.image(&ImageDesc::d2("hdr", F16, w, h).storage().color())?,
                g.image(&ImageDesc::d2("hdr", F16, w, h).storage().color())?,
            ],
            taa,
            dof,
            bloom,
            bloom_up,
            ldr,
            water: match wet {
                true => Some([
                    g.image(&ImageDesc::d2("water depth", D32, w, h).depth())?,
                    g.image(&ImageDesc::d2("water flow", F16, w, h).color())?,
                    g.image(&ImageDesc::d2("water normal", F16, w, h).color())?,
                    g.image(&ImageDesc::d2("water uv", vk::Format::R32G32B32A32_SFLOAT, w, h).color())?,
                    g.image(&ImageDesc::d2("dry", F16, w, h).storage())?,
                ]),
                false => None,
            },
        });
        Ok(())
    }

    /// Ganzes Bild rendern. `present` ist das Fensterbild oder `None` ohne Fenster.
    pub fn render(&mut self, v: &View, out: [u32; 2], swap: Option<&Swapchain>) -> Result<bool> {
        self.res.commit()?;
        self.water(&v.water)?;
        self.targets(out, self.water.as_ref().is_some_and(|w| !w.counts.is_empty()))?;
        let mut cmd = self.gpu.begin()?;
        let image = match swap {
            Some(s) => match s.acquire(&cmd)? {
                Some(i) => Some((s, i)),
                None => {
                    self.gpu.submit(cmd, None)?;
                    return Ok(true);
                }
            },
            None => None,
        };
        self.record(&mut cmd, v)?;
        let t = self.t.as_ref().unwrap();
        if let Some((s, i)) = image {
            let img = &s.images[i as usize];
            cmd.discard(img);
            cmd.blit(&t.ldr, img);
            cmd.using(img, Use::Present);
        }
        let r = self.gpu.submit(cmd, image)?;
        self.n += 1;
        Ok(r)
    }

    /// Netze, Wellenfelder und Karte für die Gewässer der Szene. Nur bei Änderungen gibt es etwas zu tun.
    fn water(&mut self, set: &Arc<WaterSet>) -> Result<()> {
        if self.water.as_ref().map_or(set.list.is_empty(), |w| Arc::ptr_eq(&w.set, set)) {
            return Ok(());
        }
        let g = self.gpu.clone();
        let mut old = self.water.take();
        if let Some(w) = &mut old {
            w.verts.drain(..).flatten().for_each(|b| g.destroy_buffer(b));
        }
        let (h0, work, maps, rings, river) = match old {
            Some(w) => {
                g.destroy_buffer(w.list);
                g.destroy_image(w.map);
                g.destroy_image(w.flow);
                g.destroy_buffer(w.falls);
                (w.h0, w.work, w.maps, w.rings, w.river)
            }
            None => {
                let n = water::WAVE_N as u32;
                let two = |name: &str, f, mips: u32| -> Result<Vec<[Image; 2]>> {
                    (0..3)
                        .map(|_| {
                            Ok([
                                g.image(&ImageDesc::d2(name, f, n, n).mips(mips).storage())?,
                                g.image(&ImageDesc::d2(name, f, n, n).mips(mips).storage())?,
                            ])
                        })
                        .collect()
                };
                let ring = || g.image(&ImageDesc::d2("rings", vk::Format::R16G16_SFLOAT, RINGS, RINGS).storage());
                let grid = |name: &str, f, mips: u32| -> Result<[Image; 2]> {
                    Ok([
                        g.image(&ImageDesc::d2(name, f, RINGS, RINGS).mips(mips).storage())?,
                        g.image(&ImageDesc::d2(name, f, RINGS, RINGS).mips(mips).storage())?,
                    ])
                };
                let river = River {
                    ground: grid("river ground", F16, 1)?,
                    at: 0,
                    flow: grid("river flow", F16, 1)?,
                    press: grid("river pressure", vk::Format::R32G32_SFLOAT, 1)?,
                    hit: grid("river impact", vk::Format::R16_SFLOAT, 10)?,
                    spray: g.buffer_with("spray", &vec![0f32; SPRAY as usize * 12])?,
                };
                (
                    g.buffer_with("wave start", &water::spectrum().concat())?,
                    two("wave work", vk::Format::R32G32B32A32_SFLOAT, 1)?,
                    two("waves", F16, 9)?,
                    [ring()?, ring()?],
                    river,
                )
            }
        };
        let mut verts = vec![];
        let mut counts = vec![];
        let mut list = vec![];
        for w in &set.list {
            let b = w.band();
            let buf = if b.is_empty() { None } else { Some(g.buffer_with("river", &b)?) };
            let q = w.gpu(buf.as_ref().map_or(0, |b| b.addr), b.len());
            counts.push((q.cols - 1) * (q.rows - 1) * 6);
            list.push(q);
            verts.push(buf);
        }
        if list.is_empty() {
            list.push(WaterGpu::zeroed());
        }
        let n = set.n.max(1) as u32;
        let level: Vec<f32> = if set.map.is_empty() { vec![water::DRY] } else { set.map.iter().map(|v| v.y).collect() };
        let map = g.image(&ImageDesc::d2("water level", vk::Format::R32_SFLOAT, n, n))?;
        g.fill_image(&map, bytemuck::cast_slice(&level), &[0])?;
        let speed: Vec<[f32; 2]> =
            if set.map.is_empty() { vec![[0.0; 2]] } else { set.map.iter().map(|v| [v.x, v.z]).collect() };
        let flow = g.image(&ImageDesc::d2("water speed", vk::Format::R32G32_SFLOAT, n, n))?;
        g.fill_image(&flow, bytemuck::cast_slice(&speed), &[0])?;
        let mut falls: Vec<_> = set.list.iter().flat_map(|w| w.falls()).collect();
        falls.truncate(12);
        let falls_n = falls.len() as u32;
        falls.resize(falls.len().max(1), water::Fall::zeroed());
        let falls = g.buffer_with("falls", &falls)?;
        self.water = Some(Water {
            flow,
            falls,
            falls_n,
            river,
            set: set.clone(),
            h0,
            work,
            maps,
            rings,
            ring_corner: Vec2::ZERO,
            fresh: true,
            verts,
            list: g.buffer_with("waters", &list)?,
            counts,
            map,
        });
        Ok(())
    }

    fn record(&mut self, cmd: &mut Cmd, v: &View) -> Result<()> {
        let t = self.t.as_ref().context("there are no render targets")?;
        let (cur, old) = ((self.n & 1) as usize, 1 - (self.n & 1) as usize);
        let fi = (self.n % FRAMES as u64) as usize;
        {
            let s: &[u32] = bytemuck::cast_slice(&self.stats[fi].read()[..128]);
            (self.stats_clusters, self.stats_tris) = (s[13] + s[15], s[16]);
        }
        // 1 = alles neu, 2 = nur die Verläufe in Renderauflösung (dynamische Auflösung)
        let reset = if v.cut { 1 } else { self.reset_next };
        self.reset_next = 0;
        let [w, h] = t.res;
        let (rw, rh) = (w as f32, h as f32);
        let c = &v.cam;
        let near = 0.05;
        let phases = ((t.out[0] as f32 / rw).powi(2) * 8.0).ceil() as u32;
        let ji = (self.n as u32 % phases.max(8)) + 1;
        let jit = Vec2::new(halton(ji, 2) - 0.5, halton(ji, 3) - 0.5);
        let up = Mat4::from_axis_angle((c.target - c.pos).normalize_or(Vec3::NEG_Z), c.roll.to_radians())
            .transform_vector3(Vec3::Y);
        let view = Mat4::look_at_rh(c.pos, c.target, up);
        let mut proj = Mat4::perspective_infinite_reverse_rh(c.fov.to_radians(), rw / rh, near);
        proj.y_axis.y *= -1.0;
        let vp_clean = proj * view;
        // Versatz in Pixeln: Bildinhalt wandert um +jit
        let vp = Mat4::from_translation(Vec3::new(jit.x * 2.0 / rw, jit.y * 2.0 / rh, 0.0)) * vp_clean;
        if self.n == 0 || reset == 1 {
            (self.prev_vp, self.prev_cam) = (vp_clean, c.pos);
        }
        let m = vp_clean.transpose();
        let plane = |p: Vec4| (p / p.truncate().length()).to_array();
        let e = &v.env;
        let (sa, sh) = (e.sun_angle.to_radians(), e.sun_height.to_radians());
        let sun = Vec3::new(sa.cos() * sh.cos(), sh.sin(), sa.sin() * sh.cos());
        let sunc = Vec3::from(e.sun_color) * e.sun_strength;
        // Umgebungslicht: Mittel des Himmels, für Partikel, Nebel und letzte Abpraller
        let photo = self.skies.get(&e.sky_image).copied();
        let ambient = (Vec3::from(e.zenith) * 0.55 + Vec3::from(e.horizon) * 0.45) * e.sky
            + Vec3::new(0.02, 0.10, 0.06) * e.aurora * 0.12;
        let ambient = photo.map_or(ambient, |p| Vec3::from(p.1) * e.sky);
        let (zenith, horizon) = photo.map_or((e.zenith, e.horizon), |p| (p.1, p.1));
        let mut mists = v.mists.clone();
        mists.truncate(32);
        let mists_n = mists.len() as u32;
        let mut treads = v.treads.clone();
        treads.sort_by(|a, b| {
            Vec3::from(a.pos).distance_squared(c.pos).total_cmp(&Vec3::from(b.pos).distance_squared(c.pos))
        });
        treads.truncate(8);
        let treads_n = treads.len() as u32;
        if treads.is_empty() {
            treads.push(Tread::zeroed());
        }
        if mists.is_empty() {
            mists.push(MistGpu::zeroed());
        }
        let level = self
            .water
            .as_ref()
            .filter(|w| !w.counts.is_empty())
            .map(|w| (w.map.tex, [w.set.corner.x, w.set.corner.y, 1.0 / (w.set.step * w.set.n as f32), 0.45]));
        let lights: Vec<LightGpu> = if v.lights.is_empty() { vec![LightGpu::zeroed()] } else { v.lights.clone() };
        let lod_px = rh / (2.0 * (c.fov.to_radians() * 0.5).tan());

        let count = v.instances.len().min(MAX_INST as usize);
        let skins = self.place_skinned(
            v,
            count,
            lod_px / self.quality.lod.max(0.1),
            c.pos,
            &[
                plane(m.w_axis + m.x_axis),
                plane(m.w_axis - m.x_axis),
                plane(m.w_axis + m.y_axis),
                plane(m.w_axis - m.y_axis),
            ],
        )?;
        let t = self.t.as_ref().unwrap();
        // Umgefärbte Dinge bekommen eine eigene Materialtabelle, gleiche teilen sie sich
        let mut painted: HashMap<(u32, usize), u64> = HashMap::new();
        let mut table = |i: &Instance| {
            let g = &self.res.meshes[i.mesh as usize];
            let Some(p) = &i.paint else { return g.gpu.materials };
            *painted.entry((i.mesh, Arc::as_ptr(p) as usize)).or_insert_with(|| {
                let ids: Vec<u32> = g
                    .material_names
                    .iter()
                    .map(|n| {
                        self.res
                            .material_ids
                            .get(p.get(n).unwrap_or(n))
                            .or(self.res.material_ids.get(n))
                            .copied()
                            .unwrap_or(0)
                    })
                    .collect();
                cmd.data(&ids)
            })
        };
        let pool = self.res.pool.as_ref().map_or(0, |b| b.addr);
        let inst: Vec<InstanceGpu> = v.instances[..count]
            .iter()
            .map(|i| InstanceGpu {
                m: rows(&i.xform),
                p: rows(&i.prev),
                skinned: i.skinned.map_or(0, |s| pool + skins[&s].at),
                mesh: i.mesh,
                flags: {
                    let m = &self.res.meshes[i.mesh as usize];
                    // Zwischen Kamera und Spielfigur wird Störendes aufgelöst
                    let near = || {
                        i.skinned.is_none()
                            && i.flags & I_TERRAIN == 0
                            && i.xform.transform_point3(Vec3::from_slice(&m.gpu.sphere[..3])).distance(c.pos)
                                - m.gpu.sphere[3] * i.xform.x_axis.truncate().length()
                                < c.see_through.max(6.0)
                    };
                    i.flags
                        | if i.dissolve > 0.0 || c.see_through > 0.0 && near() { I_HOLES } else { 0 }
                        | if m.cut || i.paint.is_some() { I_CUT } else { 0 }
                },
                scale: i.origin.map_or_else(
                    || {
                        i.xform
                            .x_axis
                            .truncate()
                            .length()
                            .max(i.xform.y_axis.truncate().length())
                            .max(i.xform.z_axis.truncate().length())
                    },
                    |o| o.1,
                ),
                snow: i.snow,
                glow: i.glow,
                variation: i.variation,
                tint: i.tint,
                lod_bias: i.lod_bias,
                dissolve: i.dissolve,
                materials: table(i),
                rt_first: i
                    .skinned
                    .map_or(0, |s| if skins[&s].near { 0 } else { self.res.meshes[i.mesh as usize].info.rt_far }),
                lod_error: i.skinned.map_or(0.0, |s| skins[&s].error),
                pad: [0; 2],
                origin: i.spot(c.pos).map_or([0.0; 4], |o| {
                    let p = if !i.body.is_empty() { o.0 - self.res.meshes[i.mesh as usize].center * o.1 } else { o.0 };
                    [p.x, p.y, p.z, o.1]
                }),
            })
            .collect();
        let pick = |n: &str| self.res.sets.get(n).map_or([0; 3], |s| s.ids);
        let (snow, packed, moss) = (pick("snow_fresh"), pick("snow_packed"), pick("moss"));
        let trail_size = 48.0;
        let step = trail_size / TRAIL as f32;
        let want = Vec2::new(c.pos.x, c.pos.z);
        let center = if self.trail_fresh || want.distance(self.trail_center) > trail_size * 0.22 {
            (want / step).round() * step
        } else {
            self.trail_center
        };
        let shift = (center - self.trail_center) / trail_size;
        self.trail_center = center;
        // Fernes zuerst, damit sich Flammen richtig überdecken
        let mut fires = v.fires.clone();
        fires.retain(|f| f[3] > 0.0 && f[7] > 0.0);
        fires.sort_by(|a, b| {
            Vec3::from_slice(&b[..3])
                .distance_squared(c.pos)
                .total_cmp(&Vec3::from_slice(&a[..3]).distance_squared(c.pos))
        });
        let fires_n = fires.len() as u32;
        if fires.is_empty() {
            fires.push([0.0; 8]);
        }
        let frame = FrameGpu {
            instances: cmd.data(&inst),
            meshes: self.res.mesh_buf.as_ref().map_or(0, |b| b.addr),
            materials: self.res.material_buf.as_ref().map_or(0, |b| b.addr),
            lights: cmd.data(&lights),
            vp: vp.to_cols_array(),
            vp_clean: vp_clean.to_cols_array(),
            vp_prev: self.prev_vp.to_cols_array(),
            inv_vp: vp.inverse().to_cols_array(),
            inv_vp_prev: self.prev_inv.to_cols_array(),
            view: view.to_cols_array(),
            frustum: [
                plane(m.w_axis + m.x_axis),
                plane(m.w_axis - m.x_axis),
                plane(m.w_axis + m.y_axis),
                plane(m.w_axis - m.y_axis),
                plane(m.w_axis - Vec4::W * near),
            ],
            cam: c.pos.into(),
            time: v.time,
            cam_prev: self.prev_cam.into(),
            number: self.n as u32,
            res: [rw, rh],
            res_inv: [1.0 / rw, 1.0 / rh],
            out_res: [t.out[0] as f32, t.out[1] as f32],
            jitter: jit.into(),
            sun_dir: sun.into(),
            sun_radius: (e.sun_size * 0.5).to_radians().tan(),
            sun_color: sunc.into(),
            exposure: e.exposure,
            fog_color: e.horizon,
            fog_density: e.fog,
            sky_zenith: zenith,
            sky_intensity: e.sky,
            sky_horizon: horizon,
            aurora: e.aurora,
            fires: cmd.data(&fires),
            fires_n,
            see_through: c.see_through,
            trail_center: center.into(),
            trail_size,
            trail_depth: 1.0,
            near,
            lod_px: lod_px / self.quality.lod.max(0.1),
            wind: e.wind,
            mip_bias: (rw / t.out[0] as f32).log2() - 0.25,
            light_count: v.lights.len() as u32,
            instance_count: count as u32,
            blue_noise: self.blue_noise,
            trail_tex: self.trail[cur].tex,
            snow_base: snow[0],
            snow_norm: snow[1],
            snow_orm: snow[2],
            sky_tex: self.sky.tex,
            fog_tex: self.fog[2].tex,
            fire_first: self.fire_tex.0,
            fire_count: self.fire_tex.1,
            reset,
            fog_height: e.fog_height,
            cloud: e.clouds,
            dt: v.dt.max(1e-4),
            debug: v.debug,
            grade_lift: e.lift,
            saturation: e.saturation,
            contrast: e.contrast,
            sky_img: photo.map_or(u32::MAX, |p| p.0),
            sky_turn: e.sky_turn / 360.0,
            water_map: level.map_or(u32::MAX, |l| l.0),
            water_area: level.map_or([0.0; 4], |l| l.1),
            mists: cmd.data(&mists),
            mists_n,
            fog_far: e.fog_far.max(5.0),
            focus: c.focus,
            aperture: c.aperture,
            vignette: e.vignette,
            fade: v.fade,
            ambient: ambient.into(),
            snowfall: e.snowfall,
            packed_base: packed[0],
            packed_norm: packed[1],
            packed_orm: packed[2],
            moon: e.moon as u32,
            moss_base: moss[0],
            moss_norm: moss[1],
            moss_orm: moss[2],
            falls_n: self.water.as_ref().map_or(0, |w| w.falls_n),
            falls: self.water.as_ref().map_or(0, |w| w.falls.addr),
            treads: cmd.data(&treads),
            treads_n,
            pad_t: 0,
        };
        let f = cmd.data(&[frame]);
        let (pl, p) = (&self.pipelines, self.p);
        let p_skin = p.skin;

        // ---- Schneespuren und Himmel
        cmd.scope("tracks+sky", |cmd| {
            let stamps: Vec<Stamp> = if v.stamps.is_empty() { vec![Stamp::zeroed()] } else { v.stamps.clone() };
            cmd.sampled(&[&self.trail[old]]).storage(&[&self.trail[cur]]);
            let far = if self.trail_fresh { [9.0, 9.0] } else { shift.to_array() };
            let tp = TrailPush {
                s: cmd.data(&stamps),
                count: v.stamps.len() as u32,
                src: self.trail[old].tex,
                dst: self.trail[cur].rw[0],
                n: TRAIL,
                center: center.into(),
                shift: far,
                size: trail_size,
                heal: v.dt * 0.0006 * e.snowfall,
            };
            cmd.dispatch_px(pl.get(p.trails), &tp, TRAIL, TRAIL);
            cmd.storage(&[&self.sky]);
            let mut a = [0u32; 19];
            a[15] = self.sky.rw[0];
            (a[16], a[17]) = (SKY[0], SKY[1]);
            cmd.dispatch_px(pl.get(p.sky), &ids(f, &a), SKY[0], SKY[1]);
            mips(cmd, &self.sky);
            cmd.sampled(&[&self.sky, &self.trail[cur]]);
        });
        self.trail_fresh = false;

        // ---- Figuren verformen, Raytracing-Welt aktualisieren
        cmd.scope("characters+world", |cmd| {
            for (&s, p) in &skins {
                let k = &self.res.skinned[s as usize];
                let m = &self.res.meshes[k.mesh as usize];
                let sp = SkinPush {
                    src: m.gpu.verts,
                    skin: m.skin,
                    bones: cmd.data(&k.bones),
                    prev: cmd.data(&k.prev),
                    dst: pool + p.at,
                    off: 0,
                    count: p.count,
                    first: k.fresh as u32,
                };
                cmd.dispatch(pl.get(p_skin), &sp, [p.count.div_ceil(64), 1, 1]);
            }
            cmd.barrier();
            // Reihum neu bauen, dazwischen nur anpassen
            let dynb: Vec<_> = skins
                .iter()
                .filter(|(_, p)| p.build)
                .map(|(&s, p)| {
                    let k = &self.res.skinned[s as usize];
                    let blas = if p.near { k.near.as_ref().unwrap() } else { &k.far };
                    (
                        blas,
                        self.res.skin_geo(k.mesh, !p.near, p.at),
                        k.fresh || !k.built[p.near as usize] || (self.n as usize + s as usize * 3) % 8 == 0,
                    )
                })
                .collect();
            cmd.build_dynamic(&dynb, &self.blas_scratch);
            cmd.barrier();
            let tl: Vec<TlasInstance> = v.instances[..count]
                .iter()
                .enumerate()
                // Was kaum drei Pixel groß erscheint, wirft auch keinen sichtbaren Schatten
                .filter(|(k, i)| {
                    i.rt && i.dissolve < 0.5
                        && (i.skinned.is_some()
                            || self.res.meshes[i.mesh as usize].gpu.sphere[3] * inst[*k].scale
                                > 0.004 * (i.xform.w_axis.truncate().distance(c.pos) - 4.0))
                })
                .filter_map(|(k, i)| {
                    let blas = match i.skinned {
                        Some(s) => {
                            let k = &self.res.skinned[s as usize];
                            if skins[&s].near { k.near.as_ref()?.addr } else { k.far.addr }
                        }
                        None => self.res.meshes[i.mesh as usize].blas.as_ref()?.addr,
                    };
                    // Das Strahlennetz des Geländes ist gröber als das sichtbare. Um den größten Fehler abgesenkt, ragt es
                    // nirgends heraus und wirft keine falschen Schattenflecken in Mulden.
                    let mut x = i.xform;
                    if i.flags & I_TERRAIN != 0 {
                        x.w_axis.y -= self.res.meshes[i.mesh as usize].info.rt_error;
                    }
                    // Durchbrochene Blätter prüft der Strahl nur in der Nähe genau
                    let far = i.xform.w_axis.truncate().distance(c.pos)
                        - self.res.meshes[i.mesh as usize].gpu.sphere[3] * inst[k].scale
                        > 14.0;
                    // 8: steht dem Wasser im Weg, 16: Figuren
                    let mask = 1 | if i.skinned.is_some() {
                        16
                    } else if i.flags & I_WIND == 0 {
                        8
                    } else {
                        0
                    };
                    Some(TlasInstance::new(bytemuck::cast(rows(&x)), k as u32, mask, blas, far))
                })
                .collect();
            cmd.build_tlas(&self.tlas, &self.scratch, &tl);
            cmd.barrier();
        });
        for (s, p) in skins.iter().filter(|(_, p)| p.build) {
            self.res.skinned[*s as usize].built[p.near as usize] = true;
        }
        for s in &mut self.res.skinned {
            s.prev.clone_from(&s.bones);
            s.fresh = false;
        }

        // ---- Geometrie in zwei Durchgängen mit Verdeckungsprüfung
        let hz = &t.hzb;
        let mut work: Vec<[u32; 2]> = vec![];
        // Von nah nach fern: Was vorne steht, erspart dem Dahinter das teure Schattieren
        let mut order: Vec<(f32, u32)> = v.instances[..count]
            .iter()
            .zip(&inst)
            .enumerate()
            .map(|(k, (i, g))| {
                let s = &self.res.meshes[i.mesh as usize].gpu.sphere;
                (i.xform.transform_point3(Vec3::from_slice(&s[..3])).distance(c.pos) - s[3] * g.scale, k as u32)
            })
            .collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, k) in order {
            let k = k as usize;
            let i = &inst[k];
            if v.instances[k].skinned.is_some_and(|s| !skins.get(&s).is_some_and(|p| p.seen)) {
                continue;
            }
            let g = &self.res.meshes[i.mesh as usize].gpu;
            let s = Vec3::from_slice(&g.sphere[..3]);
            let (mid, r) = if i.skinned != 0 {
                (Vec3::from_slice(&i.origin[..3]) + s * i.origin[3], g.sphere[3] * i.scale * 2.2)
            } else {
                (v.instances[k].xform.transform_point3(s), g.sphere[3] * i.scale)
            };
            if frame.frustum.iter().all(|p| Vec3::from_slice(p).dot(mid) + p[3] >= -r) {
                work.extend((0..g.chunk_count).step_by(32).map(|c| [k as u32, c]));
            }
        }
        let works = work.len() as u32;
        let work = if work.is_empty() { 0 } else { cmd.data(&work) };
        let gp = |phase| GeoPush {
            work,
            work_count: works,
            f,
            l: self.lists.addr,
            chunks: self.chunks.addr,
            visible: self.visible.addr,
            retry: self.retry.addr,
            hzb: hz.tex,
            hzb_mips: hz.mips,
            hzb_size: [hz.w(), hz.h()],
            phase,
            vis: t.vis.tex,
            size: [w, h],
            dst: [t.albedo.rw[0], t.normal[cur].rw[0], t.material.rw[0], t.motion.rw[0], t.emissive.rw[0]],
        };
        let draw = |cmd: &Cmd, again: bool| {
            let clear = (!again).then_some([0.0; 4]);
            cmd.render(&[Attach { img: &t.vis, clear }], Some(Attach { img: &t.depth[cur], clear }), |c| {
                c.bind(pl.get(p.geo), &gp(again as u32));
                c.mesh_tasks_indirect(&self.lists, if again { 36 } else { 24 });
                c.bind(pl.get(p.geo_cut), &gp(2 | again as u32));
                c.mesh_tasks_indirect(&self.lists, if again { 100 } else { 88 });
            });
        };
        cmd.scope("select", |cmd| {
            cmd.sampled(&[hz]);
            cmd.dispatch(pl.get(p.reset), &gp(0), [1, 1, 1]);
            cmd.barrier();
            cmd.dispatch(pl.get(p.cull_inst), &gp(0), [works.min(4096), works.div_ceil(4096).max(1), 1]);
            cmd.barrier();
            cmd.dispatch_indirect(pl.get(p.cull_clust), &gp(0), &self.lists, 0);
            cmd.barrier();
        });
        cmd.scope("geometry", |cmd| draw(cmd, false));
        cmd.scope("recheck", |cmd| {
            pyramid(cmd, pl.get(p.hzb), &t.depth[cur], hz);
            cmd.sampled(&[hz]);
            cmd.dispatch_indirect(pl.get(p.cull_again), &gp(1), &self.lists, 12);
            cmd.barrier();
            draw(cmd, true);
            pyramid(cmd, pl.get(p.hzb), &t.depth[cur], hz);
            cmd.copy_buffer(&self.lists, 0, &self.stats[fi], 0, 128);
        });
        cmd.scope("materials", |cmd| {
            cmd.sampled(&[&t.vis]).storage(&[&t.albedo, &t.normal[cur], &t.material, &t.motion, &t.emissive]);
            cmd.dispatch_px(pl.get(p.resolve), &gp(0), w, h);
        });

        // ---- Licht
        let g = [
            &t.depth[cur],
            &t.albedo,
            &t.normal[cur],
            &t.material,
            &t.motion,
            &t.emissive,
            &t.depth[old],
            &t.normal[old],
            &t.hdr[old],
        ];
        cmd.scope("light (rt)", |cmd| {
            cmd.sampled(&g).storage(&t.noisy.each_ref());
            let q = ids(
                f,
                &[
                    t.depth[cur].tex,
                    t.normal[cur].tex,
                    t.material.tex,
                    t.motion.tex,
                    t.hdr[old].tex,
                    t.depth[old].tex,
                    t.noisy[0].rw[0],
                    t.noisy[1].rw[0],
                    t.noisy[2].rw[0],
                    self.quality.gi as u32,
                ],
            );
            cmd.dispatch_px(pl.get(p.lighting), &q, w, h);
        });
        let dn =
            |input: &[Image; 3], hist: &[Image; 3], len_in: &Image, out: &[Image; 3], len_out: &Image, step: u32| {
                ids(
                    f,
                    &[
                        t.depth[cur].tex,
                        t.normal[cur].tex,
                        t.material.tex,
                        t.motion.tex,
                        t.depth[old].tex,
                        t.normal[old].tex,
                        input[0].tex,
                        input[1].tex,
                        input[2].tex,
                        hist[0].tex,
                        hist[1].tex,
                        hist[2].tex,
                        len_in.tex,
                        out[0].rw[0],
                        out[1].rw[0],
                        out[2].rw[0],
                        len_out.rw[0],
                        step,
                    ],
                )
            };
        cmd.scope("denoise", |cmd| {
            cmd.sampled(&t.noisy.each_ref()).sampled(&t.hist[old].each_ref()).sampled(&[&t.len[old]]);
            cmd.storage(&t.work[0].each_ref()).storage(&[&t.len[cur]]);
            cmd.dispatch_px(
                pl.get(p.temporal),
                &dn(&t.noisy, &t.hist[old], &t.len[old], &t.work[0], &t.len[cur], 0),
                w,
                h,
            );
            cmd.sampled(&[&t.len[cur]]);
            // Erste Glättung wird zum Verlauf für den nächsten Frame
            let order: [(&[Image; 3], &[Image; 3], u32); 4] = [
                (&t.work[0], &t.hist[cur], 1),
                (&t.hist[cur], &t.work[1], 2),
                (&t.work[1], &t.work[0], 4),
                (&t.work[0], &t.work[1], 8),
            ];
            for (a, b, s) in order {
                cmd.sampled(&a.each_ref()).storage(&b.each_ref());
                cmd.dispatch_px(pl.get(p.atrous), &dn(a, a, &t.len[cur], b, &t.len[old], s), w, h);
            }
        });
        let lit = &t.work[1];
        let comp = |out_hdr: u32, hist: u32, out_fog: u32| {
            ids(
                f,
                &[
                    t.depth[cur].tex,
                    t.albedo.tex,
                    t.normal[cur].tex,
                    t.material.tex,
                    t.emissive.tex,
                    lit[0].tex,
                    lit[1].tex,
                    lit[2].tex,
                    self.fog[2].tex,
                    out_hdr,
                    hist,
                    out_fog,
                    FOG[0],
                    FOG[1],
                    FOG[2],
                    self.sky.rw[0],
                    SKY[0],
                    SKY[1],
                ],
            )
        };
        cmd.scope("fog", |cmd| {
            cmd.sampled(&[&self.fog[old]]).storage(&[&self.fog[cur]]);
            cmd.dispatch(
                pl.get(p.fog_light),
                &comp(0, self.fog[old].tex, self.fog[cur].rw[0]),
                FOG.map(|v| v.div_ceil(4)),
            );
            cmd.sampled(&[&self.fog[cur]]).storage(&[&self.fog[2]]);
            cmd.dispatch_px(pl.get(p.fog_sum), &comp(0, self.fog[cur].tex, self.fog[2].rw[0]), FOG[0], FOG[1]);
        });
        cmd.scope("composite", |cmd| {
            cmd.sampled(&lit.each_ref()).sampled(&[&self.fog[2]]).storage(&[&t.hdr[cur]]);
            cmd.dispatch_px(pl.get(p.composite), &comp(t.hdr[cur].rw[0], 0, 0), w, h);
        });
        if let (Some(lake), Some(wt)) = (&mut self.water, &t.water) {
            let base = WaterPush {
                f,
                w: lake.list.addr,
                h0: lake.h0.addr,
                s: 0,
                id: 0,
                count: 0,
                src: 0,
                dst: 0,
                dir: 0,
                patch: 0.0,
                corner: [0.0; 2],
                shift: [0.0; 2],
            };
            cmd.scope("waves", |cmd| {
                let n = water::WAVE_N as u32;
                let all: Vec<&Image> = lake.work.iter().flatten().collect();
                cmd.storage(&all);
                for (c, w) in lake.work.iter().enumerate() {
                    let q = WaterPush {
                        h0: lake.h0.addr + (c * water::WAVE_N * water::WAVE_N * 8) as u64,
                        src: w[0].rw[0],
                        dst: w[1].rw[0],
                        patch: water::PATCH[c],
                        ..base
                    };
                    cmd.dispatch_px(pl.get(p.spectrum), &q, n, n);
                }
                for dir in 0..2 {
                    cmd.barrier();
                    for w in &lake.work {
                        cmd.dispatch(
                            pl.get(p.fft),
                            &WaterPush { src: w[0].rw[0], dst: w[1].rw[0], dir, ..base },
                            [n, 1, 1],
                        );
                    }
                }
                cmd.barrier();
                for (w, m) in lake.work.iter().flatten().zip(lake.maps.iter().flatten()) {
                    cmd.blit(w, m);
                    mips(cmd, m);
                }
                let all: Vec<&Image> = lake.maps.iter().flatten().collect();
                cmd.sampled(&all);
            });
            cmd.scope("river", |cmd| {
                // Wellenringe: Feld wandert in ganzen Zellen mit der Kamera
                let cell = RING_SIZE / RINGS as f32;
                let look = c.pos + (c.target - c.pos).normalize_or(Vec3::NEG_Z) * RING_SIZE * 0.35;
                let corner = ((Vec2::new(look.x, look.z) - RING_SIZE * 0.5) / cell / 8.0).round() * 8.0 * cell;
                let shift =
                    if lake.fresh || v.cut { [1e4; 2] } else { ((corner - lake.ring_corner) / cell).to_array() };
                let fresh = lake.fresh || v.cut || shift[0].abs().max(shift[1].abs()) > RINGS as f32 * 0.5;
                (lake.ring_corner, lake.fresh) = (corner, false);
                // Strömung um Steine und Figuren. Nach einem Schnitt laufen zwei Sekunden vorweg, damit die Wirbel schon da sind
                let (rv, warm) = (&mut lake.river, if fresh { 36 } else { 1 });
                let (g0, g1) = (rv.at, 1 - rv.at);
                rv.at = g1;
                let push = RiverPush {
                    f,
                    falls: lake.falls.addr,
                    spray: rv.spray.addr,
                    corner: corner.into(),
                    cell,
                    dt: if fresh { 0.06 } else { v.dt.clamp(1e-4, 0.05) },
                    shift,
                    falls_n: lake.falls_n,
                    fresh: fresh as u32,
                    a: 0,
                    b: 0,
                    c: 0,
                    d: 0,
                    flow_map: lake.flow.tex,
                    n: SPRAY,
                    pad: [0.0; 2],
                };
                cmd.sampled(&[&rv.ground[g0]]).storage(&[&rv.ground[g1]]);
                cmd.dispatch_px(
                    pl.get(p.ground),
                    &RiverPush { a: rv.ground[g0].tex, b: rv.ground[g1].rw[0], ..push },
                    RINGS,
                    RINGS,
                );
                cmd.sampled(&[&rv.ground[g1]]);
                let ground = rv.ground[g1].tex;
                for k in 0..warm {
                    let push = if k == 0 { push } else { RiverPush { shift: [0.0; 2], fresh: 0, ..push } };
                    cmd.sampled(&[&rv.flow[0], &rv.press[0]]).storage(&[&rv.flow[1]]);
                    cmd.dispatch_px(
                        pl.get(p.advect),
                        &RiverPush { a: ground, b: rv.flow[0].tex, c: rv.press[0].tex, d: rv.flow[1].rw[0], ..push },
                        RINGS,
                        RINGS,
                    );
                    cmd.sampled(&[&rv.flow[1]]).storage(&[&rv.press[1]]);
                    cmd.dispatch_px(
                        pl.get(p.divergence),
                        &RiverPush { a: ground, b: rv.flow[1].tex, c: rv.press[0].tex, d: rv.press[1].rw[0], ..push },
                        RINGS,
                        RINGS,
                    );
                    for i in 0..if fresh { 25 } else { 17 } {
                        let (x, y) = (&rv.press[1 - (i & 1)], &rv.press[i & 1]);
                        cmd.sampled(&[x]).storage(&[y]);
                        cmd.dispatch_px(
                            pl.get(p.relax),
                            &RiverPush { a: ground, c: x.tex, d: y.rw[0], ..push },
                            RINGS,
                            RINGS,
                        );
                    }
                    cmd.sampled(&[&rv.press[0]]).storage(&[&rv.flow[0], &rv.hit[0]]);
                    cmd.dispatch_px(
                        pl.get(p.project),
                        &RiverPush {
                            a: ground,
                            b: rv.flow[1].tex,
                            c: rv.press[0].tex,
                            d: rv.flow[0].rw[0],
                            pad: [rv.hit[0].rw[0] as f32, 0.0],
                            ..push
                        },
                        RINGS,
                        RINGS,
                    );
                    if k == 0 || k + 1 == warm || k % 8 == 0 {
                        cmd.blit(&rv.hit[0], &rv.hit[1]);
                        mips(cmd, &rv.hit[1]);
                        cmd.sampled(&[&rv.hit[1]]);
                    }
                    cmd.barrier();
                    cmd.dispatch(
                        pl.get(p.spray_step),
                        &RiverPush { a: rv.hit[1].tex, c: ground, pad: [0.0, k as f32], ..push },
                        [SPRAY.div_ceil(64), 1, 1],
                    );
                    cmd.barrier();
                }
                cmd.sampled(&[&rv.flow[0]]);
                let drops = if v.drops.is_empty() { vec![[0.0; 4]] } else { v.drops.clone() };
                cmd.sampled(&[&lake.rings[old]]).storage(&[&lake.rings[cur]]);
                cmd.dispatch_px(
                    pl.get(p.ripples),
                    &WaterPush {
                        w: cmd.data(&drops),
                        count: v.drops.len() as u32,
                        src: lake.rings[old].tex,
                        dst: lake.rings[cur].rw[0],
                        patch: cell,
                        corner: corner.into(),
                        shift,
                        id: rv.flow[0].tex,
                        dir: ground,
                        ..base
                    },
                    RINGS,
                    RINGS,
                );
                cmd.sampled(&[&lake.rings[cur]]);
            });
            cmd.scope("water", |cmd| {
                let [wd, wf, wn, wu, dry] = wt;
                let ids = |k: usize| [0, 1, 2].map(|c: usize| lake.maps[c][k].tex);
                let under = lake.set.at(c.pos.x, c.pos.z).is_some_and(|l| c.pos.y < l.y) as u32 as f32;
                let set = WaterSetGpu {
                    depth: t.depth[cur].tex,
                    normal: t.normal[cur].tex,
                    sun: lit[2].tex,
                    hdr_in: dry.tex,
                    hdr_out: t.hdr[cur].rw[0],
                    motion_out: t.motion.rw[0],
                    fog: self.fog[2].tex,
                    wdepth: wd.tex,
                    wflow: wf.tex,
                    wnormal: wn.tex,
                    wuv: wu.tex,
                    prev_hdr: t.hdr[old].tex,
                    prev_depth: t.depth[old].tex,
                    wave_a: ids(0),
                    wave_b: ids(1),
                    ripple: lake.rings[cur].tex,
                    ripple_pos: (lake.ring_corner + RING_SIZE * 0.5).into(),
                    ripple_size: RING_SIZE,
                    under,
                    river: lake.river.flow[0].tex,
                    ground: lake.river.ground[lake.river.at].tex,
                    falls: lake.falls.addr,
                    falls_n: lake.falls_n,
                    pad: 0,
                };
                let base = WaterPush { s: cmd.data(&[set]), ..base };
                cmd.sampled(&[&t.depth[cur]]);
                let zero = Some([0.0; 4]);
                cmd.render(
                    &[
                        Attach { img: wf, clear: zero },
                        Attach { img: wn, clear: zero },
                        Attach { img: wu, clear: zero },
                    ],
                    Some(Attach { img: wd, clear: zero }),
                    |cmd| {
                        for (k, n) in lake.counts.iter().enumerate() {
                            cmd.bind(pl.get(p.water), &WaterPush { id: k as u32, ..base });
                            cmd.draw(*n, 1);
                        }
                    },
                );
                cmd.blit(&t.hdr[cur], dry);
                cmd.sampled(&[wd, wf, wn, wu, dry]).storage(&[&t.hdr[cur], &t.motion]);
                cmd.dispatch_px(pl.get(p.water_shade), &base, w, h);
            });
        }
        cmd.scope("particles", |cmd| {
            let flakes = 14000;
            let parts: Vec<Particle> =
                if v.particles.is_empty() { vec![Particle::zeroed()] } else { v.particles.clone() };
            let bands: Vec<RibbonVert> =
                if v.ribbons.is_empty() { vec![Zeroable::zeroed()] } else { v.ribbons.clone() };
            let bp = PartPush { f, p: cmd.data(&bands), depth: t.depth[cur].tex, count: 0 };
            let pp = PartPush { f, p: cmd.data(&parts), depth: t.depth[cur].tex, count: 0 };
            cmd.render(&[Attach { img: &t.hdr[cur], clear: None }], None, |c| {
                if e.snowfall > 0.0 {
                    c.bind(pl.get(p.flakes), &pp);
                    c.draw(flakes * 6, 1);
                }
                if let Some(l) = self.water.as_ref().filter(|w| !w.counts.is_empty()) {
                    c.bind(
                        pl.get(p.spray),
                        &RiverPush { f, spray: l.river.spray.addr, a: t.depth[cur].tex, ..Zeroable::zeroed() },
                    );
                    c.draw(SPRAY * 6, 1);
                }
                if !v.ribbons.is_empty() {
                    c.bind(pl.get(p.ribbons), &bp);
                    c.draw(v.ribbons.len() as u32, 1);
                }
                if !v.particles.is_empty() {
                    c.bind(pl.get(p.parts), &pp);
                    c.draw(v.particles.len() as u32 * 6, 1);
                }
            });
        });

        // ---- Hochskalieren und Nachbearbeitung in voller Auflösung
        let [ow, oh] = t.out;
        let osz = [ow as f32, oh as f32];
        cmd.scope("upscale", |cmd| {
            cmd.sampled(&[&t.hdr[cur], &t.taa[old], &t.motion]).storage(&[&t.taa[cur]]);
            cmd.dispatch_px(
                pl.get(p.taa),
                &ids(f, &[t.hdr[cur].tex, t.depth[cur].tex, t.motion.tex, t.taa[old].tex, t.taa[cur].rw[0]]),
                ow,
                oh,
            );
        });
        cmd.scope("post", |cmd| {
            let post = |src: &Image, dst: Option<&Image>, aux: u32, amount: f32, mode: u32| {
                let d = dst.unwrap_or(src);
                PostPush {
                    f,
                    src: src.tex,
                    dst: dst.map_or(0, |d| d.rw[0]),
                    aux,
                    depth: t.depth[cur].tex,
                    size: [d.w() as f32, d.h() as f32],
                    src_size: [src.w() as f32, src.h() as f32],
                    amount,
                    mode,
                    expo: self.expo.addr,
                }
            };
            let mut src = &t.taa[cur];
            if c.aperture > 0.0 {
                cmd.sampled(&[src]).storage(&[&t.dof]);
                cmd.dispatch_px(pl.get(p.dof), &post(src, Some(&t.dof), 0, 0.0, 0), ow, oh);
                src = &t.dof;
            }
            let mut from = src;
            for (i, b) in t.bloom.iter().enumerate() {
                cmd.sampled(&[from]).storage(&[b]);
                cmd.dispatch_px(pl.get(p.down), &post(from, Some(b), 0, 0.0, (i == 0) as u32), b.w(), b.h());
                from = b;
            }
            cmd.sampled(&[from]);
            cmd.dispatch(pl.get(p.meter), &post(&t.bloom[4], None, 0, 0.0, 0), [1, 1, 1]);
            cmd.barrier();
            for i in (0..t.bloom.len() - 1).rev() {
                let b = &t.bloom_up[i];
                cmd.sampled(&[from, &t.bloom[i]]).storage(&[b]);
                cmd.dispatch_px(pl.get(p.up), &post(from, Some(b), t.bloom[i].tex, 0.62, 0), b.w(), b.h());
                from = b;
            }
            cmd.sampled(&[from, src]).storage(&[&t.ldr]);
            let mut q = post(src, Some(&t.ldr), from.tex, self.quality.sharpen, 0);
            q.size = osz;
            cmd.dispatch_px(pl.get(p.post), &q, ow, oh);
            if !v.ui.is_empty() {
                let up = UiPush { items: cmd.data(&v.ui), size: osz, font: self.font, pad: 0 };
                cmd.render(&[Attach { img: &t.ldr, clear: None }], None, |c| {
                    c.bind(pl.get(p.ui), &up);
                    c.draw(v.ui.len() as u32 * 6, 1);
                });
            }
        });
        self.prev_vp = vp_clean;
        self.prev_inv = vp.inverse();
        self.prev_cam = c.pos;
        Ok(())
    }

    /// Für jede Figur entscheiden, wie viele Ecken und welches Raytracing-Netz dieses Bild braucht.
    /// Figuren in der Ferne kosten dadurch fast nichts, außerhalb des Bildes bewegt sich nur ihr Schatten.
    fn place_skinned(
        &mut self,
        v: &View,
        count: usize,
        lod_px: f32,
        cam: Vec3,
        planes: &[[f32; 4]; 4],
    ) -> Result<BTreeMap<u32, Skin>> {
        let mut out = BTreeMap::new();
        let mut at = 0u64;
        let mut fine = 0;
        let limit = crate::res::POOL * 32;
        let mut who: Vec<_> = v.instances[..count]
            .iter()
            .filter_map(|i| Some((i.skinned?, i.spot(cam)?, i.lod_bias, !i.body.is_empty())))
            .collect();
        who.sort_by(|a, b| a.1.0.distance_squared(cam).total_cmp(&b.1.0.distance_squared(cam)));
        struct Want {
            s: u32,
            error: f32,
            seen: bool,
            near: bool,
            build: bool,
        }
        let mut all = vec![];
        for (s, (pos, scale), bias, free) in who {
            let k = &self.res.skinned[s as usize];
            let m = &self.res.meshes[k.mesh as usize];
            let size = (m.radius + m.center.length()) * scale * 1.3;
            let d = pos.distance(cam);
            let seen = planes.iter().all(|p| Vec3::from_slice(p).dot(pos) + p[3] > -size);
            let near = d < 11.0 * scale.max(0.6) && fine < 6;
            fine += near as usize;
            // Kleinster Fehler, der von hier aus noch erlaubt ist: geometry.slang benutzt genau denselben Wert
            let mid = if free { pos } else { pos + Vec3::Y * (cam.y - pos.y).clamp(0.0, m.max.y * scale) };
            let error = (mid.distance(cam) - 0.35 * scale).max(0.15) / (scale * lod_px * bias);
            // Unsichtbares und Fernes wirft Schatten, die nicht in jedem Bild neu sein müssen
            let every = if near {
                1
            } else if seen {
                (d / 18.0) as u64 + 1
            } else {
                (d / 9.0) as u64 + 2
            }
            .min(12);
            let build = k.fresh || !k.built[near as usize] || (self.n + s as u64) % every == 0;
            all.push(Want { s, error, seen, near, build });
        }
        let verts = |w: &Want, more: f32| {
            let m = &self.res.meshes[self.res.skinned[w.s as usize].mesh as usize];
            let rt = Mesh::need(&m.info, if w.near { m.info.rt_error } else { f32::MAX });
            (if w.seen { Mesh::need(&m.info, w.error * more).max(rt) } else { rt }).min(m.vertex_count)
        };
        // Stehen zu viele Figuren direkt vor der Kamera, werden alle gemeinsam etwas gröber
        let mut more = 1.0;
        while more < 1e4 && all.iter().map(|w| (verts(w, more) as u64 * 32).next_multiple_of(256)).sum::<u64>() > limit
        {
            more *= 1.2;
        }
        for w in &all {
            let n = verts(w, more);
            if at + n as u64 * 32 > limit {
                log::warn!(
                    "too many characters at once: at most {} million vertices fit into memory",
                    crate::res::POOL / 1_000_000
                );
            }
            out.insert(
                w.s,
                Skin {
                    at: if at + n as u64 * 32 > limit { 0 } else { at },
                    count: n,
                    error: w.error * more,
                    near: w.near,
                    build: w.build,
                    seen: w.seen,
                },
            );
            at = (at + n as u64 * 32).next_multiple_of(256);
        }
        for (s, p) in &out {
            if p.near && self.res.skinned[*s as usize].near.is_none() {
                let b = self.gpu.dynamic_blas(&self.res.skin_geo(self.res.skinned[*s as usize].mesh, false, 0))?;
                self.res.skinned[*s as usize].near = Some(b);
            }
        }
        Ok(out)
    }

    /// Letztes Bild als RGBA8 lesen.
    pub fn capture(&self) -> Result<(u32, u32, Vec<u8>)> {
        let t = self.t.as_ref().context("no frame has been rendered yet")?;
        let size = t.out[0] as u64 * t.out[1] as u64 * 4;
        let b = self.gpu.buffer("capture", size, gpu_location_readback())?;
        let cmd = self.gpu.begin()?;
        cmd.copy_to_buffer(&t.ldr, &b);
        self.gpu.submit(cmd, None)?;
        self.gpu.wait_submitted()?;
        let mut d = b.read()[..size as usize].to_vec();
        d.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        self.gpu.destroy_buffer(b);
        Ok((t.out[0], t.out[1], d))
    }
    pub fn render_size(&self) -> [u32; 2] {
        self.t.as_ref().map_or([0; 2], |t| t.res)
    }
}

/// Mip-Kette durch wiederholtes Verkleinern.
fn mips(cmd: &Cmd, img: &Image) {
    use vk::{AccessFlags2 as A, ImageLayout as L, PipelineStageFlags2 as S};
    cmd.using(img, Use::CopyDst);
    let d = &cmd.gpu.dev;
    let bar = |m: u32, from: L, to: L, sa: A, da: A| {
        let b = [vk::ImageMemoryBarrier2::default()
            .src_stage_mask(S::ALL_TRANSFER)
            .dst_stage_mask(S::ALL_TRANSFER)
            .src_access_mask(sa)
            .dst_access_mask(da)
            .old_layout(from)
            .new_layout(to)
            .image(img.raw)
            .subresource_range(vk::ImageSubresourceRange {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                base_mip_level: m,
                level_count: 1,
                base_array_layer: 0,
                layer_count: 1,
            })];
        unsafe { d.cmd_pipeline_barrier2(cmd.raw, &vk::DependencyInfo::default().image_memory_barriers(&b)) }
    };
    for m in 1..img.mips {
        bar(m - 1, L::TRANSFER_DST_OPTIMAL, L::TRANSFER_SRC_OPTIMAL, A::TRANSFER_WRITE, A::TRANSFER_READ);
        let sub = |mip| vk::ImageSubresourceLayers {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            mip_level: mip,
            base_array_layer: 0,
            layer_count: 1,
        };
        let ext = |m: u32| {
            [
                vk::Offset3D::default(),
                vk::Offset3D { x: (img.w() >> m).max(1) as i32, y: (img.h() >> m).max(1) as i32, z: 1 },
            ]
        };
        let r = [vk::ImageBlit {
            src_subresource: sub(m - 1),
            src_offsets: ext(m - 1),
            dst_subresource: sub(m),
            dst_offsets: ext(m),
        }];
        unsafe {
            d.cmd_blit_image(
                cmd.raw,
                img.raw,
                L::TRANSFER_SRC_OPTIMAL,
                img.raw,
                L::TRANSFER_DST_OPTIMAL,
                &r,
                vk::Filter::LINEAR,
            )
        }
        bar(m - 1, L::TRANSFER_SRC_OPTIMAL, L::TRANSFER_DST_OPTIMAL, A::NONE, A::TRANSFER_WRITE);
    }
}

fn pyramid(cmd: &Cmd, pipe: vk::Pipeline, depth: &Image, hz: &Image) {
    cmd.sampled(&[depth]).storage(&[hz]);
    for m in 0..hz.mips {
        let size = [(hz.w() >> m).max(1), (hz.h() >> m).max(1)];
        let p = HzbPush {
            src: if m == 0 { depth.tex } else { hz.rw[m as usize - 1] },
            dst: hz.rw[m as usize],
            size,
            first: (m == 0) as u32,
            src_size: [depth.w(), depth.h()],
        };
        cmd.dispatch_px(pipe, &p, size[0], size[1]);
        cmd.storage(&[hz]);
    }
}
