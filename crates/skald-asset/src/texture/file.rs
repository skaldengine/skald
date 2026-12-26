use super::{TEX_VERSION, Texture};
use crate::packed;
use anyhow::{Context, Result, ensure};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use skald_files::Stream;
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
};

const MAGIC: &[u8; 4] = b"SKT2";
const TIGHT: u64 = 1 << 15;

#[derive(Serialize, Deserialize)]
struct Head {
    #[serde(flatten)]
    t: Texture,
    packed: Vec<u64>,
    bytes: u64,
}
impl Head {
    fn read(f: &mut impl Read, path: &Path) -> Result<(Self, u64)> {
        let mut b = [0; 8];
        f.read_exact(&mut b).with_context(|| format!("{} is damaged", path.display()))?;
        ensure!(&b[..4] == MAGIC, "{}: outdated texture format", path.display());
        let n = u32::from_le_bytes(b[4..].try_into()?) as usize;
        let head = packed::list::<u8>(f, n).with_context(|| format!("{} is damaged", path.display()))?;
        let h: Head = serde_json::from_slice(&head)?;
        ensure!(h.t.version == TEX_VERSION, "{}: outdated texture format", path.display());
        ensure!(h.whole(), "{} is damaged", path.display());
        Ok((h, 8 + n as u64))
    }
    fn whole(&self) -> bool {
        let from = &self.t.offsets;
        let all = self.packed.iter().try_fold(0u64, |s, n| s.checked_add(*n));
        from.len() == self.packed.len()
            && from.is_sorted()
            && from.last().is_some_and(|last| *last <= self.bytes)
            && all.is_some_and(|all| self.bytes / TIGHT <= all)
    }
    fn end(&self, m: usize) -> u64 {
        self.t.offsets.get(m + 1).copied().unwrap_or(self.bytes)
    }
}

impl Texture {
    pub fn save(&self, path: &Path) -> Result<()> {
        self.write(path, 3)
    }
    pub fn trim(from: &Path, to: &Path, top: u32) -> Result<bool> {
        renew(from)?;
        let (h, _) = Head::read(&mut open(from)?, from)?;
        if h.t.size[0].max(h.t.size[1]) <= top {
            return Ok(false);
        }
        Self::fit(from, top)?.0.write(to, 19)?;
        Ok(true)
    }
    fn write(&self, path: &Path, level: i32) -> Result<()> {
        let end = |m: usize| self.offsets.get(m + 1).map_or(self.data.len(), |o| *o as usize);
        let blocks: Vec<Vec<u8>> = (0..self.offsets.len())
            .into_par_iter()
            .map(|m| Ok(zstd::bulk::compress(&self.data[self.offsets[m] as usize..end(m)], level)?))
            .collect::<Result<_>>()?;
        let packed = blocks.iter().map(|b| b.len() as u64).collect();
        let t = Texture { data: vec![], ..self.clone() };
        let head = serde_json::to_vec(&Head { t, packed, bytes: self.data.len() as u64 })?;
        let tmp = skald_files::beside(path);
        let mut f = std::io::BufWriter::new(File::create(&tmp)?);
        f.write_all(MAGIC)?;
        f.write_all(&(head.len() as u32).to_le_bytes())?;
        f.write_all(&head)?;
        blocks.iter().rev().try_for_each(|b| f.write_all(b))?;
        f.into_inner().map_err(|e| e.into_error())?;
        Ok(std::fs::rename(tmp, path)?)
    }
    pub fn load(path: &Path) -> Result<Self> {
        Self::part(path, 0)
    }
    pub fn part(path: &Path, skip: usize) -> Result<Self> {
        Ok(Self::read(path, |_| skip)?.0)
    }
    pub fn fit(path: &Path, top: u32) -> Result<(Self, u32)> {
        Self::read(path, |full| (0..).find(|k| full >> k <= top).unwrap_or(0))
    }
    fn read(path: &Path, skip: impl FnOnce(u32) -> usize) -> Result<(Self, u32)> {
        renew(path)?;
        let mut f = open(path)?;
        let (h, at) = Head::read(&mut f, path)?;
        let full = h.t.size[0].max(h.t.size[1]);
        let skip = skip(full).min(h.t.offsets.len() - 1);
        let all = &h.packed[skip..];
        let raw = skald_files::read_range(path, at, all.iter().sum::<u64>() as usize)?;
        let mut data = vec![0u8; (h.bytes - h.t.offsets[skip]) as usize];
        let (mut from, mut to) = (&raw[..], &mut data[..]);
        let mut work = vec![];
        for (k, n) in all.iter().enumerate().rev() {
            let (a, rest) = from.split_at(*n as usize);
            let m = skip + k;
            let cut = to.len() - (h.end(m) - h.t.offsets[m]) as usize;
            let (left, b) = to.split_at_mut(cut);
            work.push((a, b));
            (from, to) = (rest, left);
        }
        work.into_par_iter().try_for_each(|(a, b)| -> Result<()> {
            let n = zstd::bulk::decompress_to_buffer(a, b)?;
            ensure!(n == b.len(), "{} is damaged", path.display());
            Ok(())
        })?;
        let offsets = h.t.offsets[skip..].iter().map(|o| o - h.t.offsets[skip]).collect();
        let size = [(h.t.size[0] >> skip).max(1), (h.t.size[1] >> skip).max(1), h.t.size[2]];
        Ok((Texture { size, offsets, data, ..h.t }, full))
    }
}

