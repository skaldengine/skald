use std::{fs, path::PathBuf};

pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("skald-packages-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    pub fn put(&self, path: &str, bytes: impl AsRef<[u8]>) -> &Self {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
        self
    }
    #[cfg(unix)]
    pub fn link(&self, to: &str, at: &str) {
        std::os::unix::fs::symlink(self.0.join(to), self.0.join(at)).unwrap();
    }
    #[cfg(windows)]
    pub fn link(&self, to: &str, at: &str) {
        let mut mklink = std::process::Command::new("cmd");
        mklink.args(["/C", "mklink", "/J"]).args([at, to].map(|p| self.0.join(p.replace('/', "\\"))));
        assert!(mklink.output().unwrap().status.success());
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}
