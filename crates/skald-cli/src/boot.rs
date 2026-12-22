//! Start: Projektordner finden, Grafikkarte öffnen, Renderer und Dateien laden.
use anyhow::Result;
use skald_core::world::World;
use skald_gpu::Gpu;
use skald_render::Renderer;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
};

/// Ordner mit `games/` und `shaders/`: aktueller Ordner oder einer darüber, sonst neben der Programmdatei.
pub fn root() -> Result<PathBuf> {
    let mut at = vec![std::env::current_dir()?];
    if let Ok(e) = std::env::current_exe() {
        at.extend(e.parent().map(Path::to_path_buf));
    }
    for a in at {
        if let Some(p) =
            a.ancestors().find(|p| p.join("shaders/common.slang").exists() || p.join("skald.pack").exists())
        {
            return Ok(p.to_path_buf());
        }
    }
    anyhow::bail!(
        "No Skald project found. Run this command inside the project folder, the one that contains games/ and shaders/."
    )
}

pub fn gpu(display: Option<raw_window_handle::RawDisplayHandle>, validate: bool, root: &Path) -> Result<Arc<Gpu>> {
    if validate {
        let d = root.join("tools/vksdk/Bin");
        if d.exists() {
            unsafe { std::env::set_var("VK_ADD_LAYER_PATH", d) };
        }
    }
    Gpu::new(display, validate)
}

pub fn renderer(gpu: &Arc<Gpu>, root: &Path) -> Result<Renderer> {
    Renderer::new(gpu, &root.join("shaders"), &root.join("cache/shaders"), &slangc(root))
}
/// Shader-Übersetzer: SKALD_SLANGC, sonst der aus scripts/setup, sonst irgendeiner im Suchpfad.
pub fn slangc(root: &Path) -> PathBuf {
    let exe = format!("slangc{}", std::env::consts::EXE_SUFFIX);
    let own = root.join("tools/slang/bin").join(&exe);
    std::env::var_os("SKALD_SLANGC").map(PathBuf::from).unwrap_or(if own.exists() { own } else { exe.into() })
}

/// Ordnet jeder Figur ihr verformbares Netz auf der Grafikkarte zu.
#[derive(Default)]
pub struct Slots {
    pub map: HashMap<u32, u32>,
    free: Vec<(u32, u32)>,
}
impl Slots {
    pub fn update(&mut self, w: &World, r: &mut Renderer) -> Result<()> {
        let gone: Vec<u32> =
            self.map.keys().copied().filter(|id| w.get(*id).is_none_or(|e| e.char.is_none())).collect();
        for id in gone {
            let s = self.map.remove(&id).unwrap();
            self.free.push((r.res.skinned[s as usize].mesh, s));
        }
        for e in &w.entities {
            let Some(c) = &e.char else { continue };
            let Some(&m) = r.res.mesh_ids.get(&e.model) else { continue };
            // Neues Netz an derselben Figur: das alte freigeben
            if let Some(&s) = self.map.get(&e.id)
                && r.res.skinned[s as usize].mesh != m
            {
                self.map.remove(&e.id);
                self.free.push((r.res.skinned[s as usize].mesh, s));
            }
            let s = match self.map.get(&e.id) {
                Some(s) => *s,
                None => {
                    let s = match self.free.iter().position(|f| f.0 == m) {
                        Some(k) => self.free.swap_remove(k).1,
                        None => r.res.add_skinned(m, c.anim.skin.len())?,
                    };
                    r.res.skinned[s as usize].fresh = true;
                    self.map.insert(e.id, s);
                    s
                }
            };
            r.res.skinned[s as usize].bones.clone_from(&c.anim.skin);
        }
        Ok(())
    }
    /// Neues Spiel, gleiche Netze: alles wieder freigeben.
    pub fn clear(&mut self, r: &Renderer) {
        self.free.extend(self.map.drain().map(|(_, s)| (r.res.skinned[s as usize].mesh, s)));
    }
}
