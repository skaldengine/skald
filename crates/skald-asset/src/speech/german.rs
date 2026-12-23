//! Deutsche Wörter in Laute übersetzen: Regeln von links nach rechts, dazu häufige Ausnahmen.
use super::phones::phone;

/// Kleine Wörter, die den Regeln nicht folgen, und solche mit kurzem Vokal vor einem Konsonanten
const KNOWN: &[(&str, &str)] = &[
    ("das", "d a s"),
    ("was", "v a s"),
    ("es", "E s"),
    ("an", "a n"),
    ("am", "a m"),
    ("im", "I m"),
    ("in", "I n"),
    ("bin", "b I n"),
    ("bis", "b I s"),
    ("um", "U m"),
    ("ob", "O p"),
    ("und", "U n t"),
    ("von", "f O n"),
    ("vom", "f O m"),
    ("vor", "f o: 6"),
    ("zum", "ts U m"),
    ("zur", "ts u: 6"),
    ("zu", "ts u:"),
    ("hat", "h a t"),
    ("man", "m a n"),
    ("mit", "m I t"),
    ("weg", "v E k"),
    ("ab", "a p"),
    ("der", "d e: 6"),
    ("er", "e: 6"),
    ("wer", "v e: 6"),
    ("her", "h e: 6"),
    ("dem", "d e: m"),
    ("den", "d e: n"),
    ("wen", "v e: n"),
    ("des", "d E s"),
    ("wir", "v i: 6"),
    ("mir", "m i: 6"),
    ("dir", "d i: 6"),
    ("ihr", "i: 6"),
    ("jetzt", "j E t s t"),
    ("nach", "n a: x"),
    ("hoch", "h o: x"),
    ("noch", "n O x"),
    ("doch", "d O x"),
    ("auch", "a U x"),
    ("nicht", "n I C t"),
    ("sind", "z I n t"),
    ("wird", "v I 6 t"),
    ("wohl", "v o: l"),
    ("viel", "f i: l"),
    ("vier", "f i: 6"),
    ("mönch", "m 9 n C"),
    ("berg", "b E 6 k"),
    ("stadt", "S t a t"),
    ("eis", "a I s"),
    ("tot", "t o: t"),
    ("tod", "t o: t"),
    ("mond", "m o: n t"),
    ("wort", "v O 6 t"),
    ("gab", "g a: p"),
    ("lag", "l a: k"),
    ("weil", "v a I l"),
    ("städte", "S t E: t @"),
];
/// Vorsilben ohne Ton
const LIGHT: &[&str] = &["be", "ge", "er", "ver", "zer", "ent", "emp"];
/// Vorsilben, die ein Wort im Inneren neu beginnen lassen
const FRONT: &[&str] =
    &["be", "ge", "er", "ver", "zer", "ent", "auf", "aus", "ein", "an", "ab", "vor", "über", "unter", "hin", "her"];

fn vowel(c: char) -> bool {
    "aeiouyäöü".contains(c)
}

/// Laute und die Stelle des betonten Vokals darin
pub fn word(w: &str) -> (Vec<u8>, usize) {
    if let Some((_, p)) = KNOWN.iter().find(|k| k.0 == w) {
        let v = split(p);
        let stress = v.iter().position(|p| is_vowel(*p)).unwrap_or(0);
        return (v, stress);
    }
    let c: Vec<char> = w.chars().collect();
    let mut r = Reader { c: &c, out: vec![], first: true };
    // Eine unbetonte Vorsilbe spricht sich für sich, danach beginnt das Wort neu
    let front = FRONT.iter().find(|p| w.starts_with(**p) && c.len() > p.chars().count() + 3);
    let start = front.map_or(0, |p| p.chars().count()).min(c.len());
    let light = front.is_some_and(|p| LIGHT.contains(p)) && !c.get(start).is_some_and(|c| *c == 'r' || *c == 'h');
    if light {
        let (p, vowel) = (front.unwrap(), if ["be", "ge"].contains(front.unwrap()) { "@" } else { "E" });
        let text = match *p {
            "er" => "E 6".into(),
            "ver" => "f E 6".into(),
            "zer" => "ts E 6".into(),
            p => p.chars().map(|c| if c == 'e' { vowel.into() } else { c.to_string() }).collect::<Vec<_>>().join(" "),
        };
        r.out = split(&text);
    }
    let from = r.out.len();
    r.read(if light { start } else { 0 }, if light { None } else { front.map(|_| start) });
    let stress = (from..r.out.len()).find(|i| is_vowel(r.out[*i])).unwrap_or(0);
    (r.out, stress)
}
fn is_vowel(p: u8) -> bool {
    super::phones::get(p).kind == super::phones::Kind::Vowel
}
fn split(p: &str) -> Vec<u8> {
    p.split_whitespace().flat_map(|s| if s == "ts" { vec!["t", "s"] } else { vec![s] }).filter_map(phone).collect()
}

