//! Color palette parsing and normalization.
//!
//! Supports modern and legacy Omarchy colors.toml files without
//! depending on Crabshell's rendering or reactive systems.

use std::collections::BTreeMap;

// ANSI terminal colors in their standard numerical order.
const ANSI_KEYS: [&str; 16] = [
    "background",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "foreground",
    "muted",
    "bright_red",
    "bright_green",
    "bright_yellow",
    "bright_blue",
    "bright_magenta",
    "bright_cyan",
    "bright_foreground",
];

// Canonical Omarchy names and their older equivalents.
const ALIASES: [(&str, &str); 10] = [
    ("background", "bg"),
    ("dark_background", "dark_bg"),
    ("darker_background", "darker_bg"),
    ("lighter_background", "lighter_bg"),
    ("foreground", "fg"),
    ("dark_foreground", "dark_fg"),
    ("light_foreground", "light_fg"),
    ("bright_foreground", "bright_fg"),
    ("magenta", "purple"),
    ("bright_magenta", "bright_purple"),
];

/// Determins whether a palette represents a light or dark theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

/// A normalized color palette shared by Sightline and external applications.
///
/// Colors remain hexadecimal strings so they can be converted into
/// Crabshell colors or written into application configuration files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub mode: ThemeMode,
    colors: BTreeMap<String, String>,
}

impl Palette {
    /// Parse an Omarchy-compatible colors.toml document.
    ///
    /// `light_mode_marker` indicates whether the imported theme directory
    /// contains the legacy Omarchy light.mode file.
    pub fn from_toml(source: &str, light_mode_marker: bool) -> Result<Self, String> {
        let table: toml::Table = toml::from_str(source).map_err(|err| err.to_string())?;

        // Preserve string-valued properties, including additional
        // application-specific colors and gradient definitions.
        let mut colors: BTreeMap<String, String> = table
            .into_iter()
            .filter_map(|(key, value)| value.as_str().map(|value| (key, value.trim().to_owned())))
            .collect();

        // Prefer modern names, falling back to their legacy aliases.
        for (canonical, legacy) in ALIASES {
            inherit(&mut colors, canonical, &[legacy]);
        }

        // Convert older numbered ANSI colors into semantic colors.
        for (index, name) in ANSI_KEYS.iter().enumerate() {
            let ansi = format!("color{index}");
            inherit(&mut colors, name, &[ansi.as_str()]);
        }

        // Resolve missing semantic colors from existing palette values.
        inherit(&mut colors, "accent", &["blue"]);
        inherit(&mut colors, "muted", &["dark_foreground", "foreground"]);
        inherit(&mut colors, "selection", &["selection_background", "muted"]);
        inherit(&mut colors, "lighter_background", &["background"]);
        inherit(&mut colors, "dark_foreground", &["muted"]);
        inherit(&mut colors, "light_foreground", &["foreground"]);
        inherit(&mut colors, "bright_foreground", &["foreground"]);
        inherit(&mut colors, "orange", &["yellow"]);

        // Derive optional shades when the imported theme lacks them.
        derive_shade(&mut colors, "dark_background", "background", 0, 25)?;
        derive_shade(&mut colors, "darker_background", "background", 0, 50)?;
        derive_shade(&mut colors, "brown", "orange", 0, 50)?;

        for name in ["red", "green", "yellow", "blue", "magenta", "cyan"] {
            let bright = format!("bright_{name}");
            derive_shade(&mut colors, &bright, name, 255, 20)?;
        }

        // Make both semantic and numbered colors available to integrations.
        for (index, name) in ANSI_KEYS.iter().enumerate() {
            required_rgb(&colors, name)?;

            let ansi = format!("color{index}");
            inherit(&mut colors, &ansi, &[*name]);
            required_rgb(&colors, &ansi)?;
        }

        // Supply older property names used by application configurations.
        for (canonical, legacy) in ALIASES {
            if let Some(value) = colors.get(canonical).cloned() {
                colors.insert(legacy.to_owned(), value);
            }
        }

        inherit(&mut colors, "cursor", &["bright_foreground"]);
        inherit(&mut colors, "selection_background", &["selection"]);
        inherit(&mut colors, "selection_foreground", &["bright_foreground"]);

        // Validate solid colors used by the shell before accepting the theme.
        for name in [
            "accent",
            "selection",
            "dark_background",
            "darker_background",
            "lighter_background",
            "dark_foreground",
            "light_foreground",
            "orange",
            "brown",
            "cursor",
            "selection_background",
            "selection_foreground",
        ] {
            required_rgb(&colors, name)?;
        }

        // Explicit mode takes precedence over legacy mode detection.
        inherit(&mut colors, "mode", &["theme_type"]);

        let mode = match colors.get("mode").map(String::as_str) {
            Some("dark") => ThemeMode::Dark,
            Some("light") => ThemeMode::Light,
            Some(value) => {
                return Err(format!("Unsupported theme mode: {value}"));
            }
            None if light_mode_marker => ThemeMode::Light,
            None => {
                let [r, g, b] = required_rgb(&colors, "background")?;

                // Infer the mode from background brightness
                // when the theme does not explicitly declare one.
                if u16::from(r) + u16::from(g) + u16::from(b) > 382 {
                    ThemeMode::Light
                } else {
                    ThemeMode::Dark
                }
            }
        };

        Ok(Self { mode, colors })
    }

