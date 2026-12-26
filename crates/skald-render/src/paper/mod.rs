mod burning;
mod card;
mod cmd;
mod diff;
mod list;
mod make;
mod memory;
mod outdoors;
mod rays;
mod scenes;
mod shapes;
mod stage;
mod state;
mod submit;
mod table;
mod weak;

use anyhow::Result;
use skald_files::Workspace;
use skald_gpu::{Gpu, ShaderPaths};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};

fn engine() -> Workspace {
    Workspace::flat(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}
fn gpu(weak: bool, intel: bool) -> Result<Arc<Gpu>> {
    *state::state() = state::State { weak, intel, ..Default::default() };
    let entry = unsafe { ash::Entry::from_static_fn(ash::StaticFn { get_instance_proc_addr: table::of_instance }) };
    let gpu = Gpu::on(entry, None, false, &mut [])?;
    state::state().gpu = Arc::downgrade(&gpu);
    Ok(gpu)
}
fn folder() -> PathBuf {
    std::env::temp_dir().join(format!("skald_paper_{}", std::process::id()))
}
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
        };
        paths.stand_ins().map(|_| paths).map_err(|e| format!("{e:#}"))
    };
    READY.get_or_init(make).clone().map_err(anyhow::Error::msg)
}
