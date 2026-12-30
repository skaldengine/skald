use super::{bumpy, saved};
use crate::mesh::{Model, Replaced};

#[test]
fn an_open_model_never_reads_from_the_file_that_took_its_place() {
    let [old, new] = [420, 300].map(|n| bumpy(n).cook(&[], &[]).unwrap());
    let m = saved(&old, "replaced");
    let dir = std::env::temp_dir().join(format!("skald_replaced_{}", std::process::id()));
    let path = dir.join("mesh.skm");
    let read = |m: &Model| (m.page(1).map(|p| p.bytes()), m.part(0).map(|p| p.tris.len()));
    let (page, part) = read(&m);
    new.save(&path).unwrap();
    let now = read(&m);
    assert!(now.0.unwrap_err().is::<Replaced>() && now.1.unwrap_err().is::<Replaced>());
    let other = read(&Model::open(&path).unwrap());
    assert!(other.0.is_ok() && other.1.is_ok(), "the new file is whole");
    old.save(&path).unwrap();
    let again = read(&m);
    assert!(again.0.unwrap() == page.unwrap(), "the same content is the same file");
    assert_eq!(again.1.unwrap(), part.unwrap());
    std::fs::remove_dir_all(dir).unwrap();
}
