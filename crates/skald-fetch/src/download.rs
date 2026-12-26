use crate::{
    disk::{self, Mode, Open, Sink},
    fail::{At, Code, Fail, Result, clean},
    login::Login,
    net::{Ask, Net, good, header, of_body},
    watch::{Stage, Watch, tell},
};
use md5::Md5;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read},
    path::Path,
    time::{Duration, Instant},
};
use ureq::{Body, http::Response};

const TRIES: u32 = 4;

pub(crate) struct Load<'a> {
    pub net: &'a Net,
    pub open: Open,
    pub url: &'a str,
    pub login: Option<&'a Login>,
    pub to: &'a Path,
    pub watch: Watch<'a>,
}

#[derive(Clone, Copy)]
pub(crate) enum Told<'a> {
    Sha256(&'a str),
    Md5(&'a str),
}

impl Told<'_> {
    fn text(&self) -> &str {
        match self {
            Self::Sha256(text) | Self::Md5(text) => text,
        }
    }
    fn hash(&self) -> Hash {
        match self {
            Self::Sha256(_) => Hash::Sha256(Sha256::new()),
            Self::Md5(_) => Hash::Md5(Md5::new()),
        }
    }
}

enum Hash {
    Sha256(Sha256),
    Md5(Md5),
}

impl Hash {
    fn update(&mut self, bytes: &[u8]) {
        match self {
            Self::Sha256(hash) => hash.update(bytes),
            Self::Md5(hash) => hash.update(bytes),
        }
    }
    fn hex(self) -> String {
        match self {
            Self::Sha256(hash) => disk::hex(&hash.finalize()),
            Self::Md5(hash) => disk::hex(&hash.finalize()),
        }
    }
}

enum End {
    Whole(u64, String),
    Again,
}

struct Flow<'a> {
    load: &'a Load<'a>,
    part: &'a Path,
    hash: Hash,
    done: u64,
    most: u64,
    total: u64,
}

