use super::{Actions, Input};
use anyhow::{Context, Result, bail};
use glam::Vec2;

pub(super) fn write(f: &Input, acts: &Actions) -> String {
    let mut s = format!("{} {} {} {} {}", f.dt, f.mv.x, f.mv.y, f.look.x, f.look.y);
    s += if f.pad { " pad" } else { "" };
    s += if f.rim { " rim" } else { "" };
    s += if f.touch { " touch" } else { "" };
    if let Some(p) = f.at {
        s += &format!(" at={};{}", p.x, p.y);
    }
    if f.wheel != 0.0 {
        s += &format!(" wheel={}", f.wheel);
    }
    for (k, p) in f.pull.iter().enumerate().filter(|p| *p.1 != 0.0) {
        s += &format!(" pull{k}={p}");
    }
    s += &super::seat::steering(f.steer, f.steer_turn);
    s += &super::cells::write(&f.cells);
    for (_, a) in acts.list.iter().enumerate().filter(|(k, _)| f.down >> k & 1 != 0) {
        s += &format!(" {}", a.name);
    }
    s + &super::seat::write(&f.seats, acts)
}
pub(super) fn read(line: &str, acts: &Actions, at: &str) -> Result<(usize, Input)> {
    let (line, seats) = line.split_once(super::seat::MARK).unwrap_or((line, ""));
    let w: Vec<_> = line.split_whitespace().collect();
    let num =
        |t: Option<&str>| t.and_then(|x| x.parse::<f32>().ok()).with_context(|| format!("{at}: expected a number"));
    let f = |i: usize| num(w.get(i).copied());
    let mut a = Input { dt: f(1)?, mv: Vec2::new(f(2)?, f(3)?), look: Vec2::new(f(4)?, f(5)?), ..Default::default() };
    a.seats = super::seat::read(seats, acts, at)?;
    let mut cells = vec![];
    for x in &w[6..] {
        match x.split_once('=') {
            None if *x == "pad" => a.pad = true,
            None if *x == "rim" => a.rim = true,
            None if *x == "touch" => a.touch = true,
            None => a.down |= acts.bit(x).with_context(|| at.to_string())?,
            Some(("at", v)) => {
                let (x, y) = v.split_once(';').unwrap_or((v, ""));
                a.at = Some(Vec2::new(num(Some(x))?, num(Some(y))?));
            }
            Some((k, v)) if k.starts_with(super::cells::MARK) => {
                cells.push(super::cells::read(&k[super::cells::MARK.len()..], v, at)?);
            }
            Some(("wheel", v)) => a.wheel = num(Some(v))?,
            Some(("steer", v)) => a.steer = Some(num(Some(v))?),
            Some(("turn", v)) => {
                a.steer_turn = Some(super::seat::turned(v).with_context(|| format!("{at}: expected two numbers"))?);
            }
            Some((k, v)) => match k.strip_prefix("pull").and_then(|k| a.pull.get_mut(k.parse::<usize>().ok()?)) {
                Some(p) => *p = num(Some(v))?,
                None => bail!("{at}: '{k}' is unknown"),
            },
        }
    }
    a.cells = (!cells.is_empty()).then(|| cells.into());
    Ok((f(0)? as usize, a))
}
