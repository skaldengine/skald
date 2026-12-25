use crate::work;
use wasm_bindgen::prelude::*;
use wgpu::*;

unsafe extern "C" {
    fn __wasm_call_ctors();
}

fn plain(e: impl std::fmt::Debug) -> JsError {
    JsError::new(&format!("{e:?}"))
}

#[wasm_bindgen]
pub fn prepare() {
    // SAFETY: the page calls this once, before anything else
    unsafe { __wasm_call_ctors() };
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub fn compute() -> Result<String, JsError> {
    work::everything(false).map(|r| r.1.to_string()).map_err(plain)
}

#[wasm_bindgen]
pub struct Picture {
    surface: Surface<'static>,
    device: Device,
    queue: Queue,
    colour: Color,
    card: String,
}

#[wasm_bindgen]
pub async fn draw(canvas: web_sys::HtmlCanvasElement) -> Result<Picture, JsError> {
    let [r, g, b] = work::lua(false).and_then(|l| work::colour(&l)).map_err(plain)?;
    let (width, height) = (canvas.width(), canvas.height());
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
    let surface = instance.create_surface(SurfaceTarget::Canvas(canvas)).map_err(plain)?;
    let want = RequestAdapterOptions { compatible_surface: Some(&surface), ..Default::default() };
    let adapter = instance.request_adapter(&want).await.map_err(plain)?;
    let (device, queue) = adapter.request_device(&DeviceDescriptor::default()).await.map_err(plain)?;
    let config = surface.get_default_config(&adapter, width, height).ok_or_else(|| plain("no format"))?;
    surface.configure(&device, &config);
    let limits = adapter.limits();
    let card = format!(
        "{:?}, {} storage buffers and {} storage textures per stage",
        config.format, limits.max_storage_buffers_per_shader_stage, limits.max_storage_textures_per_shader_stage
    );
    Ok(Picture { surface, device, queue, colour: Color { r, g, b, a: 1.0 }, card })
}

#[wasm_bindgen]
impl Picture {
    pub fn card(&self) -> String {
        self.card.clone()
    }
    pub fn fill(&self) -> Result<(), JsError> {
        let frame = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(t) | CurrentSurfaceTexture::Suboptimal(t) => t,
            _ => return Err(plain("no picture to draw into")),
        };
        let view = frame.texture.create_view(&Default::default());
        let mut orders = self.device.create_command_encoder(&Default::default());
        orders.begin_render_pass(&RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations { load: LoadOp::Clear(self.colour), store: StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        self.queue.submit([orders.finish()]);
        self.queue.present(frame);
        Ok(())
    }
}