struct Reader<'a> {
    c: &'a [char],
    out: Vec<u8>,
    /// Noch kein Vokal seit dem Wortanfang
    first: bool,
}
impl Reader<'_> {
    fn at(&self, i: usize) -> char {
        self.c.get(i).copied().unwrap_or(' ')
    }
    fn is(&self, i: usize, s: &str) -> bool {
        s.chars().enumerate().all(|(k, c)| self.at(i + k) == c)
    }
    fn put(&mut self, s: &str) {
        self.out.extend(split(s));
    }
    /// `seam`: hier beginnt nach einer Vorsilbe das eigentliche Wort
    fn read(&mut self, mut i: usize, seam: Option<usize>) {
        let begin = i;
        while i < self.c.len() {
            let head = i == begin || Some(i) == seam;
            i += if vowel(self.at(i)) { self.vowels(i, head) } else { self.consonants(i, head) };
        }
    }
    /// Ein Vokal ist lang vor h, vor einem einzelnen Konsonanten mit Vokal danach und am Ende
    fn long(&self, i: usize) -> bool {
        let (a, b) = (self.at(i), self.at(i + 1));
        match self.at(i) {
            ' ' => true,
            'h' => true,
            'ß' => true,
            'c' | 'x' | 'z' => false,
            's' if b == 'c' => false,
            _ if a == b => false,
            // Muta cum liquida zählt wie ein Konsonant: „Zebra“, „Regen“, „edle“
            _ if vowel(b) => true,
            'b' | 'd' | 'g' | 't' | 'k' | 'p' if (b == 'r' || b == 'l') && vowel(self.at(i + 2)) => true,
            // Einsilbig mit einem Konsonanten am Ende: meist lang („Tag“, „Buch“)
            _ => b == ' ' && self.first,
        }
    }
    fn vowels(&mut self, i: usize, head: bool) -> usize {
        for (s, p) in
            [("ei", "a I"), ("ai", "a I"), ("ey", "a I"), ("ay", "a I"), ("au", "a U"), ("eu", "O Y"), ("äu", "O Y")]
        {
            if self.is(i, s) {
                self.put(p);
                self.first = false;
                return 2;
            }
        }
        let (c, was) = (self.at(i), self.first);
        if c == 'i' && self.at(i + 1) == 'e' {
            self.put("i:");
            self.first = false;
            return if self.at(i + 2) == 'h' { 3 } else { 2 };
        }
        if c == self.at(i + 1) && "aeo".contains(c) {
            self.put(["a:", "e:", "o:"]["aeo".find(c).unwrap()]);
            self.first = false;
            return 2;
        }
        // Endungen: das e verschwindet fast
        if c == 'e' && !was && !head {
            let rest: String = self.c[i..].iter().collect();
            if rest == "er" || (rest.starts_with("er") && !vowel(self.at(i + 2))) {
                self.put("6");
                return 2;
            }
            if [
                "e", "en", "el", "em", "es", "et", "est", "end", "ens", "eln", "ern", "els", "ende", "enden", "te",
                "ten",
            ]
            .contains(&rest.as_str())
                || vowel(self.at(i + 2)) && !vowel(self.at(i + 1))
            {
                self.put("@");
                return 1;
            }
        }
        let long = self.long(i + 1);
        let p = match (c, long) {
            ('a', true) => "a:",
            ('a', _) => "a",
            ('e', true) => "e:",
            ('e', _) => "E",
            ('i', true) => "i:",
            ('i', _) => "I",
            ('o', true) => "o:",
            ('o', _) => "O",
            ('u', true) => "u:",
            ('u', _) => "U",
            ('ä', true) => "E:",
            ('ä', _) => "E",
            ('ö', true) => "2:",
            ('ö', _) => "9",
            ('ü' | 'y', true) => "y:",
            _ => "Y",
        };
        self.put(p);
        self.first = false;
        // Dehnungs-h ist stumm
        1 + (self.at(i + 1) == 'h') as usize
    }
    fn consonants(&mut self, i: usize, head: bool) -> usize {
        let (c, n) = (self.at(i), self.at(i + 1));
        let before = if i == 0 { ' ' } else { self.at(i - 1) };
        let ends = !vowel(n) && !"lrnm".contains(n) || n == ' ';
        for (s, p) in [
            ("tsch", "t S"),
            ("sch", "S"),
            ("chs", "k s"),
            ("ck", "k"),
            ("ph", "f"),
            ("qu", "k v"),
            ("tz", "t s"),
            ("dt", "t"),
            ("nk", "N k"),
            ("ng", "N"),
            ("th", "t"),
        ] {
            if self.is(i, s) && !(s == "chs" && self.at(i + 3) == 't') {
                self.put(p);
                return s.len();
            }
        }
        if c == 'c' && n == 'h' {
            self.put(if "aou".contains(before) {
                "x"
            } else if head {
                "k"
            } else {
                "C"
            });
            return 2;
        }
        if head && c == 's' && (n == 'p' || n == 't') {
            self.put("S");
            return 1;
        }
        let same = c.to_string();
        let p = match c {
            's' if vowel(n) && (head || vowel(before) || "nlrm".contains(before)) => "z",
            's' | 'ß' => "s",
            'z' => "ts",
            'v' => {
                if head || n == ' ' {
                    "f"
                } else {
                    "v"
                }
            }
            'w' => "v",
            'x' => "k s",
            'c' => {
                if "ei".contains(n) {
                    "ts"
                } else {
                    "k"
                }
            }
            'b' if ends => "p",
            'd' if ends => "t",
            'g' if n == ' ' && before == 'i' => "C",
            'g' if ends => "k",
            'r' if !vowel(n) && !head && vowel(before) => "6",
            'r' => "R",
            'h' if !head && !vowel(n) => "",
            'b' | 'd' | 'f' | 'g' | 'h' | 'j' | 'k' | 'l' | 'm' | 'n' | 'p' | 't' => &same,
            _ => "",
        };
        self.put(p);
        1 + (c == n && c != ' ') as usize
    }
}
