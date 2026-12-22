/**----------------------------------------------------
 *!  Game context providing access to engine systems.
 *----------------------------------------------------**/
use crate::audio::{AudioManager, UiAudioEvent};
use crate::input::{GameAction, InputState};
use crate::sprite::{BlendMode, Rect, RenderLayer, Sprite};
use crate::{BloomSettings, SceneParams};
use glam::Vec2;

#[derive(Debug, Clone, Copy)]
pub struct FrameStats {
    pub fps: f32,
    pub avg_fps: f32,
    pub frame_time_ms: f32,
    pub avg_frame_time_ms: f32,
    pub fixed_steps: u32,
    pub max_fixed_steps: u32,
    pub hit_fixed_step_cap: bool,
    pub fixed_debt_ms: f32,
    //? CPU time in the game's fixed steps this frame.
    pub update_ms: f32,
    //? CPU time in the game's `update` and `render` last frame (this frame's comes after).
    pub draw_ms: f32,
    //? Sprites the game queued last frame.
    pub sprites: usize,
}

impl Default for FrameStats {
    fn default() -> Self {
        Self {
            fps: 0.0,
            avg_fps: 0.0,
            frame_time_ms: 0.0,
            avg_frame_time_ms: 0.0,
            fixed_steps: 0,
            max_fixed_steps: crate::time::MAX_STEPS,
            hit_fixed_step_cap: false,
            fixed_debt_ms: 0.0,
            update_ms: 0.0,
            draw_ms: 0.0,
            sprites: 0,
        }
    }
}

//? This struct is passed to `GameApp` methods and provides:
//? - Input state (keyboard, mouse, gamepad)
//? - Delta time for frame-rate independent updates
//? - Sprite drawing API
//? - Screen dimensions
//? Interpolation alpha for render-time smoothing between physics frames.
//? - Sprite batch (current frame, internal use, cleared each frame)
pub struct Context<A: GameAction> {
    pub input: InputState<A>,
    pub delta_time: f32,
    pub screen_width: f32,
    pub screen_height: f32,
    pub camera_offset_x: f32,
    pub camera_offset_y: f32,
    //? How close the view is, about its own middle: 2.0 shows half as much, twice as big.
    pub camera_zoom: f32,
    pub fps: f32,
    pub frame_time_ms: f32,
    perf: FrameStats,
    pub show_perf_hud: bool,
    pub fixed_tick_rate: u32,
    pub target_fps: u32,
    //? Wait for the screen between frames (on unless the game turns it off, to measure). A
    //? browser always waits.
    pub vsync: bool,
    pub interpolation_alpha: f32,
    pub freeze_frames: u16,
    #[cfg(all(not(target_arch = "wasm32"), feature = "image"))]
    pub(crate) pending_capture: Option<std::path::PathBuf>,
    pub pending_shakes: Vec<(f32, f32)>,
    pub request_exit: bool,
    pub fullscreen_enabled: bool,
    pub request_fullscreen: Option<bool>,
    pub hdr_enabled: bool,
    pub request_hdr: Option<bool>,
    pub audio: AudioManager,
    pub pending_ui_audio: Vec<UiAudioEvent>,
    pub bloom: BloomSettings,
    pub(crate) scene_params_override: Option<SceneParams>,
    pub(crate) bloom_override: Option<BloomSettings>,
    pub(crate) pending_dissolve: Option<f32>,

    //* pub(crate) - public only within the current crate
    //* Vec<T> - growable, heap-allocated array
    pub(crate) sprite_batch: Vec<Sprite>,
    pub(crate) pending_textures: Vec<PendingTexture>,
    //* Id the next new texture gets (0 is the built-in white pixel).
    next_texture_id: usize,
}

//? A texture upload the engine performs before the next frame is drawn.
pub(crate) struct PendingTexture {
    pub id: usize,
    pub source: TextureSource,
    pub label: String,
}

#[cfg_attr(not(feature = "image"), allow(dead_code))]
pub(crate) enum TextureSource {
    //* Encoded image bytes (PNG), decoded by the image feature.
    Encoded(&'static [u8]),
    //* Raw 8-bit sRGB RGBA pixels.
    Rgba {
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    },
}

impl<A: GameAction> Context<A> {
    //? Create a new context with given screen dimensions
    //? and default values for other fields.
    pub fn new(screen_width: f32, screen_height: f32) -> Self {
        Self {
            input: InputState::new(),
            delta_time: 0.0,
            screen_width,
            screen_height,
            sprite_batch: Vec::new(),
            camera_offset_x: 0.0,
            camera_offset_y: 0.0,
            camera_zoom: 1.0,
            fps: 0.0,
            frame_time_ms: 0.0,
            perf: FrameStats::default(),
            show_perf_hud: true,
            fixed_tick_rate: crate::time::DEFAULT_FIXED_HZ,
            vsync: true,
            target_fps: 60, //* Default to 60 FPS target. can be changed by the game
            interpolation_alpha: 0.0,
            freeze_frames: 0,
            #[cfg(all(not(target_arch = "wasm32"), feature = "image"))]
            pending_capture: None,
            pending_shakes: Vec::new(),
            pending_textures: Vec::new(),
            next_texture_id: 1,
            request_exit: false,
            fullscreen_enabled: true,
            request_fullscreen: None,
            hdr_enabled: false,
            request_hdr: None,
            audio: AudioManager::new(),
            pending_ui_audio: Vec::new(),
            bloom: BloomSettings::default(),
            scene_params_override: None,
            bloom_override: None,
            pending_dissolve: None,
        }
    }

