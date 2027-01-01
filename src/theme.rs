//! Reactive theme management for Sightline
//!
//! Connects the independent palette and loader modules to Crabshell,
//! providing a shared theme that updates when its source files change.

pub mod loader;
pub mod palette;

use crabshell::prelude::*;

use palette::Palette;

/// Shared reactive theme service.
///
/// The palette is read-only to sonsumers. Only the theme manager
/// can replace it after successfully loading a new theme.
#[derive(Clone, Copy)]
pub struct Theme {
    pub palette: ReadSignal<Palette>,
}

impl Theme {
    /// Initialize and register the theme service at application startup.
    pub fn provide(cx: &Cx) -> Self {
        // Start with a valid palette so the shell can always render,
        // even when no external theme has been installed.
        let palette = cx.signal(loader::fallback());

        match loader::config_dir() {
            Ok(directory) => {
                let current = directory.join("current");

                // Crabshell monitors these files through symbolic links
                // and notifies us whenever their contents change.
                let colors = cx.file_view(current.join("colors.toml")).text();
                let marker = cx.file_view(current.join("light.mode")).text();

                // Reload the palette whenever either watched file changes.
                cx.effect(move || {
                    let available = colors.with(|value| value.is_some());

                    // Subscribe to changes in the legacy light-mode marker.
                    let _ = marker.get();

                    // Retain the current palette when the theme is unavailable.
                    if !available {
                        return;
                    }

                    // Only replace the palette after successful validation.
                    // Invalid updates leave the previous theme intact.
                    match loader::load_from_dir(&current) {
                        Ok(loaded) => palette.set(loaded),
                        Err(err) => eprintln!("Sightline theme: {err}"),
                    }
                });
            }
            Err(err) => eprintln!("Sightline theme: {err}"),
        }

        // Expose the palette without exposing its writable signal.
        let theme = Self {
            palette: palette.read_only(),
        };

        // Register one shared theme service for all shell components.
        cx.provide(theme);

        theme
    }

    /// Retrieve the shared theme from the current Crabshell context.
    pub fn get(cx: &Cx) -> Self {
        *cx.service::<Self>()
            .expect("Sightline theme service must be initialized")
    }

    /// Construct the bar style using the currently active palette.
    ///
    /// Reading the reactive palette allows Crabshell to automatically
    /// recalculate the style whenever the theme changes.
    pub fn bar_style(self) -> Style {
        self.palette.with(|palette| {
            let background = palette
                .get("background")
                .and_then(Color::parse)
                .unwrap_or(Color::rgb(0x10, 0x18, 0x20));

            let foreground = palette
                .get("foreground")
                .and_then(Color::parse)
                .unwrap_or(Color::rgb(0x70, 0xe0, 0xd1));

            Style::new().background(background).color(foreground)
        })
    }
}
