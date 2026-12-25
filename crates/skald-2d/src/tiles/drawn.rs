use super::{MapDesc, Read, Tiled, ldtk};
use anyhow::Result;

pub fn is_drawn(file: &str) -> bool {
    file.ends_with(".tmj") || is_ldtk(file)
}
pub(super) fn is_ldtk(file: &str) -> bool {
    file.split('#').next().is_some_and(|f| f.ends_with(".ldtk"))
}
pub fn classes(file: &str, read: Read) -> Result<Vec<String>> {
    if is_ldtk(file) { ldtk::classes(file, read) } else { Tiled::classes(file, read) }
}
pub fn open(d: &MapDesc, texels: f32, read: Read) -> Result<Tiled> {
    let texels = d.texels.unwrap_or(texels);
    let mut t = match is_ldtk(&d.file) {
        true => ldtk::load(d, texels, read)?,
        false => Tiled::load(&d.file, d.pos.into(), texels, read)?,
    };
    for o in &mut t.things {
        if let Some(n) = d.things.get(&o.class) {
            o.class = n.clone();
        }
    }
    t.things.retain(|o| !o.class.is_empty());
    Ok(t)
}
