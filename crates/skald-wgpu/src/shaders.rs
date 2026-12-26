use anyhow::{Context, Result};
use std::collections::BTreeMap;
use wgpu::*;

#[derive(Default)]
pub struct Shaders(BTreeMap<String, String>);
impl Shaders {
    pub fn new(all: impl IntoIterator<Item = (String, String)>) -> Self {
        Self(all.into_iter().collect())
    }
    pub(crate) fn module(&self, device: &Device, file: &str, entry: &str) -> Result<ShaderModule> {
        let name = format!("{}_{entry}", file.strip_suffix(".slang").unwrap_or(file));
        let text = self.0.get(&name).with_context(|| {
            format!("The shader '{name}' is not among those translated for a browser. scripts/web/wgsl.py makes them.")
        })?;
        let source = ShaderSource::Wgsl(text.as_str().into());
        Ok(device.create_shader_module(ShaderModuleDescriptor { label: Some(&name), source }))
    }
}
