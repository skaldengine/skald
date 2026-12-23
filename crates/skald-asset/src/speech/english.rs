//! Englische Wörter in Laute übersetzen: Regeln mit Umgebung nach dem Vorbild von NRL Report 7948 (gemeinfrei),
//! dazu die häufigsten Wörter, die sich an keine Regel halten.
use super::phones::{Kind, get, phone};

const KNOWN: &str = "the:D @|a:@|an:@ n|of:Q v|to:t u:|and:{ n d|i:a I|you:j u:|he:h i:|she:S i:|we:w i:|me:m i:|be:b i:|\
    was:w Q z|were:w 3:|are:A: r|is:I z|his:h I z|has:h { z|as:{ z|have:h { v|do:d u:|does:d V z|done:d V n|\
    one:w V n|once:w V n s|two:t u:|who:h u:|whose:h u: z|what:w Q t|where:w E r|there:D E r|their:D E r|they:D e: I|\
    said:s E d|says:s E z|come:k V m|some:s V m|none:n V n|love:l V v|above:@ b V v|give:g I v|live:l I v|gone:g Q n|\
    your:j O: r|our:a U r|hour:a U r|four:f O: r|for:f O: r|or:O: r|from:f r V m|with:w I D|this:D I s|that:D { t|\
    these:D i: z|those:D @ U z|then:D E n|than:D { n|them:D E m|though:D @ U|through:T r u:|thought:T O: t|\
    brought:b r O: t|enough:I n V f|rough:r V f|laugh:l A: f|could:k U d|would:w U d|should:S U d|eye:a I|eyes:a I z|\
    water:w O: t @|great:g r e: I t|again:@ g E n|people:p i: p @ l|any:E n i:|many:m E n i:|very:v E r i:|\
    old:@ U l d|cold:k @ U l d|told:t @ U l d|hold:h @ U l d|only:@ U n l i:|over:@ U v @|even:i: v @ n|ever:E v @|\
    never:n E v @|every:E v r i:|been:b I n|into:I n t u:|friend:f r E n d|heart:h A: r t|earth:3: T|world:w 3: l d|\
    word:w 3: d|words:w 3: d z|work:w 3: k|worm:w 3: m|blood:b l V d|door:d O: r|poor:p O: r|floor:f l O: r|\
    move:m u: v|prove:p r u: v|lose:l u: z|woman:w U m @ n|women:w I m I n|child:tS a I l d|children:tS I l d r @ n|\
    wind:w I n d|find:f a I n d|kind:k a I n d|mind:m a I n d|behind:b I h a I n d|climb:k l a I m|snow:s n @ U|\
    monk:m V N k|mountain:m a U n t @ n|mountains:m a U n t @ n z|dragon:d r { g @ n|river:r I v @|stone:s t @ U n|\
    warm:w O: m|war:w O:|listen:l I s @ n|dead:d E d|head:h E d|bread:b r E d|breath:b r E T|death:d E T|\
    know:n @ U|show:S @ U|low:l @ U|slow:s l @ U|own:@ U n|now:n a U|how:h a U|down:d a U n|town:t a U n|\
    stay:s t e: I|may:m e: I|day:d e: I|away:@ w e: I|no:n @ U|go:g @ U|so:s @ U|my:m a I|by:b a I|why:w a I|\
    if:I f|it:I t|its:I t s|in:I n|on:Q n|at:{ t|us:V s|up:V p|not:n Q t|but:b V t|not:n Q t";

