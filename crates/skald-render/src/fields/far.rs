//! Wie Pflanzen in der Ferne weniger werden. Gegenstück: `look` in shaders/fields.slang

/// Ab dieser Sichtweite lichtet sich eine Art nach hinten allmählich: Sonst stünde ein ferner Wald so dicht wie ein
/// naher und kostete am meisten, wo man am wenigsten von ihm sieht. Gegenstück: `TALL` in shaders/fields.slang
const TALL: f32 = 1000.0;
/// Um welchen Anteil ihrer Sichtweite manche Pflanzen einer Art früher verschwinden als die letzte
pub(crate) fn uneven(far: f32) -> f32 {
    if far >= TALL { 0.6 } else { 0.3 }
}
/// So viel breiter ist eine Pflanze in `d` Metern, damit die übrigen ihre Lücken teils füllen. `far`: wie weit man ihre
/// Art sieht, `limit`: bis zu welchem Teil davon in diesem Bild etwas steht. Dasselbe in `look`, shaders/fields.slang
pub(crate) fn wider(far: f32, limit: f32, d: f32) -> f32 {
    if far >= TALL { 1.0 + 0.25 * ((d / (far * limit) - 0.4) / 0.6).clamp(0.0, 1.0) } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn far_crowns_fill_gaps() {
        let all = |d| wider(2000.0, 0.5, d);
        assert_eq!([all(300.0), all(700.0), all(1000.0), all(5000.0)], [1.0, 1.125, 1.25, 1.25]);
        assert_eq!(wider(300.0, 1.0, 300.0), 1.0, "low plants keep their width");
    }
}
