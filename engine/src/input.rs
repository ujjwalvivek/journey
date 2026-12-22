/**----------------------------------------------------------------------
 *!  Action-based input handling for keyboard, mouse, and gamepad.
 *----------------------------------------------------------------------**/
#[cfg(not(target_arch = "wasm32"))]
use gilrs::{Axis, Button, Gilrs};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

//? Stick travel below this counts as centred: worn sticks rest a little off zero.
const STICK_DEAD_ZONE: f32 = 0.25;
//? Where a trigger read as an axis (-1 to 1) counts as pulled: a little under halfway.
#[cfg(not(target_arch = "wasm32"))]
const TRIGGER_AXIS: f32 = -0.2;

//? Radial dead zone, rescaled so movement starts smoothly past its edge.
fn dead_zone(stick: glam::Vec2) -> [f32; 2] {
    let len = stick.length();
    if len < STICK_DEAD_ZONE {
        [0.0, 0.0]
    } else {
        let scaled = stick / len * ((len - STICK_DEAD_ZONE) / (1.0 - STICK_DEAD_ZONE)).min(1.0);
        [scaled.x, scaled.y]
    }
}

//? The left stick from the browser's first two axes. Down is positive there, as it is for
//? the engine, so nothing is turned round; gilrs has up positive and is.
#[cfg(any(test, target_arch = "wasm32"))]
fn web_stick(x: f32, y: f32) -> glam::Vec2 {
    glam::Vec2::new(x, y)
}

//? Firefox on Linux swaps X and Y for Xbox pads on the xpad and microsoft drivers, but
//? not for xone (Xbox adapters and wired GIP pads), which also send X as BTN_NORTH and
//? Y as BTN_WEST. Compensate there so the standard mapping lands on the same buttons.
//? The browser half of the guess: it can't change while the page is open.
#[cfg(target_arch = "wasm32")]
fn web_firefox_on_linux() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let Ok(ua) = web_sys::Window::navigator(&window).user_agent() else {
        return false;
    };
    ua.contains("Gecko/") && ua.contains("Linux") && !ua.contains("Android")
}

//? The pad half of the guess: an Xbox pad, by its vendor id or its name.
#[cfg(target_arch = "wasm32")]
fn web_xbox_pad(pad: &web_sys::Gamepad) -> bool {
    let id = web_sys::Gamepad::id(pad).to_ascii_lowercase();
    id.starts_with("045e-") || id.contains("xbox") || id.contains("microsoft")
}

//? What the browser backend learned about the pad in a slot when it first saw it.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone, Copy, PartialEq)]
enum WebPad {
    Standard { xy_swapped: bool },
    //* No "standard" mapping, so its button numbers mean nothing portable. Logged once.
    Unmapped,
}

//? Linux's Xbox drivers (xpad, xone) send X under the code the kernel calls north and Y
//? under west, and gilrs takes those names at their word unless it has a mapping of its
//? own for the pad. Sony and Nintendo drivers use the codes as named.
#[cfg(not(target_arch = "wasm32"))]
fn x_and_y_swapped(pad: &gilrs::Gamepad<'_>) -> bool {
    const MICROSOFT: u16 = 0x045e;
    let name = pad.os_name().to_ascii_lowercase();
    cfg!(target_os = "linux")
        && pad.mapping_source() == gilrs::MappingSource::Driver
        && (pad.vendor_id() == Some(MICROSOFT) || name.contains("xbox") || name.contains("x-box"))
}

use std::collections::HashMap;
use std::fmt::Debug;
use winit::event::{ElementState, KeyEvent, MouseButton};
use winit::keyboard::{KeyCode, PhysicalKey};

//? Trait for game-defined action enums.
pub trait GameAction: Copy + Eq + Debug + 'static {
    //* Total number of action variants.
    fn count() -> usize;

    //* Unique index for this action variant (0-based, must be < `count()`).
    fn index(&self) -> usize;

    //* Reconstruct an action from its index. Returns `None` for out-of-range indices.
    fn from_index(index: usize) -> Option<Self>;

    fn move_negative_x() -> Option<Self> {
        None
    }

    fn move_positive_x() -> Option<Self> {
        None
    }

    fn move_negative_y() -> Option<Self> {
        None
    }

    fn move_positive_y() -> Option<Self> {
        None
    }
}