/// Umgebung links, Buchstaben, Umgebung rechts, Laute. `#` Vokale, `:` beliebig viele Konsonanten, `^` einer,
/// `+` e, i oder y, `%` Endung, `_` Wortgrenze
const RULES: &str = "\
_|are|_|A: r;_|ar|o|@ r;|ar|#|E r;|as|s|{ s;|al|k|O:;|al|m|A:;|all||O: l;|alt||O: l t;|au||O:;|aw||O:;|air||E r;\
|ai||e: I;|ay||e: I;|a|^+:#|{;|a|^%|e: I;|ange|_|e: I n d Z;|ar||A: r;#:|al|_|@ l;_:|a|_|e: I;|a|_|@;|a||{;\
|b|b|;|bt|_|t;m|b|_|;|b||b;|ch|^|k;_|sch||s k;|tch||tS;|ch||tS;|ck||k;|c|+|s;|c|c|;|c||k;\
#:|ded|_|d I d;|dge||d Z;|d|d|;|d||d;#:|e|_|;_:|e|_|i:;#|ed|_|d;#:|e|d_|;|ev|er|E v;|eri|#|i: r i:;|er|#|E r;|er||@;\
|ew||j u:;|ear|^|3:;|ear||I r;|ea||i:;|eigh||e: I;|ei||i:;|ey||i:;|ee||i:;|eu||j u:;#:|es|_|I z;#:|e|s_|;#:|ely|_|l i:;\
|e|^%|i:;#:|en|_|@ n;#:|el|_|@ l;|e||E;|ff||f;|ful||f @ l;|f||f;|gh|t|;|igh||a I;|gg||g;_|gn||n;|ge|_|d Z;|g|+|d Z;|g||g;\
|h|#|h;|h||;_|in||I n;|ing|_|I N;|in|d|I n;|ier||i: @;#:|ied|_|i: d;|ied|_|a I d;|ies|_|i: z;|ie|_|a I;|ie||i:;\
|i|^%|a I;|ir||3:;|ique||i: k;|ign|_|a I n;|i|ld|a I;|i|_|a I;|i||I;|j||d Z;_|k|n|;|k||k;|le|_|@ l;|ll||l;|l||l;\
|mm||m;|mb|_|m;|m||m;|ng|_|N;|ng|^|N;|nk||N k;|nn||n;|n||n;\
|oor||O: r;|oo|k|U;|oo||u:;|ought||O: t;|ough||@ U;|ould||U d;|our||O: r;|ous|_|@ s;|ou||a U;|ow|_|@ U;|ow||a U;\
|oy||O Y;|oi||O Y;|oa||@ U;|or||O: r;|on|_|@ n;|o|^%|@ U;|o|_|@ U;|old||@ U l d;|o||Q;\
|ph||f;|pp||p;_|ps||s;|p||p;|qu||k w;|rr||r;_|wr||r;|r||r;|sh||S;|sion||Z @ n;|ssion||S @ n;|ss||s;|sure||Z @;\
#|s|#|z;#|se|_|z;|s|_|z;|st|le|s;|s||s;|tion||S @ n;|ture||tS @;|the|_|D;_|th||T;|ther||D @;|th||T;|tt||t;|t||t;\
|ur|#|U r;|ur||3:;|uy||a I;|ue||u:;|ui||u:;|u|^%|u:;|u|_|u:;|u||V;|v||v;_|wh||w;|w|#|w;|w||;_|x||z;|x||k s;\
_|y|#|j;#:|y|_|i:;_:|y|_|a I;|y|^%|a I;|y||I;|z|z|;|z||z";

fn vowel(c: char) -> bool {
    "aeiouy".contains(c)
}

pub fn word(w: &str) -> (Vec<u8>, usize) {
    let known = KNOWN.split('|').filter_map(|k| k.split_once(':')).find(|k| k.0 == w);
    let out = known.map_or_else(|| rules(w), |k| split(k.1));
    let stress = out.iter().position(|p| get(*p).kind == Kind::Vowel && get(*p).sym != "@").unwrap_or(0);
    (out, stress)
}
fn split(p: &str) -> Vec<u8> {
    let two = |s: &'static str| -> Vec<&'static str> { if s == "tS" { vec!["t", "S"] } else { vec![] } };
    p.split_whitespace()
        .flat_map(|s| {
            if s == "tS" {
                two("tS").into_iter().filter_map(phone).collect()
            } else {
                phone(s).into_iter().collect::<Vec<_>>()
            }
        })
        .collect()
}

fn rules(w: &str) -> Vec<u8> {
    let c: Vec<char> = std::iter::once('_').chain(w.chars()).chain(std::iter::once('_')).collect();
    let (mut i, mut out) = (1, vec![]);
    while i < c.len() - 1 {
        let hit = RULES.split(';').find_map(|r| {
            let p: Vec<&str> = r.split('|').collect();
            let [left, mid, right, ph] = p[..] else { return None };
            let n = mid.chars().count();
            let fits = mid.chars().enumerate().all(|(k, m)| c.get(i + k) == Some(&m));
            (fits && before(&c[..i], left) && after(&c[i + n..], right)).then_some((n, ph))
        });
        let (n, ph) = hit.unwrap_or((1, ""));
        out.extend(split(ph));
        i += n;
    }
    out
}
/// Passt die Umgebung links? Vom Buchstaben weg gelesen
fn before(c: &[char], rule: &str) -> bool {
    let mut i = c.len();
    for r in rule.chars().rev() {
        let prev = |i: usize| if i > 0 { c[i - 1] } else { '_' };
        match r {
            '#' => {
                if !vowel(prev(i)) {
                    return false;
                }
                while vowel(prev(i)) {
                    i -= 1;
                }
            }
            ':' => {
                while !vowel(prev(i)) && prev(i) != '_' {
                    i -= 1;
                }
            }
            r => {
                if prev(i) != r {
                    return false;
                }
                i = i.saturating_sub(1);
            }
        }
    }
    true
}
fn after(c: &[char], rule: &str) -> bool {
    let mut i = 0;
    for r in rule.chars() {
        let at = c.get(i).copied().unwrap_or('_');
        match r {
            '#' if vowel(at) => i += 1,
            '^' if !vowel(at) && at != '_' => i += 1,
            '+' if "eiy".contains(at) => i += 1,
            ':' => {
                while c.get(i).is_some_and(|x| !vowel(*x) && *x != '_') {
                    i += 1;
                }
            }
            '%' => {
                let rest: String = c[i.min(c.len())..].iter().collect();
                return ["er_", "e_", "es_", "ed_", "ing_", "ely_", "ers_"].contains(&rest.as_str());
            }
            '#' | '^' | '+' => return false,
            r if r == at => i += 1,
            _ => return false,
        }
    }
    true
}
