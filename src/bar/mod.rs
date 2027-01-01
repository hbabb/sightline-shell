use crabshell::prelude::*;

use crate::theme::Theme;

/// Create a status bar for the supplied monitor
pub fn build(cx: &Cx, output: &Output) -> PanelWindow {
    let theme = Theme::get(cx);

    PanelWindow::new(output)
        .anchors(Edge::Bottom | Edge::Left | Edge::Right)
        .height(32)
        .exclusive_zone(0)
        .style(move || theme.bar_style())
        .child(
            Row::new()
                .padding(4, 12)
                .child(Text::new("Sightline"))
                .child(Spacer::new())
                .child(Text::new(output.name())),
        )
}
