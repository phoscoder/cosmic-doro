//! The window's UI kit, shared in spirit with Chelete: the palette, theme
//! styles, fonts and the controls the pages use.
mod controls;
pub mod fonts;
mod palette;
mod styles;

pub use controls::*;
pub use palette::{ActivePalette, Corners, Palette, readable_on};
pub use styles::{Appearance, ThemeStyle};
