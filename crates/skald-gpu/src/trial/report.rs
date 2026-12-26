use super::{Ended, How};
use anyhow::{Context, Result};
use std::{fs::File, io::Write, path::Path, time::Instant};

pub struct Report {
    file: File,
    begin: Instant,
    places: Vec<String>,
    dead: Vec<String>,
}
impl Report {
    pub fn new(out: &Path) -> Result<Self> {
        let file = File::create(out).context("the text file could not be written beside the program")?;
        Ok(Self { file, begin: Instant::now(), places: vec![], dead: vec![] })
    }
    pub fn line(&mut self, text: &str) {
        println!("{text}");
        writeln!(self.file, "{text}\r").and_then(|()| self.file.flush()).ok();
    }
    pub fn title(&mut self, text: &str) {
        self.line(&format!("\n{text}"));
    }
    pub fn begin(&mut self, name: &str) {
        writeln!(self.file, "  begin  {name}\r").and_then(|()| self.file.flush()).ok();
    }
    pub fn step(&mut self, name: &str, e: &Ended) -> bool {
        let (word, more) = match &e.how {
            How::Fine => ("ok   ", String::new()),
            How::Error => ("error", e.tagged("error").join(" ")),
            How::Died(code) => ("DIED ", code.clone()),
            How::Lost(at) => ("LOST ", format!("the graphics card stopped {at}")),
            How::Slow => ("SLOW ", "not ready in time, stopped".into()),
        };
        let at = self.begin.elapsed().as_secs_f32();
        let more = if more.is_empty() { more } else { format!(": {more}") };
        self.line(&format!("  {word}  {name}{more}  ({:.2} s, at {at:.0} s)", e.time.as_secs_f32()));
        for m in e.tagged("said") {
            self.line(&format!("         Vulkan says: {m}"));
        }
        let place = e.tagged("died");
        if let Some(first) = place.get(1).map(|p| p.to_string()) {
            if self.places.contains(&first) {
                self.line(&format!("         {first}, as above"));
            } else {
                place.iter().for_each(|l| self.line(&format!("         {l}")));
                self.places.push(first);
            }
        }
        if e.how != How::Fine {
            self.dead.push(name.into());
        }
        e.how == How::Fine
    }
    pub fn finish(&mut self) -> Result<()> {
        let dead = std::mem::take(&mut self.dead);
        self.title(&match dead.len() {
            0 => "Done. Every step went well.".to_string(),
            n => format!("Done. {n} steps did not go well: {}", dead.join("; ")),
        });
        Ok(())
    }
}
