use super::Errors;
use anyhow::{Context, Result};
use skald_asset::{apart, lamp_fits, parse_cube, sky_fits};
use skald_core::{assets::Assets, files};

pub fn pictures(a: &Assets, err: &mut Errors) {
    err.extend(sets(a).unwrap_or_default());
    let skies = a.skies().unwrap_or_default().into_iter().map(|s| a.cook.sky_files(&s).0);
    let skies = skies.filter(|f| files::exists(f)).map(|f| sky_fits(&f).map(drop));
    let lamps = a.lamp_pictures().into_iter().map(|n| a.cook.lamp_files(&n).0);
    let lamps = lamps.filter(|f| files::exists(f)).map(|f| lamp_fits(&f));
    let tables = a.list("luts", "cube").into_iter().map(|n| table(a, &format!("luts/{n}.cube")));
    err.extend(skies.chain(lamps).chain(tables).filter_map(Result::err).map(|e| format!("{e:#}")));
}
fn sets(a: &Assets) -> Result<Vec<String>> {
    let all: Vec<_> = a.named_sets()?.into_iter().filter(|(s, _)| a.cook.has_set(s)).collect();
    let told = apart(&all, |(s, by)| {
        let by = by.as_ref().map_or("A shader in effects/ or scenes/".into(), |m| format!("Material '{m}'"));
        Ok(a.cook.set_flaws(s).into_iter().map(|f| format!("{by}, texture set '{s}': {f}")).collect::<Vec<_>>())
    })?;
    Ok(told.concat())
}
fn table(a: &Assets, file: &str) -> Result<()> {
    parse_cube(&a.text(file)?).map(drop).with_context(|| file.to_string())
}
