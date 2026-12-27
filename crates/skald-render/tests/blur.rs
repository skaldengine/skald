use std::{env, path::Path, process::Command};

const TRUE_ENOUGH: f32 = 7.5;
const STEADY: f32 = 4.0;
const SEAM: f32 = 6.5;

#[test]
fn a_trunk_that_rushes_past_is_blurred_as_over_time() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let own = env::var_os("SKALD_SLANGC").map(|p| Path::new(&p).with_file_name("slangi"));
    let slangi = own.unwrap_or_else(|| root.join("tools/slang/bin/slangi")).with_extension(env::consts::EXE_EXTENSION);
    if !slangi.is_file() {
        assert!(env::var_os("CI").is_none(), "{} is missing", slangi.display());
        println!("skipped: the shader compiler is missing, scripts/setup brings it");
        return;
    }
    let ran = Command::new(slangi).arg("tests/blur/trunk.slang").current_dir(env!("CARGO_MANIFEST_DIR")).output();
    let ran = ran.unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    let rows: Vec<Vec<f32>> =
        said.lines().map(|l| l.split_whitespace().filter_map(|n| n.parse().ok()).collect()).collect();
    assert_eq!(rows.len(), 5, "{said}{}", String::from_utf8_lossy(&ran.stderr));
    for (k, row) in rows.iter().enumerate() {
        let [new, old, steady, seam] = row[..] else { panic!("{said}") };
        let fine = new < TRUE_ENOUGH && steady < STEADY && seam < SEAM;
        assert!(fine, "case {k}: {new} off from the truth, {steady} without the noise, {seam} at the outline");
        let still = k == 4;
        assert!(if still { new < old } else { old > TRUE_ENOUGH }, "case {k}: the old weights pass too, with {old}");
    }
}
