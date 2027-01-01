use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_video::{Film, KIND};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const NO_FFMPEG: &str = "ffmpeg not found. It is needed only for this step, not to play the film. Install it from \
                         ffmpeg.org, or with 'winget install ffmpeg' or 'apt install ffmpeg'";

#[derive(clap::Args)]
pub struct Opts {
    #[arg(help = "The film: .mp4, .mkv, .webm, .mov or anything else that ffmpeg reads")]
    file: PathBuf,
    #[arg(long, help = "Name of the film in the game. Default: the name of the file")]
    name: Option<String>,
    #[arg(long, default_value_t = 3, value_parser = clap::value_parser!(u8).range(2..=15), help = "2 is the best picture and the largest file, 15 the smallest")]
    quality: u8,
    #[arg(long, value_parser = clap::value_parser!(u32).range(16..=4320), help = "Height of the picture in points, the width follows. Default: as in the file")]
    height: Option<u32>,
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..=240), help = "Pictures per second. Default: as in the file")]
    fps: Option<u32>,
    #[arg(long, help = "Leave the sound out")]
    mute: bool,
    #[arg(long, help = "Write over a film of this name")]
    replace: bool,
}
struct Source {
    matrix: &'static str,
    sound: bool,
}

fn matrix(said: &str, height: u64) -> &'static str {
    match said {
        "bt709" => "bt709",
        "smpte170m" | "bt470bg" | "smpte240m" => "bt601",
        "bt2020nc" | "bt2020c" => "bt2020",
        _ if height >= 720 => "bt709",
        _ => "bt601",
    }
}
fn named(o: &Opts) -> Result<String> {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-';
    if let Some(n) = &o.name {
        ensure!(!n.is_empty() && n.chars().all(plain), "'{n}' is no name for a film. It may have a-z, 0-9, _ and -");
        return Ok(n.clone());
    }
    let stem = o.file.file_stem().context("the file has no name")?.to_string_lossy().to_lowercase();
    Ok(stem.chars().map(|c| if plain(c) { c } else { '_' }).collect())
}
fn look(file: &Path) -> Result<Source> {
    let mut c = Command::new("ffprobe");
    c.args(["-v", "error", "-of", "json", "-show_entries", "stream=codec_type,color_space,height"]).arg(file);
    let out = c.stdin(Stdio::null()).output().context(NO_FFMPEG)?;
    let said = String::from_utf8_lossy(&out.stderr);
    ensure!(out.status.success(), "{} cannot be read: {}", file.display(), said.trim());
    read(&serde_json::from_slice(&out.stdout)?).with_context(|| format!("{} has no picture", file.display()))
}
fn read(said: &Value) -> Option<Source> {
    let all = said["streams"].as_array()?;
    let kind = |k: &str| all.iter().find(|s| s["codec_type"] == k);
    let v = kind("video")?;
    let matrix = matrix(v["color_space"].as_str().unwrap_or_default(), v["height"].as_u64().unwrap_or(0));
    Some(Source { matrix, sound: kind("audio").is_some() })
}
fn picture(o: &Opts, s: &Source) -> Vec<String> {
    let size = o.height.map_or(String::new(), |h| format!("w=-2:h={h}:"));
    let filter =
        format!("scale={size}in_color_matrix={}:out_color_matrix=bt601:out_range=pc,format=yuvj420p", s.matrix);
    let mut all = Vec::from(["-map", "0:v:0", "-vf", &filter, "-c:v", "mjpeg", "-q:v"].map(String::from));
    all.push(o.quality.to_string());
    if let Some(r) = o.fps {
        all.extend(["-r".into(), r.to_string()]);
    }
    all
}
fn convert(o: &Opts, to: &Path, sound: Option<&Path>, s: &Source) -> Result<()> {
    let mut c = Command::new("ffmpeg");
    c.args(["-v", "error", "-y", "-i"]).arg(&o.file).args(picture(o, s)).arg(to);
    if let Some(f) = sound {
        c.args(["-map", "0:a:0", "-c:a", "libvorbis", "-q:a", "5"]).arg(f);
    }
    ensure!(c.stdin(Stdio::null()).status().context(NO_FFMPEG)?.success(), "ffmpeg could not convert the film");
    Ok(())
}
pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<Value> {
    ensure!(o.file.is_file(), "there is no file {}", o.file.display());
    let (name, dir) = (named(o)?, root.game(game).join("videos"));
    let [film, sound] = [KIND, "ogg"].map(|k| dir.join(format!("{name}.{k}")));
    if film.exists() && !o.replace {
        bail!("{} already exists, --replace writes over it. Or take another --name", film.display());
    }
    let source = look(&o.file)?;
    fs::create_dir_all(&dir)?;
    let [film_part, sound_part] = [KIND, "ogg"].map(|k| dir.join(format!("{name}.part.{k}")));
    let heard = (source.sound && !o.mute).then_some(&*sound_part);
    let made = convert(o, &film_part, heard, &source).and_then(|()| Film::open(&film_part));
    let made = made.inspect_err(|_| {
        [&film_part, &sound_part].into_iter().for_each(|f| drop(fs::remove_file(f)));
    })?;
    let ([w, h], rate, pictures, secs) = (made.size, made.rate, made.count(), made.secs());
    drop(made);
    fs::rename(&film_part, &film)?;
    match heard {
        Some(f) => fs::rename(f, &sound)?,
        None if sound.exists() => fs::remove_file(&sound)?,
        None => {}
    }
    Ok(json!({
        "film": film,
        "sound": heard.map(|_| &sound),
        "size": [w, h],
        "rate": rate,
        "pictures": pictures,
        "seconds": (secs * 1000.0).round() / 1000.0,
        "megabytes": (fs::metadata(&film)?.len() as f64 / 1e5).round() / 10.0,
        "script": format!("local film = ui:video(\"{name}\", 0, 0, ui.width, 1080)"),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn opts(file: &str, name: Option<&str>) -> Opts {
        let name = name.map(String::from);
        Opts { file: file.into(), name, quality: 3, height: None, fps: None, mute: false, replace: false }
    }
    #[test]
    fn the_file_gives_the_film_its_name() {
        assert_eq!(named(&opts("a/My Intro 2.MP4", None)).unwrap(), "my_intro_2");
        assert_eq!(named(&opts("x.mp4", Some("opening"))).unwrap(), "opening");
        assert!(named(&opts("x.mp4", Some("../opening"))).is_err());
    }
    #[test]
    fn the_colours_are_read_as_they_were_written() {
        let said = |v: Value| read(&json!({ "streams": v }));
        let film = said(json!([{ "codec_type": "audio" }, { "codec_type": "video", "height": 1080 }])).unwrap();
        assert!(film.sound && film.matrix == "bt709");
        let old = said(json!([{ "codec_type": "video", "height": 1080, "color_space": "smpte170m" }])).unwrap();
        assert!(!old.sound && old.matrix == "bt601");
        assert!(said(json!([{ "codec_type": "audio" }])).is_none());
        let line = picture(&Opts { height: Some(720), fps: Some(30), ..opts("x.mp4", None) }, &film).join(" ");
        assert_eq!(
            line,
            "-map 0:v:0 -vf scale=w=-2:h=720:in_color_matrix=bt709:out_color_matrix=bt601:out_range=pc,format=yuvj420p \
             -c:v mjpeg -q:v 3 -r 30"
        );
    }
}
