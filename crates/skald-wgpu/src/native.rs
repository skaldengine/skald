use crate::{Card, Image, image::extent};
use anyhow::{Context, Result, ensure};
use std::{
    pin::pin,
    sync::mpsc,
    task::{Context as Turn, Poll, Waker},
};
use wgpu::*;

fn wait<T>(f: impl Future<Output = T>) -> T {
    let mut f = pin!(f);
    let mut turn = Turn::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(done) = f.as_mut().poll(&mut turn) {
            return done;
        }
        std::thread::yield_now();
    }
}

pub fn headless(narrow: bool) -> Result<(Card, AdapterInfo)> {
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
    let adapter = wait(instance.request_adapter(&RequestAdapterOptions::default())).context("no graphics card")?;
    let mut wanted = Card::wanted(&adapter);
    if !narrow {
        wanted.required_features = Features::empty();
    }
    let (device, queue) = wait(adapter.request_device(&wanted))?;
    Ok((Card::new(device, queue), adapter.get_info()))
}

impl Card {
    pub fn read(&self, image: &Image) -> Result<Vec<u8>> {
        let row = image.size[0] * image.format.block_copy_size(None).context("this image has no plain pixels")?;
        let wide = row.next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let size = (wide * image.size[1]) as u64;
        let usage = BufferUsages::MAP_READ | BufferUsages::COPY_DST;
        let desc = BufferDescriptor { label: Some("read"), size, usage, mapped_at_creation: false };
        let buffer = self.device.create_buffer(&desc);
        let mut orders = self.device.create_command_encoder(&Default::default());
        let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(wide), rows_per_image: None };
        let to = TexelCopyBufferInfo { buffer: &buffer, layout };
        orders.copy_texture_to_buffer(image.place(0, [0; 2]), to, extent(image.size));
        self.queue.submit([orders.finish()]);
        let (told, ear) = mpsc::channel();
        buffer.map_async(MapMode::Read, .., move |r| told.send(r).unwrap_or(()));
        self.device.poll(PollType::Wait { submission_index: None, timeout: None })?;
        let errors = self.errors();
        ensure!(errors.is_empty(), "{}", errors.join("\n"));
        ear.recv()??;
        let all = buffer.get_mapped_range(..)?;
        Ok(all.chunks(wide as usize).flat_map(|r| &r[..row as usize]).copied().collect())
    }
}
