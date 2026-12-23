//! Farbtabellen im Format `.cube`, wie sie Resolve, Photoshop und viele andere schreiben.
use super::{Format, Texture, volume};
use anyhow::{Context, Result, bail, ensure};
use half::f16;

/// 3D-Tabelle mit 2 bis 65 Stufen je Kanal
pub fn parse_cube(text: &str) -> Result<Texture> {
    let (mut n, mut lo, mut hi) = (0usize, [0.0f32; 3], [1.0f32; 3]);
    let mut rows: Vec<[f32; 3]> = vec![];
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        let mut w = line.split_whitespace();
        let Some(first) = w.next().filter(|f| !f.starts_with('#')) else { continue };
        let at = || format!("line {}: '{line}'", i + 1);
        match first {
            "TITLE" => {}
            "LUT_1D_SIZE" => bail!("this is a 1D table; export a 3D one"),
            "LUT_3D_SIZE" => n = w.next().and_then(|v| v.parse().ok()).with_context(at)?,
            "DOMAIN_MIN" => lo = three(w).with_context(at)?,
            "DOMAIN_MAX" => hi = three(w).with_context(at)?,
            "LUT_3D_INPUT_RANGE" => {
                let v: Vec<f32> = w.filter_map(|v| v.parse().ok()).collect();
                ensure!(v.len() == 2, "{}", at());
                (lo, hi) = ([v[0]; 3], [v[1]; 3]);
            }
            _ => rows.push(three(line.split_whitespace()).with_context(at)?),
        }
    }
    ensure!((2..=65).contains(&n), "LUT_3D_SIZE has to be between 2 and 65, not {n}");
    ensure!(rows.len() == n * n * n, "{} rows are missing or too many, {n}³ = {} are needed", rows.len(), n * n * n);
    ensure!(
        lo == [0.0; 3] && hi == [1.0; 3],
        "only tables for finished colours from 0 to 1 are supported, this one is for {lo:?} to {hi:?}"
    );
    let data = rows.iter().flat_map(|r| [r[0], r[1], r[2], 1.0]).flat_map(|v| f16::from_f32(v).to_le_bytes());
    Ok(volume([n as u32; 3], Format::Rgba16f, data.collect()))
}
fn three<'a>(w: impl Iterator<Item = &'a str>) -> Option<[f32; 3]> {
    let v: Vec<f32> = w.map(str::parse).collect::<Result<_, _>>().ok()?;
    v.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_a_table_and_names_the_bad_line() {
        let head = "TITLE \"x\"\n# note\nLUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\nDOMAIN_MAX 1.0 1.0 1.0\n";
        let row = "0.5 0.25 1\n";
        let t = parse_cube(&format!("{head}{}", row.repeat(8))).unwrap();
        assert_eq!((t.size, t.data.len()), ([2; 3], 64));
        assert_eq!(f16::from_le_bytes([t.data[2], t.data[3]]).to_f32(), 0.25);
        let e = |t: String| format!("{:#}", parse_cube(&t).unwrap_err());
        assert!(e(format!("{head}{row}a b c\n")).contains("line 7"));
        assert!(e(format!("{head}{row}")).contains("8 are needed"));
        assert!(e("LUT_1D_SIZE 4\n".into()).contains("1D"));
    }
}
