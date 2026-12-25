"""Puts stand-ins where the crates of today stop, so that crates.py sees what lies behind. Only for a copy that is
thrown away: python3 tests/web/ahead.py --really"""

import sys
from pathlib import Path

STUBS = {
    "intel_tex_2": """
pub struct RgbaSurface<'a> { pub data: &'a [u8], pub width: u32, pub height: u32, pub stride: u32 }
pub struct RgSurface<'a> { pub data: &'a [u8], pub width: u32, pub height: u32, pub stride: u32 }
pub struct RSurface<'a> { pub data: &'a [u8], pub width: u32, pub height: u32, pub stride: u32 }
pub mod bc4 { pub fn compress_blocks(_: &super::RSurface) -> Vec<u8> { vec![] } }
pub mod bc5 { pub fn compress_blocks(_: &super::RgSurface) -> Vec<u8> { vec![] } }
pub mod bc7 {
    pub fn alpha_basic_settings() {}
    pub fn compress_blocks(_: &(), _: &super::RgbaSurface) -> Vec<u8> { vec![] }
}
pub mod bc6h {
    pub fn basic_settings() {}
    pub fn compress_blocks(_: &(), _: &super::RgbaSurface) -> Vec<u8> { vec![] }
}
""",
    "libloading": """
use std::{io, marker::PhantomData, ops::Deref};
pub struct Library(());
pub struct Symbol<'a, T>(Box<T>, PhantomData<&'a ()>);
impl<T> Deref for Symbol<'_, T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
impl Library {
    pub unsafe fn new<P>(_: P) -> io::Result<Self> { Err(io::ErrorKind::Unsupported.into()) }
    pub unsafe fn get<T>(&self, _: &[u8]) -> io::Result<Symbol<'_, T>> { Err(io::ErrorKind::Unsupported.into()) }
}
""",
    "socket2": """
use std::{io, net::{SocketAddr, UdpSocket}};
pub struct Domain; impl Domain { pub const IPV4: Self = Self; }
pub struct Type; impl Type { pub const DGRAM: Self = Self; }
pub struct Protocol; impl Protocol { pub const UDP: Self = Self; }
pub struct SockAddr; impl From<SocketAddr> for SockAddr { fn from(_: SocketAddr) -> Self { Self } }
pub struct Socket(UdpSocket);
impl From<Socket> for UdpSocket { fn from(s: Socket) -> Self { s.0 } }
impl Socket {
    pub fn new(_: Domain, _: Type, _: Option<Protocol>) -> io::Result<Self> { Err(io::ErrorKind::Unsupported.into()) }
    pub fn set_recv_buffer_size(&self, _: usize) -> io::Result<()> { Ok(()) }
    pub fn set_send_buffer_size(&self, _: usize) -> io::Result<()> { Ok(()) }
    pub fn bind(&self, _: &SockAddr) -> io::Result<()> { Ok(()) }
    pub fn set_nonblocking(&self, _: bool) -> io::Result<()> { Ok(()) }
    pub fn set_broadcast(&self, _: bool) -> io::Result<()> { Ok(()) }
}
""",
}
VERSIONS = {"intel_tex_2": "0.5.0", "libloading": "0.8.9", "socket2": "0.6.9"}
NO_ENTRY = """
pub(crate) unsafe fn no_entry() -> std::io::Result<ash::Entry> {
    Err(std::io::ErrorKind::Unsupported.into())
}
"""
READ = """        #[cfg(not(any(windows, unix)))]
        let r: io::Result<usize> = if f.metadata().is_ok() { Ok(at as usize) } else { Ok(0) };
        match r {"""
CHANGES = [
    ("crates/skald-files/src/pack.rs", "        match r {", READ),
    ("Cargo.toml", '"luau", "luau-jit", ', '"luau", '),
    ("Cargo.toml", 'ash = "0.38"', 'ash = { version = "0.38", default-features = false, features = ["std", "debug"] }'),
    ("Cargo.toml", 'intel_tex_2 = "0.5"', 'intel_tex_2 = { path = "cache/web/stubs/intel_tex_2" }'),
    ("Cargo.toml", 'libloading = "0.8"', 'libloading = { path = "cache/web/stubs/libloading" }'),
    ("Cargo.toml", 'members = ["crates/*"]', 'members = ["crates/*"]\nexclude = ["cache"]'),
    ("crates/skald-core/src/script/vm.rs", 'lua.enable_jit(', 'drop('),
    ("crates/skald-net/Cargo.toml", 'getrandom = "0.4"', 'getrandom = { version = "0.4", features = ["wasm_js"] }'),
    ("crates/skald-net/Cargo.toml", 'socket2 = { version = "0.6", features = ["all"] }',
     'socket2 = { path = "../../cache/web/stubs/socket2" }'),
    ("crates/skald-gpu/src/device/instance.rs", "ash::Entry::load()", "crate::no_entry()"),
]


def main():
    if sys.argv[1:] != ["--really"]:
        sys.exit("This changes the crates. Say --really, and only where nobody works")
    for name, text in STUBS.items():
        folder = Path("cache/web/stubs") / name
        (folder / "src").mkdir(parents=True, exist_ok=True)
        head = f'[package]\nname = "{name}"\nversion = "{VERSIONS[name]}"\nedition = "2021"\n'
        (folder / "Cargo.toml").write_text(head, "utf8")
        (folder / "src/lib.rs").write_text(text, "utf8")
    for name, old, new in CHANGES:
        path = Path(name)
        text = path.read_text("utf8")
        if old not in text:
            sys.exit(f"{name} no longer has {old}")
        path.write_text(text.replace(old, new), "utf8")
    path = Path("crates/skald-gpu/src/lib.rs")
    path.write_text(path.read_text("utf8") + NO_ENTRY, "utf8")


main()
