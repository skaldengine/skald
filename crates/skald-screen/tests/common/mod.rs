#![allow(dead_code)]
use skald_screen::{Ask, Frame, Look, Placed, Screen, Size, Theme, Wrong, read};
use std::rc::Rc;
use toml::{Table, Value};

pub struct Case {
    pub name: &'static str,
    pub toml: &'static str,
    pub luau: &'static str,
}
macro_rules! cases {
    ($($name:literal)*) => { [$(Case {
        name: $name,
        toml: include_str!(concat!("../screens/", $name, ".toml")),
        luau: include_str!(concat!("../screens/", $name, ".luau")),
    }),*] };
}
pub const CASES: [Case; 4] = cases!["stall" "pause" "hud" "chest"];

impl Case {
    pub fn read(&self) -> Screen {
        let file = format!("screens/{}.toml", self.name);
        read(&file, &self.toml.replace("\r\n", "\n")).unwrap_or_else(|e| panic!("{e}"))
    }
    pub fn values(&self) -> Table {
        self.read().preview.unwrap()
    }
    pub fn script(&self, by_hand: bool, module: &str) -> String {
        script(self.name, by_hand.then_some(self.luau), &self.values(), module)
    }
}
pub fn case(name: &str) -> &'static Case {
    CASES.iter().find(|c| c.name == name).unwrap()
}
pub fn script(name: &str, by_hand: Option<&str>, values: &Table, module: &str) -> String {
    let made = match by_hand {
        Some(text) => format!("(function()\n{text}\nend)()(U, f.values, f)"),
        None => format!("require({module:?}).open({name:?}, f)"),
    };
    let values = luau(&Value::Table(values.clone()));
    format!(
        "local U = require('skald/ui')
local V = {values}
local own = {{
    values = function() return V end,
    dust = function(x, y, w, h) ui:rect(x, y, w, h, {{ 1, 1, 1, 0.5 }}) end,
    note = function() return U.text('Take what you need', 'small') end,
}}
local f = setmetatable(own, {{ __index = function(_, n)
    if n == 'close' then return nil end
    return function(...) called(n, ...) end
end }})
U.show({name:?}, {made})"
    )
}
fn luau(v: &Value) -> String {
    match v {
        Value::String(s) => format!("{s:?}"),
        Value::Array(a) => format!("{{ {} }}", a.iter().map(luau).collect::<Vec<_>>().join(", ")),
        Value::Table(t) => {
            let all: Vec<String> = t.iter().map(|(k, v)| format!("[{k:?}] = {}", luau(v))).collect();
            format!("{{ {} }}", all.join(", "))
        }
        v => v.to_string(),
    }
}

pub struct Plain(Table);
impl Plain {
    pub fn look() -> Rc<dyn Look> {
        let text = include_str!("../../../skald-ui/src/text/standard.toml");
        Rc::new(Self(text.parse().unwrap()))
    }
    fn of(&self, style: &str, key: &str) -> Option<f64> {
        let v = self.0["style"].get(style)?.get(key)?;
        v.as_float().or_else(|| v.as_integer().map(|n| n as f64))
    }
}
impl Look for Plain {
    fn size(&self, text: &str, ask: &Ask) -> [f64; 2] {
        let size = ask.size.or_else(|| self.style(&ask.style)).unwrap();
        let spacing = ask.spacing.or_else(|| self.of(&ask.style, "spacing")).unwrap_or(0.0);
        let line = ask.line.or_else(|| self.of(&ask.style, "line")).unwrap_or(1.85);
        let wide = |n: usize| n as f64 * (size * 0.5 + spacing);
        let max = ask.max.unwrap_or(f64::INFINITY);
        let (mut most, mut now, mut rows) = (0, 0, 1);
        for word in text.split(' ').map(|w| if w.starts_with('<') { 2 } else { w.chars().count() }) {
            let with = if now == 0 { word } else { now + 1 + word };
            if now > 0 && wide(with) > max {
                rows += 1;
                now = word;
            } else {
                now = with;
            }
            most = most.max(now);
        }
        [wide(most), f64::from(rows) * size * line]
    }
    fn style(&self, name: &str) -> Option<f64> {
        let known = name.is_empty() || name == "body" || self.0["style"].get(name).is_some();
        known.then(|| self.of(name, "size").unwrap_or(22.0))
    }
    fn picture(&self, name: &str) -> Option<[f64; 2]> {
        ["wood", "lid"].contains(&name).then_some([200.0, 100.0])
    }
    fn theme(&self) -> Theme {
        let part = |k: &str| self.0[k].as_table().unwrap().clone();
        Theme { color: part("color"), boxes: part("box") }
    }
}

pub fn shape(f: &Frame) -> Vec<Placed> {
    f.blocks.iter().map(|b| Placed { id: String::new(), ..b.clone() }).collect()
}
pub fn screens() -> [(&'static str, Size); 10] {
    [
        ("phone", Size::new(1080, 2400)),
        ("small phone", Size::new(750, 1334)),
        ("phone on its side", Size::new(2400, 1080)),
        ("tablet", Size::new(1536, 2048)),
        ("tablet on its side", Size::new(2048, 1536)),
        ("handheld", Size::new(1280, 800)),
        ("monitor", Size::new(1920, 1080)),
        ("television", Size::new(3840, 2160)),
        ("wide monitor", Size::new(3440, 1440)),
        ("very wide monitor", Size::new(5120, 1440)),
    ]
}
pub fn wrongs(f: &Frame) -> Vec<(String, Wrong)> {
    f.troubles().into_iter().map(|t| (t.id, t.what)).collect()
}
