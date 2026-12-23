//! Einen geschriebenen Satz in Laute mit Pausen und Betonung zerlegen.
use super::{english, german, phones::phone};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    De,
    En,
}
/// Ein Wort als Laute
#[derive(Clone, Debug)]
pub struct Word {
    pub text: String,
    pub phones: Vec<u8>,
    /// Stelle des betonten Vokals in `phones`
    pub stress: usize,
    /// Trägt Bedeutung, wird also eher betont
    pub heavy: bool,
    /// Pause danach in Sekunden
    pub pause: f32,
    /// Satzende: `.`, `?`, `!`, `,` oder leer
    pub mark: char,
}

/// Wörter, die im Satz untergehen
const LIGHT_DE: &str = " der die das den dem des ein eine einen einem einer und oder aber in im an am auf aus von vom zu \
    zum zur mit bei ist sind war es er sie ich du wir ihr sich nicht so wie als dass wenn man hat ";
const LIGHT_EN: &str = " the a an and or but in on at of to for with from is are was were be been it he she i you we they \
    his her its our your my that this as if so not has have had do does by them me him us ";

/// Sprache an häufigen Wörtern und Umlauten erkennen
pub fn guess(text: &str) -> Lang {
    let t = text.to_lowercase();
    let count = |list: &str| words(&t).filter(|w| list.contains(&format!(" {w} "))).count() * 2;
    let de = count(LIGHT_DE) + t.chars().filter(|c| "äöüß".contains(*c)).count() * 3;
    if de > count(LIGHT_EN) { Lang::De } else { Lang::En }
}
fn words(t: &str) -> impl Iterator<Item = &str> {
    t.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty())
}

/// Ziffern einzeln, das genügt für Lippen
fn digit(c: char, l: Lang) -> Option<&'static str> {
    const DE: [&str; 10] = ["null", "eins", "zwei", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun"];
    const EN: [&str; 10] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
    let d = c.to_digit(10)? as usize;
    Some(if l == Lang::De { DE[d] } else { EN[d] })
}

pub fn parse(text: &str, l: Lang) -> Vec<Word> {
    let mut out: Vec<Word> = vec![];
    let mut cur = String::new();
    let flush = |cur: &mut String, out: &mut Vec<Word>| {
        let w = std::mem::take(cur);
        let w = w.trim_matches(['\'', '-']).to_string();
        if w.is_empty() {
            return;
        }
        let (phones, stress) = if l == Lang::De { german::word(&w) } else { english::word(&w.replace('\'', "")) };
        if phones.is_empty() {
            return;
        }
        let light = if l == Lang::De { LIGHT_DE } else { LIGHT_EN };
        let heavy = !light.contains(&format!(" {w} "));
        out.push(Word { text: w, phones, stress, heavy, pause: 0.0, mark: ' ' });
    };
    let pause = |out: &mut Vec<Word>, s: f32, m: char| {
        if let Some(w) = out.last_mut().filter(|w| w.pause < s) {
            (w.pause, w.mark) = (s, m);
        }
    };
    for c in text.to_lowercase().chars() {
        if c.is_alphabetic() || c == '\'' || c == '’' {
            cur.push(if c == '’' { '\'' } else { c });
            continue;
        }
        flush(&mut cur, &mut out);
        if let Some(d) = digit(c, l) {
            cur.push_str(d);
            flush(&mut cur, &mut out);
        }
        match c {
            '.' | '?' | '!' | '…' => pause(&mut out, 0.55, if c == '…' { '.' } else { c }),
            ',' | ';' | ':' | '–' | '—' => pause(&mut out, 0.26, ','),
            _ => {}
        }
    }
    flush(&mut cur, &mut out);
    out
}
/// Alle Laute hintereinander, Pausen als `_`. Für Meldungen und Tests
pub fn spell(w: &[Word]) -> String {
    let sym = |p: &u8| super::phones::get(*p).sym;
    let one = |w: &Word| {
        let s = w.phones.iter().map(sym).collect::<Vec<_>>().join(" ");
        if w.pause > 0.0 { format!("{s} _") } else { s }
    };
    w.iter().map(one).collect::<Vec<_>>().join(" | ")
}
/// Nummer der Pause
pub fn silence() -> u8 {
    phone("_").unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(l: Lang, want: &[(&str, &str)]) {
        let got: Vec<_> = want.iter().map(|(w, _)| (*w, spell(&parse(w, l)))).collect();
        let bad: Vec<_> = got.iter().zip(want).filter(|(g, w)| g.1 != w.1).map(|(g, w)| (g, w.1)).collect();
        assert!(bad.is_empty(), "{bad:#?}");
    }
    #[test]
    fn german_words() {
        check(
            Lang::De,
            &[
                ("Drache", "d R a x @"),
                ("Schlucht", "S l U x t"),
                ("Wasser", "v a s 6"),
                ("alt", "a l t"),
                ("Jahre", "j a: R @"),
                ("sprechen", "S p R E C @ n"),
                ("König", "k 2: n I C"),
                ("vergessen", "f E 6 g E s @ n"),
                ("Stein", "S t a I n"),
                ("Tag", "t a: k"),
                ("Liebe", "l i: b @"),
                ("Feuer", "f O Y 6"),
                ("Quelle", "k v E l @"),
                ("Zunge", "t s U N @"),
            ],
        );
    }
    #[test]
    fn english_words() {
        check(
            Lang::En,
            &[
                ("stone", "s t @ U n"),
                ("night", "n a I t"),
                ("sleep", "s l i: p"),
                ("shadow", "S { d @ U"),
                ("fire", "f a I r"),
                ("thing", "T I N"),
                ("make", "m e: I k"),
                ("chain", "t S e: I n"),
            ],
        );
    }
    #[test]
    fn sentences_have_pauses_and_a_language() {
        assert_eq!(guess("Der Berg schläft nicht, er wartet."), Lang::De);
        assert_eq!(guess("The mountain does not sleep, it waits."), Lang::En);
        let w = parse("Hör zu, Wanderer. 3 Tore!", Lang::De);
        assert_eq!(w.iter().map(|w| w.text.as_str()).collect::<Vec<_>>(), ["hör", "zu", "wanderer", "drei", "tore"]);
        assert!(w[1].pause > 0.1 && w[2].pause > w[1].pause && w[0].pause == 0.0);
    }
}
