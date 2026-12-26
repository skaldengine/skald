use naga::{AddressSpace, ImageClass, Module, ShaderStage, TypeInner, valid};
use std::{
    collections::HashSet,
    env::consts::EXE_SUFFIX,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    thread,
};

const STORAGE_BUFFERS: usize = 8;
const SAMPLED_IMAGES: usize = 16;
const STORAGE_IMAGES: usize = 4;
const INVOCATIONS: u32 = 256;
const LAYOUT: [&str; 3] = ["-matrix-layout-column-major", "-warnings-disable", "39001,41012,39029,30856,41017"];
const CAPABILITY: u32 = 17;
const REFUSED: [(u32, &str); 12] = [
    (9, "16 bit floats"),
    (55, "reading a storage image without stating its format"),
    (61, "waves"),
    (62, "waves"),
    (63, "waves"),
    (64, "waves"),
    (65, "waves"),
    (66, "waves"),
    (67, "waves"),
    (68, "waves"),
    (4472, "ray queries"),
    (5283, "mesh shaders"),
];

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
#[derive(Default)]
struct Reader {
    defined: HashSet<String>,
    seen: HashSet<PathBuf>,
    text: String,
}
impl Reader {
    fn new(defined: &[&str]) -> Self {
        Self { defined: defined.iter().map(|d| d.to_string()).collect(), ..Self::default() }
    }
    fn file(&mut self, file: &Path) {
        if self.seen.insert(file.into()) {
            self.lines(&std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display())));
        }
    }
    fn holds(&self, rule: &str) -> bool {
        let one = |t: &str| {
            let name = t.trim_start_matches('!').strip_prefix("defined(").and_then(|n| n.strip_suffix(')'));
            let known = self.defined.contains(name.unwrap_or_else(|| panic!("'#if {rule}' is not understood here")));
            known != t.starts_with('!')
        };
        rule.split("||").any(|all| all.split("&&").all(|t| one(t.trim())))
    }
    fn lines(&mut self, text: &str) {
        let mut open: Vec<bool> = vec![];
        for line in text.lines() {
            let live = open.iter().all(|o| *o);
            let Some(order) = line.trim().strip_prefix('#') else {
                if live {
                    self.text += line;
                    self.text.push('\n');
                }
                continue;
            };
            let (word, rest) = order.split_once(' ').unwrap_or((order, ""));
            let name = rest.trim().split([' ', '(']).next().unwrap_or("");
            match word {
                "ifdef" => open.push(self.defined.contains(name)),
                "ifndef" => open.push(!self.defined.contains(name)),
                "if" => open.push(self.holds(rest.trim())),
                "else" => open.last_mut().into_iter().for_each(|o| *o = !*o),
                "endif" => drop(open.pop()),
                "define" if live => drop(self.defined.insert(name.into())),
                "undef" if live => drop(self.defined.remove(name)),
                "include" if live => self.file(&root().join("shaders").join(rest.trim().trim_matches('"'))),
                _ => {}
            }
        }
    }
}
fn entries(file: &Path, defined: &[&str]) -> Vec<Entry> {
    let mut reader = Reader::new(defined);
    reader.file(file);
    let one = |part: &str| {
        let (stage, mut rest) = part.split_once("\")]").unwrap();
        while let Some(attribute) = rest.trim_start().strip_prefix('[') {
            rest = attribute.split_once(']').unwrap().1;
        }
        let name = rest.split_once('(').unwrap().0.split_whitespace().last().unwrap();
        Entry { file: file.into(), stage: stage.into(), name: name.into() }
    };
    reader.text.split("[shader(\"").skip(1).map(one).collect()
}
fn compiled(entry: &Entry, target: &str, more: &[&str]) -> Result<Vec<u8>, String> {
    let made = Command::new(slangc())
        .arg(&entry.file)
        .args(["-entry", &entry.name, "-stage", &entry.stage, "-target", target])
        .args(more)
        .args(LAYOUT)
        .arg("-I")
        .arg(root().join("shaders"))
        .output()
        .unwrap();
    if made.status.success() { Ok(made.stdout) } else { Err(String::from_utf8_lossy(&made.stderr).into()) }
}
fn wgsl(entry: &Entry) -> Result<String, String> {
    let text = String::from_utf8(compiled(entry, "wgsl", &["-DWEB"])?).unwrap();
    Ok(as_the_page_gets_it(&text, &entry.name))
}
fn as_the_page_gets_it(text: &str, entry: &str) -> String {
    let text = text.replace(&format!("fn {entry}("), "fn main(");
    let mut parts = text.split("@interpolate(");
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let (how, rest) = part.split_once(')').unwrap();
        if rest.trim_start().starts_with("@location") {
            out += &format!("@interpolate({how})");
        }
        out += rest;
    }
    out
}
fn spirv(entry: &Entry) -> Result<Vec<u32>, String> {
    let file = entry.file.file_stem().unwrap().to_string_lossy();
    let to = std::env::temp_dir().join(format!("skald_{}_{file}_{}.spv", std::process::id(), entry.name));
    let path = to.to_string_lossy();
    let vulkan = ["-profile", "spirv_1_6", "-fvk-use-scalar-layout", "-fvk-use-entrypoint-name", "-o", &path];
    compiled(entry, "spirv", &[&vulkan[..], &["-default-image-format-unknown"]].concat())?;
    let bytes = std::fs::read(&to).map_err(|e| e.to_string())?;
    std::fs::remove_file(&to).map_err(|e| e.to_string())?;
    Ok(bytes.chunks_exact(4).map(|w| u32::from_le_bytes(w.try_into().unwrap())).collect())
}
fn refused(code: &[u32]) -> Vec<String> {
    let (mut at, mut out) = (5, vec![]);
    while at < code.len() && code[at] & 0xffff == CAPABILITY {
        let found = REFUSED.iter().filter(|r| r.0 == code[at + 1]);
        out.extend(found.map(|r| format!("it needs {}, which a card without mesh shaders may not have", r.1)));
        at += (code[at] >> 16) as usize;
    }
    out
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
fn in_a_browser(entry: &Entry) -> Result<Vec<String>, String> {
    Ok(over_the_limits(&read(&wgsl(entry)?)?))
}
fn on_an_old_card(entry: &Entry) -> Result<Vec<String>, String> {
    Ok(refused(&spirv(entry)?))
}
type Check = fn(&Entry) -> Result<Vec<String>, String>;
fn wrong(entry: &Entry, check: Check) -> Vec<String> {
    let found = check(entry).unwrap_or_else(|e| vec![e]);
    let file = entry.file.file_name().unwrap().to_string_lossy();
    found.into_iter().map(|e| format!("{file} [{}]: {e}", entry.name)).collect()
}

#[test]
fn shaders_of_the_light_path_run_in_a_browser() {
    let mut files = slang_files("crates/skald-render/tests/web", "");
    assert!(files.len() > 2, "the shaders of this test are missing");
    files.extend(["raster_", "flat_", "ui.", "post_display"].iter().flat_map(|start| slang_files("shaders", start)));
    files.retain(|f| !f.ends_with("flat_effect.slang"));
    let all: Vec<Entry> = files.iter().flat_map(|f| entries(f, &["WEB"])).collect();
    assert_eq!(all.iter().filter(|e| e.name == "cull_nodes").count(), 1, "steps in included files are not found");
    nothing_wrong(&all, in_a_browser);
}
#[test]
fn shaders_of_the_light_path_run_on_an_old_card() {
    let shared = std::fs::read_to_string(root().join("crates/skald-render/src/frame/passes/mod.rs")).unwrap();
    let shared = shared.split_once("const LIGHT").unwrap().1.split_once("];").unwrap().0;
    let shared = shared
        .split('"')
        .filter(|n| n.ends_with(".slang"))
        .map(|n| root().join("shaders").join(n))
        .filter(|f| f.is_file());
    let mut files: Vec<PathBuf> = shared.collect();
    assert!(files.len() > 5, "the list LIGHT is not read");
    files.extend(["raster_", "flat_", "light_"].iter().flat_map(|start| slang_files("shaders", start)));
    files.retain(|f| !f.ends_with("flat_effect.slang"));
    nothing_wrong(&files.iter().flat_map(|f| entries(f, &[])).collect::<Vec<_>>(), on_an_old_card);
}
fn nothing_wrong(all: &[Entry], check: Check) {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut found = vec![];
        while let Some(entry) = all.get(next.fetch_add(1, Relaxed)) {
            found.extend(wrong(entry, check));
        }
        found
    };
    let compilers = thread::available_parallelism().map_or(1, |n| n.get().min(4));
    let mut found: Vec<String> = thread::scope(|s| {
        let running: Vec<_> = (0..compilers).map(|_| s.spawn(work)).collect();
        running.into_iter().flat_map(|r| r.join().unwrap()).collect()
    });
    found.sort();
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn a_shader_that_a_browser_refuses_is_found() {
    let far = "@group(0) @binding(0) var<storage, read> a: array<u32>;\n@compute @workgroup_size(32, 32, 1)\n\
               fn main() { _ = a[0]; }";
    let found = over_the_limits(&read(far).unwrap());
    assert_eq!(found, ["a group has 1024 invocations, a browser promises 256"]);
    assert!(read("fn f() -> f32 { return 1u; }").is_err());
}
#[test]
fn the_text_of_a_shader_is_mended_like_in_the_script_for_the_page() {
    let made =
        "fn cast(@location(0) @interpolate(flat) @location(1) a : u32, @interpolate(flat)  b : u32) { cast_(); }";
    let page = "fn main(@location(0) @interpolate(flat) @location(1) a : u32,   b : u32) { cast_(); }";
    assert_eq!(as_the_page_gets_it(made, "cast"), page);
}