fn open(path: &Path) -> Result<Stream<'static>> {
    Ok(skald_files::open(path)?)
}

fn renew(path: &Path) -> Result<()> {
    let mut b = [0; 4];
    open(path)?.read_exact(&mut b).with_context(|| format!("{} is damaged", path.display()))?;
    if b != 0xFD2F_B528u32.to_le_bytes() {
        return Ok(());
    }
    let (mut z, head) = packed::open(path)?;
    let mut t: Texture = serde_json::from_slice(&head)?;
    ensure!(t.version == TEX_VERSION, "{}: outdated texture format", path.display());
    z.read_to_end(&mut t.data)?;
    drop(z);
    t.save(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Format;
    fn sample() -> Texture {
        let sizes = [64usize, 16, 16, 16];
        let offsets = [0, 64, 80, 96].to_vec();
        let data = (0..sizes.iter().sum::<usize>()).map(|i| (i * 7 % 251) as u8).collect();
        Texture { version: TEX_VERSION, format: Format::R8, size: [8, 8, 1], offsets, mean: [0.5; 4], data }
    }
    #[test]
    fn whole_and_coarse_parts() {
        let p = std::env::temp_dir().join("skald_texture_part.skt");
        let t = sample();
        t.save(&p).unwrap();
        let all = Texture::load(&p).unwrap();
        assert_eq!((all.size, &all.offsets, &all.data), (t.size, &t.offsets, &t.data));
        let (half, same) = (t.clone().halved(), Texture::part(&p, 1).unwrap());
        assert_eq!((half.size, half.offsets, half.data), (same.size, same.offsets, same.data));
        let part = Texture::part(&p, 2).unwrap();
        assert_eq!((part.size, part.offsets, &part.data[..]), ([2, 2, 1], vec![0, 16], &t.data[80..]));
        let (part, full) = Texture::fit(&p, 4).unwrap();
        assert_eq!((part.size, full), ([4, 4, 1], 8));
        assert_eq!(Texture::part(&p, 9).unwrap().size, [1, 1, 1]);
    }
    #[test]
    fn a_trimmed_copy_is_the_coarse_part() {
        let d = std::env::temp_dir();
        let [from, to] = ["a", "b"].map(|n| d.join(format!("skald_texture_trim_{n}.skt")));
        std::fs::remove_file(&to).ok();
        sample().save(&from).unwrap();
        assert!(!Texture::trim(&from, &to, 8).unwrap() && !to.exists());
        assert!(Texture::trim(&from, &to, 4).unwrap());
        let (part, all) = (Texture::load(&to).unwrap(), sample());
        assert_eq!((part.size, part.offsets, &part.data[..]), ([4, 4, 1], vec![0, 16, 32], &all.data[64..]));
        assert_eq!(Texture::fit(&to, 64).unwrap().1, 4);
    }
    #[test]
    fn sizes_that_do_not_fit_the_file_are_errors() {
        let p = std::env::temp_dir().join(format!("skald_texture_sizes_{}.skt", std::process::id()));
        let good = || Head { t: sample(), packed: vec![20; 4], bytes: 112 };
        let says = |n: Option<u32>, h: &Head| {
            let head = serde_json::to_vec(h).unwrap();
            let n = n.unwrap_or(head.len() as u32);
            std::fs::write(&p, [&MAGIC[..], &n.to_le_bytes(), &head, &[0; 80]].concat()).unwrap();
            format!("{:#}", Texture::load(&p).err().expect("an error"))
        };
        assert!(says(Some(u32::MAX), &good()).contains("is damaged"));
        let changes: [(&str, fn(&mut Head)); 6] = [
            ("bytes", |h| h.bytes = 1 << 40),
            ("no bytes", |h| h.bytes = 0),
            ("packed", |h| h.packed[1] = u64::MAX),
            ("one packed", |h| h.packed.truncate(1)),
            ("order", |h| h.t.offsets[1] = 90),
            ("none", |h| (h.t.offsets, h.packed) = Default::default()),
        ];
        for (what, change) in changes {
            let mut h = good();
            change(&mut h);
            assert!(says(None, &h).contains("is damaged"), "{what}");
        }
        let mut long = good();
        long.packed[3] = 1 << 40;
        assert!(says(None, &long).contains("has only"));
        std::fs::remove_file(p).unwrap();
    }
    #[test]
    fn old_files_are_rewritten() {
        let p = std::env::temp_dir().join("skald_texture_old.skt");
        let t = sample();
        packed::save(&p, 1, &t, &[&t.data]).unwrap();
        assert_eq!(Texture::part(&p, 1).unwrap().data, t.data[64..]);
        assert_eq!(&std::fs::read(&p).unwrap()[..4], MAGIC);
    }
}