//? Gamepad buttons that can be bound to game actions via `InputMap::bind_button()`.
//? The names follow the standard layout (gilrs natively, Web Gamepad API in the browser).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GamepadButton {
    South,
    East,
    North,
    West,
    LeftTrigger,
    LeftTrigger2,
    RightTrigger,
    RightTrigger2,
    Select,
    Start,
    Mode,
    LeftThumb,
    RightThumb,
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
}

//? Number of `GamepadButton` variants (raw state array size).
const GAMEPAD_BUTTON_COUNT: usize = 17;

impl GamepadButton {
    const ALL: [GamepadButton; GAMEPAD_BUTTON_COUNT] = [
        GamepadButton::South,
        GamepadButton::East,
        GamepadButton::North,
        GamepadButton::West,
        GamepadButton::LeftTrigger,
        GamepadButton::LeftTrigger2,
        GamepadButton::RightTrigger,
        GamepadButton::RightTrigger2,
        GamepadButton::Select,
        GamepadButton::Start,
        GamepadButton::Mode,
        GamepadButton::LeftThumb,
        GamepadButton::RightThumb,
        GamepadButton::DPadUp,
        GamepadButton::DPadDown,
        GamepadButton::DPadLeft,
        GamepadButton::DPadRight,
    ];

    //? Slot in the raw state array: declaration order, the same way `Key` indexes.
    //? `ALL` must list the variants in that order (a test checks it).
    fn index(self) -> usize {
        self as usize
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn native(self) -> Button {
        match self {
            GamepadButton::South => Button::South,
            GamepadButton::East => Button::East,
            GamepadButton::North => Button::North,
            GamepadButton::West => Button::West,
            GamepadButton::LeftTrigger => Button::LeftTrigger,
            GamepadButton::LeftTrigger2 => Button::LeftTrigger2,
            GamepadButton::RightTrigger => Button::RightTrigger,
            GamepadButton::RightTrigger2 => Button::RightTrigger2,
            GamepadButton::Select => Button::Select,
            GamepadButton::Start => Button::Start,
            GamepadButton::Mode => Button::Mode,
            GamepadButton::LeftThumb => Button::LeftThumb,
            GamepadButton::RightThumb => Button::RightThumb,
            GamepadButton::DPadUp => Button::DPadUp,
            GamepadButton::DPadDown => Button::DPadDown,
            GamepadButton::DPadLeft => Button::DPadLeft,
            GamepadButton::DPadRight => Button::DPadRight,
        }
    }

    //? Indices from the W3C "standard" gamepad mapping.
    #[cfg(target_arch = "wasm32")]
    fn web_index(self) -> usize {
        match self {
            GamepadButton::South => 0,
            GamepadButton::East => 1,
            GamepadButton::West => 2,
            GamepadButton::North => 3,
            GamepadButton::LeftTrigger => 4,
            GamepadButton::RightTrigger => 5,
            GamepadButton::LeftTrigger2 => 6,
            GamepadButton::RightTrigger2 => 7,
            GamepadButton::Select => 8,
            GamepadButton::Start => 9,
            GamepadButton::LeftThumb => 10,
            GamepadButton::RightThumb => 11,
            GamepadButton::DPadUp => 12,
            GamepadButton::DPadDown => 13,
            GamepadButton::DPadLeft => 14,
            GamepadButton::DPadRight => 15,
            GamepadButton::Mode => 16,
        }
    }
}

//? Mouse buttons that can be bound to game actions via `InputMap::bind_mouse()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseBinding {
    Left,
    Right,
    Middle,
}

//? Number of `Key` variants (raw key state array size).
const KEY_COUNT: usize = 18;

//? Keyboard key enumeration (hardware-specific).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    W,
    A,
    S,
    D,
    Space,
    Shift,
    Alt,
    Up,
    Down,
    Left,
    Right,
    F12,
    Escape,
    Enter,
    F1,
    Tab,
    Q,
    E,
}

