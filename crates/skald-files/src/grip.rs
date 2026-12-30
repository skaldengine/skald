use crate::{Packs, disk, ends_before, inside, named};
use std::{
    borrow::Cow,
    fs::File,
    io::Result,
    path::{Path, PathBuf},
};

enum Source {
    Pack(&'static Packs, String),
    Disk(File, u64),
}
pub struct Grip {
    path: PathBuf,
    from: Source,
    first: Vec<u8>,
}
impl Grip {
    pub fn new(path: &Path, first: usize) -> Result<Self> {
        let path = path.to_path_buf();
        if let Some((packs, name)) = inside(&path) {
            return Ok(Self { path, from: Source::Pack(packs, name), first: vec![] });
        }
        let file = File::open(&path).map_err(named(&path))?;
        let size = file.metadata().map_err(named(&path))?.len();
        let mut start = vec![0; first.min(usize::try_from(size).unwrap_or(first))];
        disk::read_at(&file, &mut start, 0).map_err(named(&path))?;
        Ok(Self { path, from: Source::Disk(file, size), first: start })
    }
    pub fn range(&self, offset: u64, len: usize) -> Result<Cow<'_, [u8]>> {
        let (file, size) = match &self.from {
            Source::Pack(packs, name) => return packs.read_range(name, offset, len).map(Cow::Owned),
            Source::Disk(file, size) => (file, *size),
        };
        ends_before(&self.path.display(), size, offset, len)?;
        let held = usize::try_from(offset).ok().and_then(|at| self.first.get(at..)?.get(..len));
        if let Some(held) = held {
            return Ok(Cow::Borrowed(held));
        }
        let mut b = vec![0; len];
        disk::read_at(file, &mut b, offset).map_err(named(&self.path))?;
        Ok(Cow::Owned(b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::ErrorKind;

    #[test]
    fn a_grip_reads_the_same_as_one_part_after_the_other() {
        let f = std::env::temp_dir().join(format!("skald-grip-{}", std::process::id()));
        std::fs::write(&f, b"0123456789").unwrap();
        for first in [0, 4, 10, 1000] {
            let g = Grip::new(&f, first).unwrap();
            for (offset, len) in [(0, 0), (0, 4), (1, 3), (2, 6), (4, 6), (8, 2), (10, 0)] {
                assert_eq!(*g.range(offset, len).unwrap(), crate::read_range(&f, offset, len).unwrap(), "{first}");
            }
            for (offset, len) in [(4, 7), (0, usize::MAX), (11, 0), (u64::MAX, 1)] {
                assert_eq!(g.range(offset, len).unwrap_err().kind(), ErrorKind::UnexpectedEof, "{offset} {len}");
            }
        }
        std::fs::remove_file(&f).unwrap();
        assert_eq!(Grip::new(&f, 4).err().unwrap().kind(), ErrorKind::NotFound);
    }
}
