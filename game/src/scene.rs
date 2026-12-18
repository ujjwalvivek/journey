/**-------------------------------------------------------------------------------------
 *!  The camera's tuning and the workshop's debug overlays.
 *?  Set from the tuning panel (workshop.rs).
 *-------------------------------------------------------------------------------------**/
#[derive(Debug, Clone, Copy)]
pub struct CameraTuning {
    pub lookahead_x: f32,
    pub dead_zone_x: f32,
    pub dead_zone_y: f32,
    pub vertical_bias: f32,
    pub catchup_speed: f32,
}

impl Default for CameraTuning {
    fn default() -> Self {
        Self {
            lookahead_x: 69.0,
            dead_zone_x: 64.0,
            dead_zone_y: 96.0,
            vertical_bias: 18.0,
            catchup_speed: 8.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GameScene {
    pub show_collision_box: bool,
    pub show_combat: bool,
    pub show_dead_zone: bool,
    pub camera: CameraTuning,
}

impl Default for GameScene {
    fn default() -> Self {
        Self {
            show_collision_box: false,
            show_combat: false,
            show_dead_zone: false,
            camera: CameraTuning::default(),
        }
    }
}
