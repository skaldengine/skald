//! OBJ mit seinen Materialien (MTL). Auch das liest `ufbx`, nur die Materialdateien sucht dieser Teil selbst, damit
//! ein Pfad aus der Datei nicht irgendwohin zeigen kann.
use super::{build, options};
use crate::{gltf::Doc, project::inside};
use anyhow::{Context, Result};
use std::path::Path;
use ufbx::{BlobOpt, FileFormat, LoadOpts};

pub fn open(path: &Path) -> Result<Doc> {
    let b = crate::load(path)?;
    let dir = path.parent().unwrap_or(Path::new("."));
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let mut names = libraries(&b);
    if names.is_empty() {
        names.push(format!("{stem}.mtl"));
    }
    let (mut looks, mut lost) = (vec![], vec![]);
    for n in names {
        match find(dir, &n) {
            Some(b) => looks.extend(b.into_iter().chain(*b"\n")),
            None => lost.push(n),
        }
    }
    let mut d = parse(&b, &looks, dir, &stem).with_context(|| path.display().to_string())?;
    if !lost.is_empty() && !d.list("materials").is_empty() {
        let n = lost.join(", ");
        d.notes.insert(format!("The materials are grey, because {n} is missing. Put it next to the model"));
    }
    Ok(d)
}
/// `looks`: Inhalt der Materialdateien
pub fn parse(b: &[u8], looks: &[u8], dir: &Path, stem: &str) -> Result<Doc> {
    let o = LoadOpts {
        file_format: FileFormat::Obj,
        obj_mtl_data: BlobOpt::Ref(looks),
        // Eine Einheit nennt das Format nicht. Üblich sind Meter, für alles andere gibt es --scale
        obj_unit_meters: 1.0,
        obj_axes: ufbx::axes_right_handed_y_up(),
        ..options()
    };
    build(b, dir, stem, o).context("the OBJ file cannot be read")
}
/// Namen hinter `mtllib`. Ein Name darf Leerzeichen haben, mehrere stehen meistens in eigenen Zeilen
fn libraries(b: &[u8]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for l in b.split(|c| *c == b'\n').filter(|l| l.trim_ascii_start().starts_with(b"mtllib")) {
        let own = String::from_utf8_lossy(&l.trim_ascii()[6..]).trim().replace('\\', "/");
        if !own.is_empty() && !out.contains(&own) {
            out.push(own);
        }
    }
    out
}
/// Erst wie genannt, dann nur unter dem Namen neben dem Modell. Nie außerhalb seines Ordners
fn find(dir: &Path, name: &str) -> Option<Vec<u8>> {
    let short = name.rsplit('/').next().unwrap_or(name);
    [name, short].into_iter().filter_map(|n| inside(dir, n)).find_map(|p| crate::load(&p).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gltf::{floats, index};
    const HOUSE: &str = "# ein Dreieck und ein Viereck\nmtllib my house.mtl\no Wall\nv 0 0 0\nv 1 0 0\nv 1 2 0\nv 0 2 0\n\
        vt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\nvn 0 0 1\nusemtl brick\nf 1/1/1 2/2/1 3/3/1 4/4/1\nusemtl gate\nf 1 2 3\n";
    const LOOKS: &str = "newmtl brick\nKd 0.6 0.2 0.1\nNs 100\nnewmtl gate\nKd 1 1 1\nd 0.5\nPm 1\nPr 0.25\n";

    #[test]
    fn faces_and_materials_arrive() {
        let d = parse(HOUSE.as_bytes(), LOOKS.as_bytes(), Path::new("."), "house").unwrap();
        let parts: Vec<_> = d.list("meshes").iter().flat_map(|m| m["primitives"].as_array().unwrap()).collect();
        let named = |n: &str| {
            let at = d.list("materials").iter().position(|m| m["name"] == n).unwrap();
            let p = parts.iter().find(|p| index(&p["material"]) == Some(at)).unwrap();
            (&d.list("materials")[at], d.read(index(&p["indices"]).unwrap()).unwrap().1.len())
        };
        let (brick, corners) = named("brick");
        assert_eq!(corners, 6);
        let c = floats::<4>(&brick["pbrMetallicRoughness"]["baseColorFactor"], [0.0; 4]);
        assert!((c[0] - 0.6).abs() < 1e-4 && c[3] == 1.0, "{brick}");
        let (gate, corners) = named("gate");
        let p = &gate["pbrMetallicRoughness"];
        assert_eq!((corners, gate["alphaMode"].as_str()), (3, Some("BLEND")));
        assert!(p["metallicFactor"] == 1.0 && p["roughnessFactor"] == 0.25, "{gate}");
        // Höhe in Metern, ungedreht
        let a = index(&parts[0]["attributes"]["POSITION"]).unwrap();
        assert!(d.vecs::<3>(a).unwrap().iter().any(|p| *p == [1.0, 2.0, 0.0]));
    }
    #[test]
    fn material_files_are_found_by_name() {
        assert_eq!(libraries(HOUSE.as_bytes()), ["my house.mtl"]);
        assert_eq!(libraries(b"mtllib a.mtl\r\nv 0 0 0\nmtllib sub\\b.mtl\r\n"), ["a.mtl", "sub/b.mtl"]);
        let dir = std::env::temp_dir().join(format!("skald_obj_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("house.obj"), HOUSE).unwrap();
        let d = open(&dir.join("house.obj")).unwrap();
        assert!(d.notes.iter().any(|n| n.contains("my house.mtl is missing")), "{:?}", d.notes);
        std::fs::write(dir.join("my house.mtl"), LOOKS).unwrap();
        assert!(open(&dir.join("house.obj")).unwrap().notes.is_empty());
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        assert!(find(&dir.join("sub"), "../my house.mtl").is_none(), "nothing outside the folder is read");
        assert!(find(&dir, "C:/work/my house.mtl").is_some() && find(&dir, "../sub/my house.mtl").is_some());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn nonsense_is_no_model() {
        for s in ["f 1 2 3\n", "v a b c\nf 1/9/9 -5 7\n", "usemtl x\nf\n", "v 1 1 1\nf 1 1 99999999999999\n"] {
            // Ein Fehler oder ein leeres Modell, aber nie ein Absturz
            drop(parse(s.as_bytes(), b"newmtl\nmap_Kd\n", Path::new("."), "x"));
        }
    }
}
