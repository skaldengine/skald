use anyhow::{Result, ensure};
use skald_edit::{Kind, Project, ThingId, ThingKind, json};

pub fn make(p: &mut Project, things: &[ThingId], name: &str) -> Result<ThingId> {
    let all: Vec<_> = things.iter().filter_map(|id| p.info(*id)).collect();
    if !all.iter().any(|i| i.kind == Kind::Thing(ThingKind::Object)) {
        return p.make_prefab(things, name, None);
    }
    ensure!(all.len() == 1, "Choose one object, everything below it comes along. Put several into a group first");
    let what = format!("{}:{}", all[0].file, all[0].line);
    p.act("prefab.make", &json!({ "what": what, "name": name }).into())?;
    Ok(all[0].id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    const YARD: &str = "# the yard\n[[object]]\nname = \"car\"\nmodel = \"car\"\npos = [1, 0, 2]\n\n\
                        [[object]]\nname = \"car/lamp\"\nlight.power = 5\n\n[[object]]\nname = \"tree\"\nmodel = \"tree\"\n";
    #[test]
    fn an_object_becomes_a_prefab_with_what_stands_below_it() {
        let dir = std::env::temp_dir().join(format!("skald-prefab-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        fs::create_dir_all(dir.join("scenes")).unwrap();
        fs::write(dir.join("game.toml"), "title = \"t\"\nstart = \"yard\"\n").unwrap();
        fs::write(dir.join("scenes/yard.toml"), YARD).unwrap();
        let mut p = Project::new(&dir);
        p.open_scene("yard").unwrap();
        let ids: Vec<ThingId> = p.list("scenes/yard.toml").iter().map(|i| i.id).collect();
        let both = p.transact("Make the prefab taxi", |p| make(p, &[ids[0], ids[2]], "taxi"));
        assert!(both.unwrap_err().to_string().contains("Choose one object"));
        let new = p.transact("Make the prefab taxi", |p| make(p, &ids[..1], "taxi")).unwrap();
        assert_eq!(p.get(new, "prefab"), Some(json!("taxi")));
        p.save().unwrap();
        let [scene, made] = ["scenes/yard.toml", "prefabs/taxi.toml"].map(|f| fs::read_to_string(dir.join(f)).unwrap());
        assert!(scene.contains("prefab = \"taxi\"") && !scene.contains("car/lamp"), "{scene}");
        assert!(made.contains("model = \"car\"") && made.contains("name = \"lamp\""), "{made}");
        p.undo().unwrap();
        p.save().unwrap();
        assert_eq!(fs::read_to_string(dir.join("scenes/yard.toml")).unwrap(), YARD);
        fs::remove_dir_all(&dir).ok();
    }
}
