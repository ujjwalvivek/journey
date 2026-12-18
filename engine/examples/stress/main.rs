/**--------------------------------------------------------------------------------
 *!  Stress test: how many sprites the renderer draws before it drops below 60 FPS.
 *?  Run it in its own window, natively:
 *?    cargo run -p journey-engine --example stress --release
 *?  Space (or the button in the middle) adds particles; the panel adds more, clears
 *?  them and switches the physics on and off.
 *--------------------------------------------------------------------------------**/
mod panel;
mod particles;

use engine::{Context, FixedTime, GameAction, GameApp, Key, SceneParams, egui};
use particles::{SPAWN_BATCH, Stress};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Spawn,
}

impl GameAction for Action {
    fn count() -> usize {
        1
    }

    fn index(&self) -> usize {
        *self as usize
    }

    fn from_index(index: usize) -> Option<Self> {
        (index == 0).then_some(Self::Spawn)
    }
}

impl GameApp for Stress {
    type Action = Action;

    fn window_title() -> &'static str {
        "Journey Engine: stress test"
    }

    fn init(ctx: &mut Context<Action>) -> Self {
        ctx.input
            .input_map_mut()
            .bind_key(Key::Space, Action::Spawn);
        Stress::new()
    }

    fn update(&mut self, ctx: &mut Context<Action>) {
        ctx.target_fps = 60;
        self.update_stable_fps(ctx);
        if ctx.input.is_action_just_pressed(Action::Spawn) {
            self.queue_spawn(SPAWN_BATCH);
        }
    }

    fn fixed_update(&mut self, ctx: &mut Context<Action>, fixed_time: &FixedTime) {
        Stress::fixed_update(self, ctx, fixed_time);
    }

    fn render(&mut self, ctx: &mut Context<Action>) {
        Stress::render(self, ctx);
    }

    fn ui(
        &mut self,
        egui_ctx: &egui::Context,
        ctx: &mut Context<Action>,
        scene_params: &mut SceneParams,
    ) {
        scene_params.sky.enabled = false;
        scene_params.fog_enabled = false;
        scene_params.background_color = [5.0 / 255.0, 5.0 / 255.0, 6.0 / 255.0];
        Stress::ui(self, egui_ctx, ctx);
    }
}

fn main() {
    engine::run::<Stress>();
}
