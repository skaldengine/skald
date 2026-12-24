//! Befehle, mit denen Leute einen Server verwalten: von seiner Konsole, aus dem Spiel, aus einem Skript. Jeder ist eine
//! Zeile, die Antwort ist ein Text zum Anzeigen.
mod look;

use super::{
    super::{Deed, Net, letters::Letter},
    Halt, Rank,
    people::short,
};
use look::long;
use skald_net::door::{Who, clean};

/// Name, was danach kommt, wer es darf, was es tut
const ORDERS: [(&str, &str, Rank, &str); 14] = [
    ("who", "", Rank::Helper, "everybody who is here"),
    ("people", "[TEXT]", Rank::Helper, "everybody who has ever been here, or those with TEXT in their name"),
    ("kick", "NAME [WHY]", Rank::Helper, "remove somebody"),
    ("ban", "NAME [30m|12h|7d] [WHY]", Rank::Helper, "remove somebody and keep them out, for good without a time"),
    ("unban", "NAME", Rank::Helper, "let somebody in again"),
    ("bans", "", Rank::Helper, "who is kept out"),
    ("lock", "", Rank::Helper, "let in only people who have been here before"),
    ("unlock", "", Rank::Helper, "let in everybody"),
    ("helper", "NAME", Rank::Host, "let somebody do everything up to here"),
    ("host", "NAME", Rank::Host, "let somebody do everything"),
    ("demote", "NAME", Rank::Host, "take these rights away"),
    ("save", "", Rank::Host, "save the world now"),
    ("restart", "", Rank::Host, "save, read the files of the game again and go on, everybody comes back"),
    ("stop", "", Rank::Host, "save and end the server"),
];
/// Länger ist kein Befehl
pub const LONG: usize = 300;

type Said = Result<String, String>;

