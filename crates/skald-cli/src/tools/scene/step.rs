use super::{Cmd, work};
use crate::{
    acts::{agents, shortened, voice},
    dev,
};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use skald_core::{
    assets::{Assets, Folder},
    files::Workspace,
    scene::SceneDesc,
};
use skald_edit::{
    Project,
    actions::{Answer, Fate, Who},
};
use skald_editor::review::ASKED;

pub const NAME: &str = "scene";

#[derive(Serialize, Deserialize)]
pub struct Order {
    pub cmd: Cmd,
    pub scene: Option<String>,
    pub dry: bool,
    pub accepted: bool,
}
impl Order {
    pub fn changes(&self) -> bool {
        !self.dry && !matches!(self.cmd, Cmd::List { .. } | Cmd::Get { .. })
    }
    pub fn run(&self, root: &Workspace, game: &str) -> Result<Value> {
        if dev::runs(root, game) {
            let args = serde_json::to_value(self)?;
            return dev::ask(root, NAME, args.as_object().cloned().unwrap_or_default());
        }
        let folder = Folder::open(root, game)?;
        let by = voice::author();
        let mut answer = on_files(&mut crate::acts::project(&folder), root, game, self, &by)?;
        if !self.changes() {
            answer.as_object_mut().into_iter().for_each(|o| drop(o.remove("review")));
        }
        Ok(answer)
    }
    pub fn on(&self, p: &mut Project, root: &Workspace, game: &str) -> Result<Answer> {
        let a = Assets::open(root, game)?;
        let scene = self.scene.clone().unwrap_or_else(|| a.info.start.clone());
        p.packs = a.packs.clone();
        p.open_scene(&scene)?;
        p.in_one_step(!self.changes(), |p| {
            let more = work(p, &scene, &self.cmd)?;
            if !matches!(self.cmd, Cmd::List { .. } | Cmd::Get { .. }) {
                a.unsaved.replace(p.unsaved());
                SceneDesc::load(&a, &scene).context("nothing was changed")?;
            }
            let more = more.as_object().cloned().unwrap_or_default();
            Ok(Answer { more, ..Answer::default() })
        })
    }
    pub fn told(&self, answer: Answer) -> Result<Value> {
        let reads = matches!(self.cmd, Cmd::List { .. } | Cmd::Get { .. });
        shortened(answer, reads)
    }
    pub fn may_delete(&self, answer: &Answer) -> Result<()> {
        let (all, agents) = (answer.deleted(), agents());
        if !self.accepted && agents.ask_before_large_delete && agents.is_large(all, 0) {
            bail!("this deletes {all} things, and the human wants to be asked before that. Ask them, or delete fewer");
        }
        Ok(())
    }
}
pub fn order(cmd: Cmd, scene: Option<String>, dry: bool) -> Order {
    Order { cmd, scene, dry, accepted: std::env::var_os(ASKED).is_some() }
}
pub fn read(args: &Map<String, Value>) -> Result<Order> {
    serde_json::from_value(Value::Object(args.clone())).context("this skald and the running one differ")
}
pub fn on_files(
    p: &mut Project,
    root: &Workspace,
    game: &str,
    order: &Order,
    by: &skald_edit::actions::Author,
) -> Result<Value> {
    p.refresh()?;
    let mut answer = p.signed(by, |p| order.on(p, root, game))?;
    if p.is_dirty() {
        let saved = p.save()?;
        if let Some(c) = saved.blocked.first() {
            bail!("{} was changed by somebody else at the same moment, nothing is written there. Try again", c.file);
        }
    }
    if order.changes() && by.kind == Who::Agent {
        answer.more.insert("review".into(), json!(Fate::None));
    }
    order.told(answer)
}
