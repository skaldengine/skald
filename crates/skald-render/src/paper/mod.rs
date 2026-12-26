#[cfg(test)]
mod burning;
mod card;
mod cmd;
#[cfg(test)]
mod diff;
#[cfg(test)]
mod list;
mod make;
mod memory;
#[cfg(test)]
mod outdoors;
mod rays;
#[cfg(test)]
mod scenes;
#[cfg(test)]
mod shapes;
#[cfg(test)]
mod stage;
#[cfg_attr(not(test), allow(dead_code))]
mod state;
mod submit;
mod table;
mod weak;

use anyhow::Result;
use skald_gpu::Gpu;
use std::sync::Arc;
#[cfg(test)]
use {
    skald_files::Workspace,
    skald_gpu::ShaderPaths,
    std::{
        path::{Path, PathBuf},
        sync::OnceLock,
    },
};

fn on_paper() -> Result<Arc<Gpu>> {
    let entry = unsafe { ash::Entry::from_static_fn(ash::StaticFn { get_instance_proc_addr: table::of_instance }) };
    Gpu::on(entry, None, false, &mut [])
}
#[cfg(feature = "paper")]
pub fn paper(weak: bool) -> Result<Arc<Gpu>> {
    {
        let mut s = state::state();
        (s.quiet, s.weak) = (true, weak);
    }
    on_paper()
}

#[cfg(test)]
fn engine() -> Workspace {
    Workspace::flat(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}
#[cfg(test)]
fn gpu(weak: bool, intel: bool) -> Result<Arc<Gpu>> {
    *state::state() = state::State { weak, intel, ..Default::default() };
    let gpu = on_paper()?;
    state::state().gpu = Arc::downgrade(&gpu);
    Ok(gpu)
}
#[cfg(test)]
fn folder() -> PathBuf {
    std::env::temp_dir().join(format!("skald_paper_{}", std::process::id()))
}
#[cfg(test)]
fn shaders() -> Result<ShaderPaths> {
    static READY: OnceLock<Result<ShaderPaths, String>> = OnceLock::new();
    let make = || {
        let to = folder();
        let paths = ShaderPaths {
            own: Default::default(),
            src: engine().engine("shaders"),
            ready: to.join("ready"),
            spirv: to.join("spirv"),
            driver: to.join("driver"),
            slangc: "slangc".into(),
            blank: false,
        };
        paths.stand_ins().map(|_| paths).map_err(|e| format!("{e:#}"))
    };
    READY.get_or_init(make).clone().map_err(anyhow::Error::msg)
}
