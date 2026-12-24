//! Einen Effekt abwandeln: andere Farbe, größer, kräftiger, ein anderer aus derselben Familie. Geändert werden nur
//! Zahlen im Text, Reihenfolge und Kommentare bleiben. So entsteht aus einem Stück vom Lager ein eigenes.
use anyhow::{Context, Result, anyhow, ensure};
use skald_core::effects::{EffectDesc, EmitterDesc, LookName};
use toml_edit::{DocumentMut, Item, Table, Value};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Restyle {
    /// Neue Farbe für alles, was leuchtet. Rauch, Staub und Steine behalten ihre
    pub color: Option<[f32; 3]>,
    /// Faktor für alle Maße. Tempo wächst mit der Wurzel, wie bei `scale` von `fx:play`
    pub size: f32,
    /// Faktor für Anzahl, Helligkeit und Druck
    pub power: f32,
    /// Andere Zahl, anderes Stück. 0 = wie die Vorlage
    pub seed: u32,
}
impl Default for Restyle {
    fn default() -> Self {
        Self { color: None, size: 1.0, power: 1.0, seed: 0 }
    }
}

/// Zwei bis vier Stellen genügen, sonst steht 0.30000001192 in der Datei
fn tidy(v: f64) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return 0.0;
    }
    let k = 10f64.powi(2 - v.abs().log10().floor() as i32);
    (v * k).round() / k
}
/// `f` auf jede Zahl des Werts anwenden, bei einer Liste mit ihrer Stelle
fn each(v: &mut Value, at: usize, f: &mut dyn FnMut(usize, f64) -> f64) {
    let old = match v {
        Value::Integer(i) => *i.value() as f64,
        Value::Float(x) => *x.value(),
        Value::Array(a) => return a.iter_mut().enumerate().for_each(|(i, v)| each(v, i, f)),
        _ => return,
    };
    let new = f(at, old);
    if new == old {
        return;
    }
    let new = tidy(new);
    let decor = v.decor().clone();
    *v = if new.fract() == 0.0 && new.abs() < 1e9 { Value::from(new as i64) } else { Value::from(new) };
    *v.decor_mut() = decor;
}
/// Eine Tabelle, ob sie nun `[light]` heißt oder `light = { … }`
fn change(t: Option<&mut Item>, keys: &[&str], f: &mut dyn FnMut(usize, f64) -> f64) {
    let Some(t) = t.and_then(Item::as_table_like_mut) else { return };
    for k in keys {
        if let Some(v) = t.get_mut(k).and_then(Item::as_value_mut) {
            each(v, 0, f);
        }
    }
}
fn times(t: Option<&mut Item>, keys: &[&str], by: f64) {
    if by != 1.0 {
        change(t, keys, &mut |_, v| v * by);
    }
}

/// Der Text mit den neuen Zahlen. Er bleibt ein gültiger Effekt, wenn er vorher einer war
pub fn restyle(text: &str, r: &Restyle) -> Result<String> {
    ensure!((0.1..=20.0).contains(&r.size), "the size is a factor from 0.1 to 20, it is {}", r.size);
    ensure!((0.1..=5.0).contains(&r.power), "the power is a factor from 0.1 to 5, it is {}", r.power);
    let desc: EffectDesc = toml::from_str(text).context("the effect cannot be read")?;
    let mut doc: DocumentMut = text.parse().map_err(|e| anyhow!("{e}"))?;
    if let Some(c) = r.color {
        dye(&mut doc, &desc, c)?;
    }
    grow(&mut doc, r.size as f64);
    strengthen(&mut doc, &desc, r.power as f64);
    if r.seed != 0 {
        vary(&mut doc, &desc, r.seed);
    }
    let new = doc.to_string();
    toml::from_str::<EffectDesc>(&new).context("the changed effect cannot be read any more")?;
    Ok(new)
}
fn emitters(doc: &mut DocumentMut) -> impl Iterator<Item = &mut Table> {
    doc.get_mut("emitter").and_then(Item::as_array_of_tables_mut).into_iter().flat_map(|a| a.iter_mut())
}
/// Schlüssel einer Quelle, deren Tabelle selbst kein `Item` ist
fn turn(t: &mut Table, keys: &[&str], f: &mut dyn FnMut(usize, f64) -> f64) {
    for k in keys {
        if let Some(v) = t.get_mut(k).and_then(Item::as_value_mut) {
            each(v, 0, f);
        }
    }
}

fn grow(doc: &mut DocumentMut, k: f64) {
    if k == 1.0 {
        return;
    }
    let fast = k.sqrt();
    times(Some(doc.as_item_mut()), &["ignites"], k);
    times(Some(doc.as_item_mut()), &["range"], k.max(1.0));
    for t in emitters(doc) {
        turn(t, &["at", "area", "size", "swirl_size", "pull_at", "pull_range", "soft"], &mut |_, v| v * k);
        turn(t, &["vel", "spread", "outward", "swirl", "stretch"], &mut |_, v| v * fast);
        turn(t, &["per_metre"], &mut |_, v| v / k);
        times(t.get_mut("light"), &["power", "range"], k);
    }
    times(doc.get_mut("light"), &["at", "power", "range"], k);
    times(doc.get_mut("push"), &["at", "radius"], k);
    times(doc.get_mut("push"), &["power"], fast);
    times(doc.get_mut("flow"), &["at", "area", "below"], k);
    times(doc.get_mut("flow"), &["vel"], fast);
    change(doc.get_mut("flow"), &["size"], &mut |_, v| (v * k).clamp(0.5, 40.0));
}

