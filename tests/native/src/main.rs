use mlua::{Function, Lua, Table, Value, chunk::Compiler, ffi};
use std::{collections::BTreeMap, ffi::CString, time::Instant};

unsafe extern "C" {
    fn feedback_begin(state: *mut ffi::lua_State);
    fn feedback_compile(state: *mut ffi::lua_State, index: i32, feedback: i32, name: *const i8);
}

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let feedback = mode == "feedback";
    if feedback {
        for f in ["LuauCodegenRuntimeFeedback", "LuauRuntimeFeedback", "LuauPromoteProto"] {
            println!("FLAG {f} {:?}", Lua::set_fflag(f, true));
        }
    }
    let lua = Lua::new();
    lua.enable_jit(false);
    lua.globals().set_safeenv(true);
    lua.set_compiler(Compiler::new().set_optimization_level(2).set_type_info_level(1));
    if feedback {
        unsafe { lua.exec_raw::<()>((), |s| feedback_begin(s)).unwrap() };
    }
    let cases: Table = lua.load(include_str!("cases.luau")).set_name("=cases").eval().unwrap();
    let all: BTreeMap<String, Function> = cases.pairs::<String, Function>().map(Result::unwrap).collect();
    for (name, f) in all {
        if mode != "read" {
            let text = CString::new(name.clone()).unwrap();
            unsafe {
                lua.exec_raw::<()>(f.clone(), |s| {
                    feedback_compile(s, -1, feedback as i32, text.as_ptr().cast());
                    ffi::lua_settop(s, 0);
                })
                .unwrap()
            };
        }
        let mut last = (Value::Nil, 0.0);
        for k in 0..60 {
            last = f.call::<(Value, f64)>(()).unwrap();
            if k % 10 == 9 {
                lua.gc_collect().unwrap();
            }
        }
        let mut each = vec![];
        for _ in 0..80 {
            let at = Instant::now();
            last = f.call::<(Value, f64)>(()).unwrap();
            each.push(at.elapsed().as_secs_f64() * 1e9 / last.1);
        }
        each.sort_by(f64::total_cmp);
        println!("NS {mode} {name} {:.1} result {:?}", each[each.len() / 4], last.0);
    }
}
