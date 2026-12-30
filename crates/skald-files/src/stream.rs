use crate::{layer::File, packs::Packs, part_of, read_range};
use std::{
    io::{Error, ErrorKind, Read, Result, Seek, SeekFrom},
    path::Path,
};

pub enum Stream<'a> {
    Disk(std::fs::File),
    Pack(Packed<'a>),
}
pub struct Packed<'a> {
    packs: &'a Packs,
    file: &'a File,
    pos: u64,
    buf: Vec<u8>,
    at: u64,
}
const AHEAD: u64 = 2 << 20;

impl<'a> Stream<'a> {
    pub(crate) fn packed(packs: &'a Packs, file: &'a File) -> Self {
        Self::Pack(Packed { packs, file, pos: 0, buf: vec![], at: 0 })
    }
    pub fn part(&self, p: &Path, offset: u64, len: usize) -> Result<Vec<u8>> {
        match self {
            Self::Disk(f) => part_of(f, p, offset, len),
            Self::Pack(_) => read_range(p, offset, len),
        }
    }
}
impl Packed<'_> {
    fn fill(&mut self) -> Result<()> {
        let b = self.file.block_size();
        let next = !self.buf.is_empty() && self.pos == self.at + self.buf.len() as u64;
        let n = if next { (self.buf.len() as u64 * 2).min(AHEAD) } else { b };
        self.at = self.pos / b * b;
        self.buf.resize(n.min(self.file.size - self.at) as usize, 0);
        self.packs.range(self.file, self.at, &mut self.buf).inspect_err(|_| self.buf.clear())
    }
}
impl Read for Packed<'_> {
    fn read(&mut self, out: &mut [u8]) -> Result<usize> {
        if self.pos >= self.file.size || out.is_empty() {
            return Ok(0);
        }
        if !(self.at..self.at + self.buf.len() as u64).contains(&self.pos) {
            self.fill()?;
        }
        let rest = &self.buf[(self.pos - self.at) as usize..];
        let n = rest.len().min(out.len());
        out[..n].copy_from_slice(&rest[..n]);
        self.pos += n as u64;
        Ok(n)
    }
}
impl Read for Stream<'_> {
    fn read(&mut self, out: &mut [u8]) -> Result<usize> {
        match self {
            Self::Disk(f) => f.read(out),
            Self::Pack(p) => p.read(out),
        }
    }
}
impl Seek for Stream<'_> {
    fn seek(&mut self, to: SeekFrom) -> Result<u64> {
        let p = match self {
            Self::Disk(f) => return f.seek(to),
            Self::Pack(p) => p,
        };
        let at = match to {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::End(n) => p.file.size.checked_add_signed(n),
            SeekFrom::Current(n) => p.pos.checked_add_signed(n),
        };
        p.pos = at.ok_or_else(|| Error::new(ErrorKind::InvalidInput, "seek before the start of the file"))?;
        Ok(p.pos)
    }
}
