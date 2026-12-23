//! Laute im Klang finden. Jeder Laut hat aus der Tabelle eine Vorlage seines Spektrums. Mit Text wird die bekannte
//! Folge an den Klang gelegt, ohne Text die wahrscheinlichste gesucht. Beides ist dieselbe Suche über Dauern.
use super::{
    dsp::{BANDS, Frame, STEP},
    model::{Model, Part, Row, Sound, State, model, parts},
    phones::{Kind, PHONES, get, phone},
    text::{Word, silence},
};

/// Ein Laut mit Anfang und Ende in Sekunden
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seg {
    pub phone: u8,
    pub from: f32,
    pub to: f32,
    /// Trägt die Betonung seines Wortes: 0, 0.5 leicht, 1
    pub stress: f32,
}

/// Folge von Zuständen an den Klang legen. Liefert Anfang und Ende je Zustand in Fenstern.
fn fit(rows: &[Row], st: &[State]) -> Vec<(usize, usize)> {
    let (n, t) = (rows.len(), rows[0].sum.len());
    let mut best = vec![f32::MAX; (n + 1) * t];
    let mut from = vec![(0u32, 0u32); (n + 1) * t];
    best[0] = 0.0;
    for s in 0..n {
        let pause = get(st[s].phone).kind == Kind::Pause;
        // Vorgänger: der davor und, wenn der fehlen darf, auch der vorletzte
        let prev: &[usize] = if s > 0 && st[s - 1].skip { &[s, s - 1] } else { &[s] };
        for e in 1..t {
            let (mut b, mut o) = (f32::MAX, (0, 0));
            for d in rows[s].min..=rows[s].max.min(e) {
                for p in prev {
                    let c = best[p * t + e - d];
                    if c < f32::MAX && c < b {
                        let c = c + rows[s].cost(e - d, e, pause);
                        if c < b {
                            (b, o) = (c, (*p as u32, (e - d) as u32));
                        }
                    }
                }
            }
            (best[(s + 1) * t + e], from[(s + 1) * t + e]) = (b, o);
        }
    }
    let mut out = vec![(0, 0); n];
    let mut s = if st[n - 1].skip && best[(n - 1) * t + t - 1] < best[n * t + t - 1] { n - 1 } else { n };
    let mut e = t - 1;
    if best[s * t + e] == f32::MAX {
        return vec![];
    }
    while s > 0 {
        let (p, a) = from[s * t + e];
        out[s - 1] = (a as usize, e);
        (s, e) = (p as usize, a as usize);
    }
    out
}

fn states(words: &[Word]) -> Vec<State> {
    let rest = |skip| State { phone: silence(), part: Part::All, skip, stress: 0.0 };
    let mut out = vec![rest(true)];
    for (i, w) in words.iter().enumerate() {
        for (k, p) in w.phones.iter().enumerate() {
            let stress = if k != w.stress {
                0.0
            } else if w.heavy {
                1.0
            } else {
                0.5
            };
            out.extend(parts(*p).iter().map(|part| State { phone: *p, part: *part, skip: false, stress }));
        }
        if w.pause > 0.0 || i + 1 == words.len() || w.heavy {
            out.push(rest(true));
        }
    }
    out
}
fn segments(st: &[State], at: &[(usize, usize)]) -> Vec<Seg> {
    let mut out: Vec<Seg> = vec![];
    for (s, (a, b)) in st.iter().zip(at).filter(|(_, (a, b))| b > a) {
        let (from, to) = (*a as f32 * STEP, *b as f32 * STEP);
        match out.last_mut().filter(|l| s.part == Part::Burst && l.phone == s.phone) {
            Some(l) => l.to = to,
            None => out.push(Seg { phone: s.phone, from, to, stress: s.stress }),
        }
    }
    out
}

