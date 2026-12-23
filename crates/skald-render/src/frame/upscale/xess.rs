//! Intel XeSS als Verfahren. Bibliothek: libxess.dll, siehe dll.rs. Läuft auf allen Karten, auf Intel mit XMX schneller.
use super::{
    super::{Ctx, Targets},
    Upscaler, dll,
    xess_api::{Api, ExecParams, FLAGS, Handle, InitParams, QUALITY, View, text},
};
use anyhow::{Result, bail, ensure};
use skald_gpu::{Cmd, Gpu, Guest, Use, vk};
use std::{
    ffi::{CStr, CString, c_char, c_void},
    path::PathBuf,
    sync::{Arc, mpsc},
};

pub struct XessLib {
    api: Api,
    pub version: String,
    pub refused: Option<String>,
    _lib: libloading::Library,
}
fn check(what: &str, code: i32) -> Result<()> {
    ensure!(code >= 0, "XeSS cannot {what}: {}.", text(code));
    Ok(())
}
/// Namen aus einer Liste, die der Bibliothek gehört
unsafe fn names(n: u32, p: *const *const c_char) -> Vec<CString> {
    let all = if p.is_null() { &[] } else { unsafe { std::slice::from_raw_parts(p, n as usize) } };
    all.iter().map(|p| unsafe { CStr::from_ptr(*p) }.to_owned()).collect()
}
impl XessLib {
    pub fn load(dirs: &[PathBuf]) -> Result<Self> {
        let (lib, _) = dll::open(dirs, "libxess.dll")?;
        let api = Api::of(&lib)?;
        let mut v = [0; 4];
        check("tell its version", unsafe { (api.version)(&mut v) })?;
        ensure!(v[0] >= 2, "libxess.dll {}.{} is too old, version 2 or newer is needed.", v[0], v[1]);
        Ok(Self { api, version: format!("{}.{}.{}", v[0], v[1], v[2]), refused: None, _lib: lib })
    }
}
impl Guest for XessLib {
    fn name(&self) -> &str {
        "XeSS"
    }
    fn instance(&mut self) -> Vec<CString> {
        let (mut n, mut p, mut api) = (0, std::ptr::null(), 0);
        let r = unsafe { (self.api.instance_ext)(&mut n, &mut p, &mut api) };
        if r >= 0 { unsafe { names(n, p) } } else { vec![] }
    }
    fn device(&mut self, i: vk::Instance, p: vk::PhysicalDevice) -> Result<Vec<CString>> {
        let (mut n, mut list) = (0, std::ptr::null());
        check("run here", unsafe { (self.api.device_ext)(i, p, &mut n, &mut list) })?;
        Ok(unsafe { names(n, list) })
    }
    fn features(&mut self, i: vk::Instance, p: vk::PhysicalDevice, mut chain: *mut c_void) -> Result<*mut c_void> {
        check("run here", unsafe { (self.api.device_features)(i, p, &mut chain) })?;
        Ok(chain)
    }
    fn refuse(&mut self, why: String) {
        log::warn!("XeSS stays off: {why}");
        self.refused = Some(why);
    }
}

/// Der Zusammenhang gehört der Bibliothek und wandert einmal vom Ladefaden herüber
struct Context(Handle);
unsafe impl Send for Context {}