impl Key {
    fn from_keycode(code: KeyCode) -> Option<Self> {
        match code {
            KeyCode::KeyW => Some(Key::W),
            KeyCode::KeyA => Some(Key::A),
            KeyCode::KeyS => Some(Key::S),
            KeyCode::KeyD => Some(Key::D),
            KeyCode::Space => Some(Key::Space),
            KeyCode::ShiftLeft => Some(Key::Shift),
            KeyCode::AltLeft => Some(Key::Alt),
            KeyCode::ArrowUp => Some(Key::Up),
            KeyCode::ArrowDown => Some(Key::Down),
            KeyCode::ArrowLeft => Some(Key::Left),
            KeyCode::ArrowRight => Some(Key::Right),
            KeyCode::F12 => Some(Key::F12),
            KeyCode::Escape => Some(Key::Escape),
            KeyCode::Enter | KeyCode::NumpadEnter => Some(Key::Enter),
            KeyCode::F1 => Some(Key::F1),
            KeyCode::Tab => Some(Key::Tab),
            KeyCode::KeyQ => Some(Key::Q),
            KeyCode::KeyE => Some(Key::E),
            _ => None,
        }
    }
}

//? Input mapping between hardware inputs and game actions.
pub struct InputMap<A: GameAction> {
    keyboard_map: HashMap<Key, A>,
    mouse_map: HashMap<MouseBinding, A>,
    gamepad_map: HashMap<GamepadButton, A>,
}

impl<A: GameAction> InputMap<A> {
    pub fn new() -> Self {
        Self {
            keyboard_map: HashMap::new(),
            mouse_map: HashMap::new(),
            gamepad_map: HashMap::new(),
        }
    }

    pub fn bind_key(&mut self, key: Key, action: A) {
        self.keyboard_map.insert(key, action);
    }

    pub fn bind_mouse(&mut self, button: MouseBinding, action: A) {
        self.mouse_map.insert(button, action);
    }

    pub fn bind_button(&mut self, button: GamepadButton, action: A) {
        self.gamepad_map.insert(button, action);
    }
}

impl<A: GameAction> Default for InputMap<A> {
    fn default() -> Self {
        Self::new()
    }
}

//? Input buffer entry: (action, time_pressed).
#[derive(Debug, Clone, Copy)]
struct BufferedInput<A: GameAction> {
    action: A,
    time_pressed: f32,
}

//? A frame of gamepad state, in portable button names, before action bindings.
#[derive(Debug, Clone, Copy, Default)]
struct GamepadReading {
    buttons: [bool; GAMEPAD_BUTTON_COUNT],
    stick: glam::Vec2,
}

impl GamepadReading {
    fn pressed(&self, button: GamepadButton) -> bool {
        self.buttons[button.index()]
    }

    //? X and Y trade places: the one fix-up every backend's guess (or the override) asks for.
    fn swap_x_and_y(&mut self) {
        self.buttons
            .swap(GamepadButton::North.index(), GamepadButton::West.index());
    }

    //? Fold one pad into the frame: a button held on any pad counts, the stick pushed
    //? furthest wins.
    fn merge(&mut self, pad: &GamepadReading) {
        for (held, &down) in self.buttons.iter_mut().zip(&pad.buttons) {
            *held |= down;
        }
        if pad.stick.length() > self.stick.length() {
            self.stick = pad.stick;
        }
    }
}

//? Input state tracking keyboard, mouse, and gamepad.
pub struct InputState<A: GameAction> {
    keys: [bool; KEY_COUNT],
    keys_prev: [bool; KEY_COUNT],
    actions: Vec<bool>,
    actions_prev: Vec<bool>,
    mouse_buttons: [bool; 3],
    gamepad_axes: [f32; 2],
    //* Actions held by bound gamepad buttons this frame (one per action, not per button).
    gamepad_actions: Vec<bool>,
    //* Every pad merged into portable button names, this frame and last.
    gamepad: GamepadReading,
    gamepad_prev: GamepadReading,
    input_map: InputMap<A>,

    #[cfg(not(target_arch = "wasm32"))]
    gilrs: Option<Gilrs>,
    //? `None` lets each backend guess the X/Y swap per pad, `Some` forces it for every pad.
    gamepad_xy_swap: Option<bool>,
    //? Browser only: per pad slot, what it was found to be when first seen.
    #[cfg(target_arch = "wasm32")]
    web_pads: Vec<Option<WebPad>>,
    #[cfg(target_arch = "wasm32")]
    web_firefox_on_linux: bool,
    input_buffer: Vec<BufferedInput<A>>,
    current_time: f32,
    //* Actions held by code rather than a device (scripted play, tests, demos).
    virtual_actions: Vec<bool>,
    //* Raw keys held by code, and their state last frame.
    virtual_keys: [bool; KEY_COUNT],
    virtual_keys_prev: [bool; KEY_COUNT],
    mouse_buttons_prev: [bool; 3],
    //* Cursor in window pixels, and in game-screen pixels (inside the letterbox) once mapped.
    cursor_window: Option<(f32, f32)>,
    cursor_screen: Option<glam::Vec2>,
    cursor_moved: bool,
}

