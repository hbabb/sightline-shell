pub mod loader;
pub mod palette;

use crabshell::prelude::*;

// TODO: Implement configurable themes
pub const BACKGROUND: Color = Color::rgb(0x10, 0x18, 0x20);
pub const FOREGROUND: Color = Color::rgb(0x70, 0xe0, 0xd1);

pub const BAR_STYLE: Style = Style::new().background(BACKGROUND).color(FOREGROUND);
