use super::{super::Project, Named, script_of};
use anyhow::Result;

const SCENE: &str = r#"# {title}

[env]
exposure = 1.0

[camera]
pos = [7, 4, 10]
target = [0, 1, 0]

[[light]]
name = "key"
pos = [4, 5, 3]
color = [1, 0.82, 0.62]
power = 30
range = 30
"#;
const SCRIPT: &str = r#"-- {title}

function start()
end

function tick(dt)
end
"#;

pub fn scene_texts(name: &str) -> [String; 2] {
    [SCENE, SCRIPT].map(|t| t.replace("{title}", name))
}
impl Project {
    pub fn new_scene(&mut self, name: &str) -> Result<Vec<String>> {
        Named::Scene.check(name)?;
        self.edit(&format!("New scene {name}"), |p| {
            p.is_free(Named::Scene, name)?;
            let mut made = vec![];
            for (file, text) in [format!("scenes/{name}.toml"), script_of(name)].into_iter().zip(scene_texts(name)) {
                if p.now(&file).is_some() {
                    continue;
                }
                p.create(&file)?;
                p.set_text(&file, &text)?;
                made.push(file);
            }
            Ok(made)
        })
    }
}