impl<A: GameAction> InputState<A> {
    pub fn new() -> Self {
        let action_count = A::count();
        Self {
            keys: [false; KEY_COUNT],
            keys_prev: [false; KEY_COUNT],
            actions: vec![false; action_count],
            actions_prev: vec![false; action_count],
            mouse_buttons: [false; 3],
            gamepad_axes: [0.0; 2],
            gamepad_actions: vec![false; action_count],
            gamepad: GamepadReading::default(),
            gamepad_prev: GamepadReading::default(),
            input_map: InputMap::new(),

            #[cfg(not(target_arch = "wasm32"))]
            gilrs: match Gilrs::new() {
                Ok(g) => Some(g),
                Err(e) => {
                    log::warn!("Failed to initialize gamepad support: {e}");
                    None
                }
            },
            gamepad_xy_swap: None,
            #[cfg(target_arch = "wasm32")]
            web_pads: Vec::new(),
            #[cfg(target_arch = "wasm32")]
            web_firefox_on_linux: web_firefox_on_linux(),
            input_buffer: Vec::with_capacity(8),
            current_time: 0.0,
            virtual_actions: vec![false; action_count],
            virtual_keys: [false; KEY_COUNT],
            virtual_keys_prev: [false; KEY_COUNT],
            mouse_buttons_prev: [false; 3],
            cursor_window: None,
            cursor_screen: None,
            cursor_moved: false,
        }
    }

    //? Is a gamepad button held on any pad, bound to an action or not?
    pub fn is_button_pressed(&self, button: GamepadButton) -> bool {
        self.gamepad.pressed(button)
    }

    //? Was a gamepad button pressed this frame (rising edge), bound to an action or not?
    pub fn is_button_just_pressed(&self, button: GamepadButton) -> bool {
        self.gamepad.pressed(button) && !self.gamepad_prev.pressed(button)
    }

    //? Force the gamepad X/Y swap on or off for every pad. `None` uses the engine's guess.
    pub fn set_gamepad_xy_swap(&mut self, swap: Option<bool>) {
        self.gamepad_xy_swap = swap;
    }

    //? Hold or release an action from code. It merges with real input from the next frame,
    //? the same way a held gamepad button does.
    pub fn set_virtual_action(&mut self, action: A, pressed: bool) {
        self.virtual_actions[action.index()] = pressed;
    }

    //? Hold or release a raw key from code (scripted play), alongside real key events.
    pub fn set_virtual_key(&mut self, key: Key, pressed: bool) {
        self.virtual_keys[key as usize] = pressed;
    }

    pub fn is_action_pressed(&self, action: A) -> bool {
        self.actions[action.index()]
    }

    pub fn is_action_just_pressed(&self, action: A) -> bool {
        let idx = action.index();
        self.actions[idx] && !self.actions_prev[idx]
    }

    pub fn was_action_pressed_buffered(&self, action: A, buffer_window: f32) -> bool {
        if self.is_action_just_pressed(action) {
            return true;
        }

        for buffered in &self.input_buffer {
            if buffered.action == action {
                let elapsed = self.current_time - buffered.time_pressed;
                if elapsed <= buffer_window {
                    return true;
                }
            }
        }

        false
    }

    //? Check if a raw key is pressed (for non-action keys like Escape).
    #[allow(dead_code)]
    pub fn is_key_pressed(&self, key: Key) -> bool {
        self.keys[key as usize] || self.virtual_keys[key as usize]
    }

    //? Check if a raw key was just pressed this frame.
    #[allow(dead_code)]
    pub fn is_key_just_pressed(&self, key: Key) -> bool {
        let idx = key as usize;
        (self.keys[idx] && !self.keys_prev[idx])
            || (self.virtual_keys[idx] && !self.virtual_keys_prev[idx])
    }

