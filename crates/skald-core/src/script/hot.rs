use super::R;
use crate::tally;
use mlua::{Function, Lua, debug::Debug, ffi};
use skald_work::{Instant, part};
use std::{
    collections::{HashMap, HashSet},
    sync::{LazyLock, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

const ENOUGH: u32 = 10;
const STEPS: u32 = 64;
const PER_STEP: Duration = Duration::from_micros(250);

type Spot = (&'static str, usize);
static KNOWN: LazyLock<Mutex<HashSet<Spot>>> = LazyLock::new(Default::default);

fn known() -> MutexGuard<'static, HashSet<Spot>> {
    KNOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
struct Heat {
    hits: HashMap<Spot, u32>,
    chosen: HashSet<Spot>,
    waiting: Vec<Function>,
    steps: u32,
}
impl Heat {
    fn hit(&mut self, spot: Spot, was_hot: bool) -> bool {
        if self.chosen.contains(&spot) {
            return false;
        }
        let hits = self.hits.entry(spot).or_default();
        *hits += 1;
        (was_hot || *hits >= ENOUGH) && self.chosen.insert(spot)
    }
    fn step(&mut self) {
        self.steps += 1;
        if self.steps.is_multiple_of(STEPS) {
            self.hits.clear();
        }
    }
}

pub(super) fn begin(lua: &Lua) {
    let how = std::env::var("SKALD_JIT").unwrap_or_default();
    lua.enable_jit(how == "all");
    if how != "all" && how != "0" && is_supported() {
        lua.set_app_data(Heat::default());
    }
}

fn is_supported() -> bool {
    unsafe { ffi::luau_codegen_supported() != 0 }
}

pub(super) fn feel(lua: &Lua, d: &Debug) {
    let Some(mut heat) = lua.app_data_mut::<Heat>() else { return };
    let s = d.source();
    let (Some(file), Some(line)) = (s.short_src, s.line_defined) else { return };
    if s.what == "main" || file == "eval" {
        return;
    }
    let spot = (skald_work::name(&file), line);
    let was_hot = known().contains(&spot);
    if heat.hit(spot, was_hot) {
        known().insert(spot);
        heat.waiting.push(d.function());
    }
}

pub(super) fn forge(lua: &Lua) -> R<()> {
    let Some(mut heat) = lua.app_data_mut::<Heat>() else { return Ok(()) };
    heat.step();
    let waiting = std::mem::take(&mut heat.waiting);
    drop(heat);
    if waiting.is_empty() {
        return Ok(());
    }
    part!("machine code");
    let begun = Instant::now();
    let mut rest = waiting.into_iter();
    for f in rest.by_ref() {
        make_native(lua, f)?;
        tally::add("function made native", 1);
        if begun.elapsed() > PER_STEP {
            break;
        }
    }
    if let Some(mut heat) = lua.app_data_mut::<Heat>() {
        heat.waiting.splice(0..0, rest);
    }
    Ok(())
}

fn make_native(lua: &Lua, f: Function) -> R<()> {
    unsafe {
        lua.exec_raw(f, |state| {
            ffi::luau_codegen_compile(state, -1);
            ffi::lua_settop(state, 0);
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::code;
    use std::collections::BTreeSet;

    const MATHS: &str = r#"
local function mix(n)
    local out, seed = {}, 12345
    local function rand(a, b)
        seed = (seed * 1103515245 + 12345) % 2147483648
        return a + (b - a) * (seed / 2147483648)
    end
    local function put(x) table.insert(out, if x == x then string.pack("<d", x) else "not a no") end
    local function each(v) put(v.x) put(v.y) put(v.z) end
    for _ = 1, n do
        local a, b, t = rand(-900, 900), rand(-3, 3), rand(0, 1)
        local p, q = vector.create(a, b, t), vector.create(rand(-9, 9), rand(-9, 9), rand(-9, 9))
        put(a * b + t) put(a / b - t) put(a % b) put(a // b) put(a ^ 2) put(a ^ 3) put(math.abs(a) ^ 0.5)
        put(math.abs(a) ^ t) put(math.sin(a)) put(math.cos(a)) put(math.tan(b)) put(math.atan2(a, b)) put(math.exp(b))
        put(math.log(math.abs(a))) put(math.sqrt(math.abs(a))) put(math.floor(a)) put(math.ceil(a)) put(math.round(a))
        put(math.clamp(a, b, 5)) put(math.min(a, b, t)) put(math.max(a, b, t)) put(math.sign(a)) put(math.fmod(a, b))
        put(math.noise(b, t)) put(math.map(a, -900, 900, b, 7)) put(math.lerp(a, b, t)) put(math.pow(math.abs(b), t))
        put(vector.dot(p, q)) put(vector.magnitude(p)) put(vector.angle(p, q))
        each(p * t + q) each(p / q) each(-p * q) each(p // q) each(vector.normalize(p)) each(vector.cross(p, q))
        each(vector.lerp(p, q, t)) each(vector.floor(p)) each(vector.max(p, q)) each(vector.clamp(p, vector.min(q, -q), vector.max(q, -q)))
        put(bit32.bxor(math.floor(math.abs(a)), 77)) put(a * 0.1 + b * 0.2 + t * 0.3)
    end
    return table.concat(out)
end
return mix
"#;

    #[test]
    fn machine_code_reckons_the_same_to_the_last_bit() {
        let run = |text: &str, native: bool| {
            let lua = Lua::new();
            lua.globals().set_safeenv(true);
            lua.enable_jit(false);
            let mix: Function = code::chunk(&lua, "test/maths.luau", text).eval().unwrap();
            if native && is_supported() {
                make_native(&lua, mix.clone()).unwrap();
            }
            mix.call::<mlua::LuaString>(2000).unwrap().as_bytes().to_vec()
        };
        let named = MATHS.replace("math.lerp(", "lerp(");
        let named = format!("local lerp = math.lerp{named}");
        for text in [MATHS, named.as_str()] {
            let (slow, fast) = (run(text, false), run(text, true));
            assert_eq!((slow.len(), fast.len()), (2000 * 62 * 8, 2000 * 62 * 8));
            let pairs = slow.chunks(8).zip(fast.chunks(8)).enumerate();
            let other: BTreeSet<usize> = pairs.filter(|(_, (a, b))| a != b).map(|(k, _)| k % 62).collect();
            assert!(other.is_empty(), "these of the 62 values differ: {other:?}");
        }
    }

    #[test]
    fn what_the_watch_meets_often_becomes_machine_code_once() {
        if !is_supported() {
            return;
        }
        let lua = Lua::new();
        lua.enable_jit(false);
        lua.set_app_data(Heat::default());
        let met = |lua: &Lua, ()| {
            lua.inspect_stack(1, |d| feel(lua, d));
            Ok(())
        };
        let knock = lua.create_function(met).unwrap();
        lua.globals().set("knock", knock).unwrap();
        let text = "function busy(n) local s = 0 for k = 1, n do s += k % 7 knock() end return s end\n\
                    function lazy(n) return busy(n) end";
        code::chunk(&lua, "test/busy.luau", text).exec().unwrap();
        let lazy: Function = lua.globals().get("lazy").unwrap();
        let made = |knocks: u32| {
            tally::count("function made native", || {
                assert_eq!(lazy.call::<u32>(knocks).unwrap(), (1..=knocks).map(|k| k % 7).sum::<u32>());
                forge(&lua).unwrap();
            })
        };
        assert_eq!([made(ENOUGH - 1), made(1), made(ENOUGH * 9), made(0)], [0, 1, 0, 0]);
    }

    #[test]
    fn only_what_costs_much_in_every_step_is_chosen() {
        let (little, much) = (("little", 1), ("much", 1));
        let mut heat = Heat::default();
        for step in 0..STEPS * 20 {
            if step % STEPS < ENOUGH - 1 {
                assert!(!heat.hit(little, false));
            }
            heat.step();
        }
        let chosen = (0..ENOUGH * 3).filter(|_| heat.hit(much, false)).count();
        assert_eq!(chosen, 1);
        assert!(heat.hit(("before", 1), true), "what was chosen in the last scene is chosen at once");
    }

    #[test]
    fn a_function_becomes_machine_code_while_a_coroutine_waits_in_it() {
        let lua = Lua::new();
        lua.enable_jit(false);
        let text = "local function f(n) local s = n for k = 1, 5 do s = s * 2 + coroutine.yield(s) end return s end\n\
                    return f, coroutine.wrap(f)";
        let (f, wait): (Function, Function) = code::chunk(&lua, "test/wait.luau", text).eval().unwrap();
        let first = [wait.call::<f64>(1).unwrap(), wait.call::<f64>(1).unwrap()];
        if is_supported() {
            make_native(&lua, f).unwrap();
        }
        lua.gc_collect().unwrap();
        let rest: Vec<f64> = (0..4).map(|_| wait.call(1).unwrap()).collect();
        assert_eq!((first, &rest[..]), ([1.0, 3.0], &[7.0, 15.0, 31.0, 63.0][..]));
    }
}
