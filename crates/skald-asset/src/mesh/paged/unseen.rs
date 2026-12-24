//! Ein Netz für Rechner, die es nie zeichnen: Was daraus ein Hindernis macht und was seine Maße sind, bleibt, die Seiten
//! und die übrigen Stufen fallen weg. Eine solche Datei liest sich wie jede andere, nur ist nichts darauf zu sehen.
use super::{Figure, Model};
use crate::mesh::rays::RayLevel;
use anyhow::Result;
use std::path::Path;

impl Model {
    /// Nach `to` schreiben, was [`Self::info`] und [`Self::faces`] brauchen. Beide sagen danach dasselbe wie vorher
    pub fn unseen(&self, to: &Path) -> Result<Self> {
        let mut m = Self { info: self.info.clone(), grid: self.grid, ..Default::default() };
        let f = &self.figure;
        if !f.vertices.is_empty() {
            let near = self.near();
            m.figure = Figure {
                vertices: f.vertices.clone(),
                rt_indices: f.rt_indices[..near * 3].to_vec(),
                rt_materials: f.rt_materials[..near].to_vec(),
                ..Default::default()
            };
            return m.write(to, &[]);
        }
        let Some(l) = self.handy() else { return m.write(to, &[]) };
        m.parts = self.parts[l.first as usize..][..l.count as usize].to_vec();
        m.levels = vec![RayLevel { first: 0, ..*l }];
        let body = |p: &super::PartInfo| skald_files::read_range(&self.path, self.start + p.at, p.len as usize);
        let bodies: Vec<_> = m.parts.iter().map(body).collect::<Result<_, _>>()?;
        m.write(to, &bodies)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::{bumpy, saved};

    #[test]
    fn a_mesh_nobody_sees_stops_the_same_things() {
        let m = saved(&bumpy(420).cook(&[], &[]).unwrap(), "unseen");
        let to = m.path.with_file_name("small.skm");
        m.unseen(&to).unwrap();
        let small = Model::open(&to).unwrap();
        assert_eq!((small.pages.len(), small.levels.len()), (0, 1));
        assert!(small.faces().unwrap() == m.faces().unwrap() && !small.surface().unwrap().is_empty());
        let info = Model::info(&to).unwrap();
        assert_eq!((info.min, info.max, &info.materials), (m.info.min, m.info.max, &m.info.materials));
        let size = |p: &Path| std::fs::metadata(p).unwrap().len();
        assert!(size(&to) * 2 < size(&m.path), "{} of {}", size(&to), size(&m.path));
        std::fs::remove_dir_all(to.parent().unwrap()).unwrap();
    }
}
