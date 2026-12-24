//! Befehle, die nur nachsehen: wer da ist, wer je da war, wer draußen bleibt.
use super::{
    super::{
        super::{Net, Player},
        Person,
        people::short,
    },
    NO_WORLD, Said,
};
use skald_net::door::{Who, today};

pub(super) fn long(secs: f64) -> String {
    match secs {
        s if s < 90.0 => format!("{s:.0} s"),
        s if s < 5400.0 => format!("{:.0} min", s / 60.0),
        s if s < 172_800.0 => format!("{:.1} h", s / 3600.0),
        s => format!("{:.0} days", s / 86_400.0),
    }
}
impl Net {
    pub(super) fn here(&self) -> String {
        let one = |(k, p): (usize, &Player)| {
            let mut t = format!("#{} {}", k + 1, p.name);
            match p.bot {
                true => t += ", played by the game",
                false => t += &format!(", {}, {:.0} ms", p.rank.name(), p.ping),
            }
            if !p.bot && !p.here {
                t += ", away";
            }
            if let (Some(w), Some(l)) = (&p.who, &self.lasting) {
                let played = l.people.get(w).map_or(0.0, |q| q.played);
                t += &format!(", {} in all, {}", long(played), short(w));
            }
            t
        };
        let all: Vec<_> = self.crowd().map(one).collect();
        if all.is_empty() { "nobody is here".into() } else { all.join("\n") }
    }
    pub(super) fn everybody(&self, text: &str) -> Said {
        const MOST: usize = 40;
        let l = self.lasting.as_ref().ok_or(NO_WORLD)?;
        let (low, now) = (text.to_lowercase(), today());
        let mut all: Vec<_> = l.people.iter().filter(|p| p.1.name.to_lowercase().contains(&low)).collect();
        all.sort_by_key(|p| std::cmp::Reverse(p.1.last));
        let one = |(w, p): &(&Who, &Person)| {
            let ago = long(now.saturating_sub(p.last) as f64);
            let out = if p.ban.as_ref().is_some_and(|b| b.bar().holds(now)) { ", banned" } else { "" };
            format!("{}, {}, here {ago} ago, {} in all, {}{out}", p.name, p.rank.name(), long(p.played), short(w))
        };
        let mut t: Vec<_> = all.iter().take(MOST).map(one).collect();
        if all.len() > MOST {
            t.push(format!("and {} more", all.len() - MOST));
        }
        Ok(if t.is_empty() { "nobody".into() } else { t.join("\n") })
    }
    pub(super) fn barred(&self) -> Said {
        let (l, now) = (self.lasting.as_ref().ok_or(NO_WORLD)?, today());
        let one = |(w, p): (&Who, &Person)| {
            let b = p.ban.as_ref().filter(|b| b.bar().holds(now))?;
            let time = if b.until == 0 { "for good".into() } else { format!("for {}", long((b.until - now) as f64)) };
            let why = if b.why.is_empty() { String::new() } else { format!(": {}", b.why) };
            Some(format!("{} ({}), {time}, by {}{why}", p.name, short(w), b.by))
        };
        let all: Vec<_> = l.people.iter().filter_map(one).collect();
        Ok(if all.is_empty() { "nobody is banned".into() } else { all.join("\n") })
    }
}
