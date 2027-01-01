#[cfg(test)]
mod burning;
mod card;
#[cfg(test)]
mod change;
mod cmd;
#[cfg(test)]
mod diff;
#[cfg(test)]
mod dying;
#[cfg(test)]
mod every;
#[cfg(test)]
mod fields;
#[cfg(test)]
mod games;
#[cfg(test)]
mod ground;
#[cfg(test)]
mod larger;
#[cfg(test)]
mod list;
mod make;
mod memory;
#[cfg(test)]
mod mixed;
#[cfg(test)]
mod outdoors;
#[cfg(test)]
mod painter;
#[cfg(test)]
mod parts;
mod rays;
mod reach;
#[cfg(test)]
mod savings;
#[cfg(test)]
mod scenes;
#[cfg(test)]
mod shapes;
#[cfg(test)]
mod ship;
#[cfg(test)]
mod soil;
#[cfg(test)]
mod stage;
#[cfg_attr(not(test), allow(dead_code))]
mod state;
#[cfg(test)]
mod steady;
mod strict;
mod submit;
mod table;
#[cfg(test)]
mod trees;
#[cfg(test)]
mod waits;
#[cfg(test)]
mod weak;
#[cfg(test)]
mod worn;

use anyhow::Result;
use skald_gpu::Gpu;
use std::sync::Arc;
#[cfg(test)]
use {
    skald_files::Workspace,
    skald_gpu::ShaderPaths,
    std::{
        env::consts::EXE_EXTENSION,
        path::{Path, PathBuf},
        sync::OnceLock,
    },
};

fn on_paper(plays: Option<&str>) -> Result<Arc<Gpu>> {
    let entry = unsafe { ash::Entry::from_static_fn(ash::StaticFn { get_instance_proc_addr: table::of_instance }) };
    match plays {
        Some(card) => Gpu::played(entry, card),
        None => Gpu::on(entry, None, false, &mut []),
    }
}
#[cfg(feature = "paper")]
pub fn paper(weak: bool) -> Result<Arc<Gpu>> {
    {
        let mut s = state::state();
        (s.quiet, s.weak) = (true, weak);
    }
    on_paper(None)
}

#[cfg(test)]
fn engine() -> Workspace {
    Workspace::flat(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq)]
enum Host {
    Strong,
    Weak,
    Intel,
    Plays(&'static str),
}
#[cfg(test)]
fn gpu(host: Host) -> Result<Arc<Gpu>> {
    let (weak, intel) = (matches!(host, Host::Weak | Host::Intel), host == Host::Intel);
    *state::state() = state::State { weak, intel, ..Default::default() };
    let gpu = on_paper(if let Host::Plays(card) = host { Some(card) } else { None })?;
    state::state().gpu = Arc::downgrade(&gpu);
    Ok(gpu)
}
#[cfg(test)]
pub(crate) fn finished(all: impl Iterator<Item = u32>) {
    state::state().finished = all.collect();
}
#[cfg(test)]
fn folder() -> PathBuf {
    std::env::temp_dir().join(format!("skald_paper_{}", std::process::id()))
}
#[cfg(test)]
fn shaders() -> Result<ShaderPaths> {
    static READY: OnceLock<Result<ShaderPaths, String>> = OnceLock::new();
    let make = || {
        let paths = paths(folder().join("spirv"), "slangc".into());
        paths.stand_ins().map(|_| paths).map_err(|e| format!("{e:#}"))
    };
    READY.get_or_init(make).clone().map_err(anyhow::Error::msg)
}
#[cfg(test)]
fn paths(spirv: PathBuf, slangc: PathBuf) -> ShaderPaths {
    let to = folder();
    ShaderPaths {
        own: Default::default(),
        src: engine().engine("shaders"),
        ready: to.join("ready"),
        spirv,
        driver: to.join("driver"),
        slangc,
        blank: false,
    }
}
#[cfg(test)]
fn real_shaders() -> Option<ShaderPaths> {
    let own = std::env::var_os("SKALD_SLANGC").map(PathBuf::from);
    let slangc = own.unwrap_or_else(|| engine().engine("tools/slang/bin").join("slangc").with_extension(EXE_EXTENSION));
    if slangc.is_file() {
        return Some(paths(engine().engine("target/shaders"), slangc));
    }
    assert!(std::env::var_os("CI").is_none(), "{} is missing", slangc.display());
    println!("skipped: the shader compiler is missing, scripts/setup brings it");
    None
}
