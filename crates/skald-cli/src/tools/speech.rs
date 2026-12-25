//! Sprache auf der Kommandozeile: eine Platzhalterstimme erzeugen und nachsehen, welche Laute erkannt wurden.
use anyhow::{Context, Result, bail, ensure};
use skald_asset::speech::{Lang, Voice, guess, speak};
use skald_core::assets::Assets;
use skald_core::files::Workspace;
use std::path::{Path, PathBuf};

/// Hz der Aufnahmen, siehe `voice.rs`
const RATE: u32 = 32_000;
const DEFAULT: &str = "placeholder";

#[derive(clap::Args)]
pub struct VoiceOpts {
    /// What to say. German or English
    text: String,
    /// Name of the recording: writes speech/<name>.wav and speech/<name>.txt into the game
    #[arg(long, default_value = DEFAULT)]
    name: String,
    /// de or en, recognised from the text if left out
    #[arg(long, value_parser = ["de", "en"])]
    lang: Option<String>,
    /// Pitch in Hz: 90 is a deep voice, 200 a high one
    #[arg(long, default_value_t = 105.0)]
    pitch: f32,
    /// Speed, 1 = normal
    #[arg(long, default_value_t = 1.0)]
    speed: f32,
    /// Size of the voice: below 1 a large person, above 1 a small one
    #[arg(long, default_value_t = 1.0)]
    size: f32,
    /// Breath, 0 to 1
    #[arg(long, default_value_t = 0.25)]
    breath: f32,
    /// Roughness, 0 to 1
    #[arg(long, default_value_t = 0.2)]
    rough: f32,
    /// Liveliness of the melody, 1 = normal
    #[arg(long, default_value_t = 1.0)]
    tune: f32,
    /// Write to this file instead
    #[arg(short, long)]
    out: Option<PathBuf>,
    /// Write over a recording of this name
    #[arg(long)]
    replace: bool,
}

pub fn voice(root: &Workspace, game: &str, o: &VoiceOpts) -> Result<()> {
    ensure!(o.speed > 0.2 && o.size > 0.4 && o.pitch > 30.0, "speed, size and pitch must be larger");
    let lang = match o.lang.as_deref() {
        Some("de") => Lang::De,
        Some(_) => Lang::En,
        None => guess(&o.text),
    };
    let v = Voice { pitch: o.pitch, speed: o.speed, size: o.size, breath: o.breath, rough: o.rough, tune: o.tune };
    let (x, _) = speak(&o.text, lang, &v);
    ensure!(!x.is_empty(), "there is nothing to say in '{}'", o.text);
    let out = o.out.clone().unwrap_or_else(|| root.game(game).join("speech").join(&o.name));
    let out = out.with_extension("wav");
    if !o.replace && (o.out.is_some() || o.name != DEFAULT) {
        free(&out)?;
    }
    std::fs::create_dir_all(out.parent().context("the file needs a folder")?)?;
    std::fs::write(&out, wav(&x, RATE))?;
    let tag = if matches!(lang, Lang::De) { "de" } else { "en" };
    std::fs::write(out.with_extension("txt"), format!("[{tag}] {}\n", o.text))?;
    println!("{} ({:.1} s)", out.display(), x.len() as f32 / RATE as f32);
    Ok(())
}

fn free(out: &Path) -> Result<()> {
    let there = ["wav", "ogg", "txt"].map(|e| out.with_extension(e)).into_iter().find(|p| p.exists());
    match there {
        Some(p) => bail!("{} already exists, --replace writes over it. Or take another --name", p.display()),
        None => Ok(()),
    }
}

/// Laute einer Aufnahme mit ihren Zeiten ausgeben
pub fn lips(root: &Workspace, game: &str, name: &str) -> Result<()> {
    let a = Assets::open(root, game)?;
    let all = a.takes()?;
    let take = all.iter().find(|t| t.name == name).with_context(|| {
        let known: Vec<_> = all.iter().map(|t| t.name.as_str()).collect();
        format!("There is no recording speech/{name}.wav or .ogg. Known: {}", known.join(", "))
    })?;
    let l = a.cook.lips(take)?;
    println!("{name}: {:.2} s", l.len());
    l.phones().iter().for_each(|(p, a, b)| println!("{a:7.3} {b:7.3}  {p}"));
    Ok(())
}

/// WAV mit 16 Bit, Mono
fn wav(x: &[f32], rate: u32) -> Vec<u8> {
    let n = x.len() as u32 * 2;
    let mut b = Vec::with_capacity(n as usize + 44);
    b.extend(b"RIFF");
    b.extend((36 + n).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend([1u16, 1].iter().flat_map(|v| v.to_le_bytes()));
    b.extend([rate, rate * 2].iter().flat_map(|v| v.to_le_bytes()));
    b.extend([2u16, 16].iter().flat_map(|v| v.to_le_bytes()));
    b.extend(b"data");
    b.extend(n.to_le_bytes());
    b.extend(x.iter().flat_map(|v| ((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()));
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recording_is_not_written_over() {
        let d = std::env::temp_dir().join(format!("skald_voice_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let out = d.join("guard.wav");
        assert!(free(&out).is_ok());
        for e in ["wav", "ogg", "txt"] {
            let p = out.with_extension(e);
            std::fs::write(&p, "own").unwrap();
            assert!(free(&out).unwrap_err().to_string().contains("--replace"), "{e}");
            std::fs::remove_file(p).unwrap();
        }
        std::fs::remove_dir_all(d).unwrap();
    }
}
