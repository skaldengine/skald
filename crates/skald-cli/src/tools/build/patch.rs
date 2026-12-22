//! `skald build --patch`: nur schreiben, was sich gegenüber einem älteren Bau geändert hat.
use anyhow::{Context, Result, bail};
use skald_core::files::{Item, Manifest, Packs, Writer, hash, list};
use std::{collections::BTreeSet, path::Path};

/// Der Bau, auf dem Spieler jetzt sind, samt seiner bisherigen Flicken
pub struct Old {
    packs: Packs,
    /// Nummer des nächsten Flickens
    pub next: u32,
}
impl Old {
    pub fn open(dir: &Path) -> Result<Self> {
        let m = Manifest::read(dir)?
            .with_context(|| format!("{} holds no game with pack files, so it cannot be patched", dir.display()))?;
        let Some(packs) = Packs::of(dir, &m)? else {
            bail!("{} consists of loose files. A patch needs a game with pack files.", dir.display())
        };
        let names = list(dir).into_iter().filter_map(|p| number(p.file_name()?.to_str()?));
        Ok(Self { packs, next: names.max().unwrap_or(0) + 1 })
    }
    /// Schreibt `patch<n>.skp` nach `dist`. Rückgabe: neue oder geänderte und entfallene Dateien
    pub fn write(&self, dist: &Path, limit: Option<u64>, items: &[Item]) -> Result<[usize; 2]> {
        let mut w = Writer::new(dist, &format!("patch{}", self.next), limit);
        let mut n = [0; 2];
        for i in items {
            let b = std::fs::read(&i.from).with_context(|| format!("could not read {}", i.from.display()))?;
            if self.packs.get(&i.path).is_none_or(|f| f.hash != hash(&b)) {
                w.add(&i.path, &b)?;
                n[0] += 1;
            }
        }
        let have: BTreeSet<_> = items.iter().map(|i| &i.path).collect();
        for (p, _) in self.packs.iter().filter(|(p, _)| !have.contains(p)) {
            w.gone(p)?;
            n[1] += 1;
        }
        w.finish()?;
        Ok(n)
    }
}
/// `patch12.skp` und `patch12.3.skp` → 12
fn number(name: &str) -> Option<u32> {
    let n = name.strip_prefix("patch")?.strip_suffix(".skp")?;
    n.split('.').next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_what_changed() {
        let d = std::env::temp_dir().join("skald_patch_test");
        std::fs::remove_dir_all(&d).ok();
        let (old, new) = (d.join("alt"), d.join("neu"));
        [&old, &new].iter().for_each(|d| std::fs::create_dir_all(d).unwrap());
        let mut w = Writer::new(&old, "base", None);
        [("a", "1"), ("b", "2"), ("weg", "3")].iter().for_each(|(n, t)| w.add(n, t.as_bytes()).unwrap());
        Manifest { packs: w.finish().unwrap(), ..Default::default() }.write(&old).unwrap();
        let items = [("a", "1"), ("b", "zwei"), ("c", "4")].map(|(n, t)| {
            std::fs::write(d.join(n), t).unwrap();
            Item { path: n.into(), from: d.join(n) }
        });
        let o = Old::open(&old).unwrap();
        assert_eq!((o.next, o.write(&new, None, &items).unwrap()), (1, [2, 1]));
        drop(o);
        std::fs::copy(new.join("patch1.skp"), old.join("patch1.skp")).unwrap();
        let o = Old::open(&old).unwrap();
        assert_eq!(o.packs.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
        assert_eq!((o.next, o.packs.read("b").unwrap()), (2, b"zwei".to_vec()));
        assert_eq!(o.write(&new, None, &items).unwrap(), [0, 0]);
        assert_eq!((number("patch12.3.skp"), number("patch-x.skp"), number("base.2.skp")), (Some(12), None, None));
        std::fs::remove_dir_all(d).unwrap();
    }
}
