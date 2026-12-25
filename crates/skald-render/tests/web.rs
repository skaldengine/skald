use naga::{AddressSpace, ImageClass, Module, ShaderStage, TypeInner, valid};
use std::{
    env::consts::EXE_SUFFIX,
    path::{Path, PathBuf},
    process::Command,
    thread,
};

const STORAGE_BUFFERS: usize = 8;
const SAMPLED_IMAGES: usize = 16;
const STORAGE_IMAGES: usize = 4;
const INVOCATIONS: u32 = 256;

struct Entry {
    file: PathBuf,
    stage: String,
    name: String,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn slangc() -> PathBuf {
    let own = std::env::var_os("SKALD_SLANGC").map(PathBuf::from);
    let path = own.unwrap_or_else(|| root().join(format!("tools/slang/bin/slangc{EXE_SUFFIX}")));
    assert!(
        path.is_file(),
        "The shader compiler {} is missing. Run scripts/setup.ps1 (Windows) or scripts/setup.sh (Linux).",
        path.display()
    );
    path
}
fn slang_files(folder: &str, start: &str) -> Vec<PathBuf> {
    let all = std::fs::read_dir(root().join(folder)).unwrap().map(|f| f.unwrap().path());
    let fits = |f: &PathBuf| {
        let name = f.file_name().unwrap().to_string_lossy();
        name.starts_with(start) && name.ends_with(".slang")
    };
    all.filter(fits).collect()
}
fn entries(file: &Path) -> Vec<Entry> {
    let text = std::fs::read_to_string(file).unwrap();
    let one = |part: &str| {
        let (stage, mut rest) = part.split_once("\")]").unwrap();
        while let Some(attribute) = rest.trim_start().strip_prefix('[') {
            rest = attribute.split_once(']').unwrap().1;
        }
        let name = rest.split_once('(').unwrap().0.split_whitespace().last().unwrap();
        Entry { file: file.into(), stage: stage.into(), name: name.into() }
    };
    text.split("[shader(\"").skip(1).map(one).collect()
}
fn wgsl(entry: &Entry) -> Result<String, String> {
    let made = Command::new(slangc())
        .arg(&entry.file)
        .args(["-entry", &entry.name, "-stage", &entry.stage, "-target", "wgsl", "-DWEB"])
        .args(["-matrix-layout-column-major", "-warnings-disable", "39001,41012,39029,30856,41017", "-I"])
        .arg(root().join("shaders"))
        .output()
        .unwrap();
    if made.status.success() {
        Ok(String::from_utf8(made.stdout).unwrap())
    } else {
        Err(String::from_utf8_lossy(&made.stderr).into())
    }
}
fn read(text: &str) -> Result<Module, String> {
    let module = naga::front::wgsl::parse_str(text).map_err(|e| e.emit_to_string(text))?;
    valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::empty())
        .validate(&module)
        .map_err(|e| e.emit_to_string(text))?;
    Ok(module)
}
fn over_the_limits(module: &Module) -> Vec<String> {
    let (mut buffers, mut sampled, mut storage) = (0, 0, 0);
    for (_, v) in module.global_variables.iter() {
        match (v.space, &module.types[v.ty].inner) {
            (AddressSpace::Storage { .. }, _) => buffers += 1,
            (_, TypeInner::Image { class: ImageClass::Storage { .. }, .. }) => storage += 1,
            (_, TypeInner::Image { .. }) => sampled += 1,
            _ => {}
        }
    }
    let count = [
        ("storage buffers", buffers, STORAGE_BUFFERS),
        ("sampled images", sampled, SAMPLED_IMAGES),
        ("storage images", storage, STORAGE_IMAGES),
    ];
    let mut out: Vec<String> = count
        .iter()
        .filter(|(_, n, most)| n > most)
        .map(|(what, n, most)| format!("it uses {n} {what}, a browser promises {most}"))
        .collect();
    for e in module.entry_points.iter().filter(|e| e.stage == ShaderStage::Compute) {
        let n: u32 = e.workgroup_size.iter().product();
        if n > INVOCATIONS {
            out.push(format!("a group has {n} invocations, a browser promises {INVOCATIONS}"));
        }
    }
    out
}
fn check(entry: &Entry) -> Vec<String> {
    let found = match wgsl(entry).and_then(|text| read(&text)) {
        Ok(module) => over_the_limits(&module),
        Err(e) => vec![e],
    };
    let file = entry.file.file_name().unwrap().to_string_lossy();
    found.into_iter().map(|e| format!("{file} [{}]: {e}", entry.name)).collect()
}

#[test]
fn shaders_of_the_light_path_run_in_a_browser() {
    let mut files = slang_files("crates/skald-render/tests/web", "");
    assert!(files.len() > 2, "the shaders of this test are missing");
    files.extend(slang_files("shaders", "raster_"));
    let all: Vec<Entry> = files.iter().flat_map(|f| entries(f)).collect();
    let wrong: Vec<String> = thread::scope(|s| {
        let running: Vec<_> = all.iter().map(|e| s.spawn(move || check(e))).collect();
        running.into_iter().flat_map(|r| r.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_shader_that_a_browser_refuses_is_found() {
    let far = "@group(0) @binding(0) var<storage, read> a: array<u32>;\n@compute @workgroup_size(32, 32, 1)\n\
               fn main() { _ = a[0]; }";
    let found = over_the_limits(&read(far).unwrap());
    assert_eq!(found, ["a group has 1024 invocations, a browser promises 256"]);
    assert!(read("fn f() -> f32 { return 1u; }").is_err());
}
