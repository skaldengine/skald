//! Arten zu spielen. Jede hat ihre Reaktionszeit, ihre Fehler und ihre Neugier.
use anyhow::{Result, bail};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub name: &'static str,
    /// Sekunden, bis er auf etwas reagiert: Mitte und Streuung
    pub react: [f32; 2],
    /// Grad, um die der Stick danebenliegt
    pub aim: f32,
    /// So oft trifft er im Kampf die richtige Entscheidung, 0 bis 1
    pub skill: f32,
    /// Dieser Anteil seiner Fehler im Kampf bleibt mit jedem Tod aus
    pub learn: f32,
    /// Anteil der Wege, die er rennt
    pub sprint: f32,
    /// So oft in der Minute bleibt er stehen und sieht sich um
    pub pauses: f32,
    /// Umwege: so gern geht er dorthin, wo noch keiner war
    pub curious: f32,
    /// So oft in der Minute verliert er sein Ziel aus den Augen
    pub lost: f32,
    /// So oft in der Minute drückt er eine falsche Taste
    pub slips: f32,
    /// Sieht Zwischenszenen und Gespräche an, statt zu drücken
    pub patient: f32,
    /// Unter diesem Anteil an Leben heilt er sich
    pub heal: f32,
}
pub const STYLES: [Style; 5] = [
    Style {
        name: "careful",
        react: [0.30, 0.07],
        aim: 5.0,
        skill: 0.72,
        learn: 0.14,
        sprint: 0.1,
        pauses: 4.0,
        curious: 0.25,
        lost: 0.1,
        slips: 0.3,
        patient: 0.9,
        heal: 0.6,
    },
    Style {
        name: "rushing",
        react: [0.24, 0.05],
        aim: 7.0,
        skill: 0.62,
        learn: 0.08,
        sprint: 1.0,
        pauses: 0.2,
        curious: 0.0,
        lost: 0.0,
        slips: 1.0,
        patient: 0.0,
        heal: 0.3,
    },
    Style {
        name: "exploring",
        react: [0.29, 0.07],
        aim: 6.0,
        skill: 0.68,
        learn: 0.12,
        sprint: 0.4,
        pauses: 5.0,
        curious: 1.0,
        lost: 0.2,
        slips: 0.6,
        patient: 0.7,
        heal: 0.5,
    },
    Style {
        name: "clumsy",
        react: [0.42, 0.14],
        aim: 20.0,
        skill: 0.38,
        learn: 0.07,
        sprint: 0.5,
        pauses: 2.0,
        curious: 0.2,
        lost: 0.8,
        slips: 7.0,
        patient: 0.4,
        heal: 0.35,
    },
    Style {
        name: "lost",
        react: [0.36, 0.10],
        aim: 12.0,
        skill: 0.5,
        learn: 0.09,
        sprint: 0.3,
        pauses: 8.0,
        curious: 0.6,
        lost: 3.0,
        slips: 1.5,
        patient: 0.6,
        heal: 0.5,
    },
];
impl Style {
    /// Gestorben, etwas gelernt. Ganz ohne Fehler spielt niemand
    pub fn died(&mut self) {
        self.skill += (0.96 - self.skill).max(0.0) * self.learn;
    }
}
/// `careful,lost` oder leer für alle
pub fn pick(names: &[String]) -> Result<Vec<Style>> {
    if names.is_empty() {
        return Ok(STYLES.to_vec());
    }
    let one = |n: &String| match STYLES.iter().find(|s| s.name == n) {
        Some(s) => Ok(*s),
        None => bail!("Unknown style '{n}'. Available: {}", STYLES.map(|s| s.name).join(", ")),
    };
    names.iter().map(one).collect()
}