    //? The cursor in game-screen pixels (the internal resolution), if it is over the game.
    pub fn cursor(&self) -> Option<glam::Vec2> {
        self.cursor_screen
    }

    //? True on frames when the cursor moved (so a resting mouse doesn't steal keyboard focus).
    pub fn cursor_moved(&self) -> bool {
        self.cursor_moved
    }

    pub fn is_mouse_just_pressed(&self, button: MouseBinding) -> bool {
        let i = match button {
            MouseBinding::Left => 0,
            MouseBinding::Right => 1,
            MouseBinding::Middle => 2,
        };
        self.mouse_buttons[i] && !self.mouse_buttons_prev[i]
    }

    pub(crate) fn handle_cursor(&mut self, x: f32, y: f32) {
        self.cursor_window = Some((x, y));
        self.cursor_moved = true;
    }

    //? Map the window cursor into the letterboxed game viewport (called by the runtime).
    pub(crate) fn map_cursor(&mut self, viewport: [f32; 4], internal: (u32, u32)) {
        let [vx, vy, vw, vh] = viewport;
        self.cursor_screen = self.cursor_window.and_then(|(x, y)| {
            let u = (x - vx) / vw;
            let v = (y - vy) / vh;
            ((0.0..1.0).contains(&u) && (0.0..1.0).contains(&v))
                .then(|| glam::Vec2::new(u * internal.0 as f32, v * internal.1 as f32))
        });
    }

    pub fn is_mouse_pressed(&self, button: MouseButton) -> bool {
        match button {
            MouseButton::Left => self.mouse_buttons[0],
            MouseButton::Right => self.mouse_buttons[1],
            MouseButton::Middle => self.mouse_buttons[2],
            _ => false,
        }
    }

    //? Get horizontal movement axis (-1.0 to 1.0).
    pub fn get_move_x(&self) -> f32 {
        let mut value = 0.0;

        if let Some(left) = A::move_negative_x()
            && self.is_action_pressed(left)
        {
            value -= 1.0;
        }
        if let Some(right) = A::move_positive_x()
            && self.is_action_pressed(right)
        {
            value += 1.0;
        }

        if self.gamepad_axes[0] != 0.0 {
            value = self.gamepad_axes[0];
        }

        value
    }

    //? Get vertical movement axis (-1.0 to 1.0).
    pub fn get_move_y(&self) -> f32 {
        let mut value = 0.0;

        if let Some(up) = A::move_negative_y()
            && self.is_action_pressed(up)
        {
            value -= 1.0;
        }
        if let Some(down) = A::move_positive_y()
            && self.is_action_pressed(down)
        {
            value += 1.0;
        }

        if self.gamepad_axes[1] != 0.0 {
            value = self.gamepad_axes[1];
        }

        value
    }

    pub fn any_keyboard_or_mouse(&self) -> bool {
        self.keys.iter().any(|&k| k) || self.mouse_buttons.iter().any(|&b| b)
    }

    pub fn any_gamepad(&self) -> bool {
        self.gamepad_axes.iter().any(|&a| a != 0.0) || self.gamepad_actions.iter().any(|&b| b)
    }

    //? Read each connected pad in portable button names, with the backend's guess at
    //? whether its X and Y are swapped. The caller applies the swap and merges the pads.
    #[cfg(not(target_arch = "wasm32"))]
    fn read_pads(&mut self, mut each: impl FnMut(GamepadReading, bool)) {
        let Some(gilrs) = self.gilrs.as_mut() else {
            return;
        };
        //? Drain events so gilrs updates its state, then read that state directly:
        //? events alone miss analog triggers (they only send value changes) and can
        //? leave a stick reading stuck above zero.
        while gilrs.next_event().is_some() {}
        for (_, pad) in gilrs.gamepads() {
            if !pad.is_connected() {
                continue;
            }
            let mut reading = GamepadReading::default();
            let down = |b: Button| {
                //? Some drivers (xone, for Xbox pads) have no trigger buttons at all:
                //? the triggers are axes, resting at -1 and reaching 1.
                let trigger = match b {
                    Button::LeftTrigger2 => Some(Axis::LeftZ),
                    Button::RightTrigger2 => Some(Axis::RightZ),
                    _ => None,
                };
                if let Some(axis) = trigger
                    && pad.button_code(b).is_none()
                {
                    return pad
                        .axis_data(axis)
                        .is_some_and(|d| d.value() > TRIGGER_AXIS);
                }
                pad.is_pressed(b) || pad.button_data(b).is_some_and(|d| d.value() > 0.5)
            };
            for button in GamepadButton::ALL {
                if down(button.native()) {
                    reading.buttons[button.index()] = true;
                }
            }
            reading.stick =
                glam::Vec2::new(pad.value(Axis::LeftStickX), -pad.value(Axis::LeftStickY));
            each(reading, x_and_y_swapped(&pad));
        }
    }