pub struct Xess {
    gpu: Arc<Gpu>,
    lib: &'static XessLib,
    coming: Option<mpsc::Receiver<Result<Context>>>,
    ctx: Option<Context>,
    /// Ausgabegröße, Stufe und die Renderauflösungen, mit denen sie umgehen kann
    set: Option<([u32; 2], i32, [[u32; 2]; 2])>,
}
impl Xess {
    pub fn new(gpu: &Arc<Gpu>) -> Option<Self> {
        let lib = dll::kept()?.xess.as_ref().ok().filter(|l| l.refused.is_none())?;
        Some(Self { gpu: gpu.clone(), lib, coming: None, ctx: None, set: None })
    }
    /// Zusammenhang und Pipelines entstehen neben dem Spiel. Bis dahin arbeitet ein anderes Verfahren
    fn begin(&mut self) -> Result<bool> {
        if self.ctx.is_some() {
            return Ok(true);
        }
        let Some(r) = &self.coming else {
            let (tx, rx) = mpsc::channel();
            let (gpu, lib) = (self.gpu.clone(), self.lib);
            self.coming = Some(rx);
            std::thread::Builder::new().name("xess".into()).spawn(move || {
                let mut h = std::ptr::null_mut();
                let mut go = || -> Result<Context> {
                    check("start", unsafe {
                        (lib.api.create)(gpu.instance.handle(), gpu.phys, gpu.dev.handle(), &mut h)
                    })?;
                    check("build its shaders", unsafe { (lib.api.build)(h, vk::PipelineCache::null(), true, FLAGS) })?;
                    Ok(Context(h))
                };
                let _ = tx.send(go());
            })?;
            return Ok(false);
        };
        match r.try_recv() {
            Ok(c) => self.ctx = Some(c?),
            Err(mpsc::TryRecvError::Empty) => return Ok(false),
            Err(_) => bail!("XeSS ended while it was starting."),
        }
        Ok(true)
    }
    /// Die schärfste Stufe, die diese Renderauflösung annimmt. Wechselt nur, wenn die jetzige nicht mehr passt
    fn fit(&mut self, res: [u32; 2], out: [u32; 2]) -> Result<Handle> {
        let h = self.ctx.as_ref().map(|c| c.0).unwrap_or_default();
        let inside = |[lo, hi]: [[u32; 2]; 2]| (0..2).all(|i| (lo[i]..=hi[i] + 8).contains(&res[i]));
        if self.set.is_some_and(|(o, _, r)| o == out && inside(r)) {
            return Ok(h);
        }
        for q in QUALITY {
            let (mut best, mut lo, mut hi) = ([0; 2], [0; 2], [0; 2]);
            if unsafe { (self.lib.api.range)(h, &out, q, &mut best, &mut lo, &mut hi) } < 0 || !inside([lo, hi]) {
                continue;
            }
            // Kein Bild darf mehr mit dem alten Speicher rechnen
            self.gpu.wait_submitted()?;
            let p = InitParams { out, quality: q, flags: FLAGS, nodes: [1, 1], ..Default::default() };
            check("change its size", unsafe { (self.lib.api.init)(h, &p) })?;
            check("scale the motion", unsafe { (self.lib.api.velocity)(h, res[0] as f32, res[1] as f32) })?;
            self.set = Some((out, q, [lo, hi]));
            return Ok(h);
        }
        bail!("XeSS cannot upscale {}×{} to {}×{}.", res[0], res[1], out[0], out[1])
    }
}
impl Upscaler for Xess {
    fn ready(&mut self, _: &Targets) -> Result<bool> {
        self.begin()
    }
    fn record(&mut self, cmd: &mut Cmd, x: &Ctx, fresh: bool) -> Result<()> {
        let (t, out) = (x.t, &x.t.full.taa[x.cur]);
        let had = self.set.map(|s| (s.0, s.1));
        let h = self.fit(t.res, t.out)?;
        let new = had != self.set.map(|s| (s.0, s.1));
        check("scale the motion", unsafe { (self.lib.api.velocity)(h, t.res[0] as f32, t.res[1] as f32) })?;
        let (color, depth) = (&t.hdr[x.cur], &t.depth[x.cur]);
        cmd.sampled(&[color, &t.motion, &t.mask]).storage(&[out]).using(depth, Use::Sampled);
        let p = ExecParams {
            color: View::of(color),
            motion: View::of(&t.motion),
            depth: View::of(depth),
            mask: View::of(&t.mask),
            out: View::of(out),
            jitter: x.eye.jitter.into(),
            exposure_scale: 1.0,
            reset: (fresh || new) as u32,
            size: t.res,
            ..Default::default()
        };
        let r = unsafe { (self.lib.api.execute)(h, cmd.raw(), &p) };
        cmd.rebind();
        check("draw this frame", r)
    }
}
impl Drop for Xess {
    fn drop(&mut self) {
        // Der Ladefaden darf sein Ergebnis noch abliefern
        let late = self.coming.take().and_then(|r| r.recv().ok()).and_then(|r| r.ok());
        for c in self.ctx.take().into_iter().chain(late) {
            self.gpu.wait_idle();
            unsafe { (self.lib.api.destroy)(c.0) };
        }
    }
}
