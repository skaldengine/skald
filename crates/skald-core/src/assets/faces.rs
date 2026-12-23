//! Grobe Dreiecke der Modelle, für Bewuchs und als Hindernis. Alle Welten eines Programms teilen sie sich, und sobald
//! keine sie mehr braucht, geht ihr Speicher zurück.
use super::{Assets, cooker::stamp};
use crate::phys::solid_mesh;
use anyhow::{Context, Result};
use glam::Vec3;
use rapier3d::prelude::TriMesh;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError, Weak},
};

/// Dreiecke der Oberfläche eines Modells
pub type Surface = Arc<Vec<[Vec3; 3]>>;

#[derive(Default)]
struct Kept {
    /// Stand der Datei
    key: String,
    surface: Weak<Vec<[Vec3; 3]>>,
    solid: Weak<TriMesh>,
}
#[derive(Clone, Default)]
pub(super) struct Faces(Arc<Mutex<HashMap<String, Kept>>>);
impl Faces {
    fn all(&self) -> MutexGuard<'_, HashMap<String, Kept>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
    /// Was von diesem Stand der Datei noch da ist
    fn find(&self, name: &str, key: &str) -> (Option<Surface>, Option<Arc<TriMesh>>) {
        let all = self.all();
        let k = all.get(name).filter(|k| k.key == key);
        k.map_or((None, None), |k| (k.surface.upgrade(), k.solid.upgrade()))
    }
    fn keep(&self, name: &str, key: String, f: impl FnOnce(&mut Kept)) {
        let mut all = self.all();
        let k = all.entry(name.into()).or_default();
        if k.key != key {
            *k = Kept { key, ..Default::default() };
        }
        f(k);
    }
    /// Zahl und Bytes dessen, was gerade jemand hält
    pub fn held(&self) -> (usize, u64) {
        let all = self.all();
        let size = |k: &Kept| {
            let surface = k.surface.upgrade().map_or(0, |s| s.len() * size_of::<[Vec3; 3]>());
            // Je Dreieck drei Nummern, ein Knoten im Suchbaum und seine Verweise
            let solid = k.solid.upgrade().map_or(0, |m| m.vertices().len() * 12 + m.indices().len() * (12 + 64 + 8));
            (surface + solid) as u64
        };
        let sizes = all.values().map(size).filter(|s| *s > 0);
        sizes.fold((0, 0), |a, s| (a.0 + 1, a.1 + s))
    }
}
impl Assets {
    fn face_key(&self, name: &str) -> String {
        stamp(&self.cook.mesh_files(name).0).unwrap_or_default() + &self.cook.open_model(name)
    }
    /// Oberfläche eines Modells als Dreiecke, für Bewuchs
    pub fn surface(&self, name: &str) -> Result<Surface> {
        let key = self.face_key(name);
        let s = match self.faces.find(name, &key) {
            (Some(s), _) => return Ok(s),
            (_, Some(m)) => {
                Arc::new(m.triangles().map(|t| [t.a, t.b, t.c].map(|p| Vec3::new(p.x, p.y, p.z))).collect())
            }
            _ => Arc::new(self.mesh(name)?.surface()?),
        };
        self.faces.keep(name, key, |k| k.surface = Arc::downgrade(&s));
        Ok(s)
    }
    /// Dieselben Dreiecke als Hindernis
    pub fn solid(&self, name: &str) -> Result<Arc<TriMesh>> {
        let key = self.face_key(name);
        if let (_, Some(m)) = self.faces.find(name, &key) {
            return Ok(m);
        }
        let m = solid_mesh(&self.surface(name)?).with_context(|| format!("model '{name}' cannot be a collider"))?;
        let m = Arc::new(m);
        self.faces.keep(name, key, |k| k.solid = Arc::downgrade(&m));
        Ok(m)
    }
}
