use super::bare;
use crate::bits::{Bad, Got, Reader, Writer};
use std::collections::BTreeSet;

const MOST: usize = 40;
const NAME: usize = 48;
const VERSION: usize = 16;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pack {
    name: String,
    version: String,
    sum: u64,
}
impl Pack {
    pub fn new(name: &str, version: &str, sum: u64) -> Self {
        let cut = |t: &str, most: usize| t.get(..most).unwrap_or(t).to_string();
        Self { name: cut(name, NAME), version: cut(version, VERSION), sum }
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn mark(&self) -> String {
        format!("{} {} {}", self.name, self.version, self.sum)
    }
}
pub(super) fn write(w: &mut Writer, all: &[Pack]) {
    let all = &all[..all.len().min(MOST)];
    w.put(all.len() as u32, 8);
    for p in all {
        w.text(&p.name);
        w.text(&p.version);
        w.long(p.sum);
    }
}
pub(super) fn read(r: &mut Reader) -> Got<Vec<Pack>> {
    let n = r.get(8)? as usize;
    if n > MOST {
        return Err(Bad("too many packages"));
    }
    let mut one =
        || -> Got<Pack> { Ok(Pack { name: bare(&r.text(NAME)?), version: bare(&r.text(VERSION)?), sum: r.long()? }) };
    (0..n).map(|_| one()).collect()
}
pub(super) fn differ(guest: &[Pack], server: &[Pack]) -> Option<String> {
    let server = &server[..server.len().min(MOST)];
    let names: BTreeSet<&str> = guest.iter().chain(server).map(Pack::name).collect();
    let find = |all: &[Pack], name: &str| all.iter().find(|p| p.name == name).cloned();
    names.into_iter().find_map(|name| {
        let what = match (find(guest, name), find(server, name)) {
            (Some(a), Some(b)) if a == b => return None,
            (Some(a), Some(b)) if a.version == b.version => {
                format!("is {} here and on the server, but with other files", a.version)
            }
            (Some(a), Some(b)) => format!("is {} here and {} on the server", a.version, b.version),
            (Some(a), None) => format!("is {} here and missing on the server", a.version),
            (None, b) => format!("is missing here and {} on the server", b.unwrap_or_default().version),
        };
        Some(format!("the package '{name}' {what}: copy the game with its packages from one side to the other"))
    })
}
