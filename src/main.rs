mod bar;
mod theme;

use crabshell::prelude::*;

fn main() {
    crabshell::run(|cx| {
        // Initialize shared services before creating windows.
        theme::Theme::provide(cx);

        // Create a status bar for each connected monitor.
        cx.per_output(bar::build);
    });
}
