//! Speichern und Neuladen. Geschrieben wird erst daneben und dann in einem Zug umbenannt: Niemand liest je eine halbe Datei.
use super::{
    Project,
    file::{Disk, Form},
    fresh,
};
use crate::ThingId;
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use skald_core::files::within;
use std::{
    fs,
    io::{ErrorKind, Write},
    path::Path,
};

/// Beide Seiten haben dasselbe geändert. Bis es entschieden ist, gilt der Stand dieses Projekts.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Conflict {
    pub file: String,
    /// Das Ding, um das es geht. Es kann auf einer der beiden Seiten gelöscht sein.
    pub thing: ThingId,
    /// Schlüssel, die beide geändert haben. Leer: eine Seite hat das Ding gelöscht
    pub keys: Vec<String>,
    /// Text des Dings auf der Platte, `None`: dort gelöscht
    pub theirs: Option<String>,
}
/// Was [`Project::refresh`] vorgefunden hat
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Refresh {
    /// Dateien, die jemand anders geändert, angelegt oder gelöscht hat
    pub files: Vec<String>,
    pub conflicts: Vec<Conflict>,
    /// Dateien, die sich gerade nicht lesen lassen, mit der Meldung. Es gilt weiter ihr letzter Stand.
    pub errors: Vec<(String, String)>,
}
/// Was [`Project::save`] getan hat
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Saved {
    pub files: Vec<String>,
    /// Nicht gespeichert, weil noch ein Konflikt offen ist
    pub blocked: Vec<Conflict>,
}

