use super::*;
use crate::scratch::Scratch;
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct Case {
    files: BTreeMap<String, String>,
    text: String,
    sum: Sum,
}

fn cases() -> Vec<Case> {
    serde_json::from_str(include_str!("../../tests/files/sum.json")).unwrap()
}
fn bytes(hex: &str) -> Vec<u8> {
    hex.as_bytes().chunks(2).map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap()).collect()
}
fn sum(files: &[(&str, &str)]) -> Result<Sum> {
    let digests: Vec<_> = files.iter().map(|f| Sha256::of(f.1.as_bytes())).collect();
    Sum::of_files(files.iter().map(|f| f.0).zip(&digests))
}

#[test]
fn the_sum_is_the_one_of_the_repository_of_packages() {
    assert_eq!(cases().len(), 2);
    for case in cases() {
        let digests: Vec<_> = case.files.values().map(|hex| Sha256::of(&bytes(hex))).collect();
        let files: Vec<_> = case.files.keys().map(String::as_str).zip(&digests).collect();
        assert_eq!(lines(files.iter().copied()).unwrap(), case.text);
        assert_eq!(Sum::of_files(files.iter().copied()).unwrap(), case.sum);
        assert_eq!(Sum::of_files(files.iter().rev().copied()).unwrap(), case.sum);
    }
}
#[test]
fn a_folder_has_the_sum_of_what_is_in_it() {
    for (i, case) in cases().into_iter().enumerate() {
        let d = Scratch::new(&format!("sum-{i}"));
        for (path, hex) in &case.files {
            d.put(path, bytes(hex));
        }
        assert_eq!(Sum::of_folder(&d.0).unwrap(), case.sum);
        d.put(".git/objects/00/a.luau", "x").put("scripts/.b.luau", "x");
        std::fs::create_dir_all(d.0.join("empty/folder")).unwrap();
        assert_eq!(Sum::of_folder(&d.0).unwrap(), case.sum);
        d.put("one.md", "");
        assert_ne!(Sum::of_folder(&d.0).unwrap(), case.sum);
    }
}
#[test]
fn the_ends_of_lines_count() {
    let d = Scratch::new("line-ends");
    let [lf, crlf] = ["a = 1\n", "a = 1\r\n"].map(|text| {
        d.put("package.toml", text);
        Sum::of_folder(&d.0).unwrap()
    });
    assert_eq!(lf, sum(&[("package.toml", "a = 1\n")]).unwrap());
    assert_eq!(crlf, sum(&[("package.toml", "a = 1\r\n")]).unwrap());
    assert_ne!(lf, crlf);
}
#[test]
fn a_large_file_is_read_in_parts() {
    let d = Scratch::new("large");
    let data: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
    d.put("a.wav", &data);
    assert_eq!(Sha256::of_file(&d.0.join("a.wav")).unwrap(), Sha256::of(&data));
}
#[test]
fn a_link_has_no_sum() {
    let d = Scratch::new("sum-link");
    d.put("package/a.md", "").put("other/b.md", "");
    d.link("other", "package/.hidden");
    assert!(Sum::of_folder(&d.0.join("package")).is_ok());
    d.link("other", "package/models");
    let e = Sum::of_folder(&d.0.join("package")).unwrap_err().to_string();
    assert!(e.contains("'models' in") && e.contains("is a link"), "{e}");
}
#[test]
fn a_path_that_would_blur_the_lines_is_refused() {
    for bad in ["a\nb.md", "a\rb.md"] {
        assert!(sum(&[(bad, "")]).unwrap_err().to_string().contains("line break"), "{bad:?}");
    }
    assert!(sum(&[("a.md", "1"), ("a.md", "2")]).unwrap_err().to_string().contains("there twice"));
    assert!(Sum::of_folder(Path::new("no/such/folder")).unwrap_err().to_string().contains("cannot be read"));
}
