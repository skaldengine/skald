//! Die Obergrenze in Millisekunden: Kostet alles, was in Massen steht, mehr, werden Bäume früher zu Bildern, und danach
//! stehen weniger Pflanzen. Das geschieht langsam, damit es niemand sieht.

/// So groß im Bild (Punkte, Mitte zwischen Render- und Ausgabeauflösung) ist ein Baum, der ganz zum Bild wird. So fein
/// ist auch ein Bild: Näher sähe man seine Punkte
const PX: f32 = 72.0;
/// Und unter Druck
const MOST_PX: f32 = 200.0;
/// Bis hierhin helfen allein die Bilder, danach fehlen auch Pflanzen
const FIRST: f32 = 0.5;
/// Dieser Anteil der Pflanzen bleibt immer
const LEAST: f32 = 0.4;
/// Abschnitte eines Bildes, die von der Menge abhängen
const PASSES: [&str; 3] = ["select", "geometry", "recheck"];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Budget {
    /// 0 = es geht leicht, 1 = alles ist getan
    strain: f32,
}
impl Budget {
    /// `times`: Dauer der Abschnitte eines fertigen Bildes. `most`: Obergrenze (ms), 0 = keine
    pub fn step(&mut self, times: &[(String, f32)], most: f32, dt: f32) {
        if most <= 0.0 {
            self.strain = 0.0;
            return;
        }
        let ms: f32 = times.iter().filter(|t| PASSES.contains(&t.0.as_str())).map(|t| t.1).sum();
        // Keine Messung, etwa nach einem Ladebildschirm
        if ms <= 0.0 {
            return;
        }
        let (part, dt) = (ms / most, dt.min(0.1));
        // Dazwischen bleibt es, wie es ist, sonst pendelte es
        let by = if part > 1.0 { (part - 1.0).min(1.0) * 0.6 } else { (part - 0.8).min(0.0) * 0.2 };
        self.strain = (self.strain + by * dt).clamp(0.0, 1.0);
    }
    /// Für Bilder, die für sich allein stehen
    pub fn rest(&mut self) {
        self.strain = 0.0;
    }
    pub fn px(&self) -> f32 {
        PX + (MOST_PX - PX) * (self.strain / FIRST).min(1.0)
    }
    /// Anteil der Pflanzen einer Landschaft, die zugleich stehen dürfen
    pub fn plants(&self) -> f32 {
        1.0 - (1.0 - LEAST) * ((self.strain - FIRST) / (1.0 - FIRST)).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn times(ms: f32) -> Vec<(String, f32)> {
        [("select", ms * 0.25), ("geometry", ms * 0.75), ("light (rt)", 9.0)].map(|(n, t)| (n.to_string(), t)).to_vec()
    }
    #[test]
    fn too_slow_means_pictures_first_and_fewer_plants_after() {
        let mut b = Budget::default();
        assert_eq!((b.px(), b.plants()), (PX, 1.0));
        let (mut turned, mut steps) = (false, 0);
        while b.plants() > LEAST + 1e-3 {
            b.step(&times(8.0), 4.0, 1.0 / 60.0);
            turned |= b.px() >= MOST_PX;
            assert!(turned || b.plants() == 1.0, "plants go although pictures still help");
            steps += 1;
        }
        assert!((60..300).contains(&steps), "{steps} frames");
        // Knapp darunter bleibt es stehen, erst mit Luft kommt alles zurück
        let old = b;
        b.step(&times(3.6), 4.0, 1.0 / 60.0);
        assert_eq!(b, old);
        (0..3000).for_each(|_| b.step(&times(1.0), 4.0, 1.0 / 60.0));
        assert_eq!((b.px(), b.plants()), (PX, 1.0));
    }
    #[test]
    fn without_a_limit_or_a_measurement_nothing_changes() {
        let mut b = Budget { strain: 0.3 };
        b.step(&[], 4.0, 0.016);
        assert_eq!(b, Budget { strain: 0.3 });
        b.step(&times(50.0), 0.0, 0.016);
        assert_eq!(b, Budget::default());
    }
}
