use anyhow::{Context, Result, bail, ensure};
use std::io::{ErrorKind, Read, Seek, SeekFrom};

const HEAD: u32 = 1 << 20;
const ROW: usize = 16;
const LARGEST: u32 = 8192;

pub struct Described {
    pub size: [u32; 2],
    pub rate: f64,
    pub places: Vec<(u64, u32)>,
}
struct Track {
    nr: usize,
    size: [u32; 2],
    rate: f64,
}

fn number(b: &[u8], at: usize) -> Result<u32> {
    let all = b.get(at..at + 4).context("its description is cut off")?;
    Ok(u32::from_le_bytes([all[0], all[1], all[2], all[3]]))
}
fn name(b: &[u8], at: usize) -> &[u8] {
    b.get(at..at + 4).unwrap_or_default()
}
fn chunk(f: &mut impl Read) -> Result<Option<([u8; 4], u32)>> {
    let mut b = [0; 8];
    match f.read_exact(&mut b) {
        Ok(()) => Ok(Some(([b[0], b[1], b[2], b[3]], number(&b, 4)?))),
        Err(e) if e.kind() == ErrorKind::UnexpectedEof => Ok(None),
        Err(e) => Err(e.into()),
    }
}
fn part(f: &mut impl Read, len: u32) -> Result<Vec<u8>> {
    let mut b = vec![];
    f.take(len.into()).read_to_end(&mut b)?;
    ensure!(b.len() == len as usize, "the file ends too early");
    Ok(b)
}

pub fn read(f: &mut (impl Read + Seek)) -> Result<Described> {
    let (Some((kind, whole)), form) = (chunk(f)?, part(f, 4)) else { bail!("the file is empty") };
    ensure!(&kind == b"RIFF" && form.is_ok_and(|f| f == b"AVI "), "this is no AVI file");
    let end = 8 + u64::from(whole);
    let (mut track, mut movie, mut list, mut at) = (None, None, None, 12);
    while at + 8 <= end {
        f.seek(SeekFrom::Start(at))?;
        let Some((id, len)) = chunk(f)? else { break };
        match &id {
            b"LIST" => match &part(f, 4)?[..] {
                b"hdrl" => track = Some(head(&part(f, len.saturating_sub(4).min(HEAD))?)?),
                b"movi" => movie = Some(at + 8),
                _ => {}
            },
            b"idx1" => list = Some(part(f, len)?),
            _ => {}
        }
        at += 8 + u64::from(len) + u64::from(len & 1);
    }
    f.seek(SeekFrom::Start(end + u64::from(whole & 1)))?;
    ensure!(!chunk(f)?.is_some_and(|c| &c.0 == b"RIFF"), "it is larger than 1 GB, use fewer or smaller pictures");
    let t = track.context("it does not say how its pictures are stored")?;
    let (movie, list) = (movie.context("it has no pictures")?, list.context("the list of its pictures is missing")?);
    let places = places(f, movie, &list, t.nr)?;
    Ok(Described { size: t.size, rate: t.rate, places })
}
fn head(b: &[u8]) -> Result<Track> {
    let (mut at, mut nr) = (0, 0);
    while at + 12 <= b.len() {
        let (id, len) = (name(b, at), number(b, at + 4)? as usize);
        if id == b"LIST" && name(b, at + 8) == b"strl" {
            let all = b.get(at + 12..(at + 8).saturating_add(len)).context("its description is cut off")?;
            if let Some(t) = track(all, nr)? {
                return Ok(t);
            }
            nr += 1;
        }
        at = at.saturating_add(8 + len + (len & 1));
    }
    bail!("it has no pictures")
}
fn track(b: &[u8], nr: usize) -> Result<Option<Track>> {
    let (mut at, mut rate) = (0, None);
    while at + 8 <= b.len() {
        let (id, len) = (name(b, at), number(b, at + 4)? as usize);
        let own = b.get(at + 8..).unwrap_or_default();
        if id == b"strh" {
            if name(own, 0) != b"vids" {
                return Ok(None);
            }
            let (scale, per) = (number(own, 20)?, number(own, 24)?);
            ensure!(scale > 0 && per > 0, "it does not say how many pictures a second has");
            rate = Some(f64::from(per) / f64::from(scale));
        } else if id == b"strf" {
            let (size, coded) = ([number(own, 4)?, number(own, 8)?], name(own, 16));
            let named = String::from_utf8_lossy(coded);
            ensure!(coded.eq_ignore_ascii_case(b"MJPG"), "its pictures are stored as '{named}' and not as JPEG");
            let [w, h] = size;
            ensure!((1..=LARGEST).contains(&w) && (1..=LARGEST).contains(&h), "{w} × {h} points do not work");
            let rate = rate.context("its description is out of order")?;
            ensure!((1.0..=240.0).contains(&rate), "{rate} pictures in a second do not work, use 1 to 240");
            return Ok(Some(Track { nr, size, rate }));
        }
        at = at.saturating_add(8 + len + (len & 1));
    }
    Ok(None)
}
fn places(f: &mut (impl Read + Seek), movie: u64, list: &[u8], nr: usize) -> Result<Vec<(u64, u32)>> {
    let mine = format!("{nr:02}");
    let is_mine = |id: &[u8]| id.starts_with(mine.as_bytes()) && (id.ends_with(b"dc") || id.ends_with(b"db"));
    let rows: Vec<&[u8]> = list.chunks_exact(ROW).filter(|r| is_mine(&r[..4])).collect();
    let first = number(rows.first().context("it has no pictures")?, 8)?;
    f.seek(SeekFrom::Start(movie + u64::from(first)))?;
    let from = if chunk(f)?.is_some_and(|c| is_mine(&c.0)) { movie } else { 0 };
    let mut out: Vec<(u64, u32)> = vec![];
    for r in rows {
        let (at, len) = (from + u64::from(number(r, 8)?) + 8, number(r, 12)?);
        let same = out.last().copied().filter(|_| len == 0);
        out.push(same.unwrap_or((at, len)));
    }
    Ok(out)
}
