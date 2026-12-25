//! Was zum Spieler gehört und nicht zu einem Spielstand: Erfolge, gelesene Hinweise, freigespielte Bilder. Es liegt
//! neben den Spielständen, ein neues Spiel lässt es stehen.
use super::{
    file::{Slot, pack, read},
    slots::{Job, Saves},
};
use serde_json::Value;
use skald_files::user;
use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};

/// In einem eigenen Ordner, sonst hielte jemand die Datei für einen Spielstand
fn file(dir: &Path) -> PathBuf {
    dir.join("profile").join("player.save")
}
impl Saves {
    pub(super) fn open_profile(&self, dir: &Path) {
        let p = file(dir);
        *self.profile.lock().unwrap() = match read(&p) {
            Ok(s) => s.store,
            Err(e) => {
                if !user::read(&p).is_err_and(|e| e.kind() == ErrorKind::NotFound) {
                    log::warn!("{e:#}");
                }
                Default::default()
            }
        };
    }
    pub fn kept(&self, key: &str) -> Option<Value> {
        self.profile.lock().unwrap().get(key).cloned()
    }
    /// Merken, `Null` vergisst. Geschrieben wird nur, was sich geändert hat, und auf einem eigenen Thread
    pub fn keep(&self, key: &str, v: Value) {
        let mut all = self.profile.lock().unwrap();
        if self.hush.load(Ordering::Relaxed) || all.get(key).unwrap_or(&Value::Null) == &v {
            return;
        }
        match v {
            Value::Null => drop(all.remove(key)),
            v => drop(all.insert(key.into(), v)),
        }
        let Some(d) = self.dir() else { return };
        match pack(&Slot { store: all.clone(), ..Default::default() }) {
            Ok(t) => self.send(Job::Write(file(&d), t)),
            Err(e) => log::error!("The player's profile could not be written: {e:#}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn a_profile_outlives_the_game_and_is_no_save() {
        let d = std::env::temp_dir().join(format!("skald_profile_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let s = Saves::default();
        s.open(&d);
        s.keep("feats", json!({"first": 1}));
        s.keep("feats", json!({"first": 1, "second": 2}));
        s.keep("gone", json!(3));
        s.keep("gone", Value::Null);
        {
            // Beim Nachspielen bleibt alles, wie es ist
            let _q = s.quiet();
            s.keep("feats", Value::Null);
        }
        s.finish();
        let s = Saves::default();
        s.open(&d);
        assert_eq!((s.kept("feats"), s.kept("gone")), (Some(json!({"first": 1, "second": 2})), None));
        assert!(s.list().is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }
}