fn shines(e: &EmitterDesc) -> bool {
    e.is_lit() < 0.5 && !matches!(e.look, LookName::Haze | LookName::Shock)
}
fn strengthen(doc: &mut DocumentMut, desc: &EffectDesc, p: f64) {
    if p == 1.0 {
        return;
    }
    for (t, e) in emitters(doc).zip(&desc.emitter) {
        // Ein einzelner Blitz bleibt einer, er wird nur heller
        if e.burst > 2 {
            turn(t, &["burst"], &mut |_, v| (v * p).round().max(1.0));
        }
        turn(t, &["rate", "per_metre"], &mut |_, v| v * p);
        let (bright, cover) = if shines(e) { (p.powf(0.5), 1.0) } else { (1.0, p.powf(0.35)) };
        turn(t, &["color"], &mut |i, v| if i < 3 { v * bright } else { (v * cover).min(v.max(1.0)) });
        times(t.get_mut("light"), &["power"], p);
    }
    times(doc.get_mut("light"), &["power"], p);
    times(doc.get_mut("push"), &["power"], p.sqrt());
    times(doc.get_mut("flow"), &["fuel", "smoke"], p.sqrt());
}

/// Zufall zu einem Schlüssel einer Quelle, -1 bis 1: Mit derselben Zahl kommt immer dasselbe heraus
fn luck(seed: u32, nr: usize, key: &str) -> f64 {
    let start = (seed as u64) << 32 | nr as u64;
    let mut h = key.bytes().fold(start ^ 0x9e37_79b9_7f4a_7c15, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    h = (h ^ h >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ h >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
    (h >> 40) as f64 / (1u64 << 23) as f64 - 1.0
}
/// Wie stark jeder Schlüssel schwanken darf. Wann etwas geschieht, bleibt: Danach richtet sich der Kampf
const LOOSE: [(&str, f64); 10] = [
    ("life", 0.15),
    ("size", 0.18),
    ("vel", 0.15),
    ("spread", 0.25),
    ("outward", 0.18),
    ("rate", 0.15),
    ("swirl", 0.4),
    ("swirl_size", 0.3),
    ("spin", 0.4),
    ("drag", 0.15),
];
fn vary(doc: &mut DocumentMut, desc: &EffectDesc, seed: u32) {
    // Ein Hauch anderer Farbe, für alle Teile derselbe
    let hue: [f64; 3] = std::array::from_fn(|i| 1.0 + 0.10 * luck(seed, i, "hue"));
    for (nr, (t, e)) in emitters(doc).zip(&desc.emitter).enumerate() {
        for (key, by) in LOOSE {
            let k = 1.0 + by * luck(seed, nr, key);
            turn(t, &[key], &mut |_, v| v * k);
        }
        if e.burst > 2 {
            let k = 1.0 + 0.2 * luck(seed, nr, "burst");
            turn(t, &["burst"], &mut |_, v| (v * k).round().max(1.0));
        }
        if shines(e) {
            turn(t, &["color"], &mut |i, v| if i < 3 { v * hue[i] } else { v });
        }
    }
}

/// Wie bunt eine Farbe ist, 0 = grau
fn vivid(c: &[f32]) -> f32 {
    let (top, low) = (c.iter().copied().fold(0.0, f32::max), c.iter().copied().fold(f32::MAX, f32::min));
    if top > 0.0 { 1.0 - low.max(0.0) / top } else { 0.0 }
}
/// Darunter gilt eine Farbe als weiß
const PALE: f32 = 0.35;

/// Alles, was leuchtet, bekommt die neue Farbe mit seiner alten Helligkeit. Weiße Kerne bleiben weiß, außer das ganze
/// Stück ist es, wie die Spur einer Klinge
fn dye(doc: &mut DocumentMut, desc: &EffectDesc, to: [f32; 3]) -> Result<()> {
    let top = to.iter().copied().fold(0.0, f32::max);
    ensure!(top > 0.0 && to.iter().all(|v| (0.0..=1e4).contains(v)), "the color needs three numbers, one above 0");
    let to = to.map(|v| (v / top) as f64);
    let own = |e: &EmitterDesc| {
        let row = e.colors.iter().map(|c| vivid(&c[1..4])).chain(e.palette.iter().map(|c| vivid(c)));
        (vivid(&e.color[..3]), row.fold(0.0, f32::max))
    };
    let most = desc.emitter.iter().filter(|e| shines(e)).map(|e| own(e).0.max(own(e).1)).fold(0.0, f32::max);
    let pale = most < PALE;
    let mixed = |c: [f64; 3], all: bool| {
        let m = c[0].max(c[1]).max(c[2]);
        let k = if all { 0.9 } else { (vivid(&c.map(|v| v as f32)) as f64 * 1.25).min(1.0) };
        std::array::from_fn::<f64, 3, _>(|i| m * (1.0 - k + k * to[i]))
    };
    // Was niemand schrieb, stünde sonst in der alten Farbe da
    let written = |c: &[f32]| toml_edit::value(c.iter().map(|v| tidy(*v as f64)).collect::<toml_edit::Array>());
    for (t, e) in emitters(doc).zip(&desc.emitter).filter(|(_, e)| shines(e)) {
        if !t.contains_key("color") {
            t.insert("color", written(&e.color));
        }
        let (base, rows) = own(e);
        let first = pale || base >= rows.min(PALE);
        if first {
            three(t.get_mut("color"), 0, &|c| mixed(c, pale));
        }
        // Ist die Farbe selbst gefärbt, sagt der Verlauf nur noch, wie hell sie ist
        let gray = |c: [f64; 3]| {
            let (m, k) = (c[0].max(c[1]).max(c[2]), vivid(&c.map(|v| v as f32)) as f64);
            c.map(|v| v + (m - v) * k)
        };
        for (key, from) in [("colors", 1), ("palette", 0)] {
            let list = t.get_mut(key).and_then(Item::as_array_mut);
            for v in list.into_iter().flat_map(|a| a.iter_mut()) {
                if first { paint(v, from, &gray) } else { paint(v, from, &|c| mixed(c, false)) }
            }
        }
    }
    let lamp = |c: [f64; 3]| mixed(c, desc.light.as_ref().is_some_and(|l| vivid(&l.color) < PALE));
    if let (Some(l), Some(d)) = (doc.get_mut("light").and_then(Item::as_table_like_mut), &desc.light) {
        if !l.contains_key("color") {
            l.insert("color", written(&d.color));
        }
        three(l.get_mut("color"), 0, &lamp);
    }
    if let Some(f) = doc.get_mut("flow").and_then(Item::as_table_like_mut)
        && desc.flow.as_ref().is_some_and(|f| f.fuel > 0.0)
    {
        f.insert("tint", written(&to.map(|v| v as f32)));
    }
    Ok(())
}
fn three(v: Option<&mut Item>, from: usize, f: &dyn Fn([f64; 3]) -> [f64; 3]) {
    if let Some(v) = v.and_then(Item::as_value_mut) {
        paint(v, from, f);
    }
}
/// Drei Zahlen einer Liste ab der Stelle `from` zusammen ändern
fn paint(v: &mut Value, from: usize, f: &dyn Fn([f64; 3]) -> [f64; 3]) {
    let mut old = vec![];
    each(v, 0, &mut |_, x| {
        old.push(x);
        x
    });
    let Some(c) = old.get(from..from + 3) else { return };
    let new = f([c[0], c[1], c[2]]);
    each(v, 0, &mut |i, x| if (from..from + 3).contains(&i) { new[i - from] } else { x });
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::effects::built_in_texts;
    fn read(t: &str) -> EffectDesc {
        toml::from_str(t).unwrap()
    }

    #[test]
    fn everything_in_stock_can_be_restyled() {
        let r = Restyle { color: Some([0.2, 0.4, 1.0]), size: 1.7, power: 1.4, seed: 5 };
        for (n, t) in built_in_texts() {
            let new = restyle(t, &r).unwrap_or_else(|e| panic!("{n}: {e:#}"));
            assert_eq!(new, restyle(t, &r).unwrap(), "{n}: the same number gives the same effect");
            assert_eq!(read(&new).emitter.len(), read(t).emitter.len());
            // Auf Windows kann Git die Dateien mit \r\n auschecken, geschrieben wird immer \n
            assert_eq!(restyle(t, &Restyle::default()).unwrap(), t.replace("\r\n", "\n"), "{n}");
        }
    }
    #[test]
    fn only_what_shines_takes_the_color() {
        let t = "# A test\n[[emitter]]\nlook = 'spark' # keeps\ncolor = [16, 7, 1.8, 1]\n[[emitter]]\ncolor = [0.4, 0.3, 0.2, 0.2]\n";
        let new = restyle(t, &Restyle { color: Some([0.0, 0.0, 0.5]), ..Default::default() }).unwrap();
        let d = read(&new);
        assert!(new.starts_with("# A test\n") && new.contains("# keeps"), "{new}");
        assert!(d.emitter[0].color[2] == 16.0 && d.emitter[0].color[0] < 1.0, "{new}");
        assert_eq!(d.emitter[1].color, [0.4, 0.3, 0.2, 0.2]);
        // Eine weiße Klinge wird als Ganzes rot
        let new = restyle(
            "[[emitter]]\nlook = 'arc'\ncolor = [7, 8, 10, 1]",
            &Restyle { color: Some([1.0, 0.0, 0.0]), ..Default::default() },
        );
        let c = read(&new.unwrap()).emitter[0].color;
        assert!(c[0] == 10.0 && c[1] <= 1.01, "{c:?}");
    }
}
