mod engine;
mod pack;
mod play;
mod record;
#[allow(dead_code)]
mod see;
mod vulkan;

use anyhow::{Context, Result, bail, ensure};
use engine::Img;
use skald_render::Look;
use std::path::{Path, PathBuf};
use web_draw::{Painter, tape::Tape};

const LIMIT: f32 = 2.0;
const FLIP: f32 = 0.1;

fn draw(tape: &Path, shaders: &Path, to: &Path, narrow: bool, pictures: &[usize]) -> Result<()> {
    let (card, info) = skald_wgpu::headless(narrow)?;
    println!("{} through {:?}, the scene is {:?}", info.name, info.backend, card.scene);
    let tape = Tape::read(std::fs::read(tape)?)?;
    let font = (tape.font.0, &tape.font.1[..]);
    let mut painter = Painter::new(card, &std::fs::read_to_string(shaders)?, font)?;
    let mut last = None;
    for &n in pictures {
        painter.draw(tape.view(n)?, tape.out, &Look::default(), |f, picture| {
            f.submit();
            last = Some(picture.clone());
        })?;
        let picture = last.take().context("nothing was drawn")?;
        let px = painter.card.read(&picture)?;
        Img { w: picture.size[0], h: picture.size[1], px }.save(&to.join(format!("{n}.png")))?;
    }
    Ok(())
}

fn compare(a: &Path, b: &Path, to: &Path) -> Result<()> {
    let mut bad = vec![];
    let mut names: Vec<_> = std::fs::read_dir(a)?.map(|f| Ok(f?.file_name())).collect::<Result<_>>()?;
    names.sort();
    for name in &names {
        let (old, new) = (Img::load(&a.join(name))?, Img::load(&b.join(name))?);
        ensure!([old.w, old.h] == [new.w, new.h], "{name:?} has another size");
        let v = see::judge::judge(&old, &new);
        let most = old.px.iter().zip(&new.px).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
        let other = old.px.chunks_exact(4).zip(new.px.chunks_exact(4)).filter(|(a, b)| a != b).count();
        let share = other as f32 * 100.0 / (old.w * old.h) as f32;
        println!(
            "{name:?}: FLIP {:.4}, visible on {:.2} %, {share:.2} % of the points differ, at most by {most}",
            v.flip,
            v.seen * 100.0
        );
        if v.seen * 100.0 > LIMIT || v.flip > FLIP {
            bad.push(name);
        }
        Img::sheet(&[old, new, v.map], 2).save(&to.join(name))?;
    }
    ensure!(!names.is_empty(), "there are no pictures in {}", a.display());
    ensure!(bad.is_empty(), "{bad:?} look different, see {}", to.display());
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let home = std::env::current_dir()?;
    let path = |p: &str| -> PathBuf { home.join(p) };
    let numbers = |all: &[&str]| -> Result<Vec<usize>> { Ok(all.iter().map(|n| n.parse()).collect::<Result<_, _>>()?) };
    match args[..] {
        ["record", kind, bot, from, count, every, to] => {
            let n = numbers(&[from, count, every])?;
            record::record(&home, kind, bot, [n[0], n[1], n[2]], &path(to))
        }
        ["draw", tape, shaders, to, format, ref n @ ..] => {
            draw(&path(tape), &path(shaders), &path(to), format == "narrow", &numbers(n)?)
        }
        ["vulkan", tape, to, ref n @ ..] => vulkan::draw(&home, &path(tape), &path(to), &numbers(n)?),
        ["pack", kind, name, to] => pack::pack(&home, kind, name, &path(to)),
        ["play", pack, shaders, to] => play::play(&path(pack), &path(shaders), &path(to)),
        ["compare", a, b, to] => compare(&path(a), &path(b), &path(to)),
        _ => bail!(
            "record KIND BOT FROM COUNT EVERY FILE, draw TAPE SHADERS FOLDER narrow|wide PICTURES …, \
             vulkan TAPE FOLDER PICTURES …, pack KIND NAME FILE, \
             play PACK SHADERS FOLDER or compare FOLDER FOLDER FOLDER"
        ),
    }
}
