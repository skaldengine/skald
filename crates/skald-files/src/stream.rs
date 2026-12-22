//! Eine Datei der Reihe nach lesen, lose oder aus einem Paket.
use crate::packs::{File, Packs};
use std::io::{Error, ErrorKind, Read, Result, Seek, SeekFrom};

pub enum Stream<'a> {
    Disk(std::fs::File),
    Pack(Packed<'a>),
}
pub struct Packed<'a> {
    packs: &'a Packs,
    file: &'a File,
    pos: u64,
    /// Der Block, in dem zuletzt gelesen wurde
    buf: Vec<u8>,
    have: Option<u64>,
}
impl<'a> Stream<'a> {
    pub(crate) fn packed(packs: &'a Packs, file: &'a File) -> Self {
        Self::Pack(Packed { packs, file, pos: 0, buf: vec![], have: None })
    }
}
impl Read for Packed<'_> {
    fn read(&mut self, out: &mut [u8]) -> Result<usize> {
        if self.pos >= self.file.size || out.is_empty() {
            return Ok(0);
        }
        let b = self.file.block_size();
        let i = self.pos / b;
        if self.have != Some(i) {
            self.have = None;
            self.buf.resize((self.file.size - i * b).min(b) as usize, 0);
            self.packs.piece(self.file, i as usize, 0, &mut self.buf)?;
            self.have = Some(i);
        }
        let rest = &self.buf[(self.pos % b) as usize..];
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
