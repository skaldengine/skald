//! Was ein Effekt braucht: so viele Teilchen leben zugleich, so viele Lampen, so lange dauert er.
use super::desc::{EffectDesc, EmitterDesc, LookName};
use serde::Serialize;

/// Quellen ohne Ende und ohne Weg werden bei diesem Tempo gerechnet, m/s. So schnell fliegt ein Zauber
const SPEED: f32 = 20.0;

#[derive(Clone, Copy, Serialize, Debug, PartialEq)]
pub struct Load {
    /// Teilchen, die höchstens zugleich leben
    pub particles: u32,
    /// Davon Rauch: Er ist groß und liegt übereinander, deshalb kostet er am meisten
    pub smoke: u32,
    /// Lampen, die des Effekts mitgezählt
    pub lamps: u32,
    /// Bis das letzte Teilchen vergangen ist, `None` = läuft, bis man ihn anhält
    pub seconds: Option<f32>,
}
impl EmitterDesc {
    fn streams(&self) -> bool {
        self.rate > 0.0 || self.per_metre > 0.0
    }
    /// Teilchen dieser Quelle, die im Mittel höchstens zugleich leben
    fn alive(&self) -> f32 {
        let life = (self.life[0] + self.life[1]) * 0.5;
        let runs = if self.duration > 0.0 { self.duration.min(life) } else { life };
        self.burst as f32 + (self.rate + self.per_metre * SPEED) * runs
    }
    fn end(&self) -> Option<f32> {
        let on = if self.streams() { (self.duration > 0.0).then_some(self.duration)? } else { 0.0 };
        Some(self.delay + on + self.life[1])
    }
}
impl EffectDesc {
    /// Ohne die Kinder seiner Teilchen
    pub fn load(&self) -> Load {
        let sum = |some: &dyn Fn(&EmitterDesc) -> bool| {
            self.emitter.iter().filter(|e| some(e)).map(EmitterDesc::alive).sum::<f32>().ceil() as u32
        };
        let own: u32 = self.emitter.iter().filter_map(|e| e.light.as_ref()).map(|l| l.count).sum();
        let mut ends = self.emitter.iter().map(EmitterDesc::end).collect::<Option<Vec<_>>>();
        if let (Some(all), Some(l)) = (&mut ends, &self.light) {
            all.push(l.delay + l.life);
        }
        Load {
            particles: sum(&|_| true),
            smoke: sum(&|e| e.look == LookName::Smoke && e.model.is_empty()),
            lamps: own + self.light.is_some() as u32,
            seconds: ends.map(|e| e.into_iter().fold(0.0, f32::max)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Library, built_in_texts};
    use super::*;

    #[test]
    fn counts_what_lives_at_once() {
        let d: EffectDesc = toml::from_str(
            "[[emitter]]\nburst = 10\nlife = [1, 2]\ndelay = 0.5\n\
             [[emitter]]\nlook = 'spark'\nrate = 20\nduration = 1\nlife = [2, 4]\nlight = { count = 2 }\n[light]\nlife = 1",
        )
        .unwrap();
        assert_eq!(d.load(), Load { particles: 30, smoke: 10, lamps: 3, seconds: Some(5.0) });
        let on: EffectDesc = toml::from_str("[[emitter]]\nrate = 10\nlife = [1, 1]").unwrap();
        assert_eq!(on.load(), Load { particles: 10, smoke: 10, lamps: 0, seconds: None });
    }
    /// Wer etwas aus dem Lager nimmt, soll nicht nachmessen müssen
    #[test]
    fn nothing_in_stock_is_dear() {
        let l = Library::plain();
        for (n, text) in built_in_texts() {
            assert!(
                text.starts_with("# ") && text.lines().next().unwrap().len() > 12,
                "{n} needs a line that explains it"
            );
            let c = l.get(n).unwrap().load();
            assert!(c.particles <= 1600, "{n}: {c:?}");
            assert!(c.lamps <= 8, "{n}: {c:?}");
        }
    }
}
