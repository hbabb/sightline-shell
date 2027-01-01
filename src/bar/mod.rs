use crabshell::prelude::*;

use crate::theme::BAR_STYLE;

// Create a status bar for the supplied monitor
pub fn build(_cx: &Cx, output: &Output) -> PanelWindow {
    PanelWindow::new(output)
        .anchors(Edge::Bottom | Edge::Left | Edge::Right)
        .height(32)
        .exclusive_zone(0)
        .style(BAR_STYLE)
        .child(
            Row::new()
                .padding(4, 12)
                .child(Text::new("Sightline"))
                .child(Spacer::new())
                .child(Text::new(output.name())),
        )
}
