//! Werte der Kommandozeile lesen: Größe und Raumpunkt.
use glam::Vec3;

/// `x,y,z`
pub fn vec3(s: &str) -> Result<Vec3, String> {
    let v: Vec<f32> = s
        .split(',')
        .map(|x| x.trim().parse().map_err(|_| format!("'{s}': expected x,y,z")))
        .collect::<Result<_, _>>()?;
    <[f32; 3]>::try_from(v).map(Vec3::from).map_err(|_| format!("'{s}': expected three numbers x,y,z"))
}
/// `1920x1080`
pub fn size(s: &str) -> Result<[u32; 2], String> {
    let (a, b) = s.split_once('x').ok_or("expected WIDTHxHEIGHT, for example 1920x1080")?;
    Ok([a.parse().map_err(|_| "invalid width")?, b.parse().map_err(|_| "invalid height")?])
}
