use crate::{
    fail::{At, Fail, Result},
    watch::{Stage, Watch, tell},
};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, TryLockError},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering::Relaxed},
    time::{Duration, Instant},
};

pub(crate) trait Sink: Write {
    fn settle(&mut self) -> io::Result<()>;
}

impl Sink for File {
    fn settle(&mut self) -> io::Result<()> {
        self.sync_all()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    New,
    Fresh,
    More,
}

pub(crate) type Open = fn(&Path, Mode) -> io::Result<Box<dyn Sink>>;

pub(crate) fn open(path: &Path, mode: Mode) -> io::Result<Box<dyn Sink>> {
    let mut how = File::options();
    match mode {
        Mode::New => how.write(true).create_new(true),
        Mode::Fresh => how.write(true).create(true).truncate(true),
        Mode::More => how.append(true),
    };
    Ok(Box::new(how.open(path)?))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn short(text: &str) -> String {
    hex(&Sha256::digest(text.as_bytes()))[..16].into()
}

pub(crate) fn beside(path: &Path, more: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(more);
    name.into()
}

const FILE: Duration = Duration::from_secs(3);
const FOLDER: Duration = Duration::from_secs(30);

pub(crate) fn patient<T>(act: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    patient_for(FILE, act, || true)
}

fn patient_for<T>(
    most: Duration,
    mut act: impl FnMut() -> io::Result<T>,
    mut go_on: impl FnMut() -> bool,
) -> io::Result<T> {
    let started = Instant::now();
    loop {
        match act() {
            Err(e) if cfg!(windows) && may_pass(&e) && started.elapsed() < most && go_on() => {
                std::thread::sleep(Duration::from_millis(50));
            }
            r => return r,
        }
    }
}

pub(crate) fn move_folder(from: &Path, to: &Path, watch: Watch) -> Result<()> {
    let mut told = Ok(());
    let moved = patient_for(
        FOLDER,
        || fs::rename(from, to),
        || {
            told = tell(watch, Stage::Waiting, 0, 0);
            told.is_ok() && !to.exists()
        },
    );
    told?;
    moved.at(to)
}

fn may_pass(e: &io::Error) -> bool {
    e.kind() == io::ErrorKind::PermissionDenied || matches!(e.raw_os_error(), Some(32 | 33))
}

pub(crate) fn remove(path: &Path) -> Result<()> {
    let there = fs::symlink_metadata(path);
    let act = || match &there {
        Ok(m) if m.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(_) => Ok(()),
    };
    match patient(act) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(Fail::file(&e, path)),
        _ => Ok(()),
    }
}

pub(crate) fn folder_of(path: &Path) -> Result<()> {
    let folder = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(folder).at(folder)
}

pub(crate) fn write_whole(path: &Path, bytes: &[u8]) -> Result<()> {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    folder_of(path)?;
    let new = beside(path, &format!(".{}-{}", std::process::id(), COUNT.fetch_add(1, Relaxed)));
    let written = fs::write(&new, bytes).and_then(|()| patient(|| fs::rename(&new, path)));
    if written.is_err() {
        fs::remove_file(&new).ok();
    }
    written.at(path)
}

pub(crate) struct Held(#[allow(dead_code)] File);

pub(crate) fn hold(path: &Path, watch: Watch) -> Result<Held> {
    folder_of(path)?;
    let file = File::options().create(true).truncate(false).write(true).open(path).at(path)?;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(Held(file)),
            Err(TryLockError::Error(e)) => return Err(Fail::file(&e, path)),
            Err(TryLockError::WouldBlock) => {
                tell(watch, Stage::Waiting, 0, 0)?;
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
}
