use parking_lot::Mutex;
use std::{
    cell::Cell,
    path::{Path, PathBuf},
    ptr::null_mut,
    sync::atomic::{AtomicPtr, Ordering::SeqCst},
};

pub(super) const SURE: u8 = b'!';
pub(super) const FIRST: u8 = b'?';
pub(super) const MORE: u8 = b'+';
const ROOM: usize = 64;

static KEPT: Mutex<Vec<&'static Note>> = Mutex::new(vec![]);
static RUNNING: [AtomicPtr<Note>; ROOM] = [const { AtomicPtr::new(null_mut()) }; ROOM];

#[derive(Clone, Copy)]
enum Mine {
    Never,
    Nothing,
    Now(*const Note),
}
thread_local! {
    static MINE: Cell<Mine> = const { Cell::new(Mine::Never) };
}

pub(super) struct Note {
    file: PathBuf,
    program: String,
    lines: [Vec<u8>; 3],
    #[cfg(windows)]
    path: Vec<u16>,
}
impl Note {
    pub fn keep(file: &Path, who: &str, program: &str) -> &'static Self {
        let line = |kind: u8| format!("{}\t{who}\t{program}\n", kind as char).into_bytes();
        let lines = [SURE, FIRST, MORE].map(line);
        let mut kept = KEPT.lock();
        if let Some(n) = kept.iter().copied().find(|n| n.program == program && n.lines == lines && n.file == file) {
            return n;
        }
        let new: &'static Self = Box::leak(Box::new(Self {
            file: file.into(),
            program: program.into(),
            lines,
            #[cfg(windows)]
            path: wide(file),
        }));
        kept.push(new);
        new
    }
    pub fn parse<'a>(line: &'a str, who: &str) -> Option<(u8, &'a str)> {
        let mut parts = line.splitn(3, '\t');
        let kind = *parts.next()?.as_bytes().first()?;
        let same = parts.next()? == who && [SURE, FIRST, MORE].contains(&kind);
        Some((kind, parts.next()?)).filter(|_| same)
    }
    pub fn write(&self, kind: u8) {
        let line = self.lines.iter().find(|l| l[0] == kind);
        line.into_iter().for_each(|l| self.append(l));
    }
    #[cfg(windows)]
    fn append(&self, line: &[u8]) {
        unsafe {
            let f = CreateFileW(self.path.as_ptr(), APPEND, SHARED, std::ptr::null(), ALWAYS, NORMAL, null_mut());
            if f as isize != -1 {
                WriteFile(f, line.as_ptr(), line.len() as u32, &mut 0, null_mut());
                CloseHandle(f);
            }
        }
    }
    #[cfg(not(windows))]
    fn append(&self, line: &[u8]) {
        use std::{fs::OpenOptions, io::Write};
        let f = OpenOptions::new().append(true).create(true).open(&self.file);
        f.and_then(|mut f| f.write_all(line)).ok();
    }
}
#[cfg(windows)]
fn wide(file: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    let file = std::path::absolute(file).unwrap_or_else(|_| file.into());
    file.as_os_str().encode_wide().chain([0]).collect()
}
#[cfg(windows)]
const APPEND: u32 = 4;
#[cfg(windows)]
const SHARED: u32 = 1 | 2;
#[cfg(windows)]
const ALWAYS: u32 = 4;
#[cfg(windows)]
const NORMAL: u32 = 0x80;
#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileW(
        name: *const u16,
        access: u32,
        share: u32,
        security: *const std::ffi::c_void,
        how: u32,
        flags: u32,
        like: *mut std::ffi::c_void,
    ) -> *mut std::ffi::c_void;
    fn WriteFile(
        file: *mut std::ffi::c_void,
        from: *const u8,
        bytes: u32,
        wrote: *mut u32,
        later: *mut std::ffi::c_void,
    ) -> i32;
    fn CloseHandle(file: *mut std::ffi::c_void) -> i32;
}

pub(super) struct Making {
    place: Option<usize>,
    before: Mine,
}
impl Making {
    pub fn new(note: &'static Note) -> Self {
        let to = std::ptr::from_ref(note).cast_mut();
        let place = RUNNING.iter().position(|r| r.compare_exchange(null_mut(), to, SeqCst, SeqCst).is_ok());
        Self { place, before: MINE.replace(Mine::Now(note)) }
    }
}
impl Drop for Making {
    fn drop(&mut self) {
        MINE.set(if let Mine::Never = self.before { Mine::Nothing } else { self.before });
        self.place.into_iter().for_each(|i| RUNNING[i].store(null_mut(), SeqCst));
    }
}

pub fn is_making() -> bool {
    crate::LOAD.is_busy() || crate::rt::is_under_way() || running().next().is_some()
}
fn running() -> impl Iterator<Item = &'static Note> {
    RUNNING.iter().filter_map(|r| unsafe { r.load(SeqCst).as_ref() })
}
pub fn remember_death(in_the_engine: bool) -> Option<&'static str> {
    match MINE.try_with(Cell::get).unwrap_or(Mine::Never) {
        Mine::Now(n) => {
            let n: &'static Note = unsafe { &*n };
            n.write(SURE);
            Some(&n.program)
        }
        Mine::Never if !in_the_engine => {
            running().enumerate().for_each(|(i, n)| n.write(if i == 0 { FIRST } else { MORE }));
            None
        }
        _ => None,
    }
}
