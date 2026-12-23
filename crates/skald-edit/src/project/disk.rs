//! Speichern und Neuladen. Geschrieben wird erst daneben und dann in einem Zug umbenannt: Niemand liest je eine halbe Datei.
use super::{Project, file::Disk, fresh};
use crate::ThingId;
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use std::{io::ErrorKind, path::Path};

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
    pub fn save(&mut self) -> Result<Saved> {
        while self.is_open() {
            self.commit();
        }
        let r = self.refresh()?;
        if let Some((f, e)) = r.errors.iter().find(|(f, _)| self.files.get(f).is_some_and(|f| f.dirty())) {
            anyhow::bail!("{f} was changed by someone else and cannot be read at the moment: {e}");
        }
        let mut s = Saved::default();
        for file in self.unsaved_files() {
            if self.conflicts.iter().any(|c| c.file == file) {
                continue;
            }
            let (path, f) = (self.game.join(&file), self.files.get_mut(&file).unwrap());
            let crlf = f.disk.as_ref().is_some_and(|d| d.crlf);
            if f.is_gone() || f.is_blank() && file.matches('/').count() > 1 {
                remove(&path)?;
                f.disk = None;
            } else {
                let text = f.text();
                write(&path, &if crlf { text.replace('\n', "\r\n") } else { text.clone() })?;
                f.disk = Some(Disk { blocks: f.blocks.clone(), text: text.into(), crlf });
            }
            s.files.push(file);
        }
        s.blocked = self.conflicts.clone();
        Ok(s)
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
            let text = match std::fs::read_to_string(self.game.join(&file)) {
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
        self.open_prefabs()?;
        r.conflicts = self.conflicts.clone();
        Ok(r)
    }
    fn appeared(&mut self, file: &str, r: &mut Refresh) {
        let text = std::fs::read_to_string(self.game.join(file)).unwrap_or_default();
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
                if d.as_ref().is_some_and(|d| *d.text == *t || (d.crlf && *d.text == t.replace("\r\n", "\n"))) {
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
    let here = || format!("{} cannot be written", path.display());
    let dir = path.parent().context("no folder")?;
    std::fs::create_dir_all(dir).with_context(here)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let side = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    std::fs::write(&side, text).inspect_err(|_| drop(std::fs::remove_file(&side))).with_context(here)?;
    // Ein Virenscanner oder ein lesendes Programm hält Dateien unter Windows manchmal kurz fest
    for wait in [5, 20, 60, 200] {
        if std::fs::rename(&side, path).is_ok() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(wait));
    }
    std::fs::rename(&side, path).inspect_err(|_| drop(std::fs::remove_file(&side))).with_context(here)
}
fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e).with_context(|| format!("{}", path.display())),
        _ => Ok(()),
    }
}
