/**--------------------------------------------------------------------------------
 *!  Frame capture: copy a presented frame to a PNG on disk (native only).
 *?  Used for scripted play, tests and screenshots. Blocks until the GPU has
 *?  finished the frame, so it is for development, not for every frame.
 *--------------------------------------------------------------------------------**/
use std::path::PathBuf;

pub(crate) struct CaptureJob {
    buffer: wgpu::Buffer,
    width: u32,
    height: u32,
    padded_bytes_per_row: u32,
    path: PathBuf,
}

//? Record a copy of `texture` into a readable buffer on `encoder`.
pub(crate) fn copy_frame(
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    texture: &wgpu::Texture,
    path: PathBuf,
) -> CaptureJob {
    let width = texture.width();
    let height = texture.height();
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let padded_bytes_per_row = (width * 4).div_ceil(align) * align;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Frame Capture"),
        size: padded_bytes_per_row as u64 * height as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_bytes_per_row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    CaptureJob {
        buffer,
        width,
        height,
        padded_bytes_per_row,
        path,
    }
}

//? Wait for the copy, convert to RGBA and write the PNG. Call after submitting.
pub(crate) fn save(device: &wgpu::Device, job: CaptureJob, format: wgpu::TextureFormat) {
    let swap_red_blue = match format {
        wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb => true,
        wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb => false,
        other => {
            log::warn!("Frame capture skipped: surface format {other:?} is not 8-bit RGBA");
            return;
        }
    };

    let slice = job.buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    if let Err(e) = device.poll(wgpu::PollType::wait_indefinitely()) {
        log::warn!("Frame capture failed while waiting for the GPU: {e}");
        return;
    }

    let data = slice.get_mapped_range();
    let row_bytes = (job.width * 4) as usize;
    let mut rgba = Vec::with_capacity(row_bytes * job.height as usize);
    for row in 0..job.height as usize {
        let start = row * job.padded_bytes_per_row as usize;
        rgba.extend_from_slice(&data[start..start + row_bytes]);
    }
    drop(data);
    job.buffer.unmap();

    for pixel in rgba.as_chunks_mut::<4>().0 {
        if swap_red_blue {
            pixel.swap(0, 2);
        }
        pixel[3] = 255;
    }

    if let Some(dir) = job.path.parent()
        && !dir.as_os_str().is_empty()
    {
        let _ = std::fs::create_dir_all(dir);
    }
    match image::save_buffer(
        &job.path,
        &rgba,
        job.width,
        job.height,
        image::ExtendedColorType::Rgba8,
    ) {
        Ok(()) => log::info!("Captured frame to {}", job.path.display()),
        Err(e) => log::warn!("Frame capture failed to write {}: {e}", job.path.display()),
    }
}
