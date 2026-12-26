use super::super::code;
use anyhow::Result;
use mlua::{Function, Lua, ffi};

pub(super) struct Lines {
    lua: Lua,
    made: Function,
}

impl Lines {
    pub fn read(name: &str, text: &str) -> Result<Self> {
        let lua = Lua::new();
        lua.enable_jit(false);
        let made = lua.load(text).set_compiler(code::slow(text)).set_name(format!("={name}")).into_function();
        Ok(Self { made: made.map_err(super::super::error::clean)?, lua })
    }
    pub fn nearest(&self, line: u32) -> Option<u32> {
        let mut got = -1;
        let done = unsafe {
            self.lua.exec_raw::<()>(self.made.clone(), |st| got = ffi::lua_breakpoint(st, -1, line as i32, 1))
        };
        done.ok().and_then(|_| u32::try_from(got).ok())
    }
}

pub fn nearest(name: &str, text: &str, line: u32) -> Result<Option<u32>> {
    Ok(Lines::read(name, text)?.nearest(line))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_without_code_moves_to_the_next_one() {
        let text = "local a = 1\n\n-- a word\nlocal function f()\n    return a\nend\nreturn f\n";
        let at = |line| nearest("scripts/s.luau", text, line).unwrap();
        assert_eq!((at(1), at(2), at(5)), (Some(1), Some(4), Some(5)));
        assert_eq!(at(90), None);
        assert!(nearest("scripts/s.luau", "local = 3", 1).unwrap_err().to_string().contains("scripts/s.luau:1"));
    }
}