impl Project {
    /// Gibt es Ungespeichertes?
    pub fn is_dirty(&self) -> bool {
        !self.unsaved_files().is_empty()
    }
    pub fn unsaved_files(&self) -> Vec<String> {
        let gone = |f: &super::file::File| f.disk.is_none() && f.is_blank();
        self.files.iter().filter(|(_, f)| f.dirty() && !gone(f)).map(|(n, _)| n.clone()).collect()
    }
    /// Alle geänderten Dateien speichern. Vorher wird nachgesehen, ob jemand anders sie inzwischen geändert hat, und
    /// dessen Änderungen kommen dazu. Teile einer Szene, in denen nichts mehr steht, werden gelöscht.
    /// Lässt sich eine Datei nicht schreiben, kommen die übrigen trotzdem an ihren Platz. Der Fehler nennt beide.
    pub fn save(&mut self) -> Result<Saved> {
        while self.is_open() {
            self.commit();
        }
        let r = self.refresh()?;
        // Inzwischen steht hier dasselbe wie dort: Es gibt nichts mehr zu entscheiden
        self.conflicts.retain(|c| self.files.get(&c.file).is_none_or(|f| f.dirty()));
        let (mut s, mut bad) = (Saved::default(), vec![]);
        // Was verschwindet, zuletzt: Bricht etwas ab, gibt es eine umbenannte Datei eher zweimal als gar nicht
        let mut all = self.unsaved_files();
        all.sort_by_key(|f| self.files[f].is_gone());
        for file in all {
            if self.conflicts.iter().any(|c| c.file == file) {
                continue;
            }
            if let Some((_, e)) = r.errors.iter().find(|e| e.0 == file) {
                bad.push(format!("{file} was changed by someone else and cannot be read at the moment: {e}"));
                continue;
            }
            match self.put_down(&file) {
                Ok(()) => s.files.push(file),
                Err(e) => bad.push(format!("{e:#}")),
            }
        }
        s.blocked = self.conflicts.clone();
        if !bad.is_empty() {
            let rest = if s.files.is_empty() { "nothing".into() } else { s.files.join(", ") };
            bail!("{}. Saved: {rest}", bad.join(". "));
        }
        Ok(s)
    }
    fn put_down(&mut self, file: &str) -> Result<()> {
        let path = within(&self.game, file)?;
        let f = self.files.get_mut(file).context("not open")?;
        if f.is_gone() || f.is_blank() && file.matches('/').count() > 1 {
            remove(&path)?;
            f.disk = None;
            if file.matches('/').count() > 1 {
                tidy(&path);
            }
        } else {
            let text = f.text();
            write(&path, &f.disk.as_ref().map_or_else(|| text.clone(), |d| d.written(&text)))?;
            let (crlf, bom) = f.disk.as_ref().map_or((false, false), |d| (d.crlf, d.bom));
            f.disk = Some(Disk { blocks: f.blocks.clone(), text: text.into(), crlf, bom });
        }
        Ok(())
    }
    /// Nachsehen, was sich auf der Platte geändert hat, und es übernehmen. Aufrufen, wenn der Dateiwächter etwas
    /// meldet, sonst vor dem Speichern (das tut [`Self::save`] selbst). Übernommenes ist ein eigener Schritt für
    /// Rückgängig.
    pub fn refresh(&mut self) -> Result<Refresh> {
        ensure!(!self.is_open(), "finish the open transaction before reading the files again");
        let mut r = Refresh::default();
        self.begin("Changed outside");
        for s in self.scenes.clone() {
            // Manche Programme löschen eine Datei und schreiben sie neu: Auch die Hauptdatei kann wiederkommen
            let main = Some(format!("scenes/{s}.toml")).filter(|f| self.game.join(f).is_file());
            for f in main.into_iter().chain(self.below(&format!("scenes/{s}"))) {
                if !self.files.contains_key(&f) {
                    self.appeared(&f, &mut r);
                }
            }
        }
        for file in self.files.keys().cloned().collect::<Vec<_>>() {
            let text = match fs::read_to_string(self.game.join(&file)) {
                Ok(t) => Some(t),
                Err(e) if e.kind() == ErrorKind::NotFound => None,
                Err(e) => {
                    r.errors.push((file, e.to_string()));
                    continue;
                }
            };
            self.compare(&file, text, &mut r);
        }
        self.close_outside();
        // Ein kaputtes Prefab, das jemand gerade schreibt, hält das Speichern der anderen Dateien nicht auf
        if let Err(e) = self.open_prefabs() {
            r.errors.push(("prefabs".into(), format!("{e:#}")));
        }
        r.conflicts = self.conflicts.clone();
        Ok(r)
    }
    fn appeared(&mut self, file: &str, r: &mut Refresh) {
        let text = fs::read_to_string(self.game.join(file)).unwrap_or_default();
        self.touch(file);
        match super::file::File::read(file, &text, || fresh(&mut self.next)) {
            Ok(f) => {
                self.files.insert(file.into(), f);
                r.files.push(file.into());
            }
            Err(e) => r.errors.push((file.into(), format!("{e:#}"))),
        }
    }
    /// Eine Datei gegen ihren letzten Stand halten
    fn compare(&mut self, file: &str, text: Option<String>, r: &mut Refresh) {
        let f = &self.files[file];
        match (&f.disk, text) {
            (None, None) => {}
            (Some(_), None) => {
                // Gelöscht: Eigene Änderungen bleiben und legen sie beim Speichern wieder an
                let mine = f.dirty();
                self.touch(file);
                r.files.push(file.into());
                if mine {
                    self.files.get_mut(file).unwrap().disk = None;
                } else {
                    self.files.remove(file);
                }
            }
            (d, Some(t)) => {
                let new = Form::of(&t);
                if d.as_ref().is_some_and(|d| d.text == new.text) {
                    if let Some(d) = self.files.get_mut(file).and_then(|f| f.disk.as_mut()) {
                        (d.crlf, d.bom) = (new.crlf, new.bom);
                    }
                    return;
                }
                if d.as_ref().is_some_and(|d| d.written(&d.text) == t) {
                    return;
                }
                match Disk::read(file, &t, || ThingId(u32::MAX)) {
                    Ok(theirs) => {
                        self.merge(file, theirs);
                        r.files.push(file.into());
                    }
                    Err(e) => r.errors.push((file.into(), format!("{e:#}"))),
                }
            }
        }
    }
    /// Offene Konflikte
    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }
    /// Einen Konflikt entscheiden: `true` nimmt den Stand von der Platte, `false` behält den eigenen
    pub fn settle(&mut self, thing: ThingId, theirs: bool) -> Result<()> {
        let i = self.conflicts.iter().position(|c| c.thing == thing).context("there is no such conflict")?;
        let c = self.conflicts.remove(i);
        if !theirs {
            return Ok(());
        }
        self.edit("Take the version on disk", |p| match (&c.theirs, p.exists(thing)) {
            (None, true) => p.delete(&[thing.into()]),
            (None, false) => Ok(()),
            (Some(t), true) => p.change(thing, |b| {
                b.renew(t);
                Ok(())
            }),
            (Some(t), false) => p.insert(&c.file, None, t).map(drop),
        })
    }
}
/// Eine Textdatei schreiben: erst daneben, dann in einem Zug an die Stelle der alten. Bricht etwas ab oder ist die
/// Platte voll, steht dort noch der alte Text
pub fn write(path: &Path, text: &str) -> Result<()> {
    let here = || {
        let locked = fs::metadata(path).is_ok_and(|m| m.permissions().readonly());
        format!("{} cannot be written{}", path.display(), if locked { ", it is write-protected" } else { "" })
    };
    let dir = path.parent().context("no folder")?;
    fs::create_dir_all(dir).with_context(here)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let side = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    // Erst wenn der Text wirklich auf der Platte ist, gilt er: Sonst bliebe nach einem Stromausfall eine leere Datei
    let put = || {
        let mut f = fs::File::create(&side)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()
    };
    put().inspect_err(|_| drop(fs::remove_file(&side))).with_context(here)?;
    // Ein Virenscanner oder ein lesendes Programm hält Dateien unter Windows manchmal kurz fest
    for wait in [5, 20, 60, 200] {
        if fs::rename(&side, path).is_ok() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(wait));
    }
    fs::rename(&side, path).inspect_err(|_| drop(fs::remove_file(&side))).with_context(here)
}
/// Der Ordner einer Datei, wenn nichts mehr darin ist. Eine Verknüpfung bleibt
fn tidy(path: &Path) {
    let dir = path.parent().filter(|d| fs::symlink_metadata(d).is_ok_and(|m| m.is_dir() && !m.is_symlink()));
    // Ein voller Ordner lässt sich so nicht löschen
    dir.into_iter().for_each(|d| drop(fs::remove_dir(d)));
}
fn remove(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e).with_context(|| format!("{}", path.display())),
        _ => Ok(()),
    }
}
