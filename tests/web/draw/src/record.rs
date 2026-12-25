use anyhow::{Result, ensure};
use skald_asset::Format;
use skald_core::{assets::Assets, files::Workspace, input::Input, script::Game};
use skald_render::View;
use std::path::Path;
use web_draw::tape::Recorder;

const OUT: [u32; 2] = [960, 540];

pub fn record(home: &Path, kind: &str, bot: &str, [from, count, every]: [usize; 3], to: &Path) -> Result<()> {
    let game = home.join("cache/web/games").join(kind);
    if !game.exists() {
        skald_start::create(&game, kind, skald_start::kind(kind)?)?;
    }
    let (root, name) = Workspace::of(home, &game);
    let mut a = Assets::open(&root, &name)?;
    let models = a.all_models()?;
    a.ready(&models)?;
    a.load_infos(&models)?;
    a.saves = Default::default();
    let mut g = Game::new(&a, "start", Default::default())?;
    g.set_bot(&a, Some(bot))?;
    let mut tape = Recorder::default();
    for n in 1..=from + count * every {
        g.tick(&a, Input { dt: 1.0 / 60.0, ..Default::default() }, OUT)?;
        g.world.borrow_mut().audio.clear();
        if n > from && (n - from) % every == 0 {
            tape.add(&seen(&g))?;
        }
    }
    let font = a.cook.table("font", Format::R8)?;
    ensure!(font.format == Format::R8, "the font is packed as {:?}", font.format);
    let all = tape.done(OUT, ([font.size[0], font.size[1]], &font.data));
    println!("{count} pictures of {kind}, {} KB", all.len() / 1024);
    Ok(std::fs::write(to, all)?)
}
fn seen(g: &Game) -> View {
    let w = g.world.borrow();
    View { flat: w.flat_view(None, 1.0, OUT), ..w.view(&Default::default(), &Default::default()) }
}