    //? Read each connected pad in portable button names, with the backend's guess at
    //? whether its X and Y are swapped. The caller applies the swap and merges the pads.
    #[cfg(target_arch = "wasm32")]
    fn read_pads(&mut self, mut each: impl FnMut(GamepadReading, bool)) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Ok(pads) = web_sys::Window::navigator(&window).get_gamepads() else {
            return;
        };
        let slots = pads.length() as usize;
        //* Slots the browser no longer lists forget their pads too.
        self.web_pads.resize(slots, None);
        for index in 0..slots {
            let value = pads.get(index as u32);
            let pad = value
                .dyn_ref::<web_sys::Gamepad>()
                .filter(|pad| web_sys::Gamepad::connected(pad));
            let Some(pad) = pad else {
                //* An empty slot forgets its pad, so the next one in it is looked at afresh.
                self.web_pads[index] = None;
                continue;
            };
            let standard = web_sys::Gamepad::mapping(pad) == web_sys::GamepadMappingType::Standard;
            //* A pad that reports the standard mapping only later is looked at again.
            if standard && self.web_pads[index] == Some(WebPad::Unmapped) {
                self.web_pads[index] = None;
            }
            let known = *self.web_pads[index].get_or_insert_with(|| {
                if standard {
                    WebPad::Standard {
                        xy_swapped: self.web_firefox_on_linux && web_xbox_pad(pad),
                    }
                } else {
                    log::warn!(
                        "Gamepad \"{}\" has no standard mapping in this browser, so it is ignored",
                        web_sys::Gamepad::id(pad)
                    );
                    WebPad::Unmapped
                }
            });
            let WebPad::Standard { xy_swapped } = known else {
                continue;
            };
            let mut reading = GamepadReading::default();
            let buttons = web_sys::Gamepad::buttons(pad);
            let down = |button: GamepadButton| {
                let value = buttons.get(button.web_index() as u32);
                let Some(state) = value.dyn_ref::<web_sys::GamepadButton>() else {
                    return false;
                };
                web_sys::GamepadButton::pressed(state) || web_sys::GamepadButton::value(state) > 0.5
            };
            for button in GamepadButton::ALL {
                if down(button) {
                    reading.buttons[button.index()] = true;
                }
            }
            let axes = web_sys::Gamepad::axes(pad);
            let axis = |i: u32| axes.get(i).as_f64().unwrap_or(0.0) as f32;
            reading.stick = web_stick(axis(0), axis(1));
            each(reading, xy_swapped);
        }
    }

    //? Called at the start of each frame. Saves previous state, rebuilds
    //? actions from raw keyboard/mouse/gamepad, and polls gamepad events.
    //? Also buffers new pressed actions and cleans up old buffer entries.
    pub fn begin_frame(&mut self, delta_time: f32) {
        self.actions_prev.clone_from(&self.actions);
        self.current_time += delta_time;

        //? Rebuild action state from raw keyboard state
        self.actions.fill(false);
        for (&key, &action) in &self.input_map.keyboard_map {
            if self.keys[key as usize] {
                self.actions[action.index()] = true;
            }
        }

        //? Apply mouse button bindings from map
        for (&binding, &action) in &self.input_map.mouse_map {
            let idx = match binding {
                MouseBinding::Left => 0,
                MouseBinding::Right => 1,
                MouseBinding::Middle => 2,
            };
            if self.mouse_buttons[idx] {
                self.actions[action.index()] = true;
            }
        }

        //? Poll the pads, swap X and Y where the override (or else the backend's guess)
        //? says to, merge them, then apply the buttons bound to actions.
        let force_swap = self.gamepad_xy_swap;
        let mut reading = GamepadReading::default();
        self.read_pads(|mut pad, guessed_swap| {
            if force_swap.unwrap_or(guessed_swap) {
                pad.swap_x_and_y();
            }
            reading.merge(&pad);
        });
        self.gamepad = reading;
        self.gamepad_actions.fill(false);
        for (&button, &action) in &self.input_map.gamepad_map {
            if reading.pressed(button) {
                self.gamepad_actions[action.index()] = true;
            }
        }
        self.gamepad_axes = dead_zone(reading.stick);

        //? Merge persistent gamepad button state into actions
        for (action, &held) in self.actions.iter_mut().zip(&self.gamepad_actions) {
            *action |= held;
        }

        //? Merge actions held from code
        for (action, &held) in self.actions.iter_mut().zip(&self.virtual_actions) {
            *action |= held;
        }

        //? Buffer freshly pressed actions (for input buffering)
        let action_count = A::count();
        for i in 0..action_count {
            if self.actions[i]
                && !self.actions_prev[i]
                && let Some(action) = A::from_index(i)
            {
                self.input_buffer.push(BufferedInput {
                    action,
                    time_pressed: self.current_time,
                });
            }
        }

        //? Clean up old buffer entries (older than 1 second)
        self.input_buffer
            .retain(|buffered| self.current_time - buffered.time_pressed < 1.0);
    }

    pub fn end_frame(&mut self) {
        self.keys_prev = self.keys;
        self.virtual_keys_prev = self.virtual_keys;
        self.mouse_buttons_prev = self.mouse_buttons;
        self.cursor_moved = false;
        self.gamepad_prev = self.gamepad;
    }

    //? Handle winit keyboard events (updates raw key state only).
    pub(crate) fn handle_key_event(&mut self, event: &KeyEvent) {
        let pressed = event.state == ElementState::Pressed;

        if let PhysicalKey::Code(keycode) = event.physical_key
            && let Some(key) = Key::from_keycode(keycode)
        {
            self.keys[key as usize] = pressed;
        }
    }

    //? Handle mouse button events (updates raw mouse state only).
    pub(crate) fn handle_mouse_button(&mut self, button: MouseButton, pressed: bool) {
        match button {
            MouseButton::Left => self.mouse_buttons[0] = pressed,
            MouseButton::Right => self.mouse_buttons[1] = pressed,
            MouseButton::Middle => self.mouse_buttons[2] = pressed,
            _ => {}
        }
    }

    pub fn input_map_mut(&mut self) -> &mut InputMap<A> {
        &mut self.input_map
    }
}

