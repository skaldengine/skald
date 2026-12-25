//! Speicherlayouts, die Shader und CPU teilen. Gegenstück: shaders/common.slang
use bytemuck::{Pod, Zeroable};
use glam::Mat4;

macro_rules! gpu {
    ($(#[$m:meta])* $v:vis struct $n:ident { $($f:ident : $t:ty),* $(,)? }) => {
        $(#[$m])*
        #[repr(C)]
        #[derive(Clone, Copy, Pod, Zeroable, Debug)]
        $v struct $n { $(pub $f: $t),* }
    };
}

gpu! { pub struct MeshGpu {
    clusters: u64, data: u64, nodes: u64, materials: u64, verts: u64, cverts: u64, ctris: u64, rt_idx: u64, rt_mat: u64,
    sphere: [f32; 4], grid_min: [i32; 3], grid: f32,
    page_first: u32, page_count: u32, node_count: u32, rt_error: f32,
} }
gpu! {
/// Speicher der Seiten, siehe `res/stream`
pub struct PagesGpu { table: u64, feed: u64, asked: u64, chunks: [u64; 64] } }
gpu! {
/// Kopf eines Strahlenteils auf der Karte
pub struct RayPartGpu { uv: [f32; 4], verts: u32, tris: u32, error: f32, pad: u32 } }
gpu! { pub struct InstanceGpu {
    m: [[f32; 4]; 3], p: [[f32; 4]; 3], skinned: u64, mesh: u32, flags: u32,
    scale: f32, snow: f32, glow: f32, variation: f32, tint: [f32; 4],
    lod_bias: f32, dissolve: f32, materials: u64, origin: [f32; 4], rt_first: u32, lod_error: f32, wet: [f32; 2],
    face: u64, decals: u64, rays: u64, channels: u32, scars: u32, dirt: u32, lift: f32, own: u32, reach: f32,
} }
gpu! { pub struct LayerGpu {
    base: u32, norm: u32, orm: u32, tile: f32, tint: [f32; 4],
    rough: f32, metal: f32, bump: f32, pom: f32, hex: f32, relief: f32, bump_far: f32,
} }
gpu! { pub struct MaterialGpu {
    a: LayerGpu, b: LayerGpu, c: LayerGpu, emissive: [f32; 3], flags: u32, mean: [f32; 3], mean_rough: f32,
    mean_metal: f32, sss: f32, folds: f32, sparkle: f32, blend_sharp: f32,
    snow_scale: f32, glow_mask: f32, wear: f32, moss: f32, contact: f32, vary: f32, stack: u32, stack_n: u32,
    relief: f32, pane: f32, glass: GlassGpu, paint: PaintGpu,
} }
gpu! {
/// `kind`: 0 undurchsichtig, 1 Körper, 2 Scheibe, 4 Schleier. Werte je Meter, siehe `res/glass.rs`
pub struct GlassGpu {
    absorb: [f32; 3], kind: u32, haze_color: [f32; 3], haze: f32,
    ior: f32, rough: f32, dispersion: f32, thick: f32,
    dirt: f32, scratches: f32, flaws: f32, flaw_size: f32,
    wavy: f32, scale: f32, opacity: f32, rim: f32,
    rim_power: f32, soft: f32, edge: f32, distort: f32,
    flow: [f32; 3], ragged: f32,
    add: u32, pattern: u32, bounces: u32, textured: u32,
} }
gpu! { pub struct PaintGpu {
    flip: [f32; 3], metal: f32, rough: f32, coat_rough: f32, flakes: f32, flake_size: f32, peel: f32,
} }
gpu! {
/// Gegenstück zu `GroomDesc`, siehe `res/groom`
pub struct GroomGpu {
    comb: [f32; 3], lift: f32, root: [f32; 3], length: f32, tip: [f32; 3], vary: f32,
    width: f32, taper: f32, bend: f32, fall: f32, curl: f32, turns: f32, clump: f32, clump_size: f32,
    frizz: f32, under: f32, stiff: f32, damp: f32, weight: f32, wind: f32, mask: u32,
    spots: [[f32; 4]; 4], soft: [f32; 4],
} }
gpu! { pub struct TermGpu { by: u32, from: f32, scale: f32, size: f32 } }
gpu! {
/// Eine Lage aus `res/stack.rs`. Liegt in einer Zeile der Materialtabelle und muss hineinpassen
pub struct StackGpu {
    a: LayerGpu, sharp: f32, amount: f32, coat: f32, flags: u32, terms: u32, lip: f32,
    term: [TermGpu; 4],
} }
const _: () = assert!(size_of::<StackGpu>() <= size_of::<MaterialGpu>());
gpu! {
/// Ecke eines leuchtenden Bandes. `kind`: 0 Klingenspur, 1 Blitz, 2 Ring, 3 Warnkreis, 4 stehende Kante des Rings.
/// `own`: Platz in [`crate::View::bands`] ab 1, 0 = keiner
pub struct RibbonVert { pos: [f32; 3], kind: f32, color: [f32; 4], uv: [f32; 2], seed: f32, own: u32 } }
gpu! { pub struct Stamp { pos: [f32; 2], dir: [f32; 2], len: f32, width: f32, depth: f32, pack: f32 } }
gpu! {
/// `kind`: 0 Rechteck, 1 Schrift, 2 Verlauf nach unten, 3 Ring, 4 Buchstabe vom Bogen, 5 Bild, 6 Strich, 7 Kasten mit
/// Rand, 8 Shader des Spiels. `sheet`: Bogen aus `View::sheets`, `frame`: Rahmen aus `View::frames`, beides ab 1, 0 = keiner. `own`: Shader aus
/// `View::ui_looks`, ab 0
#[derive(Default)]
pub struct UiItem {
    rect: [f32; 4], uv: [f32; 4], color: [f32; 4], color2: [f32; 4],
    radius: f32, soft: f32, kind: u32, param: f32,
    sheet: u32, frame: u32, edge: f32, own: u32,
} }

gpu! {
/// Rahmen für mehrere Zeichen der Oberfläche. `m`: Zeilen der Abbildung (x, y, 1) auf den Schirm, mit einer Tiefe in der
/// dritten Zeile steht er im Raum. `hide`: weicher Rand in Metern, an dem die Welt ihn verdeckt, 0 = immer vorn.
/// `clip`: sichtbar ist nur x0, y0 bis x1, y1, gemessen vor der Abbildung
pub struct UiFrame {
    m: [[f32; 3]; 3], alpha: f32, hide: f32, pad: f32, clip: [f32; 4],
} }

gpu! {
/// Eine Flamme: Kasten `lo`, `size` in der Welt, darin die Aufnahme ab Textur `first`
#[derive(Default)]
pub struct FireGpu {
    lo: [f32; 3], heat: f32, size: [f32; 3], taper: f32, tint: [f32; 3], scale: f32,
    first: u32, count: u32, gas: u32, pace: f32, rise: f32, lean: [f32; 2], foot: f32,
} }
gpu! { pub struct FrameGpu {
    instances: u64, meshes: u64, materials: u64, lights: u64,
    vp: [f32; 16], vp_clean: [f32; 16], vp_prev: [f32; 16], inv_vp: [f32; 16], inv_vp_prev: [f32; 16], view: [f32; 16],
    frustum: [[f32; 4]; 5],
    cam: [f32; 3], time: f32,
    cam_prev: [f32; 3], number: u32,
    res: [f32; 2], res_inv: [f32; 2],
    out_res: [f32; 2], jitter: [f32; 2],
    sun_dir: [f32; 3], sun_radius: f32,
    sun_color: [f32; 3], exposure: f32,
    fog_color: [f32; 3], fog_density: f32,
    sky_zenith: [f32; 3], sky_intensity: f32,
    sky_horizon: [f32; 3], aurora: f32,
    fires: u64, fires_n: u32, see_through: f32,
    trail_center: [f32; 2], trail_size: f32, trail_at: u32,
    near: f32, lod_px: f32, wind: f32, mip_bias: f32,
    light_count: u32, instance_count: u32, blue_noise: u32, trail_tex: u32,
    snow_base: u32, snow_norm: u32, snow_orm: u32, sky_tex: u32,
    fog_tex: u32, fire_first: u32, fire_count: u32, reset: u32,
    fog_height: f32, cloud: f32, dt: f32, debug: u32,
    grade_lift: [f32; 3], saturation: f32,
    focus: f32, aperture: f32, vignette: f32, fade: f32,
    ambient: [f32; 3], snowfall: f32,
    packed_base: u32, packed_norm: u32, packed_orm: u32, moon: u32,
    contrast: f32, sky_img: u32, sky_turn: f32, water_map: u32,
    water_area: [f32; 4],
    mists: u64, mists_n: u32, fog_far: f32,
    moss_base: u32, moss_norm: u32, moss_orm: u32, falls_n: u32,
    falls: u64,
    treads: u64, treads_n: u32, squeeze: f32,
    origin: [f32; 3], damp_map: u32,
    damp_area: [f32; 4],
    glass_n: u32, glass_tint: u32, glass_depth: u32, decals_n: u32, decals: u64,
    glass_mask: u32, tests_b: u32, clear_world: u64, decal_world: u64,
    lamps: u64, plan: u64,
    rays: [u32; 4],
    reach: [f32; 4],
    hit_shadows: u32, bounces: u32, water: u32, reference: u32,
    air: u64, indirect: u64, contact: u64, pages: u64,
    rubber: u32, rubber_band: f32, rubber_half: f32, drying: u32,
    tests: u32, lod: f32,
    own: u64, grids: u64,
    level_a: [f32; 3], level_mix: f32, level_b: [f32; 3], level_min: f32, level_px: [f32; 2], level_time: [f32; 2],
    lifts: u32, thin: u32, hair: f32, sun_disc: f32,
    fog_own: f32, sky_look: f32, fog_sky: f32, fog_fade: f32, fog_back: f32, see_plants: f32,
} }
gpu! { pub struct DecalGpu {
    m: [[f32; 4]; 3], uv: [f32; 4], tint: [f32; 3], material: u32,
    alpha: f32, color: f32, normal: f32, rough: f32, metal: f32, wet: f32, glow: f32, angle: f32,
    edge: f32, ragged: f32, born: f32, ends: f32, fade_in: f32, fade: f32, seed: f32, own: u32,
} }
gpu! {
/// Drückt Pflanzen beiseite oder zaust sie, `vel` in m/s
pub struct Tread { pos: [f32; 3], radius: f32, vel: [f32; 3], gust: f32 } }
gpu! {
/// `x`, `y`, `z`: Achsen des Körpers, durch seine halbe Ausdehnung geteilt. `kind`: 0 Ellipsoid, 1 Kasten, 2 Zylinder,
/// 3 Kegel
pub struct MistGpu {
    pos: [f32; 3], density: f32, x: [f32; 3], rise: f32, y: [f32; 3], kind: u32, z: [f32; 3], soft: f32,
    color: [f32; 3], clumps: f32, dust: f32, pad: [u32; 3],
} }
gpu! { pub struct WaterSetGpu {
    depth: u32, normal: u32, sun: u32, hdr_in: u32, hdr_out: u32, motion_out: u32, fog: u32,
    wdepth: u32, wflow: u32, wnormal: u32, wuv: u32, prev_hdr: u32, prev_depth: u32,
    wave_a: [u32; 3], wave_b: [u32; 3], ripple: u32, ripple_pos: [f32; 2], ripple_size: f32, under: f32,
    river: u32, ground: u32, falls: u64, falls_n: u32, mask_out: u32, above: u32, own: u32,
    tide: u64, lace: u32, eye_level: f32,
} }

/// Die drei Zeilen einer Matrix, die der Shader braucht
pub fn rows(m: &Mat4) -> [[f32; 4]; 3] {
    let t = m.transpose();
    [t.x_axis.into(), t.y_axis.into(), t.z_axis.into()]
}
