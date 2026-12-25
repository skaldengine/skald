use std::{fs, io, path::PathBuf};

fn main() {
    let file: PathBuf = std::env::args_os().nth(1).unwrap_or("skald-card.toml".into()).into();
    let whole = std::path::absolute(&file).unwrap_or(file);
    match skald_gpu::card_file().and_then(|text| Ok(fs::write(&whole, text)?)) {
        Ok(()) => {
            println!("Written: {}\nNothing was sent. The file only describes the graphics card.", whole.display())
        }
        Err(e) => println!("Error: {e:#}"),
    }
    println!("Press Enter to close this window.");
    let _ = io::stdin().read_line(&mut String::new());
}