/// Laute des Texts im Klang. Leer, wenn der Text nicht hineinpasst.
pub fn with_text(f: &[Frame], words: &[Word]) -> Vec<Seg> {
    let mut s = Sound::new(f);
    let st = states(words);
    let usual: f32 = words.iter().flat_map(|w| &w.phones).map(|p| get(*p).ms * 0.001).sum();
    let loud = f.iter().filter(|f| f.level > s.floor + 12.0).count() as f32 * STEP;
    let tempo = (loud / usual.max(0.1)).clamp(0.5, 2.2);
    let run = |s: &Sound, warp: f32, own: &[Option<Model>]| {
        let rows: Vec<Row> = st
            .iter()
            .map(|x| {
                let m = own.get(x.phone as usize * 3 + x.part as usize).cloned().flatten();
                Row::new(s, &m.unwrap_or_else(|| model(get(x.phone), x.part, warp)), *x, tempo)
            })
            .collect();
        let at = fit(&rows, &st);
        let cost: f32 = at.iter().zip(&rows).filter(|((a, b), _)| b > a).map(|((a, b), r)| r.sum[*b] - r.sum[*a]).sum();
        (at, cost)
    };
    let pick = |s: &Sound| {
        let all = [0.88, 1.0, 1.12, 1.25].map(|w| (run(s, w, &[]), w));
        all.into_iter().filter(|r| !r.0.0.is_empty()).min_by(|a, b| a.0.1.total_cmp(&b.0.1))
    };
    let Some(((mut at, _), _)) = pick(&s) else { return vec![] };
    // Klangfarbe lernen, dann noch einmal die beste Rachenlänge suchen
    s.bias = bias(&s, &st, &at, 1.0);
    let Some(((next, _), warp)) = pick(&s) else { return vec![] };
    at = next;
    // Jeder Laut nähert sich dem an, wie diese Stimme ihn spricht
    for _ in 0..2 {
        let own = learn(&s, &st, &at, warp);
        let (next, _) = run(&s, warp, &own);
        if next.is_empty() {
            break;
        }
        at = next;
    }
    segments(&st, &at)
}
/// Mittlere Abweichung der stimmhaften Laute von ihrer Vorlage
fn bias(s: &Sound, st: &[State], at: &[(usize, usize)], warp: f32) -> [f32; BANDS] {
    let (mut sum, mut n) = ([0.0; BANDS], 0.0f32);
    for (x, (a, b)) in st.iter().zip(at) {
        if matches!(get(x.phone).kind, Kind::Vowel | Kind::Glide | Kind::Nasal) {
            let m = model(get(x.phone), x.part, warp);
            for f in &s.f[*a..*b] {
                (0..BANDS).for_each(|k| sum[k] += f.band[k] - m.band[k]);
                n += 1.0;
            }
        }
    }
    sum.map(|v| (v / (n + 10.0)).clamp(-12.0, 12.0))
}
/// Vorlagen aus den gefundenen Stellen. Seltene Laute bleiben nah an der Tabelle.
fn learn(s: &Sound, st: &[State], at: &[(usize, usize)], warp: f32) -> Vec<Option<Model>> {
    let mut all: Vec<Option<(Model, f32)>> = vec![None; PHONES.len() * 3];
    for (x, (a, b)) in st.iter().zip(at).filter(|(_, (a, b))| b > a) {
        let slot = &mut all[x.phone as usize * 3 + x.part as usize];
        // Die Tabelle zählt so viel wie acht Fenster
        let (m, n) = slot.get_or_insert_with(|| {
            let mut m = model(get(x.phone), x.part, warp);
            m.band.iter_mut().for_each(|v| *v *= 8.0);
            (m.level, m.voiced) = (m.level * 8.0, m.voiced * 8.0);
            (m, 8.0)
        });
        for f in &s.f[*a..*b] {
            (0..BANDS).for_each(|k| m.band[k] += f.band[k] - s.bias[k]);
            m.level += f.level - s.top;
            m.voiced += f.voiced;
            *n += 1.0;
        }
    }
    let mean = |(m, n): (Model, f32)| Model {
        band: m.band.map(|v| v / n),
        level: m.level / n,
        voiced: m.voiced / n,
        ms: m.ms,
    };
    all.into_iter().map(|s| s.map(mean)).collect()
}

/// Ohne Text: die Folge von Lauten, die am besten klingt. Ungenauer, aber Öffnung und Rundung stimmen.
pub fn without_text(f: &[Frame]) -> Vec<Seg> {
    let mut s = Sound::new(f);
    // Laute, die sich an den Lippen nicht unterscheiden, stehen einmal für alle
    let set = "_ a a: E e: I i: O o: U u: y: 2: @ l r j w m n f v s z S C x h p b t d k g";
    let st: Vec<State> = set
        .split(' ')
        .filter_map(phone)
        .flat_map(|p| parts(p).iter().map(move |part| State { phone: p, part: *part, skip: false, stress: 0.0 }))
        .collect();
    let run = |s: &Sound, warp: f32| {
        let rows: Vec<Row> = st.iter().map(|x| Row::new(s, &model(get(x.phone), x.part, warp), *x, 1.0)).collect();
        search(&rows, &st)
    };
    let best = |s: &Sound| {
        let all = [0.88, 1.0, 1.12, 1.25].map(|w| (run(s, w), w));
        all.into_iter().min_by(|a, b| a.0.1.total_cmp(&b.0.1)).unwrap()
    };
    let ((path, _), warp) = best(&s);
    let (here, at): (Vec<State>, Vec<(usize, usize)>) = path.iter().map(|(k, a, b)| (st[*k], (*a, *b))).unzip();
    s.bias = bias(&s, &here, &at, warp).map(|v| v * 0.6);
    let ((path, _), _) = best(&s);
    let (here, at): (Vec<State>, Vec<(usize, usize)>) = path.iter().map(|(k, a, b)| (st[*k], (*a, *b))).unzip();
    segments(&here, &at)
}
/// Kürzester Weg durch beliebige Folgen. Ein Knall folgt nur auf seinen Verschluss.
fn search(rows: &[Row], st: &[State]) -> (Vec<(usize, usize, usize)>, f32) {
    let (n, t) = (rows.len(), rows[0].sum.len());
    /// Jeder neue Laut kostet, sonst zerfällt der Klang in Splitter
    const NEW: f32 = 4.0;
    let mut end = vec![(f32::MAX, 0usize, 0usize); t];
    let mut shut = vec![(f32::MAX, 0usize); n * t];
    end[0] = (0.0, 0, 0);
    for e in 1..t {
        for s in 0..n {
            let pause = get(st[s].phone).kind == Kind::Pause;
            let (mut b, mut from) = (f32::MAX, 0);
            for d in rows[s].min..=rows[s].max.min(e) {
                let c = if st[s].part == Part::Burst { shut[(s - 1) * t + e - d].0 } else { end[e - d].0 + NEW };
                if c < b {
                    let c = c + rows[s].cost(e - d, e, pause);
                    if c < b {
                        (b, from) = (c, e - d);
                    }
                }
            }
            if st[s].part == Part::Shut {
                shut[s * t + e] = (b, from);
            } else if b < end[e].0 {
                end[e] = (b, s, from);
            }
        }
    }
    let (mut out, mut e) = (vec![], t - 1);
    while e > 0 && end[e].0 < f32::MAX {
        let (_, s, a) = end[e];
        out.push((s, a, e));
        e = a;
        if st[s].part == Part::Burst {
            let a = shut[(s - 1) * t + e].1;
            out.push((s - 1, a, e));
            e = a;
        }
    }
    out.reverse();
    (out, end[t - 1].0)
}
