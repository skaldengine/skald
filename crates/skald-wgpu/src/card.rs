use crate::{Image, store::Store};
use skald_draw::Format;
use std::{
    cell::RefCell,
    collections::HashMap,
    sync::{Arc, Mutex},
};
use wgpu::*;

const SHEETS: usize = 4;
const KEEP: usize = 512;
const LOST: &str = "The graphics card was lost.";

pub struct Card {
    pub device: Device,
    pub queue: Queue,
    pub scene: Format,
    pub blank: Image,
    pub(crate) tables: BindGroupLayout,
    pub(crate) store: RefCell<Store>,
    pub(crate) shared: (BindGroupLayout, BindGroup),
    pub(crate) sheets: Vec<BindGroupLayout>,
    pages: RefCell<HashMap<Vec<u64>, BindGroup>>,
    errors: Arc<Mutex<Vec<String>>>,
}
impl Card {
    pub fn wanted(adapter: &Adapter) -> DeviceDescriptor<'static> {
        let required_features = adapter.features() & Features::RG11B10UFLOAT_RENDERABLE;
        DeviceDescriptor { label: Some("skald"), required_features, ..Default::default() }
    }
    pub fn new(device: Device, queue: Queue) -> Self {
        let errors = Arc::new(Mutex::new(vec![]));
        let heard = errors.clone();
        device.on_uncaptured_error(Arc::new(move |e: Error| {
            if let Ok(mut all) = heard.lock() {
                all.push(e.to_string());
            }
        }));
        let heard = errors.clone();
        device.set_device_lost_callback(move |_, why| {
            if let Ok(mut all) = heard.lock() {
                all.push(format!("{LOST} {why}"));
            }
        });
        let narrow = device.features().contains(Features::RG11B10UFLOAT_RENDERABLE);
        let tables = Store::layout(&device);
        let card = Self {
            scene: if narrow { Format::Rg11b10F } else { Format::Rgba16F },
            blank: blank(&device),
            store: RefCell::new(Store::new(&device, &tables, 1 << 20, 1 << 16)),
            tables,
            shared: shared(&device),
            sheets: (0..SHEETS as u32).map(|n| sheets(&device, n)).collect(),
            pages: Default::default(),
            errors,
            device,
            queue,
        };
        card.fill(&card.blank, &[0; 4], &[0]);
        card
    }
    pub fn errors(&self) -> Vec<String> {
        self.errors.lock().map(|mut all| std::mem::take(&mut *all)).unwrap_or_default()
    }
    pub(crate) fn page(&self, all: &[&Image]) -> BindGroup {
        let mut pages = self.pages.borrow_mut();
        if pages.len() > KEEP {
            pages.clear();
        }
        let key = all.iter().map(|i| i.id).collect();
        let make = || {
            let views = all.iter().map(|i| BindingResource::TextureView(&i.view));
            let entries: Vec<_> =
                (0..).zip(views).map(|(binding, resource)| BindGroupEntry { binding, resource }).collect();
            let layout = &self.sheets[all.len()];
            self.device.create_bind_group(&BindGroupDescriptor { label: Some("sheets"), layout, entries: &entries })
        };
        pages.entry(key).or_insert_with(make).clone()
    }
}

fn blank(device: &Device) -> Image {
    let texture = device.create_texture(&TextureDescriptor {
        label: Some("nothing"),
        size: crate::image::extent([1; 2]),
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    Image { id: 0, texture, view, size: [1; 2], levels: 1, format: TextureFormat::Rgba8Unorm }
}

fn shared(device: &Device) -> (BindGroupLayout, BindGroup) {
    let visibility = ShaderStages::VERTEX_FRAGMENT | ShaderStages::COMPUTE;
    let ty = BindingType::Sampler(SamplerBindingType::Filtering);
    let entry = |binding| BindGroupLayoutEntry { binding, visibility, ty, count: None };
    let layout = device
        .create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some("shared"), entries: &[entry(6), entry(7)] });
    let sampler = |label, filter, mipmap_filter| {
        device.create_sampler(&SamplerDescriptor {
            label: Some(label),
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter,
            ..Default::default()
        })
    };
    let linear = sampler("linear", FilterMode::Linear, MipmapFilterMode::Linear);
    let point = sampler("point", FilterMode::Nearest, MipmapFilterMode::Nearest);
    let entries = [
        BindGroupEntry { binding: 6, resource: BindingResource::Sampler(&linear) },
        BindGroupEntry { binding: 7, resource: BindingResource::Sampler(&point) },
    ];
    let desc = BindGroupDescriptor { label: Some("shared"), layout: &layout, entries: &entries };
    let group = device.create_bind_group(&desc);
    (layout, group)
}

fn sheets(device: &Device, n: u32) -> BindGroupLayout {
    let ty = BindingType::Texture {
        sample_type: TextureSampleType::Float { filterable: true },
        view_dimension: TextureViewDimension::D2,
        multisampled: false,
    };
    let entry = |binding| BindGroupLayoutEntry { binding, visibility: ShaderStages::FRAGMENT, ty, count: None };
    let entries: Vec<_> = (0..n).map(entry).collect();
    device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some("sheets"), entries: &entries })
}
