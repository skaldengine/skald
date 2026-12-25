//! Einen Shader des Spiels so weit verstehen, wie die Engine es braucht: welche Funktionen er hat und welche Werte.
//! Den Rest prüft der Übersetzer.
use anyhow::{Result, bail, ensure};

/// Art eines Werts
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// So viele Zahlen
    Float(usize),
    Int,
    Bool,
    Image,
    /// Speicher eines `[[compute]]` mit demselben Namen. Er hat keinen Wert, den jemand setzen könnte
    Grid,
    /// Bild eines `[[screen]]` mit `picture`: das mit demselben Namen, oder eins, das `values` nennt
    Picture,
}
impl Kind {
    fn of(t: &str) -> Option<Self> {
        Some(match t {
            "float" => Self::Float(1),
            "float2" => Self::Float(2),
            "float3" => Self::Float(3),
            "float4" => Self::Float(4),
            "int" => Self::Int,
            "bool" => Self::Bool,
            "Image" => Self::Image,
            "Grid" => Self::Grid,
            "Picture" => Self::Picture,
            _ => return None,
        })
    }
    pub fn size(self) -> usize {
        if let Self::Float(n) = self { n } else { 1 }
    }
    pub(super) fn wants(self) -> String {
        match self {
            Self::Float(1) | Self::Int => "a number".into(),
            Self::Float(n) => format!("a list of {n} numbers"),
            Self::Bool => "true or false".into(),
            Self::Image => "the name of a texture set".into(),
            Self::Grid => "left out, a Grid shows the [[compute]] of the scene with its name".into(),
            Self::Picture => "the name of a [[screen]] with `picture`".into(),
        }
    }
}
/// Ein Feld aus `struct Values`
#[derive(Clone, Debug, PartialEq)]
pub struct OwnValue {
    pub name: String,
    pub kind: Kind,
    pub default: [f32; 4],
    /// Kommentar in derselben Zeile, für den Editor
    pub note: String,
}
/// Welche Funktionen ein Shader hat, und damit, wofür er taugt
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Does {
    pub surface: bool,
    pub moves: bool,
    pub holes: bool,
    pub particle: bool,
    pub ribbon: bool,
    pub cell: bool,
    /// Teilchen aus dem Speicher eines Schritts
    pub speck: bool,
    pub screen: bool,
    /// Schreibt in ein eigenes Bild
    pub draw: bool,
    /// Beleuchtet das ganze Bild
    pub light: bool,
    /// Ein Aufkleber
    pub decal: bool,
    pub water: bool,
    /// Ein Stück der Oberfläche
    pub ui: bool,
    /// Strahlen sehen das Material ohne ihn, siehe [`super::variant::plain`]
    pub plain: bool,
}
impl Does {
    /// Für Materialien
    pub fn things(self) -> bool {
        self.surface || self.moves || self.holes
    }
    pub(super) fn any(self) -> bool {
        self.things()
            || self.particle
            || self.ribbon
            || self.cell
            || self.speck
            || self.screen
            || self.draw
            || self.light
            || self.decal
            || self.water
            || self.ui
    }
}
/// Funktionen, die nur mit ihrem ersten Parameter gemeint sind: So darf ein Helfer für 2D heißen, wie er will
pub(super) const PARTICLE: &str = "float4 particle(Particle p, Values v)";
pub(super) const RIBBON: &str = "float4 ribbon(Ribbon r, Values v)";
pub(super) const CELL: &str = "float4 cell(Cell c, Values v)";
pub(super) const SPECK: &str = "void speck(inout Speck s, Values v)";
pub(super) const SCREEN: &str = "float3 screen(Pixel p, Values v)";
pub(super) const DRAW: &str = "float4 draw(Pixel p, Values v)";
pub(super) const LIGHT: &str = "float3 light(Lit l, Values v)";
pub(super) const DECAL: &str = "void decal(inout Surface s, Point p, Values v)";
pub(super) const WATER: &str = "void water(inout Water w, Point p, Values v)";
pub(super) const UI: &str = "float4 ui(Ui u, Values v)";