/// Das erste Wort und der Rest. Ein Name mit Leerzeichen steht in Anführungszeichen
fn word(t: &str) -> (&str, &str) {
    let t = t.trim();
    if let Some((a, b)) = t.strip_prefix('"').and_then(|t| t.split_once('"')) {
        return (a, b.trim());
    }
    t.split_once(char::is_whitespace).map_or((t, ""), |(a, b)| (a, b.trim()))
}
/// `30m`, `12h`, `7d` in Sekunden
fn span(t: &str) -> Option<u64> {
    let unit = t.chars().last()?;
    let n: u64 = t[..t.len() - unit.len_utf8()].parse().ok().filter(|n| *n > 0)?;
    let each = match unit {
        's' => 1,
        'm' => 60,
        'h' => 3600,
        'd' => 24 * 3600,
        _ => return None,
    };
    n.checked_mul(each).filter(|n| *n < 1 << 40)
}
/// Jemand, den ein Befehl meint
#[derive(Clone, Copy)]
struct Aim {
    seat: Option<usize>,
    who: Option<Who>,
}
impl Net {
    /// Ein Befehl. `by`: Platz dessen, der ihn gibt, `None`: Er kommt von der Konsole oder aus dem Skript
    pub fn order(&mut self, by: Option<usize>, text: &str) -> String {
        self.obey(by, text).unwrap_or_else(|e| e)
    }
    /// `net.command`: Beim Server gilt er gleich, sonst geht er zum Server. Die Antwort kommt als Ereignis `answer`
    pub fn command(&mut self, text: &str) -> Result<(), String> {
        if text.len() > LONG {
            return Err(format!("net.command: a command has up to {LONG} bytes"));
        }
        if self.rules.roll() {
            return Err("net.command does not exist with model = \"rollback\"".into());
        }
        if self.leads() {
            let a = self.order(self.me, text);
            self.deeds.push(Deed::Answer(a));
        } else if let Some(c) = self.role.follow().and_then(|f| f.door.conn()) {
            c.write(skald_net::conn::TALK, &Letter::Order(text.into()).write(&self.rules));
        }
        Ok(())
    }
    /// Von einem Gast. Was ihm nicht zusteht, belastet sein Konto
    pub(in crate::net) fn ordered(&mut self, k: usize, text: &str) {
        let r = self.obey(Some(k), &clean(text.into()));
        let bad = r.is_err();
        let b = Letter::Answer(r.unwrap_or_else(|e| e)).write(&self.rules);
        self.role.serve().into_iter().for_each(|s| s.write(k, &b));
        self.strike(k, if bad { 8.0 } else { 2.0 });
    }
    fn obey(&mut self, by: Option<usize>, text: &str) -> Said {
        let (name, rest) = word(text.trim().trim_start_matches('/'));
        let rank = match by {
            Some(k) => self.players.get(k).and_then(Option::as_ref).map_or(Rank::Player, |p| p.rank),
            None => Rank::Host,
        };
        if name == "claim" {
            return self.claimed(by, rest);
        }
        if name == "help" || name.is_empty() {
            let may = ORDERS.iter().filter(|o| o.2 <= rank);
            let list: Vec<_> =
                may.map(|(n, args, _, what)| format!("{} - {what}", format!("{n} {args}").trim())).collect();
            return if list.is_empty() { Err(NOTHING.into()) } else { Ok(list.join("\n")) };
        }
        let Some(o) = ORDERS.iter().find(|o| o.0 == name) else {
            return Err(format!("there is no command '{name}', 'help' lists them"));
        };
        if o.2 > rank {
            return Err(if rank == Rank::Player { NOTHING.into() } else { format!("only a host may use '{name}'") });
        }
        if o.1.starts_with("NAME") && rest.is_empty() {
            return Err(format!("{name} {}: say who. A name with a space goes into quotes", o.1));
        }
        match name {
            "who" => Ok(self.here()),
            "people" => self.everybody(rest),
            "kick" | "ban" => self.remove(by, rank, name == "ban", rest),
            "unban" => self.forgive(rest),
            "bans" => self.barred(),
            "lock" | "unlock" => self.bolt(name == "lock"),
            "helper" => self.promote(by, rest, Rank::Helper),
            "host" => self.promote(by, rest, Rank::Host),
            "demote" => self.promote(by, rest, Rank::Player),
            "save" => {
                self.lasting.as_mut().ok_or(NO_WORLD)?.wanted = true;
                Ok("the world is being saved".into())
            }
            _ if !self.can_halt => Err("only a server started with 'skald host' can do this, close the game".into()),
            "restart" if self.lasting.is_none() => Err(NO_WORLD.into()),
            "restart" => {
                self.halt = Some(Halt::Restart);
                Ok("the server restarts, stay here".into())
            }
            _ => {
                self.halt = Some(Halt::Stop);
                Ok("the server stops".into())
            }
        }
    }
    /// Wer den Zettel vom Start des Servers hat, darf hier alles
    fn claimed(&mut self, by: Option<usize>, code: &str) -> Said {
        let k = by.ok_or("claim: say this in the game, the console may do everything anyway")?;
        let who = self.players[k].as_ref().and_then(|p| p.who);
        let (Some(l), Some(who)) = (&mut self.lasting, who) else { return Err(NO_WORLD.into()) };
        if l.claim.is_none() || l.claim.as_deref() != Some(&code.trim().to_lowercase()[..]) {
            return Err("this code is wrong, or the world already has a host".into());
        }
        l.claim = None;
        self.raise(who, Rank::Host);
        Ok("you are now a host of this world, 'help' lists what you may do".into())
    }
    fn raise(&mut self, who: Who, rank: Rank) {
        if let Some(l) = &mut self.lasting {
            l.people.note(who, |p| p.rank = rank);
            l.wanted = true;
        }
        self.players.iter_mut().flatten().filter(|p| p.who == Some(who)).for_each(|p| p.rank = rank);
        self.tell_roster();
    }
    fn aim_at(&self, name: &str) -> Result<Aim, String> {
        let of = |k: usize| Aim { seat: Some(k), who: self.players[k].as_ref().and_then(|p| p.who) };
        if let Some(n) = name.strip_prefix('#') {
            let k = n.parse::<usize>().ok().and_then(|n| n.checked_sub(1)).filter(|k| self.crowd().any(|p| p.0 == *k));
            return k.map(of).ok_or_else(|| format!("nobody has the place {name}, see 'who'"));
        }
        let low = name.to_lowercase();
        let here: Vec<usize> = self.crowd().filter(|p| p.1.name.to_lowercase() == low).map(|p| p.0).collect();
        let known = self.lasting.as_ref().map(|l| l.people.called(name)).unwrap_or_default();
        match (&here[..], &known[..]) {
            ([k], known) if known.len() < 2 => Ok(of(*k)),
            ([], [w]) => {
                let sits = self.crowd().find(|p| p.1.who == Some(*w)).map(|p| p.0);
                Ok(Aim { seat: sits, who: Some(*w) })
            }
            ([], []) => Err(format!("nobody is called '{name}', see 'who' and 'people'")),
            (here, known) => {
                let seats = here.iter().map(|k| format!("#{}", k + 1));
                let all: Vec<_> = seats.chain(known.iter().map(short)).collect();
                Err(format!("several people are called '{name}'. Instead of the name say one of: {}", all.join(", ")))
            }
        }
    }
    fn title(&self, a: Aim) -> String {
        let here = a.seat.and_then(|k| self.players[k].as_ref()).map(|p| p.name.clone());
        let known = || Some(self.lasting.as_ref()?.people.get(&a.who?)?.name.clone());
        here.or_else(known).unwrap_or_default()
    }
    fn remove(&mut self, by: Option<usize>, rank: Rank, ban: bool, rest: &str) -> Said {
        let (name, mut why) = word(rest);
        let a = self.aim_at(name)?;
        let title = self.title(a);
        if by.is_some() && a.seat == by {
            return Err("you cannot do this to yourself".into());
        }
        let theirs = a.seat.and_then(|k| self.players[k].as_ref()).map(|p| p.rank);
        let known = a.who.and_then(|w| Some(self.lasting.as_ref()?.people.get(&w)?.rank));
        // Ein Helfer kann keinen anderen loswerden
        if rank < Rank::Host && theirs.max(known).unwrap_or_default() >= Rank::Helper {
            return Err(format!("{title} is no ordinary player, only a host may do this"));
        }
        if self.me.is_some() && a.seat == self.me {
            return Err(format!("{title} plays on the computer of the server"));
        }
        let mut secs = 0;
        if ban {
            let (first, more) = word(why);
            if let Some(s) = span(first) {
                (secs, why) = (s, more);
            }
            let from = by.and_then(|k| self.players[k].as_ref()).map_or("the console".into(), |p| p.name.clone());
            match a.who {
                Some(w) => self.bar(w, secs, why, &from),
                // Ohne bleibende Welt gilt es für seine Adresse, solange der Server läuft
                None if a.seat.is_some() => {}
                None => return Err(NO_WORLD.into()),
            }
        }
        let why = if why.is_empty() { "by the host" } else { why };
        let until = if secs == 0 { String::new() } else { format!(" for {}", long(secs as f64)) };
        match a.seat {
            Some(k) if ban => {
                let time = if a.who.is_some() {
                    0.0
                } else if secs == 0 {
                    1e10
                } else {
                    secs as f64
                };
                self.kick(k, &format!("banned{until}, {why}"), time);
            }
            Some(k) => self.kick(k, why, 0.0),
            None if !ban => return Err(format!("{title} is not here")),
            None => {}
        }
        Ok(if ban { format!("{title} is banned{until}") } else { format!("{title} was removed") })
    }
    fn forgive(&mut self, rest: &str) -> Said {
        let a = self.aim_at(word(rest).0)?;
        self.unbar(a.who.ok_or(NO_WORLD)?);
        Ok(format!("{} may come back", self.title(a)))
    }
    fn bolt(&mut self, on: bool) -> Said {
        let l = self.lasting.as_mut().ok_or(NO_WORLD)?;
        (l.shut, l.wanted) = (on, true);
        if let Some(f) = self.role.serve().and_then(|s| s.door.folk.as_mut()) {
            f.shut = on;
        }
        Ok(if on { "only people who have been here before may join now" } else { "everybody may join now" }.into())
    }
    fn promote(&mut self, by: Option<usize>, rest: &str, rank: Rank) -> Said {
        let a = self.aim_at(word(rest).0)?;
        let who = a.who.ok_or(NO_WORLD)?;
        if a.seat.is_some() && (a.seat == by || a.seat == self.me) {
            return Err("you cannot do this to yourself".into());
        }
        self.raise(who, rank);
        Ok(format!("{} is now a {}", self.title(a), rank.name()))
    }
}
const NOTHING: &str = "only a host or a helper of this server may give commands";
const NO_WORLD: &str =
    "this server keeps no world, so it does not remember people: see 'A world that stays' in the docs";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words_and_times() {
        assert_eq!(word("kick  Bob being rude "), ("kick", "Bob being rude"));
        assert_eq!(word("\"Old Bob\" 2h"), ("Old Bob", "2h"));
        assert_eq!((word("who"), word("")), (("who", ""), ("", "")));
        assert_eq!(
            (span("30m"), span("7d"), span("m"), span("0h"), span("5ä")),
            (Some(1800), Some(604_800), None, None, None)
        );
        assert_eq!((long(45.0), long(7200.0)), ("45 s".to_string(), "2.0 h".to_string()));
    }
}
