#![no_std]

pub mod buffer;
pub mod envelope;
pub mod lut;
pub mod oscillator;
pub mod patch;
pub mod sound;

#[cfg(any(feature = "convert", feature = "instruments"))]
extern crate std;

#[cfg(feature = "convert")]
pub mod convert;

#[cfg(feature = "instruments")]
pub mod instruments;