#[derive(Debug, Default, PartialEq)]
pub(super) struct Head {
    pub does: Does,
    pub values: Vec<OwnValue>,
}

/// Ein Wort oder Zeichen und wo es beginnt
type Token<'a> = (&'a str, usize);

/// Kommentare durch Leerzeichen ersetzen, Zeilen und Stellen bleiben
pub(super) fn bare(t: &str) -> String {
    let b = t.as_bytes();
    let mut out = b.to_vec();
    let mut i = 0;
    while i < b.len() {
        let end = match &b[i..] {
            [b'"', ..] => {
                // Texte bleiben stehen, ein `//` darin ist keiner
                i += 1;
                while i < b.len() && b[i] != b'"' && b[i] != b'\n' {
                    i += 1 + (b[i] == b'\\') as usize;
                }
                i += 1;
                continue;
            }
            [b'/', b'/', ..] => t[i..].find('\n').map_or(b.len(), |n| i + n),
            [b'/', b'*', ..] => t[i + 2..].find("*/").map_or(b.len(), |n| i + n + 4),
            _ => {
                i += 1;
                continue;
            }
        };
        out[i..end].iter_mut().filter(|c| **c != b'\n').for_each(|c| *c = b' ');
        i = end;
    }
    String::from_utf8(out).unwrap_or_default()
}
fn tokens(t: &str) -> Vec<Token<'_>> {
    let (mut out, mut from) = (vec![], None);
    for (i, c) in t.char_indices() {
        if c.is_alphanumeric() || c == '_' || c == '.' {
            from.get_or_insert(i);
            continue;
        }
        if let Some(f) = from.take() {
            out.push((&t[f..i], f));
        }
        if !c.is_whitespace() {
            out.push((&t[i..i + c.len_utf8()], i));
        }
    }
    out.extend(from.map(|f| (&t[f..], f)));
    out
}
/// Zeile einer Stelle, ab eins
fn line(t: &str, at: usize) -> usize {
    t[..at].matches('\n').count() + 1
}

pub(super) fn read(text: &str) -> Result<Head> {
    let clean = bare(text);
    let all = tokens(&clean);
    let mut h = Head::default();
    h.does.plain = super::variant::plain(&clean)?;
    let (mut deep, mut empty) = (0i32, None);
    for (k, t) in all.iter().enumerate() {
        match t.0 {
            "{" => deep += 1,
            "}" => deep -= 1,
            _ => {}
        }
        if deep != 0 {
            continue;
        }
        let next = |n: usize| all.get(k + n).map_or("", |t| t.0);
        if t.0 == "struct" && next(1) == "Values" && next(2) == "{" {
            h.values = values(text, &all[k + 3..])?;
            empty = h.values.is_empty().then(|| line(text, t.1));
            continue;
        }
        if next(2) != "(" {
            continue;
        }
        let d = &mut h.does;
        let (on, wants) = match (t.0, next(1), next(3)) {
            ("void", "surface", _) => (&mut d.surface, "void surface(inout Surface s, Point p, Values v)"),
            ("float3", "move", _) => (&mut d.moves, "float3 move(Point p, Values v)"),
            ("bool", "hole", _) => (&mut d.holes, "bool hole(Point p, Values v)"),
            ("float4", "particle", "Particle") => (&mut d.particle, PARTICLE),
            ("float4", "ribbon", "Ribbon") => (&mut d.ribbon, RIBBON),
            ("float4", "cell", "Cell") => (&mut d.cell, CELL),
            ("float4", "ui", "Ui") => (&mut d.ui, UI),
            ("float3", "screen", "Pixel") => (&mut d.screen, SCREEN),
            ("float4", "draw", "Pixel") => (&mut d.draw, DRAW),
            ("float3", "light", "Lit") => (&mut d.light, LIGHT),
            ("void", "decal", "inout" | "Surface") => (&mut d.decal, DECAL),
            ("void", "water", "inout") if next(4) == "Water" => (&mut d.water, WATER),
            ("void", "speck", "inout") if next(4) == "Speck" => (&mut d.speck, SPECK),
            ("void", "speck", "Speck") => (&mut d.speck, SPECK),
            ("void", "water", "Water") => (&mut d.water, WATER),
            _ => continue,
        };
        // Der Übersetzer würde einen Fehler im erzeugten Teil melden, den niemand kennt
        let has = all[k + 3..].iter().take_while(|t| t.0 != ")").filter(|t| t.0 == ",").count();
        let need = wants.matches(',').count();
        ensure!(has == need, "line {}: this function has to be `{wants}`", line(text, t.1));
        // Ohne `inout` übersetzt sie, und nichts von dem, was sie tut, kommt an
        ensure!(
            t.0 != "void" || next(3) == "inout",
            "line {}: without `inout` the {} stays as it was, write `{wants}`",
            line(text, t.1),
            if matches!(next(1), "water" | "speck") { next(1) } else { "surface" }
        );
        *on = true;
    }
    if let Some(at) = empty.filter(|_| h.does.any()) {
        bail!("line {at}: `struct Values` is empty. Remove it, or write a value like `float amount = 1;` into it")
    }
    Ok(h)
}

