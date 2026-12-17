/**--------------------------------------------------------------------------------
 *!  The stats panel and the spawn button, drawn with egui.
 *--------------------------------------------------------------------------------**/
use crate::Action;
use crate::particles::{LARGE_SPAWN_BATCH, MAX_PARTICLES, PhysicsMode, SPAWN_BATCH, Stress};
use engine::{BloomSettings, Context, egui, ui as journey_ui};

impl Stress {
    pub fn ui(&mut self, egui_ctx: &egui::Context, ctx: &mut Context<Action>) {
        ctx.override_bloom(BloomSettings {
            enabled: true,
            threshold: 0.58,
            intensity: 0.28,
            radius: 2.0,
        });
        Self::paint_menu_grid(egui_ctx);
        self.show_stats_panel(egui_ctx, ctx);
        self.show_spawn_button(egui_ctx);
    }

    pub(crate) fn paint_menu_grid(egui_ctx: &egui::Context) {
        let t = journey_ui::theme();
        let rect = egui_ctx.viewport_rect();
        let painter = egui_ctx.layer_painter(egui::LayerId::new(
            egui::Order::Background,
            egui::Id::new("benchmark_grid"),
        ));

        let top = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), 36.0));
        painter.rect_filled(top, 0.0, t.bg_deep);
        painter.line_segment(
            [top.left_bottom(), top.right_bottom()],
            egui::Stroke::new(1.0_f32, t.stroke_soft),
        );

        let step = 64.0;
        let mut x = rect.left();
        while x <= rect.right() {
            painter.line_segment(
                [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
                egui::Stroke::new(
                    1.0_f32,
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 8),
                ),
            );
            x += step;
        }

        let mut y = rect.top();
        while y <= rect.bottom() {
            painter.line_segment(
                [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
                egui::Stroke::new(
                    1.0_f32,
                    egui::Color32::from_rgba_unmultiplied(255, 255, 255, 7),
                ),
            );
            y += step;
        }
    }

    pub(crate) fn show_stats_panel(&mut self, egui_ctx: &egui::Context, ctx: &mut Context<Action>) {
        let stats = ctx.perf();
        let t = journey_ui::theme();
        let status = if stats.avg_frame_time_ms <= 16.67 && !stats.hit_fixed_step_cap {
            "PASS 60"
        } else {
            "BELOW 60"
        };
        let load = self.particles.len() as f32 / MAX_PARTICLES as f32 * 100.0;

        egui::Area::new(egui::Id::new("benchmark_panel"))
            .anchor(egui::Align2::LEFT_TOP, [12.0, 12.0])
            .show(egui_ctx, |ui| {
                journey_ui::panel_frame().show(ui, |ui| {
                    ui.set_min_width(260.0);
                    ui.label(journey_ui::title("BENCHMARK", 18.0));
                    ui.label(
                        egui::RichText::new(format!("FPS: {:.0}", self.stable_fps))
                            .font(egui::FontId::new(13.0, egui::FontFamily::Monospace))
                            .color(t.accent),
                    );
                    journey_ui::divider(ui);
                    journey_ui::key_value(
                        ui,
                        "Particles",
                        format!("{}", self.particles.len()),
                        1.0,
                    );
                    journey_ui::key_value(ui, "Load", format!("{load:.1}%"), 1.0);
                    journey_ui::key_value(ui, "Walls", format!("{}", self.wall_hits), 1.0);
                    journey_ui::key_value(
                        ui,
                        "Physics",
                        if self.physics_enabled { "On" } else { "Off" },
                        1.0,
                    );
                    if self.physics_enabled {
                        journey_ui::key_value(ui, "Mode", self.physics_mode_label(), 1.0);
                        journey_ui::key_value(
                            ui,
                            "Checks",
                            format!("{}", self.physics_checks),
                            1.0,
                        );
                        journey_ui::key_value(ui, "Hits", format!("{}", self.physics_hits), 1.0);
                    }
                    journey_ui::key_value(ui, "Queued", format!("{}", self.pending_spawn), 1.0);
                    journey_ui::key_value(ui, "Spawned", format!("{}", self.total_spawned), 1.0);
                    journey_ui::key_value(ui, "Status", status, 1.0);
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("PARTICLES")
                            .font(egui::FontId::new(10.0, egui::FontFamily::Monospace))
                            .color(t.muted),
                    );
                    ui.horizontal(|ui| {
                        if ui.button(format!("-{LARGE_SPAWN_BATCH}")).clicked() {
                            self.remove_particles(LARGE_SPAWN_BATCH);
                        }
                        if ui.button(format!("-{SPAWN_BATCH}")).clicked() {
                            self.remove_particles(SPAWN_BATCH);
                        }
                        if ui
                            .add_enabled(
                                !self.is_full(),
                                egui::Button::new(format!("+{SPAWN_BATCH}")),
                            )
                            .clicked()
                        {
                            self.queue_spawn(SPAWN_BATCH);
                        }
                        if ui
                            .add_enabled(
                                !self.is_full(),
                                egui::Button::new(format!("+{LARGE_SPAWN_BATCH}")),
                            )
                            .clicked()
                        {
                            self.queue_spawn(LARGE_SPAWN_BATCH);
                        }
                        if ui.button("Clear").clicked() {
                            self.clear();
                        }
                    });
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("PHYSICS")
                            .font(egui::FontId::new(10.0, egui::FontFamily::Monospace))
                            .color(t.muted),
                    );
                    ui.horizontal(|ui| {
                        if ui.selectable_label(self.physics_enabled, "On").clicked() {
                            self.physics_enabled = true;
                        }
                        if ui.selectable_label(!self.physics_enabled, "Off").clicked() {
                            self.physics_enabled = false;
                        }
                    });
                    if self.physics_enabled {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(self.physics_mode == PhysicsMode::Aabb, "AABB")
                                .clicked()
                            {
                                self.physics_mode = PhysicsMode::Aabb;
                            }
                            if ui
                                .selectable_label(self.physics_mode == PhysicsMode::Fast, "Fast")
                                .clicked()
                            {
                                self.physics_mode = PhysicsMode::Fast;
                            }
                        });
                    }

                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(format!("SPACE +{SPAWN_BATCH}  ESC BACK"))
                            .font(egui::FontId::new(10.0, egui::FontFamily::Monospace))
                            .color(t.muted),
                    );
                });
            });
    }

    pub(crate) fn show_spawn_button(&mut self, egui_ctx: &egui::Context) {
        egui::Area::new(egui::Id::new("benchmark_spawn_button"))
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(egui_ctx, |ui| {
                let button = egui::Button::new(
                    egui::RichText::new(format!("+{SPAWN_BATCH}"))
                        .font(egui::FontId::new(18.0, egui::FontFamily::Monospace)),
                );
                if ui
                    .add_enabled(!self.is_full(), button.min_size(egui::vec2(104.0, 44.0)))
                    .clicked()
                {
                    self.queue_spawn(SPAWN_BATCH);
                }
            });
    }
}