    /// Retrieve a semantic, ANSI, or application-specific theme property.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.colors.get(name).map(String::as_str)
    }

    /// Retrieve one of the sixteen standard terminal colors.
    pub fn ansi(&self, index: usize) -> Option<&str> {
        if index < ANSI_KEYS.len() {
            self.get(&format!("color{index}"))
        } else {
            None
        }
    }

    /// Determin whether this palette uses dark mode.
    pub fn is_dark(&self) -> bool {
        self.mode == ThemeMode::Dark
    }
}

/// Populate a missing property using the first available source.
///
/// Existing theme values are never replaced by generated fallbacks.
fn inherit(colors: &mut BTreeMap<String, String>, target: &str, sources: &[&str]) {
    if colors.contains_key(target) {
        return;
    }

    if let Some(value) = sources
        .iter()
        .find_map(|source| colors.get(*source).cloned())
    {
        colors.insert(target.to_owned(), value);
    }
}

/// Parse a required hexadecimal RGB color without panicking.
///
/// Invalid or missing colors produce an error so the them loader
/// can retain the previoulsly working palette.
fn required_rgb(colors: &BTreeMap<String, String>, name: &str) -> Result<[u8; 3], String> {
    let value = colors
        .get(name)
        .ok_or_else(|| format!("Missing required color: {name}"))?;

    let hex = value
        .strip_prefix('#')
        .filter(|hex| hex.len() == 6)
        .ok_or_else(|| format!("Invalid color '{name}': {value}"))?;

    let rgb =
        u32::from_str_radix(hex, 16).map_err(|_| format!("Invalid color '{name}': {value}"))?;

    Ok([
        ((rgb >> 16) & 0xff) as u8,
        ((rgb >> 8) & 0xff) as u8,
        (rgb & 0xff) as u8,
    ])
}

/// Derive a missing shade by mixing an existing color with black or white.
///
/// A target channel of 0 darkens the source, while 255 brightens it.
/// Explicit colors supplied by the theme always take precedence.
fn derive_shade(
    colors: &mut BTreeMap<String, String>,
    name: &str,
    source: &str,
    target: u8,
    percent: u16,
) -> Result<(), String> {
    if colors.contains_key(name) {
        return Ok(());
    }

    let rgb = required_rgb(colors, source)?;

    let [r, g, b] = rgb.map(|channel| {
        ((u16::from(channel) * (100 - percent) + u16::from(target) * percent + 50) / 100) as u8
    });

    colors.insert(name.to_owned(), format!("#{r:02x}{g:02x}{b:02x}"));

    Ok(())
}
