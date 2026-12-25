use crate::{Player, tape::Tape};
use skald_render::Look;
use skald_wgpu::{
    Card,
    wgpu::{
        CurrentSurfaceTexture, Extent3d, Instance, InstanceDescriptor, Origin3d, RequestAdapterOptions, Surface,
        SurfaceTarget, TexelCopyTextureInfo, Texture, TextureAspect, TextureFormat, TextureUsages,
    },
};
use wasm_bindgen::prelude::*;

unsafe extern "C" {
    fn __wasm_call_ctors();
}

fn plain(e: impl std::fmt::Display) -> JsError {
    JsError::new(&format!("{e:#}"))
}

fn whole(texture: &Texture) -> TexelCopyTextureInfo<'_> {
    TexelCopyTextureInfo { texture, mip_level: 0, origin: Origin3d::ZERO, aspect: TextureAspect::All }
}

#[wasm_bindgen]
pub fn prepare() {
    unsafe { __wasm_call_ctors() };
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub struct Stage {
    surface: Surface<'static>,
    player: Player,
    note: String,
}

#[wasm_bindgen]
pub async fn open(canvas: web_sys::HtmlCanvasElement, tape: Vec<u8>, shaders: String) -> Result<Stage, JsError> {
    let tape = Tape::read(tape).map_err(plain)?;
    let [width, height] = tape.out;
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
    let surface = instance.create_surface(SurfaceTarget::Canvas(canvas)).map_err(plain)?;
    let want = RequestAdapterOptions { compatible_surface: Some(&surface), ..Default::default() };
    let adapter = instance.request_adapter(&want).await.map_err(plain)?;
    let (device, queue) = adapter.request_device(&Card::wanted(&adapter)).await.map_err(plain)?;
    let mut config = surface.get_default_config(&adapter, width, height).ok_or_else(|| plain("no format"))?;
    config.format = TextureFormat::Rgba8Unorm;
    config.usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_DST;
    surface.configure(&device, &config);
    let card = Card::new(device, queue);
    let note = format!("the scene is {:?}, {width} x {height}, {} pictures", card.scene, tape.frames.len());
    let player = Player::new(card, tape, &shaders).map_err(plain)?;
    Ok(Stage { surface, player, note })
}

#[wasm_bindgen]
impl Stage {
    pub fn note(&self) -> String {
        self.note.clone()
    }
    pub fn pictures(&self) -> usize {
        self.player.tape.frames.len()
    }
    pub fn errors(&self) -> String {
        self.player.card.errors().join("\n")
    }
    pub fn draw(&mut self, n: usize) -> Result<(), JsError> {
        let window = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => t,
            _ => return Err(plain("the canvas has no picture to draw into")),
        };
        let [width, height] = self.player.tape.out;
        let size = Extent3d { width, height, depth_or_array_layers: 1 };
        let done = self.player.draw(n, &Look::default(), |f, picture| {
            f.submit_and(|orders| {
                orders.copy_texture_to_texture(whole(&picture.texture), whole(&window.texture), size);
            });
        });
        done.map_err(plain)?;
        self.player.card.queue.present(window);
        Ok(())
    }
}
