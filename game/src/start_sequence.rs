/**----------------------------------------------------
 *!  Start sequence for the game
 *----------------------------------------------------**/
use crate::input::JourneyAction;
use crate::{GameState, JourneyGame};
use engine::egui;
use engine::{AudioResponse, Context, UiAudioEvent, ui as journey_ui};

#[cfg(target_arch = "wasm32")]
pub(crate) fn open_resonance_panel() {
    if let Some(web_window) = web_sys::window() {
        if let Ok(event) = web_sys::Event::new("journey:open-resonance") {
            let _ = web_window.dispatch_event(&event);
        }
        if let Ok(event) = web_sys::Event::new("journey:open-cadence") {
            let _ = web_window.dispatch_event(&event);
        }
    }
}

pub(crate) fn menu_letterbox_rect(ctx: &egui::Context) -> egui::Rect {
    let screen_rect = ctx.viewport_rect();
    let target_aspect = 16.0 / 9.0;
    let screen_aspect = screen_rect.width() / screen_rect.height();

    let size = if screen_aspect > target_aspect {
        egui::vec2(screen_rect.height() * target_aspect, screen_rect.height())
    } else {
        egui::vec2(screen_rect.width(), screen_rect.width() / target_aspect)
    };

    egui::Rect::from_center_size(screen_rect.center(), size)
}

impl JourneyGame {
    //? Unreachable since step 6: the title and the Workshop replaced it. Kept on purpose, not
    //? deleted (Vivek's call); see docs/steps/06-ui.md.
    pub(crate) fn show_start_menu(
        &mut self,
        ctx: &egui::Context,
        engine_ctx: &mut Context<JourneyAction>,
        animation_progress: f32,
    ) {
        let letterbox = menu_letterbox_rect(ctx);
        journey_ui::paint_screen(ctx, "menu_bg", letterbox);

        let letterbox_w = letterbox.width();
        let ui_scale = (letterbox.height() / 1080.0).clamp(0.3, 1.0);

        egui::Window::new("start_overlay")
            .title_bar(false)
            .resizable(false)
            .movable(false)
            .fixed_pos(letterbox.min)
            .fixed_size(letterbox.size())
            .frame(egui::Frame::NONE)
            .show(ctx, |_| {
                let t = (animation_progress * std::f32::consts::PI / 2.0).sin();

                let title_x_center = 0.0;
                let title_x_right = letterbox_w / 2.0 - (500.0 * ui_scale);
                let current_title_offset = title_x_center + (title_x_right - title_x_center) * t;

                egui::Area::new(egui::Id::new("start_title"))
                    .anchor(egui::Align2::CENTER_CENTER, [current_title_offset, 0.0])
                    .show(ctx, |ui| {
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                        ui.label(journey_ui::title("UNTITLED GAME", 52.0 * ui_scale));
                        ui.add_space(8.0 * ui_scale);
                        ui.label(journey_ui::command_label("Journey Engine", 14.0 * ui_scale));
                    });

                let btn_alpha = (t * 2.0 - 1.0).clamp(0.0, 1.0);

                if btn_alpha > 0.0 {
                    let menu_count: usize = 3;

                    if engine_ctx
                        .input
                        .is_action_just_pressed(JourneyAction::MoveUp)
                    {
                        self.menu_index = if self.menu_index == 0 {
                            menu_count - 1
                        } else {
                            self.menu_index - 1
                        };
                        engine_ctx.pending_ui_audio.push(UiAudioEvent::Hover);
                    }
                    if engine_ctx
                        .input
                        .is_action_just_pressed(JourneyAction::MoveDown)
                    {
                        self.menu_index = (self.menu_index + 1) % menu_count;
                        engine_ctx.pending_ui_audio.push(UiAudioEvent::Hover);
                    }
                    if self.menu_index >= menu_count {
                        self.menu_index = 0;
                    }
                    let confirmed = engine_ctx.input.is_action_just_pressed(JourneyAction::Jump);

                    egui::Area::new(egui::Id::new("start_buttons"))
                        .anchor(
                            egui::Align2::CENTER_CENTER,
                            [-letterbox_w / 2.0 + (200.0 * ui_scale), 0.0],
                        )
                        .show(ctx, |ui| {
                            ui.vertical(|ui| {
                                let btn_w = 280.0 * ui_scale;
                                let btn_h = 48.0 * ui_scale;
                                let spacing = 10.0 * ui_scale;

                                let menu_btn = |label: &str, focused: bool| {
                                    journey_ui::menu_button(label, focused, ui_scale)
                                };

                                let mut idx = 0usize;

                                let r = ui
                                    .add_sized(
                                        [btn_w, btn_h],
                                        menu_btn("Start Game", self.menu_index == idx),
                                    )
                                    .with_ui_sound(&mut engine_ctx.pending_ui_audio);
                                if r.clicked() || (self.menu_index == idx && confirmed) {
                                    self.state = GameState::InGame;
                                }
                                idx += 1;
                                ui.add_space(spacing);

                                let r = ui
                                    .add_sized(
                                        [btn_w, btn_h],
                                        menu_btn("Benchmark", self.menu_index == idx),
                                    )
                                    .with_ui_sound(&mut engine_ctx.pending_ui_audio);
                                if r.clicked() || (self.menu_index == idx && confirmed) {
                                    self.state = GameState::Benchmark;
                                }
                                idx += 1;
                                ui.add_space(spacing);

                                #[cfg(target_arch = "wasm32")]
                                {
                                    let r = ui
                                        .add_sized(
                                            [btn_w, btn_h],
                                            menu_btn("Synthesizer", self.menu_index == idx),
                                        )
                                        .with_ui_sound(&mut engine_ctx.pending_ui_audio);
                                    if r.clicked() || (self.menu_index == idx && confirmed) {
                                        open_resonance_panel();
                                    }
                                }

                                #[cfg(not(target_arch = "wasm32"))]
                                {
                                    let r = ui
                                        .add_sized(
                                            [btn_w, btn_h],
                                            menu_btn("Exit Journey", self.menu_index == idx),
                                        )
                                        .with_ui_sound(&mut engine_ctx.pending_ui_audio);
                                    if r.clicked() || (self.menu_index == idx && confirmed) {
                                        engine_ctx.request_exit = true;
                                    }
                                    let _ = idx;
                                }
                            });
                        });
                }
            });
    }
}
