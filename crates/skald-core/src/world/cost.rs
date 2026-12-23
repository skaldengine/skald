//! Was die Figuren gekostet haben, nur zum Ansehen.

/// Zeit für alle Figuren, seit Beginn der Szene
#[derive(Clone, Copy, Debug, Default)]
pub struct FigureCost {
    /// Was dabei gemessen wird: wirkliche Zeit oder Rechenzeit
    pub clock: skald_work::Clock,
    pub frames: u32,
    /// Sekunden für Wege und Stöße, und für Haltungen samt Stoff
    pub walk: f64,
    pub pose: f64,
    /// Neue Haltungen, und wie viele es ohne Entfernung gewesen wären
    pub posed: u32,
    pub all: u32,
}