/// Felder bis zur schließenden Klammer
fn values(text: &str, t: &[Token]) -> Result<Vec<OwnValue>> {
    let mut out: Vec<OwnValue> = vec![];
    let mut k = 0;
    while let Some(first) = t.get(k).filter(|t| t.0 != "}") {
        let len = t[k..].iter().position(|t| t.0 == ";").unwrap_or(t.len() - k);
        let f = &t[k..k + len];
        let at = line(text, first.1);
        let end = t.get(k + len).map_or(text.len(), |t| t.1);
        k += len + 1;
        let (Some(kind), Some(name)) = (Kind::of(first.0), f.get(1)) else {
            bail!(
                "line {at}: a value has to be `float`, `float2`, `float3`, `float4`, `int`, `bool`, `Image`, `Grid` \
                 or `Picture`, not `{}`",
                first.0
            )
        };
        ensure!(
            f.len() == 2 || f.get(2).is_some_and(|t| t.0 == "="),
            "line {at}: write one value per line: `float {} = 1;`",
            name.0
        );
        ensure!(out.iter().all(|o| o.name != name.0), "line {at}: there are two values called '{}'", name.0);
        let default = default(kind, f.get(3..).unwrap_or(&[]));
        let Some(default) = default else {
            bail!("line {at}: give the default of '{}' as plain numbers, like `float3(1, .5, 0)`", name.0)
        };
        let rest = text[end..].lines().next().unwrap_or("");
        let note = rest.split_once("//").map_or("", |n| n.1).trim_start_matches('/').trim().to_string();
        out.push(OwnValue { name: name.0.into(), kind, default, note });
    }
    ensure!(out.len() <= 32, "a shader can have at most 32 values, this one has {}", out.len());
    Ok(out)
}
/// Zahlen hinter dem Gleichheitszeichen
fn default(kind: Kind, t: &[Token]) -> Option<[f32; 4]> {
    let mut out = [0.0; 4];
    if t.is_empty() {
        return Some(out);
    }
    let (mut n, mut sign) = (0, 1.0);
    let mut set = |v: f32, n: &mut usize| {
        *out.get_mut(*n)? = v;
        *n += 1;
        Some(())
    };
    for (w, _) in t {
        match *w {
            "-" => sign = -1.0,
            "+" | "(" | ")" | "{" | "}" | "," => {}
            "float2" | "float3" | "float4" if n == 0 => {}
            "true" => set(1.0, &mut n)?,
            "false" => set(0.0, &mut n)?,
            w => {
                let v: f32 = w.trim_end_matches(['f', 'F', 'h']).parse().ok()?;
                set(sign * v, &mut n)?;
                sign = 1.0;
            }
        }
    }
    let size = kind.size();
    if n == 1 && size > 1 {
        out = [out[0]; 4];
        n = size;
    }
    (n == size && !matches!(kind, Kind::Image | Kind::Grid | Kind::Picture)).then_some(out)
}
