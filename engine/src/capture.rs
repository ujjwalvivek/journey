/**--------------------------------------------------------------------------------
 *!  Frame capture: copy a presented frame to a PNG on disk (native only).
 *?  Used for scripted play, tests and screenshots. Blocks until the GPU has
 *?  finished the frame, so it is for development, not for every frame.
 *?  `Recorder` (JOURNEY_RECORD=file) is for films: every frame as raw RGBA in one file,
 *?  from a 640 x 360 window, one fixed tick to a frame and sixty frames to a second.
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

//? Wait for the copy and return it as RGBA, every alpha full. Call after submitting.
fn read(device: &wgpu::Device, job: &CaptureJob, format: wgpu::TextureFormat) -> Option<Vec<u8>> {
    let swap_red_blue = match format {
        wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb => true,
        wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb => false,
        other => {
            log::warn!("Frame capture skipped: surface format {other:?} is not 8-bit RGBA");
            return None;
        }
    };

    let slice = job.buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    if let Err(e) = device.poll(wgpu::PollType::wait_indefinitely()) {
        log::warn!("Frame capture failed while waiting for the GPU: {e}");
        return None;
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
    Some(rgba)
}

//? Write the PNG.
pub(crate) fn save(device: &wgpu::Device, job: CaptureJob, format: wgpu::TextureFormat) {
    let Some(rgba) = read(device, &job, format) else {
        return;
    };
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

//? Where a film goes. Frame n is due n sixtieths of a second after the first; when each was
//? really drawn goes into a second file (`.times`, seconds since 1970, one to a line), for
//? fitting sound recorded beside it.
pub(crate) struct Recorder {
    file: std::io::BufWriter<std::fs::File>,
    times: std::io::BufWriter<std::fs::File>,
    start: Option<std::time::Instant>,
    frames: u32,
}

impl Recorder {
    pub(crate) const SIZE: (u32, u32) = (640, 360);
    pub(crate) const FRAME: f32 = 1.0 / crate::time::DEFAULT_FIXED_HZ as f32;

    pub(crate) fn requested() -> bool {
        std::env::var_os("JOURNEY_RECORD").is_some()
    }

    pub(crate) fn from_env() -> Option<Self> {
        let path = PathBuf::from(std::env::var_os("JOURNEY_RECORD")?);
        let times = std::fs::File::create(path.with_extension("times"));
        match std::fs::File::create(&path).and_then(|f| Ok((f, times?))) {
            Ok((file, times)) => Some(Self {
                file: std::io::BufWriter::new(file),
                times: std::io::BufWriter::new(times),
                start: None,
                frames: 0,
            }),
            Err(e) => {
                log::error!("Cannot record to {}: {e}", path.display());
                None
            }
        }
    }

    //? Sleep until the next frame is due. Late, it draws at once and catches up.
    pub(crate) fn wait(&mut self) {
        use std::io::Write;
        let now = std::time::Instant::now();
        let start = *self.start.get_or_insert(now);
        let rate = f64::from(crate::time::DEFAULT_FIXED_HZ);
        let due = start + std::time::Duration::from_secs_f64(f64::from(self.frames) / rate);
        if due > now {
            std::thread::sleep(due - now);
        }
        self.frames += 1;
        let clock = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let _ = writeln!(self.times, "{:.5}", clock.map_or(0.0, |d| d.as_secs_f64()));
    }

    pub(crate) fn copy(
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        texture: &wgpu::Texture,
    ) -> CaptureJob {
        copy_frame(device, encoder, texture, PathBuf::new())
    }

    pub(crate) fn write(
        &mut self,
        device: &wgpu::Device,
        job: CaptureJob,
        format: wgpu::TextureFormat,
    ) {
        use std::io::Write;
        if let Some(rgba) = read(device, &job, format)
            && let Err(e) = self.file.write_all(&rgba)
        {
            log::error!("Recording failed: {e}");
        }
    }
}
