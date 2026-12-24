//! `sound`: was gerade zu hören ist, als Zahlen, WAV und Bild.
use super::{
    Command,
    args::{Args, Kind::*, may},
};
use crate::{
    dev::Dev,
    engine::idle,
    session::Session,
    tools::listen::{show, speakers},
};
use anyhow::Result;
use serde_json::{Value, json};
use skald_core::audio::Audio;

pub const SOUND: Command = Command::new(
    "sound",
    "Show what can be heard: buses, loudness, voices, echoes, space, music. With seconds, the game runs on and the \
     sound is recorded as a WAV file with a picture of its waves and frequencies. 'skald sound list' and 'skald \
     sound new' take sounds and music from stock into the game, no dev mode needed.",
    &[
        may("seconds", Num, "Run the game on for this long and record it (without a window only)"),
        may("output", Text, "stereo, headphones, 5.1 or 7.1, for the recording"),
        may("voices", Num, "How many sounds to list, default 12"),
        may("reset", Bool, "Start measuring the loudness again"),
        may("out", Text, "WAV file, default sound.wav in the dev folder"),
    ],
    sound,
);

fn sound(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let most = a.num("voices").unwrap_or(12.0) as usize;
    let Some(secs) = a.num("seconds") else {
        let Some(x) = &s.e.audio else {
            anyhow::bail!("There is no sound without a window. Record some with: skald sound --seconds 3");
        };
        if a.yes("reset") {
            x.measure_again();
        }
        return Ok(x.state(&s.e.game.world.borrow(), most));
    };
    anyhow::ensure!(s.e.audio.as_ref().is_none_or(|x| x.is_tape()), "Recording works only with skald dev --headless");
    let to = a.text("output").map(speakers).transpose().map_err(anyhow::Error::msg)?;
    // Der Ton beginnt erst jetzt. Was schon lief, melden die Skripte und die Szene gleich wieder
    if s.e.audio.is_none() || to.is_some() {
        s.e.audio = Some(Audio::tape_for(&s.e.a.sounds(), to.unwrap_or_default())?);
    }
    s.paused = true;
    let (mut all, mut channels) = (vec![], 2);
    for _ in 0..(secs.clamp(0.1, 120.0) * 60.0) as u32 {
        s.advance(idle(), 1, &d.eye)?;
        if let Some(x) = &mut s.e.audio {
            channels = x.channels();
            all.extend(x.record(idle().dt));
        }
    }
    let wav = a.out(&d.dir, "sound.wav");
    skald_sound::clip::save(&wav, &all, channels)?;
    let scene = s.e.game.world.borrow().scene_name.clone();
    let png = wav.with_extension("png");
    let mut v = show(&all, channels, &scene, &png, 1400)?;
    v["wav"] = json!(wav);
    v["images"] = json!([png]);
    v["state"] = s.e.audio.as_ref().map(|x| x.state(&s.e.game.world.borrow(), most)).into();
    Ok(v)
}
