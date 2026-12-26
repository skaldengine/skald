#![cfg_attr(not(feature = "dev"), allow(dead_code))]
#![cfg_attr(not(feature = "dev"), windows_subsystem = "windows")]
mod alert;
mod boot;
mod crash;
mod doctor;
mod engine;
mod hitch;
mod keys;
mod link;
mod logger;
mod perf;
mod record;
mod session;
mod views;
mod window;

#[cfg(feature = "dev")]
mod acts;
#[cfg(feature = "dev")]
mod calm;
#[cfg(feature = "dev")]
mod cli;
#[cfg(feature = "dev")]
mod client;
#[cfg(feature = "dev")]
mod commands;
#[cfg(feature = "dev")]
mod dap;
#[cfg(feature = "dev")]
mod dev;
#[cfg(feature = "dev")]
mod editor;
#[cfg(feature = "dev")]
mod film;
#[cfg(feature = "dev")]
mod form;
#[cfg(feature = "dev")]
mod import;
#[cfg(feature = "dev")]
mod mcp;
#[cfg(feature = "dev")]
mod names;
#[cfg(feature = "dev")]
mod net;
#[cfg(feature = "dev")]
mod new;
#[cfg(feature = "dev")]
mod place;
#[cfg(feature = "dev")]
mod see;
#[cfg(feature = "dev")]
mod skin;
#[cfg(feature = "dev")]
mod tools;
#[cfg(feature = "dev")]
mod unseen;
#[cfg(feature = "dev")]
mod upscale;

#[cfg(any(not(feature = "dev"), test))]
mod launch;
#[cfg(not(feature = "dev"))]
mod packaged;

#[cfg(feature = "dev")]
use cli::run;
#[cfg(not(feature = "dev"))]
use packaged::run;

#[global_allocator]
static MEMORY: skald_work::Counting = skald_work::Counting(std::alloc::System);

fn main() {
    perf::born();
    logger::start();
    #[cfg(not(feature = "dev"))]
    let result = std::panic::catch_unwind(run).unwrap_or_else(|_| {
        if !packaged::serves() {
            alert::show("The game had to stop", &crash::full("The game stopped because of a mistake in the program."));
        }
        std::process::exit(101)
    });
    #[cfg(feature = "dev")]
    let result = run();
    if let Err(e) = result {
        eprintln!("Error: {e:#}");
        #[cfg(feature = "dev")]
        place::hint(&e);
        let help = crash::failed(&e);
        help.iter().for_each(|h| eprintln!("{h}"));
        let text = help.map_or_else(|| format!("{e:#}"), |h| format!("{h}\n\n{e:#}"));
        let text = crash::full(&text);
        #[cfg(not(feature = "dev"))]
        if !packaged::serves() {
            let title = if crash::lost_card(&e) { "The game had to stop" } else { "The game could not start" };
            alert::show(title, &text);
        }
        #[cfg(feature = "dev")]
        if std::env::args().any(|a| a == editor::ALONE) || editor::double_clicked() {
            alert::show("Skald ended with an error", &text);
        }
        std::process::exit(1);
    }
}
