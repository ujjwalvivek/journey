/**--------------------------------------------------------------------------------
 *!  The furnaces' Warden (step 13, CAST.md): he stands to the waist in the metal.
 *?  Where he is in his pit, how high the metal stands, and where his helm is. What he
 *?  does is in enemy.rs with the others. Nothing bites him but a blow straight down on
 *?  the helm, and only while a whole phrase answered has bowed him.
 *--------------------------------------------------------------------------------**/
use engine::{AABB, Vec2};

//? The middle of his chest over the metal.
pub const CHEST: f32 = 38.0;
//? How far from her he plants himself, and what his hammer covers.
pub const REACH: f32 = 42.0;
pub const BLOW: Vec2 = Vec2::new(64.0, 84.0);
//? Higher over the metal than this his hammer does not come: he throws.
pub const TOO_HIGH: f32 = 82.0;
//? Where what he throws leaves his hand: ahead of him, or behind his back when she is
//? right over him, or it would be on her at once.
pub const HAND_AHEAD: f32 = 30.0;
pub const HAND_BEHIND: f32 = 46.0;
pub const OVERHEAD: f32 = 62.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Hammer,
    Wave,
    Ball,
}

#[derive(Debug, Clone, Copy)]
pub struct Wade {
    //* The pit's ends, and the metal's surface where it stands now.
    pub lo: f32,
    pub hi: f32,
    pub surface: f32,
    //* Where it stands when nothing is poured in.
    pub still: f32,
    pub act: Act,
    //? How far he is bowed, 0 to 1.
    pub bow: f32,
    //? Ticks left of a blow, and ticks she has been out of reach.
    pub out: u16,
    pub above: u16,
    pub waves: u8,
    //* For drawing him. Ticks since his last blow, wave or throw, and how far his throw is
    //* the one from behind his back, 0 to 1.
    pub since: u16,
    pub behind: f32,
    //? How far under the metal he still is, as he comes in.
    pub sunk: f32,
}

impl Wade {
    pub fn new(lo: f32, hi: f32, surface: f32) -> Self {
        Self {
            lo,
            hi,
            surface,
            still: surface,
            act: Act::Hammer,
            bow: 0.0,
            out: 0,
            above: 0,
            waves: 0,
            since: u16::MAX,
            behind: 0.0,
            sunk: 0.0,
        }
    }

    //? Whether she is over his pit rather than on one of its banks.
    pub fn over(&self, her: Vec2) -> bool {
        let high = self.surface - her.y;
        her.x > self.lo - 4.0 && her.x < self.hi + 4.0 && (-8.0..230.0).contains(&high)
    }

    pub fn helm(&self, x: f32, facing_right: bool) -> AABB {
        let side = if facing_right { 1.0 } else { -1.0 };
        let at = Vec2::new(
            x + side * (4.0 + 22.0 * self.bow),
            self.surface - 78.0 + 30.0 * self.bow,
        );
        AABB::new(at, Vec2::new(34.0, 24.0))
    }
}
