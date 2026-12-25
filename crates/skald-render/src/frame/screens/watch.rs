use std::collections::HashMap;

const LONG: usize = 60;
const LATE: u32 = 4;
const MOST: u32 = 2;

#[derive(Default)]
struct One {
    times: Vec<f32>,
    limit: f32,
    wait: u32,
    thin: u32,
    told: bool,
}
#[derive(Default)]
pub struct Watch(HashMap<String, One>);

pub fn title(kind: &str, name: &str) -> String {
    format!("[[{kind}]] {name}")
}
impl Watch {
    pub fn note(&mut self, title: &str, limit: f32, ms: Option<f32>, shrinks: bool) -> Option<String> {
        if !self.0.contains_key(title) {
            self.0.insert(title.into(), One::default());
        }
        let o = self.0.get_mut(title)?;
        if o.limit != limit {
            *o = One { limit, ..Default::default() };
        }
        let ms = ms.filter(|_| limit > 0.0 && !o.told)?;
        if o.wait > 0 {
            o.wait -= 1;
            return None;
        }
        o.times.push(ms);
        if o.times.len() < LONG {
            return None;
        }
        o.times.sort_by(f32::total_cmp);
        let mid = o.times[LONG / 2];
        o.times.clear();
        if mid <= limit {
            return None;
        }
        if shrinks && o.thin < MOST {
            o.thin += 1;
            o.wait = LATE;
            return (o.thin == 1).then(|| {
                format!("{title} takes {mid:.2} ms and may take {limit}. Its picture is computed smaller from now on")
            });
        }
        o.told = true;
        Some(format!(
            "{title} takes {mid:.2} ms on this graphics card and may take {limit}. Give it fewer cells, a smaller picture \
             or fewer turns, or raise `limit`"
        ))
    }
    pub fn thin(&self, title: &str) -> u32 {
        self.0.get(title).map_or(0, |o| o.thin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_takes_too_long_shrinks_twice_and_then_only_says_so() {
        let mut w = Watch::default();
        let mut said = vec![];
        for _ in 0..1000 {
            said.extend(w.note("a", 1.0, Some(3.0), true));
        }
        assert_eq!((w.thin("a"), said.len(), w.thin("b")), (2, 2, 0));
        assert!(said[0].contains("smaller") && said[1].contains("raise `limit`"));
        let all = (0..500).filter_map(|n| w.note("c", 1.0, Some(if n % 9 == 0 { 9.0 } else { 0.5 }), true));
        assert_eq!(all.count(), 0);
        assert!((0..500).all(|_| w.note("d", 0.0, Some(9.0), true).is_none()));
        w.note("a", 5.0, Some(3.0), true);
        assert_eq!(w.thin("a"), 0);
    }
}