    pub fn override_scene_params(&mut self, params: SceneParams) {
        self.scene_params_override = Some(params);
    }

    pub fn override_bloom(&mut self, settings: BloomSettings) {
        self.bloom_override = Some(settings);
    }

    //? Keep the last frame drawn and let the next ones through it pixel by pixel, over this
    //? many seconds: for a change of level or scene. Real time, whatever the game's clock does.
    pub fn dissolve(&mut self, seconds: f32) {
        self.pending_dissolve = Some(seconds);
    }

    //? Queue an encoded image (PNG) for loading. Needs the image feature.
    //* Returns a 1-based texture ID for use with `draw_sprite_from_sheet()`.
    //* Textures queued in init are ready for the first frame; later ones before the next frame.
    pub fn load_texture(&mut self, bytes: &'static [u8], label: &str) -> usize {
        let id = self.next_texture_id;
        self.next_texture_id += 1;
        self.pending_textures.push(PendingTexture {
            id,
            source: TextureSource::Encoded(bytes),
            label: label.to_string(),
        });
        id
    }

    //? Create a texture from raw 8-bit sRGB RGBA pixels (`width * height * 4` bytes, row by row).
    //* For art generated in code. Works without the image feature. Returns its texture ID.
    pub fn create_texture_rgba(
        &mut self,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
        label: &str,
    ) -> usize {
        let id = self.next_texture_id;
        self.next_texture_id += 1;
        self.replace_texture_rgba(id, width, height, pixels, label);
        id
    }

    //? Replace the pixels of a texture created earlier, keeping its ID (e.g. a new floor).
    pub fn replace_texture_rgba(
        &mut self,
        id: usize,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
        label: &str,
    ) {
        assert_eq!(
            pixels.len(),
            (width * height * 4) as usize,
            "texture '{label}': expected {width}x{height} RGBA pixels"
        );
        self.pending_textures.push(PendingTexture {
            id,
            source: TextureSource::Rgba {
                width,
                height,
                pixels,
            },
            label: label.to_string(),
        });
    }

    //? Save the next presented frame (what the player sees, UI included) as a PNG.
    //? Native only. Needs a surface that allows copying; otherwise logs a warning.
    #[cfg(all(not(target_arch = "wasm32"), feature = "image"))]
    pub fn request_capture(&mut self, path: impl Into<std::path::PathBuf>) {
        self.pending_capture = Some(path.into());
    }

    //? Freeze fixed steps (FSM and physics) for N fixed ticks; lasts the same at any frame rate.
    pub fn trigger_freeze(&mut self, frames: u16) {
        self.freeze_frames = self.freeze_frames.max(frames);
    }

    //? Trigger a screen shake effect with given intensity and duration (in seconds).
    pub fn trigger_shake(&mut self, intensity: f32, duration: f32) {
        self.pending_shakes.push((intensity, duration));
    }

    //? Draw a sprite (colored rectangle or textured).
    //? # Arguments:
    //? - position: Top-left corner in screen space (0,0)
    //? - size: Width and height in pixels
    //? - color: RGBA color (each component 0.0 to 1.0)
    //? - flip_x: Horizontally flip the sprite
    pub fn draw_sprite(&mut self, position: Vec2, size: Vec2, color: [f32; 4], flip_x: bool) {
        self.draw_sprite_layer(RenderLayer::World, position, size, color, flip_x);
    }

    pub fn draw_sprite_layer(
        &mut self,
        layer: RenderLayer,
        position: Vec2,
        size: Vec2,
        color: [f32; 4],
        flip_x: bool,
    ) {
        self.sprite_batch.push(
            Sprite::new(position, size, color)
                .with_flip(flip_x)
                .with_layer(layer),
        );
        //* push to the array just like in C++ std::vector or python list.
    }

    //* Same as draw_sprite, without flip
    pub fn draw_rect(&mut self, position: Vec2, size: Vec2, color: [f32; 4]) {
        self.draw_rect_layer(RenderLayer::World, position, size, color);
    }

    pub fn draw_rect_layer(
        &mut self,
        layer: RenderLayer,
        position: Vec2,
        size: Vec2,
        color: [f32; 4],
    ) {
        self.sprite_batch
            .push(Sprite::new(position, size, color).with_layer(layer));
    }

    pub fn draw_rect_additive(&mut self, position: Vec2, size: Vec2, color: [f32; 4]) {
        self.draw_rect_additive_layer(RenderLayer::Effects, position, size, color);
    }

