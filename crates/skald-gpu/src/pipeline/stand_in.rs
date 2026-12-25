use super::{ShaderPaths, shader::entries};
use anyhow::Result;

const MAGIC: u32 = 0x0723_0203;

impl ShaderPaths {
    pub fn stand_ins(&self) -> Result<()> {
        std::fs::create_dir_all(&self.spirv)?;
        for path in skald_files::list(&self.src).iter().filter(|p| p.extension().is_some_and(|e| e == "slang")) {
            let file = path.file_name().unwrap_or_default().to_string_lossy();
            let hash = self.source_hash(&file)?;
            for (_, entry) in entries(&skald_files::read_to_string(path)?) {
                let mut code = MAGIC.to_le_bytes().to_vec();
                code.extend(format!("{file}:{entry}").bytes());
                code.resize(code.len().next_multiple_of(4), 0);
                std::fs::write(self.spv(&file, &entry, hash), code)?;
            }
        }
        Ok(())
    }
}
