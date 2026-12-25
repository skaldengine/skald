//! Findet ein fertiges Spiel jeden übersetzten Shader wieder? Ohne Grafikkarte und ohne Übersetzer.
use super::*;
use std::{collections::BTreeMap, fs, path::Path};

/// So viel, wie das Lesen verlangt: vier Bytes, mit denen SPIR-V beginnt
const CODE: [u8; 4] = [3, 2, 0x23, 7];
const C: vk::ShaderStageFlags = vk::ShaderStageFlags::COMPUTE;

fn write(p: &Path, text: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}
/// Shader der Engine und des Spiels unter diesem Ordner. Einen Übersetzer gibt es dort nicht
fn paths(root: &Path) -> ShaderPaths {
    write(&root.join("shaders/a.slang"), "#include \"b.slang\"\nvoid first() {}\nvoid second() {}\n");
    write(&root.join("shaders/b.slang"), "float b;\n");
    write(&root.join("shaders/rays.slang"), "void gen() {}\n");
    write(&root.join("shaders/ground.slang"), "void ground() {}\n");
    let glow = root.join("games/g/shaders/glow.slang");
    write(&glow, "#include \"b.slang\"\nvoid effect() {}\n");
    let pair = |a: &str, b: &str| BTreeMap::from([(a.to_string(), b.to_string())]);
    let own = Own {
        files: [("glow.slang".to_string(), glow)].into(),
        made: pair("own_a.slang", "#include \"a.slang\"\n"),
        twins: pair("a.slang:first", "own_a.slang"),
    };
    let (src, ready) = (root.join("shaders"), root.join("spirv"));
    let spirv = root.join("cache/shaders");
    ShaderPaths { own: own.into(), src, ready, driver: spirv.join("d"), spirv, slangc: root.join("no_compiler") }
}
fn pipes() -> Vec<PipeDesc> {
    let rays = vec![("gen", vk::ShaderStageFlags::RAYGEN_KHR)];
    vec![
        PipeDesc::compute("a.slang", "first"),
        PipeDesc::compute("a.slang", "second"),
        PipeDesc { name: "rays", file: "rays.slang", entries: rays, kind: Kind::Rays { depth: 1 } },
        PipeDesc::compute("ground.slang", "ground"),
        PipeDesc::compute("own/glow.slang", "fs"),
        // Diesen Shader hat das Spiel nicht mehr
        PipeDesc::compute("own/old.slang", "fs"),
    ]
}

#[test]
fn a_finished_game_has_every_shader_and_needs_no_compiler() {
    let root = std::env::temp_dir().join(format!("skald_ship_{}", std::process::id()));
    fs::remove_dir_all(&root).ok();
    let (here, all) = (paths(&root.join("engine")), pipes());
    // Was fehlt, fällt beim Bauen auf und nicht erst beim Spieler
    let e = format!("{:#}", here.ship(&all).unwrap_err());
    assert!(e.contains("shader compiler"), "{e}");
    // Der Zwilling springt nur für seinen Einstieg ein
    let want = [
        ("own_a.slang", "first"),
        ("a.slang", "second"),
        ("rays.slang", "gen"),
        ("ground.slang", "ground"),
        ("own/glow.slang", "fs"),
    ];
    let mut made = vec![];
    for (file, e) in want {
        let out = here.spv(file, e, here.source_hash(file).unwrap());
        fs::create_dir_all(&here.spirv).unwrap();
        fs::write(&out, CODE).unwrap();
        made.push(out);
    }
    made.sort();
    let ship = here.ship(&all).unwrap();
    assert_eq!(ship, made);
    // Zuerst kommt, was am längsten dauert, und Fehlendes vor allem anderen
    let hash = |f: &str| (f.to_string(), here.source_hash(f).unwrap());
    let hash: HashMap<_, _> = ["own_a.slang", "a.slang"].map(hash).into();
    let slow = here.spv("own_a.slang", "first", hash["own_a.slang"]);
    fs::write(&slow, CODE.repeat(3)).unwrap();
    assert!(here.weight(&all[0], &hash) > here.weight(&all[1], &hash));
    fs::write(&slow, CODE).unwrap();
    assert!(here.weight(&PipeDesc::compute("a.slang", "third"), &hash) > 1 << 30);
    // An einem anderen Ort, nur mit dem, was eingepackt wurde
    let there = paths(&root.join("player"));
    fs::create_dir_all(&there.spirv).unwrap();
    for f in ship {
        fs::copy(&f, there.spirv.join(f.file_name().unwrap())).unwrap();
    }
    for (file, e) in want {
        let code = there.code(file, e, C, there.source_hash(file).unwrap());
        assert_eq!(code.unwrap(), [0x0723_0203], "{file} {e}");
    }
    fs::remove_dir_all(&root).ok();
}
#[test]
fn a_shader_includes_only_files_of_the_game_and_the_engine() {
    let root = std::env::temp_dir().join(format!("skald_include_{}", std::process::id()));
    fs::remove_dir_all(&root).ok();
    let all = paths(&root);
    assert!(all.source_hash("own/glow.slang").is_ok());
    for line in ["#include \"../notes.slang\"", "#  include </notes.slang>", "import \"C:/notes.slang\";"] {
        write(&root.join("games/g/shaders/glow.slang"), &format!("{line}\nvoid effect() {{}}\n"));
        let e = format!("{:#}", all.source_hash("own/glow.slang").unwrap_err());
        assert!(e.contains("shaders/glow.slang") && e.contains("does not name a file of the game"), "{e}");
    }
    fs::remove_dir_all(&root).ok();
}