impl<A: GameAction> Default for InputState<A> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gamepad_buttons_all_in_index_order() {
        assert_eq!(GamepadButton::ALL.len(), GAMEPAD_BUTTON_COUNT);
        for (i, button) in GamepadButton::ALL.iter().enumerate() {
            assert_eq!(button.index(), i, "{button:?} is out of order in ALL");
        }
    }

    //* The W3C standard mapping: axis 1 is -1 with the stick pushed up.
    #[test]
    fn the_browsers_stick_up_is_up() {
        assert!(dead_zone(web_stick(0.0, -1.0))[1] < 0.0);
        assert!(dead_zone(web_stick(0.0, 1.0))[1] > 0.0);
        assert!(dead_zone(web_stick(1.0, 0.0))[0] > 0.0);
    }

    #[test]
    fn swap_trades_north_and_west_only() {
        let mut pad = GamepadReading::default();
        pad.buttons[GamepadButton::North.index()] = true;
        pad.buttons[GamepadButton::South.index()] = true;
        pad.swap_x_and_y();
        assert!(pad.pressed(GamepadButton::West));
        assert!(!pad.pressed(GamepadButton::North));
        assert!(pad.pressed(GamepadButton::South));
    }

    #[test]
    fn merge_holds_any_button_and_the_furthest_stick() {
        let mut frame = GamepadReading::default();
        let mut a = GamepadReading::default();
        a.buttons[GamepadButton::Start.index()] = true;
        a.stick = glam::Vec2::new(0.3, 0.0);
        let b = GamepadReading {
            stick: glam::Vec2::new(0.0, -0.9),
            ..Default::default()
        };
        frame.merge(&a);
        frame.merge(&b);
        assert!(frame.pressed(GamepadButton::Start));
        assert_eq!(frame.stick, glam::Vec2::new(0.0, -0.9));
    }
}