impl Load<'_> {
    pub(crate) fn exact(&self, size: u64, told: Told) -> Result<()> {
        disk::folder_of(self.to)?;
        let part = disk::beside(self.to, ".part");
        let (mut lost, mut spoiled, mut again) = (0, 0, 0);
        let mut resume = true;
        loop {
            match self.attempt(&part, size, told, resume) {
                Ok(End::Whole(have, sum)) if have == size && sum == told.text() => {
                    return disk::patient(|| fs::rename(&part, self.to)).at(self.to);
                }
                Ok(End::Whole(have, _)) => {
                    disk::remove(&part)?;
                    spoiled += 1;
                    resume = false;
                    if spoiled > 1 {
                        return Err(self.spoiled(have, size));
                    }
                }
                Ok(End::Again) => {
                    disk::remove(&part)?;
                    again += 1;
                    resume = false;
                    if again > 2 {
                        let text = format!("{} does not say which part of the file it sends", clean(self.url));
                        return Err(Fail::new(Code::Answer, text));
                    }
                }
                Err(e) if e.passes() && lost + 1 < TRIES => {
                    lost += 1;
                    resume = true;
                    self.wait(lost)?;
                }
                Err(e) => return Err(tidy(e, &part)),
            }
        }
    }
    pub(crate) fn loose(&self, most: u64) -> Result<()> {
        disk::folder_of(self.to)?;
        let part = disk::beside(self.to, ".part");
        let mut lost = 0;
        loop {
            let mut flow = self.flow(&part, Told::Sha256(""), most, 0);
            let end = self.ask(&[]).and_then(|mut answer| {
                good(answer.status().as_u16(), self.url)?;
                flow.take(&mut answer, Mode::Fresh)
            });
            match end {
                Ok(true) => return disk::patient(|| fs::rename(&part, self.to)).at(self.to),
                Ok(false) => {
                    disk::remove(&part)?;
                    let (url, most) = (clean(self.url), most >> 20);
                    let text = format!("{url} is larger than {most} MB, Skald does not load that");
                    return Err(Fail::new(Code::Archive, text));
                }
                Err(e) if e.passes() && lost + 1 < TRIES => {
                    lost += 1;
                    self.wait(lost)?;
                }
                Err(e) => {
                    disk::remove(&part)?;
                    return Err(e);
                }
            }
        }
    }
    fn ask(&self, headers: &[(&str, &str)]) -> Result<Response<Body>> {
        let mut all = vec![("Accept-Encoding", "identity")];
        all.extend_from_slice(headers);
        self.net.ask(&Ask { url: self.url, login: self.login, headers: &all, limit: None })
    }
    fn flow<'a>(&'a self, part: &'a Path, told: Told, most: u64, total: u64) -> Flow<'a> {
        Flow { load: self, part, hash: told.hash(), done: 0, most, total }
    }
    fn wait(&self, lost: u32) -> Result<()> {
        let end = Instant::now() + self.net.pause * (1 << (lost - 1));
        loop {
            tell(self.watch, Stage::Waiting, 0, 0)?;
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(());
            }
            std::thread::sleep(left.min(Duration::from_millis(50)));
        }
    }
    fn attempt(&self, part: &Path, size: u64, told: Told, resume: bool) -> Result<End> {
        let mut flow = self.flow(part, told, size, size);
        let have = fs::metadata(part).map_or(0, |m| m.len());
        if resume && have > 0 && have <= size {
            flow.take_in()?;
        }
        let start = flow.done;
        tell(self.watch, Stage::Loading, start, size)?;
        if start == size {
            return Ok(flow.end());
        }
        let range = format!("bytes={start}-");
        let headers = [("Range", range.as_str())];
        let mut answer = self.ask(&headers[..usize::from(start > 0)])?;
        let mode = match answer.status().as_u16() {
            206 if start > 0 => {
                if header(&answer, "content-range").as_deref().and_then(range_start) != Some(start) {
                    return Ok(End::Again);
                }
                Mode::More
            }
            200 => {
                let length = header(&answer, "content-length").and_then(|text| text.parse().ok());
                if let Some(length) = length.filter(|length| *length != size) {
                    return Ok(End::Whole(length, String::new()));
                }
                flow = self.flow(part, told, size, size);
                Mode::Fresh
            }
            416 => return Ok(End::Again),
            status => {
                good(status, self.url)?;
                let text = format!("{} sends a part of the file that nobody asked for", clean(self.url));
                return Err(Fail::new(Code::Answer, text));
            }
        };
        let within = flow.take(&mut answer, mode)?;
        if within && flow.done < size {
            let (url, done) = (clean(self.url), flow.done);
            let text = format!("the connection broke after {done} of {size} bytes of {url}. Try again");
            return Err(Fail::new(Code::Offline, text));
        }
        Ok(flow.end())
    }
    fn spoiled(&self, have: u64, size: u64) -> Fail {
        let what = match have.cmp(&size) {
            std::cmp::Ordering::Equal => "its checksum is a different one".into(),
            std::cmp::Ordering::Greater => format!("it has more than {size} bytes"),
            std::cmp::Ordering::Less => format!("it has only {have} of {size} bytes"),
        };
        let url = clean(self.url);
        Fail::new(
            Code::Spoiled,
            format!("{url} is not the file that the list describes: {what}. Nothing was installed"),
        )
    }
}

impl Flow<'_> {
    fn end(self) -> End {
        End::Whole(self.done, self.hash.hex())
    }
    fn take_in(&mut self) -> Result<()> {
        let mut file = File::open(self.part).at(self.part)?.take(self.most);
        let mut buffer = vec![0; 256 << 10];
        loop {
            tell(self.load.watch, Stage::Checking, self.done, self.total)?;
            match file.read(&mut buffer).at(self.part)? {
                0 => return Ok(()),
                n => {
                    self.hash.update(&buffer[..n]);
                    self.done += n as u64;
                }
            }
        }
    }
    fn take(&mut self, answer: &mut Response<Body>, mode: Mode) -> Result<bool> {
        let mut to = (self.load.open)(self.part, mode).at(self.part)?;
        let mut from = answer.body_mut().with_config().limit(u64::MAX).reader();
        self.copy(&mut from, to.as_mut())
    }
    fn copy(&mut self, from: &mut dyn Read, to: &mut dyn Sink) -> Result<bool> {
        let mut buffer = vec![0; 128 << 10];
        loop {
            tell(self.load.watch, Stage::Loading, self.done, self.total)?;
            let n = match from.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(of_body(&ureq::Error::Io(e), self.load.url)),
            };
            self.done += n as u64;
            if self.done > self.most {
                return Ok(false);
            }
            to.write_all(&buffer[..n]).at(self.part)?;
            self.hash.update(&buffer[..n]);
        }
        to.settle().at(self.part)?;
        Ok(true)
    }
}

fn tidy(e: Fail, part: &Path) -> Fail {
    if e.code == Code::Full {
        disk::remove(part).ok();
    }
    e
}

pub(crate) fn range_start(text: &str) -> Option<u64> {
    let (range, _) = text.trim().strip_prefix("bytes")?.trim_start().split_once('/')?;
    range.split_once('-')?.0.trim().parse().ok()
}
