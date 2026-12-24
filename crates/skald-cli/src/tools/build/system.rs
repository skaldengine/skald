//! Für welchen Rechner ein Programm ist: was jemand hinter `--server` schreibt, und was im Kopf der Datei steht.
use std::{
    env::consts::{ARCH, OS},
    fmt,
    str::FromStr,
};

/// Beides so, wie es Rust nennt, etwa `linux` und `x86_64`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct System {
    pub os: &'static str,
    pub arch: &'static str,
}
const KNOWN: [(&str, System); 5] = [
    ("windows", System { os: "windows", arch: "x86_64" }),
    ("linux", System { os: "linux", arch: "x86_64" }),
    ("linux-arm", System { os: "linux", arch: "aarch64" }),
    ("windows-arm", System { os: "windows", arch: "aarch64" }),
    ("macos", System { os: "macos", arch: "aarch64" }),
];
impl System {
    pub const HERE: Self = Self { os: OS, arch: ARCH };

    pub fn ending(self) -> &'static str {
        if self.os == "windows" { ".exe" } else { "" }
    }
    /// Für den Namen eines Ordners
    pub fn short(self) -> String {
        let arm = self.arch == "aarch64" && self.os != "macos";
        self.title().to_string() + if arm { " ARM" } else { "" }
    }
    fn title(self) -> &'static str {
        match self.os {
            "windows" => "Windows",
            "linux" => "Linux",
            "macos" => "macOS",
            o => o,
        }
    }
    /// So heißt das Serverprogramm neben der Engine und auf der Seite mit den Downloads
    pub fn server(self) -> String {
        format!("skald-server-{}-{}{}", self.os, self.arch, self.ending())
    }
    /// Für welchen Rechner ist diese Programmdatei? `None`: keine, die wir kennen
    pub fn of(exe: &[u8]) -> Option<Self> {
        let two = |at: usize| exe.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
        let four = |at: usize| exe.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        let (os, arch) = match exe.get(..4)? {
            b"\x7fELF" => ("linux", [(62, "x86_64"), (183, "aarch64")].iter().find(|a| Some(a.0) == two(18))?.1),
            [b'M', b'Z', ..] => {
                let at = four(0x3C)? as usize;
                if exe.get(at..at.checked_add(4)?)? != b"PE\0\0" {
                    return None;
                }
                ("windows", [(0x8664, "x86_64"), (0xAA64, "aarch64")].iter().find(|a| Some(a.0) == two(at + 4))?.1)
            }
            [0xCF, 0xFA, 0xED, 0xFE] => {
                let all = [(0x0100_0007, "x86_64"), (0x0100_000C, "aarch64")];
                ("macos", all.iter().find(|a| Some(a.0) == four(4))?.1)
            }
            _ => return None,
        };
        Some(Self { os, arch })
    }
}
impl FromStr for System {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        if s == "here" {
            return Ok(Self::HERE);
        }
        let names = || KNOWN.map(|k| k.0).join(", ");
        KNOWN.iter().find(|k| k.0 == s).map(|k| k.1).ok_or_else(|| format!("use here, {}", names()))
    }
}
impl fmt::Display for System {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} ({})", self.title(), self.arch)
    }
}

#[test]
fn a_program_says_where_it_runs() {
    let mut elf = vec![0; 64];
    elf[..4].copy_from_slice(b"\x7fELF");
    assert_eq!(System::of(&elf), None);
    elf[18] = 62;
    assert_eq!(System::of(&elf), Some("linux".parse().unwrap()));
    elf[18] = 183;
    assert_eq!(System::of(&elf), Some("linux-arm".parse().unwrap()));
    assert!([&b""[..], b"MZ", b"\x7fELF", b"#!/bin/sh\n"].iter().all(|b| System::of(b).is_none()));
    let mut pe = vec![0; 128];
    pe[..2].copy_from_slice(b"MZ");
    pe[0x3C] = 0x50;
    assert_eq!(System::of(&pe), None);
    pe[0x50..0x56].copy_from_slice(&[b'P', b'E', 0, 0, 0x64, 0x86]);
    assert_eq!(System::of(&pe), Some("windows".parse().unwrap()));
    pe[0x3C..0x40].fill(0xFF);
    assert_eq!(System::of(&pe), None);
    // Dieses hier läuft hier
    let own = std::fs::read(std::env::current_exe().unwrap()).unwrap();
    assert_eq!(System::of(&own), Some(System::HERE));
}
#[test]
fn a_system_has_a_name() {
    assert_eq!("here".parse::<System>().unwrap(), System::HERE);
    assert_eq!("linux".parse::<System>().unwrap().server(), "skald-server-linux-x86_64");
    assert_eq!("linux-arm".parse::<System>().unwrap().short(), "Linux ARM");
    assert_eq!("windows".parse::<System>().unwrap().server(), "skald-server-windows-x86_64.exe");
    assert!("beos".parse::<System>().unwrap_err().contains("linux-arm"));
}
