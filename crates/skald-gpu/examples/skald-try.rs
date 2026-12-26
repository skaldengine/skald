use skald_gpu::trial;
use std::{env, io, path::PathBuf, process::Command};

fn main() -> anyhow::Result<()> {
    let exe = env::current_exe()?;
    let home = exe.parent().map(PathBuf::from).unwrap_or_default();
    let shaders = home.join("spirv");
    let words: Vec<String> = env::args().skip(1).collect();
    if let [first, step] = &words[..]
        && first == "step"
    {
        std::process::exit(trial::step(step, &shaders, false));
    }
    if let [first, change, to] = &words[..]
        && first == "write"
    {
        return trial::write(change.parse()?, &shaders, to.as_ref());
    }
    let call = |step: &str| {
        let mut c = Command::new(&exe);
        c.args(["step", step]);
        c
    };
    let out = home.join("skald-try.txt");
    match trial::all(&call, &out, home.join("shaders").is_dir().then_some((&*home, words != ["quiet"]))) {
        Ok(()) => {
            println!("\nEverything is in skald-try.txt beside this program. Nothing was sent.");
            if cfg!(windows) && words.is_empty() {
                Command::new("notepad.exe").arg(&out).spawn()?;
            }
        }
        Err(e) => {
            println!("Error: {e:#}\nPress Enter to close this window.");
            if words.is_empty() {
                io::stdin().read_line(&mut String::new())?;
            }
        }
    }
    Ok(())
}