    pub fn draw_rect_additive_layer(
        &mut self,
        layer: RenderLayer,
        position: Vec2,
        size: Vec2,
        color: [f32; 4],
    ) {
        self.sprite_batch.push(
            Sprite::new(position, size, color)
                .with_layer(layer)
                .with_blend_mode(BlendMode::Additive),
        );
    }

    //? Draw a sprite from a sprite sheet.
    //? # Arguments:
    //? - position: Top-left corner in screen space (0,0)
    //? - size: Width and height in pixels
    //? - color: RGBA color (each component 0.0 to 1.0)
    //? - source_rect: Rectangle defining the sprite sheet region (pixel coordinates)
    //? - flip_x: Horizontally flip the sprite
    //? - texture_id: Which texture to use (1+ for game textures, 0 for white pixel)
    pub fn draw_sprite_from_sheet(
        &mut self,
        position: Vec2,
        size: Vec2,
        color: [f32; 4],
        source_rect: Rect,
        flip_x: bool,
        texture_id: usize,
    ) {
        self.draw_sprite_from_sheet_layer(
            RenderLayer::World,
            position,
            size,
            color,
            source_rect,
            flip_x,
            texture_id,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprite_from_sheet_layer(
        &mut self,
        layer: RenderLayer,
        position: Vec2,
        size: Vec2,
        color: [f32; 4],
        source_rect: Rect,
        flip_x: bool,
        texture_id: usize,
    ) {
        self.sprite_batch.push(
            Sprite::new(position, size, color)
                .with_source(source_rect)
                .with_flip(flip_x)
                .with_texture_id(texture_id)
                .with_layer(layer),
        );
    }

    //? Draw a sprite from a sprite sheet with additive blending.
    pub fn draw_sprite_from_sheet_additive(
        &mut self,
        position: Vec2,
        size: Vec2,
        color: [f32; 4],
        source_rect: Rect,
        flip_x: bool,
        texture_id: usize,
    ) {
        self.draw_sprite_from_sheet_additive_layer(
            RenderLayer::Effects,
            position,
            size,
            color,
            source_rect,
            flip_x,
            texture_id,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprite_from_sheet_additive_layer(
        &mut self,
        layer: RenderLayer,
        position: Vec2,
        size: Vec2,
        color: [f32; 4],
        source_rect: Rect,
        flip_x: bool,
        texture_id: usize,
    ) {
        self.sprite_batch.push(
            Sprite::new(position, size, color)
                .with_source(source_rect)
                .with_flip(flip_x)
                .with_texture_id(texture_id)
                .with_layer(layer)
                .with_blend_mode(BlendMode::Additive),
        );
    }

    //? Draw a piece of a sheet turned clockwise by `angle` about `pivot` (pixels of
    //? `source`), with that point at `at`. Its pixels stay on the world's own grid.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprite_turned_layer(
        &mut self,
        layer: RenderLayer,
        blend_mode: BlendMode,
        at: Vec2,
        source: Rect,
        pivot: Vec2,
        angle: f32,
        color: [f32; 4],
        texture_id: usize,
    ) {
        self.sprite_batch.push(
            Sprite::turned(at, source, pivot, angle, color)
                .with_texture_id(texture_id)
                .with_layer(layer)
                .with_blend_mode(blend_mode),
        );
    }

    pub fn screen_center(&self) -> Vec2 {
        Vec2::new(self.screen_width / 2.0, self.screen_height / 2.0)
    }

    pub fn fps(&self) -> f32 {
        self.perf.fps
    }

    pub fn average_fps(&self) -> f32 {
        self.perf.avg_fps
    }

    pub fn frame_time_ms(&self) -> f32 {
        self.perf.frame_time_ms
    }

    pub fn perf(&self) -> FrameStats {
        self.perf
    }

    //? Sprites queued for this frame so far: read at the end of `render` for the whole frame.
    pub fn sprites_queued(&self) -> usize {
        self.sprite_batch.len()
    }

    pub(crate) fn set_perf(&mut self, stats: FrameStats) {
        self.perf = stats;
    }

    //? Deduplicate UI audio events queued during this frame.
    pub(crate) fn drain_ui_audio_events(&mut self) {
        if self.pending_ui_audio.is_empty() {
            return;
        }
        self.pending_ui_audio.sort_unstable();
        self.pending_ui_audio.dedup();
    }

    //? Clear sprite batch (called internally between frames).
    //* Method is public within the crate, not outside.
    pub(crate) fn clear_sprites(&mut self) {
        self.sprite_batch.clear();
    }

    //? Update screen dimensions on window resize.
    #[allow(dead_code)] //* needed if dynamic resolution or windowed mode is added
    pub(crate) fn resize(&mut self, width: f32, height: f32) {
        self.screen_width = width;
        self.screen_height = height;
    }

    pub fn set_fullscreen_enabled(&mut self, enabled: bool) {
        self.request_fullscreen = Some(enabled);
    }

    pub fn set_hdr_enabled(&mut self, enabled: bool) {
        self.request_hdr = Some(enabled);
    }
}
