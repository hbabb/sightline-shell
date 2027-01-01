//! Theme discovery and loading.
//!
//! Locates theme directories, reads their color definitions,
//! and provides a built-in fall back palett.

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use super::palette::Palette;

/// Built-in Sightline palette.
///
/// Used when no valid external theme is available at startup.
/// Keeping this embedded ensures Sightline has a fallback even
/// when the user has not installed any themes.
const FALLBACK_PALETTE: &str = r##"
mode = "dark"

accent = "#33ccff"
selection = "#243c48"
muted = "#526773"

background = "#101820"
foreground = "#70e0d1"

red = "#ef6461"
green = "#70db91"
yellow = "#e5c76b"
blue = "#33aaff"
magenta = "#b499e8"
cyan = "#70e0d1"
"##;

/// Resolve Sightline's configuration directory.
///
/// Respect XDG_CONFIG_HOME when it contains an absolute path.
/// Otherwise, use the standard ~/.config directory.
pub fn config_dir() -> Result<PathBuf, String> {
    if let Some(path) = env::var_os("XDG_CONFIG_HOME") {
        let path = PathBuf::from(path);

        if path.is_absolute() {
            return Ok(path.join("sightline"));
        }
    }

    let home =
        env::var_os("HOME").ok_or_else(|| "Unable to determine home directory".to_owned())?;

    Ok(PathBuf::from(home).join(".config/sightline"))
}

/// Resolve the directory containing all installed themes.
pub fn themes_dir() -> Result<PathBuf, String> {
    Ok(config_dir()?.join("themes"))
}

/// Resolve the directory of a specific installed theme.
///
/// Theme names must be individual directory names, rather than
/// arbitrary filesystem paths.
pub fn theme_dir(name: &str) -> Result<PathBuf, String> {
    if Path::new(name).file_name() != Some(OsStr::new(name)) {
        return Err(format!("Invalid theme name: {name}"));
    }

    Ok(themes_dir()?.join(name))
}

/// Load an installed theme by its directory name.
pub fn load(name: &str) -> Result<Palette, String> {
    let directory = theme_dir(name)?;

    load_from_dir(&directory)
}

/// Load a palette from a supplied theme directory.
///
/// Accepting a directory directly also allows us to read external
/// Omarchy themes without requiring them to be installed first.
pub fn load_from_dir(directory: &Path) -> Result<Palette, String> {
    let colors_path = directory.join("colors.toml");

    // Read the TOML document, including its path in any error message.
    let source = fs::read_to_string(&colors_path)
        .map_err(|err| format!("unable to read {}: {err}", colors_path.display()))?;

    // Older Omarchy themes identify light mode using an empty marker file.
    let light_mode_marker = directory.join("light.mode").is_file();

    // Delegate color parsing, normalization, and validation to Palette.
    Palette::from_toml(&source, light_mode_marker)
        .map_err(|err| format!("Invalid theme {}: {err}", directory.display()))
}

/// Construct the build-in fallback palette.
///
/// A failure here indicates an invalid palette embedded in our source
/// code, rather than a problem with the user's configuration.
pub fn fallback() -> Palette {
    Palette::from_toml(FALLBACK_PALETTE, false).expect("Built-in Sightline palette must be valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ensure our embedded fallback remains valid as the engin evolves.
    #[test]
    fn fallback_palette_is_valid() {
        let palette = fallback();

        assert!(palette.is_dark());
        assert_eq!(palette.get("background"), Some("#101820"));
        assert_eq!(palette.get("accent"), Some("#33ccff"));

        // Verifiy that normalization supplies all sixteen ANSI colors.
        for index in 0..16 {
            assert!(palette.ansi(index).is_some());
        }
    }

    /// Theme names must not ascape the installed themes directory.
    #[test]
    fn invalid_theme_names_are_rejected() {
        for name in ["", ".", "..", "../other", "/tmp/theme"] {
            assert!(theme_dir(name).is_err());
        }
    }
}
