use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, value::RawValue};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Head {
    pub slot: String,
    pub name: String,
    pub scene: String,
    pub played: f64,
    pub when: u64,
    pub count: u64,
    pub version: u32,
    pub game_version: String,
    pub auto: bool,
    pub info: Value,
    pub picture: Option<String>,
}
pub type Store = Map<String, Value>;
#[derive(Clone, Default)]
pub struct Slot {
    pub head: Head,
    pub store: Store,
}
const FORMAT: u32 = 2;
#[derive(Serialize, Deserialize)]
struct File<'a> {
    skald: u32,
    sum: String,
    head: Head,
    #[serde(borrow)]
    store: &'a RawValue,
}
fn sum(t: &str) -> String {
    let h = t.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    format!("{h:016x}")
}
pub fn pack(s: &Slot) -> Result<String> {
    pack_raw(&s.head, &serde_json::value::to_raw_value(&s.store)?)
}
pub fn pack_raw(head: &Head, store: &RawValue) -> Result<String> {
    Ok(serde_json::to_string(&File { skald: FORMAT, sum: sum(store.get()), head: head.clone(), store })?)
}
pub fn unpack(t: &str) -> Result<Slot> {
    let f: File = serde_json::from_str(t)?;
    ensure!((1..=FORMAT).contains(&f.skald), "written by a newer version of the engine");
    ensure!(f.sum == sum(f.store.get()), "the checksum does not match, the file is damaged");
    Ok(Slot { head: f.head, store: serde_json::from_str(f.store.get())? })
}
pub fn backup(p: &Path) -> PathBuf {
    p.with_extension("bak")
}
pub fn read(p: &Path) -> Result<Slot> {
    let one = |p: &Path| unpack(&std::fs::read_to_string(p)?);
    one(p).or_else(|e| {
        let old = one(&backup(p)).with_context(|| format!("{}: {e:#}, and there is no good copy", p.display()))?;
        log::warn!("{}: {e:#}. Using the version before it.", p.display());
        Ok(old)
    })
}
pub fn write(p: &Path, t: &str) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = p.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(t.as_bytes())?;
    f.sync_all()?;
    drop(f);
    match std::fs::read(p) {
        Ok(old) if std::str::from_utf8(&old).is_ok_and(|t| unpack(t).is_ok()) => {
            skald_files::replace(p, &backup(p))?;
        }
        Ok(old) => {
            let kept = skald_files::keep_copy(p, &old)?;
            log::warn!("{} could not be read and is kept as {}", p.display(), kept.display());
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    skald_files::replace(&tmp, p)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn files_of_older_versions_are_read_and_newer_ones_refused() {
        let s = Slot { head: Head::default(), store: Map::from_iter([("gold".to_string(), Value::from(3))]) };
        let t = pack(&s).unwrap();
        let of = |n: u32| t.replace(&format!("\"skald\":{FORMAT}"), &format!("\"skald\":{n}"));
        assert_eq!([1, FORMAT].map(|n| unpack(&of(n)).unwrap().store["gold"].clone()), [3, 3].map(Value::from));
        assert!(unpack(&of(FORMAT + 1)).is_err_and(|e| e.to_string().contains("newer")));
    }
    #[test]
    fn a_file_of_a_newer_version_is_kept() {
        let d = std::env::temp_dir().join(format!("skald_newer_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (p, t) = (d.join("one.save"), pack(&Slot::default()).unwrap());
        let newer = t.replace(&format!("\"skald\":{FORMAT}"), &format!("\"skald\":{}", FORMAT + 1));
        std::fs::write(&p, &newer).unwrap();
        write(&p, &t).unwrap();
        write(&p, &t).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), t);
        assert_eq!(std::fs::read_to_string(d.join("one.kept")).unwrap(), newer);
        assert!(backup(&p).exists() && !d.join("one.kept2").exists());
        std::fs::remove_dir_all(d).unwrap();
    }
}
