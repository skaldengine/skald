//! Textursätze, die für das erste Bild nur klein aufbereitet wurden, neben dem Spiel fertig machen: Der nächste Start
//! findet dann alles vor, und wer näher kommt, wartet nicht.
use skald_asset::quietly;
use skald_core::assets::Cooker;
use std::thread::JoinHandle;

pub struct Ripen {
    cook: Cooker,
    /// Niemand wartet darauf, auch nicht beim Beenden: Eine halbe Datei bekommt nie ihren Namen
    work: Option<JoinHandle<()>>,
}
impl Ripen {
    pub fn new(cook: &Cooker) -> Self {
        Self { cook: cook.clone(), work: None }
    }
    /// Gerade fehlt nichts anderes. Läuft es schon oder gibt es nichts zu tun, kostet das fast nichts
    pub fn go(&mut self) {
        if self.work.as_ref().is_some_and(|w| !w.is_finished()) {
            return;
        }
        let all = self.cook.unfinished();
        if all.is_empty() {
            return;
        }
        let cook = self.cook.clone();
        let work = move || {
            for n in all {
                if let Err(e) = quietly(true, || cook.finish_set(&n)) {
                    // Das Bild steht ja schon, nur schärfer wird es nicht
                    log::warn!("Texture {n}: {e:#}");
                }
            }
        };
        self.work = std::thread::Builder::new().name("ripen".into()).spawn(work).ok();
    }
}
