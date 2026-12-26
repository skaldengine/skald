use anyhow::{Context, Result};
use bytemuck::Pod;
use skald_files::Stream;
use std::{
    fs::File,
    io::{BufReader, Read, Write},
    path::Path,
};

const STEP: usize = 16 << 20;

pub(crate) fn save(path: &Path, level: i32, head: &impl serde::Serialize, parts: &[&[u8]]) -> Result<()> {
    let head = serde_json::to_vec(head)?;
    let tmp = skald_files::beside(path);
    let mut z = zstd::Encoder::new(File::create(&tmp)?, level)?;
    z.multithread(4).ok();
    z.write_all(&(head.len() as u32).to_le_bytes())?;
    z.write_all(&head)?;
    for p in parts {
        z.write_all(p)?;
    }
    z.finish()?;
    std::fs::rename(tmp, path)?;
    Ok(())
}

pub(crate) fn open(path: &Path) -> Result<(zstd::Decoder<'static, BufReader<Stream<'static>>>, Vec<u8>)> {
    let mut z = zstd::Decoder::new(skald_files::open(path)?)?;
    let mut n = [0; 4];
    z.read_exact(&mut n)?;
    let head = list(&mut z, u32::from_le_bytes(n) as usize)?;
    Ok((z, head))
}

pub(crate) fn list<T: Pod>(from: &mut impl Read, n: usize) -> Result<Vec<T>> {
    let step = STEP / size_of::<T>();
    let mut v = Vec::with_capacity(n.min(step));
    while v.len() < n {
        let at = v.len();
        v.resize(n.min(at + step), T::zeroed());
        from.read_exact(bytemuck::cast_slice_mut(&mut v[at..])).context("the file is incomplete")?;
    }
    v.shrink_to_fit();
    Ok(v)
}

pub(crate) fn unpack(z: &[u8], n: usize) -> Result<Vec<u8>> {
    let mut v = Vec::with_capacity(n.min(z.len().saturating_mul(8)));
    zstd::Decoder::new(z)?.take((n as u64).saturating_add(1)).read_to_end(&mut v)?;
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_list_is_never_longer_than_its_file() {
        let b: Vec<u8> = (0..STEP + 99).map(|i| (i % 251) as u8).collect();
        assert!(list::<u8>(&mut &b[..], b.len()).unwrap() == b);
        assert_eq!(list::<[u16; 3]>(&mut &b[..], 2).unwrap(), [[256, 770, 1284], [1798, 2312, 2826]]);
        assert!(list::<u8>(&mut &b[..], 0).unwrap().is_empty());
        for n in [b.len() + 1, usize::MAX] {
            assert!(list::<u8>(&mut &b[..], n).unwrap_err().to_string().contains("incomplete"), "{n}");
        }
        assert!(list::<[f32; 14]>(&mut &b[..], usize::MAX).is_err());
    }
    #[test]
    fn a_block_gives_what_it_holds() {
        let b: Vec<u8> = (0..9000).map(|i| (i / 40) as u8).collect();
        let z = zstd::bulk::compress(&b, 3).unwrap();
        assert!(unpack(&z, b.len()).unwrap() == b && unpack(&z, usize::MAX).unwrap() == b);
        assert_eq!(unpack(&z, 100).unwrap().len(), 101);
        assert!(unpack(&z[..z.len() - 5], b.len()).is_err() && unpack(b"none", 9).is_err());
    }
    #[test]
    fn a_head_longer_than_its_file_is_an_error() {
        let p = std::env::temp_dir().join(format!("skald_packed_{}", std::process::id()));
        for (n, good) in [(5, true), (6, false), (u32::MAX, false)] {
            let b = [&n.to_le_bytes()[..], b"[1,2]"].concat();
            std::fs::write(&p, zstd::bulk::compress(&b, 3).unwrap()).unwrap();
            assert_eq!(open(&p).is_ok(), good, "{n}");
        }
        std::fs::remove_file(p).unwrap();
    }
}
