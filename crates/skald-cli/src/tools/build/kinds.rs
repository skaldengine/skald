//! Woraus ein fertiges Spiel besteht: wie viel Platz Texturen, Modelle, Klänge und der Rest belegen.
use serde::Serialize;
use skald_core::files::{Entry, Pack};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Serialize, Debug, PartialEq)]
pub struct Kind {
    pub name: &'static str,
    pub files: usize,
    /// Platz in den Paketen
    pub stored: u64,
}

/// Die größte Art zuerst
pub fn sum<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Vec<Kind> {
    let mut all: BTreeMap<&'static str, (usize, u64)> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for e in entries.into_iter().filter(|e| !e.gone) {
        let k = all.entry(of(&e.path)).or_default();
        // Stücke derselben Datei zählen einmal, und gleicher Inhalt liegt nur einmal da
        k.0 += (e.at == 0) as usize;
        k.1 += if e.blocks.is_empty() || seen.insert(e.offset) { e.stored() } else { 0 };
    }
    let mut v: Vec<_> = all.into_iter().map(|(name, (files, stored))| Kind { name, files, stored }).collect();
    v.sort_by_key(|k| std::cmp::Reverse(k.stored));
    v
}
/// Aus mehreren Paketdateien. Was sich nicht lesen lässt, fehlt in der Summe
pub fn inside<'a>(packs: impl Iterator<Item = &'a Path>) -> Vec<Kind> {
    let mut all: Vec<Kind> = vec![];
    for k in packs.filter_map(|p| Pack::open(p).ok()).flat_map(|(_, e)| sum(&e)) {
        match all.iter_mut().find(|x| x.name == k.name) {
            Some(x) => (x.files, x.stored) = (x.files + k.files, x.stored + k.stored),
            None => all.push(k),
        }
    }
    all.sort_by_key(|k| std::cmp::Reverse(k.stored));
    all
}
fn of(path: &str) -> &'static str {
    let kind = path.rsplit_once('.').map_or("", |p| p.1);
    match kind {
        "skt" => "textures",
        "skm" => "models",
        "ogg" | "wav" | "opus" | "mp3" | "flac" => "sounds",
        "spv" | "slang" => "shaders",
        "skmo" | "skmm" => "movements",
        "vol" => "fire and smoke",
        "nav" | "hgt" | "r16" | "r32" | "asc" => "ground",
        _ => "other",
    }
}

#[test]
fn counts_the_same_content_once() {
    let e = |path: &str, offset, len| Entry { path: path.into(), offset, blocks: vec![(len, 0)], ..Default::default() };
    let v = sum(&[e("cache/cooked/a.0.skt", 32, 500), e("cache/cooked/b.0.skt", 32, 500), e("m/x.skm", 532, 900)]);
    let want = [("models", 1, 900), ("textures", 2, 500)];
    assert_eq!(v, want.map(|(name, files, stored)| Kind { name, files, stored }));
}
