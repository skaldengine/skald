use crate::engine::Img;
use anyhow::{Context, Result, ensure};
use std::{path::Path, time::Instant};
use web_draw::{Painter, round::Round};

const OUT: [u32; 2] = [960, 540];
const DT: f32 = 1.0 / 60.0;
const HERO: &str = "local p = world:find('hero').pos return `{p.x} {p.y}`";

fn hero(r: &mut Round) -> Result<[f32; 2]> {
    let said = r.ask(HERO)?;
    let numbers = said.split(|c: char| !".-".contains(c) && !c.is_ascii_digit());
    let all: Vec<f32> = numbers.filter_map(|n| n.parse().ok()).collect();
    ensure!(all.len() == 2, "the hero stands at {said}");
    Ok([all[0], all[1]])
}

pub fn play(pack: &Path, shaders: &Path, to: &Path) -> Result<()> {
    ensure!(skald_work::alone(), "Start this with SKALD_ALONE=1, as in a browser.");
    let mut r = Round::open(std::fs::read(pack)?)?;
    let (card, info) = skald_wgpu::headless(true)?;
    println!("{} through {:?}", info.name, info.backend);
    let (size, px) = r.font()?;
    let mut painter = Painter::new(card, &std::fs::read_to_string(shaders)?, (size, &px))?;
    let (mut ticks, mut loudest) = (0, 0f32);
    let mut run = |r: &mut Round, count: usize| -> Result<()> {
        for _ in 0..count {
            r.step(DT, OUT)?;
            loudest = r.sound(800).iter().fold(loudest, |a, b| a.max(b.abs()));
        }
        ticks += count;
        Ok(())
    };
    run(&mut r, 120)?;
    let mut far = 0f32;
    for (n, key) in ["KeyA", "KeyD", "KeyW", "ArrowDown"].into_iter().enumerate() {
        let from = hero(&mut r)?;
        r.keys.press(key, true);
        run(&mut r, 30)?;
        r.keys.press("Space", true);
        run(&mut r, 10)?;
        let mut last = None;
        painter.draw(r.view(OUT), OUT, &r.look, |f, picture| {
            f.submit();
            last = Some(picture.clone());
        })?;
        let picture = last.context("nothing was drawn")?;
        let px = painter.card.read(&picture)?;
        Img { w: picture.size[0], h: picture.size[1], px }.save(&to.join(format!("{n}_{key}.png")))?;
        r.keys.clear();
        run(&mut r, 20)?;
        let now = hero(&mut r)?;
        println!("{key}: from {from:?} to {now:?}");
        far = far.max((now[0] - from[0]).hypot(now[1] - from[1]));
    }
    r.again(Some("finish"))?;
    let begun = Instant::now();
    let said = loop {
        run(&mut r, 1)?;
        if let Some(said) = r.said() {
            break said;
        }
        ensure!(begun.elapsed().as_secs() < 300, "The bot did not finish the game.");
    };
    let each = begun.elapsed().as_secs_f32() * 1000.0;
    println!("{ticks} steps, the loudest sound is {loudest:.3}");
    println!("The bot says {said} after {each:.0} ms.");
    ensure!(said.contains("\"ok\":true"), "The bot lost.");
    ensure!(far > 1.0, "The hero did not walk.");
    ensure!(loudest > 0.01, "The game is silent.");
    Ok(())
}
