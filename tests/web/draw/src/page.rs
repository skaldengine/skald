use crate::{
    Painter,
    round::Round,
    tape::{Tape, WORD},
};
use skald_render::Look;
use skald_wgpu::{
    Card,
    wgpu::{
        CurrentSurfaceTexture, Extent3d, Instance, InstanceDescriptor, Origin3d, RequestAdapterOptions, Surface,
        SurfaceConfiguration, SurfaceTarget, TexelCopyTextureInfo, Texture, TextureAspect, TextureFormat,
        TextureUsages,
    },
};
use wasm_bindgen::prelude::*;

const LARGEST: u32 = 4096;

unsafe extern "C" {
    fn __wasm_call_ctors();
}

pub fn plain(e: impl std::fmt::Display) -> JsError {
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

enum Show {
    Tape(Tape),
    Round(Box<Round>),
}

#[wasm_bindgen]
pub struct Stage {
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    painter: Painter,
    show: Show,
}

#[wasm_bindgen]
pub async fn open(
    canvas: web_sys::HtmlCanvasElement,
    file: Vec<u8>,
    shaders: String,
    width: u32,
    height: u32,
) -> Result<Stage, JsError> {
    let show = if file.starts_with(WORD) {
        Show::Tape(Tape::read(file).map_err(plain)?)
    } else if file.is_empty() {
        Show::Round(Box::new(Round::begin(&crate::ship::game()).map_err(plain)?))
    } else {
        Show::Round(Box::new(Round::open(file).map_err(plain)?))
    };
    let (font, [width, height]) = match &show {
        Show::Tape(t) => (t.font.clone(), t.out),
        Show::Round(r) => (r.font().map_err(plain)?, [width, height]),
    };
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
    let surface = instance.create_surface(SurfaceTarget::Canvas(canvas)).map_err(plain)?;
    let want = RequestAdapterOptions { compatible_surface: Some(&surface), ..Default::default() };
    let adapter = instance.request_adapter(&want).await.map_err(plain)?;
    let (device, queue) = adapter.request_device(&Card::wanted(&adapter)).await.map_err(plain)?;
    let config = surface.get_default_config(&adapter, width, height).ok_or_else(|| plain("no format"))?;
    let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_DST;
    let config = SurfaceConfiguration { format: TextureFormat::Rgba8Unorm, usage, ..config };
    surface.configure(&device, &config);
    let painter = Painter::new(Card::new(device, queue), &shaders, (font.0, &font.1)).map_err(plain)?;
    Ok(Stage { surface, config, painter, show })
}

#[wasm_bindgen]
impl Stage {
    pub fn note(&self) -> String {
        format!("the scene is {:?}, {} x {}", self.painter.card.scene, self.config.width, self.config.height)
    }
    pub fn errors(&self) -> String {
        self.painter.card.errors().join("\n")
    }
    pub fn resize(&mut self, width: u32, height: u32) {
        (self.config.width, self.config.height) = (width.clamp(16, LARGEST), height.clamp(16, LARGEST));
        self.surface.configure(&self.painter.card.device, &self.config);
    }
    pub fn key(&mut self, name: &str, down: bool) {
        self.round(|r| r.keys.press(name, down));
    }
    pub fn point(&mut self, x: f32, y: f32) {
        self.round(|r| r.keys.point([x, y]));
    }
    pub fn scroll(&mut self, by: f32) {
        self.round(|r| r.keys.scroll(by));
    }
    pub fn finger(&mut self, x: f32, y: f32) {
        self.round(|r| r.finger([x, y]));
    }
    pub fn lift(&mut self) {
        self.round(|r| r.keys.lift());
    }
    pub fn touch(&mut self, on: bool) {
        self.round(|r| r.keys.touch.on = on);
    }
    pub fn press(&mut self, action: &str, down: bool) {
        self.round(|r| r.keys.touch.press(action, down));
    }
    pub fn lean(&mut self, x: f32, y: f32) {
        self.round(|r| r.keys.touch.lean([x, y].into()));
    }
    pub fn thumbs(&self) -> String {
        self.played().map_or_else(String::new, Round::thumbs)
    }
    pub fn in_menu(&self) -> bool {
        self.played().is_some_and(Round::in_menu)
    }
    pub fn let_go(&mut self) {
        self.round(|r| r.keys.clear());
    }
    pub fn sound(&mut self, points: usize) -> Vec<f32> {
        if let Show::Round(r) = &mut self.show { r.sound(points) } else { vec![] }
    }
    pub fn ask(&mut self, code: &str) -> Result<String, JsError> {
        if let Show::Round(r) = &mut self.show { r.ask(code).map_err(plain) } else { Ok(String::new()) }
    }
    pub fn bot(&mut self, name: &str) -> Result<(), JsError> {
        if let Show::Round(r) = &mut self.show { r.again(Some(name)).map_err(plain) } else { Ok(()) }
    }
    pub fn step(&mut self, secs: f32) -> Result<(), JsError> {
        let out = self.size();
        if let Show::Round(r) = &mut self.show { r.step(secs, out).map_err(plain) } else { Ok(()) }
    }
    pub fn draw(&mut self, picture: usize) -> Result<bool, JsError> {
        let window = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => t,
            _ => return Ok(false),
        };
        let out = self.size();
        let (view, look) = match &self.show {
            Show::Tape(t) => (t.view(picture).map_err(plain)?, Look::default()),
            Show::Round(r) => (r.view(out), r.look),
        };
        let size = Extent3d { width: out[0], height: out[1], depth_or_array_layers: 1 };
        let done = self.painter.draw(view, out, &look, |f, picture| {
            f.submit_and(|orders| {
                orders.copy_texture_to_texture(whole(&picture.texture), whole(&window.texture), size);
            });
        });
        done.map_err(plain)?;
        self.painter.card.queue.present(window);
        Ok(true)
    }
}
impl Stage {
    fn size(&self) -> [u32; 2] {
        [self.config.width, self.config.height]
    }
    pub fn played(&self) -> Option<&Round> {
        if let Show::Round(r) = &self.show { Some(r) } else { None }
    }
    pub fn round(&mut self, act: impl FnOnce(&mut Round)) {
        if let Show::Round(r) = &mut self.show {
            act(r);
        }
    }
}
