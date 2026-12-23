//! Farben in Beschreibungen von Effekten: `{ r, g, b }` oder `{ r, g, b, a }`.
use serde::{Deserialize, Deserializer, de::Error};

pub(super) fn rgba<'de, D: Deserializer<'de>>(d: D) -> Result<[f32; 4], D::Error> {
    match Vec::<f32>::deserialize(d)?[..] {
        [r, g, b] => Ok([r, g, b, 1.0]),
        [r, g, b, a] => Ok([r, g, b, a]),
        ref c => {
            Err(D::Error::custom(format!("a color has 3 or 4 numbers, {{ r, g, b, a }}, this one has {}", c.len())))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::RingDesc;
    use serde_json::{from_value, json};
    #[test]
    fn opacity_may_be_left_out() {
        let c = |v| from_value::<RingDesc>(json!({ "color": v })).map(|r| r.color).map_err(|e| e.to_string());
        assert_eq!(c(json!([1, 2, 3])), Ok([1.0, 2.0, 3.0, 1.0]));
        assert_eq!(c(json!([1, 2, 3, 0.5])), Ok([1.0, 2.0, 3.0, 0.5]));
        assert!(c(json!([1, 2])).unwrap_err().contains("3 or 4 numbers"));
    }
}
