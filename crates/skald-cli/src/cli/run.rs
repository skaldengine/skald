use super::{
    Cmd, shot, trial,
    win::{open, play},
};
use crate::{calm, client, dev, doctor, film, import, net, place, tools, unseen, upscale};
use anyhow::{Result, ensure};
use skald_core::files::Workspace;

pub(super) fn run(cmd: Cmd, root: &Workspace, game: &str, validate: bool) -> Result<()> {
    if matches!(cmd, Cmd::Play(_) | Cmd::Dev { .. } | Cmd::Test { .. } | Cmd::Playtest(_) | Cmd::Build(_)) {
        tools::upgrade::hint(root, game).iter().for_each(|h| log::warn!("{h}"));
    }
    match cmd {
        Cmd::Import(o) => import::run(root, game, &o),
        Cmd::Motions(o) => tools::motions::run(root, game, &o),
        Cmd::Car(o) => {
            println!("{}", client::pretty(&tools::car::run(root, game, &o)?));
            Ok(())
        }
        Cmd::Track(o) => {
            println!("{}", client::pretty(&tools::track::run(root, game, &o)?));
            Ok(())
        }
        Cmd::Break(o) => {
            println!("{}", client::pretty(&tools::breaks::run(root, game, &o)?));
            Ok(())
        }
        Cmd::Video(o) => {
            println!("{}", client::pretty(&tools::video::run(root, game, &o)?));
            Ok(())
        }
        Cmd::Play(p) => play(root, game, validate, p),
        Cmd::Dev { win, headless: false, .. } => open(root, game, validate, win, true),
        Cmd::Dev { win, no_gpu, .. } => {
            let size = win.size.unwrap_or([1920, 1080]);
            let gpu = || unseen::gpu(root, validate, no_gpu);
            dev::headless(root, game, win.scene.as_deref(), size, gpu, &win.link)
        }
        Cmd::Shot(mut s) => {
            s.out = place::output(root, s.out);
            shot::run(root, game, validate, &s)
        }
        Cmd::Film(mut s) => {
            s.out = place::output(root, s.out);
            film::run(root, game, validate, &s)
        }
        Cmd::Upscale(mut o) => {
            o.out = place::output(root, o.out);
            upscale::run(root, game, validate, &o)
        }
        Cmd::Calm(mut o) => {
            o.out = place::output(root, o.out);
            calm::run(root, game, validate, &o)
        }
        Cmd::Check { all } => trial::check(root, game, all),
        Cmd::Test(o) => trial::test(root, game, &o),
        Cmd::Balance(o) => tools::balance::run(root, game, &o),
        Cmd::Playtest(o) => {
            let r = tools::playtest::playtest(root, game, &o)?;
            println!("{}", client::pretty(&r));
            let n = tools::playtest::bad(&r);
            ensure!(n == 0, "{n} finding{} must be fixed", if n == 1 { "" } else { "s" });
            Ok(())
        }
        Cmd::Compare { name, reference: Some(frames), .. } => {
            tools::truth(root, game, frames, name.as_deref(), validate)
        }
        Cmd::Compare { name, accept, .. } => {
            let good = tools::compare(root, game, accept, name.as_deref(), validate)?;
            ensure!(good, "Pictures differ. If that is intended: skald compare --accept");
            Ok(())
        }
        Cmd::Listen(mut o) => {
            o.out = place::output(root, o.out);
            tools::listen(root, game, &o)
        }
        Cmd::Doctor(o) => doctor::run(root, game, validate, &o),
        Cmd::Scene(o) => {
            println!("{}", client::pretty(&tools::scene::run(root, game, o)?));
            Ok(())
        }
        Cmd::MergeFile(_) => tools::merge::install(&root.game(game)),
        Cmd::Land(o) => {
            println!("{}", client::pretty(&tools::land::run(root, game, o)?));
            Ok(())
        }
        Cmd::Sim(c) => tools::sim::run(root, game, c),
        Cmd::Material(o) => {
            println!("{}", client::pretty(&tools::material::run(root, game, &o)?));
            Ok(())
        }
        Cmd::Effect(o) => {
            println!("{}", client::pretty(&tools::effect::run(root, game, &o)?));
            Ok(())
        }
        Cmd::Model(o) => {
            println!("{}", client::pretty(&tools::model::run(root, game, &o)?));
            Ok(())
        }
        Cmd::Assets(o) => tools::assets::run(root, game, &o),
        Cmd::Upgrade(o) => {
            println!("{}", client::pretty(&tools::upgrade::all(root, game, &o)?));
            Ok(())
        }
        Cmd::Types => {
            println!("{}", client::pretty(&tools::types::run(root, game)?));
            Ok(())
        }
        Cmd::Build(o) => match tools::may_build(root, game, &o)? {
            Some(answer) => {
                client::say(&answer);
                Ok(())
            }
            None => tools::build(root, game, o),
        },
        Cmd::Text(t) => tools::text::run(root, game, &t),
        Cmd::Host(o) => net::host(root, game, o),
        Cmd::Net(c) => net::run(root, game, c),
        Cmd::New { .. } | Cmd::Edit(_) | Cmd::Live(_) | Cmd::Docs { .. } | Cmd::Pack(_) | Cmd::Directory(_) => Ok(()),
        Cmd::Recipe { topic, .. } => {
            print!("{}", tools::recipe::save(root, game, &topic.unwrap_or_default())?);
            Ok(())
        }
        Cmd::Example | Cmd::Shaders { .. } | Cmd::Package(_) | Cmd::Blender(_) | Cmd::Vscode(_) | Cmd::Mcp => Ok(()),
        Cmd::Voice(o) => tools::voice(root, game, &o),
        Cmd::Lips { name } => tools::lips(root, game, &name),
    }
}
