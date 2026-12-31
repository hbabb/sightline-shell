# Sightline Shell

**A clear line of sight to what matters.**

Sightline is the beginning of a native Wayland desktop shell written in Rust and powered by [Crabshell](https://github.com/w0x7y/crabshell). It is being built for a keyboard-driven, Hyprland-first desktop where the shell supports the way you work instead of getting in your way.

The idea is simple: take inspiration from the desktops that get things right, understand how they work, and build something with an identity of its own.

## The vision

A desktop should give you the information you need, quick access to the things you use, and the freedom to make it your own. It shouldn't require navigating a maze of settings or running more software than necessary.

Sightline is an experiment in building that experience from the ground up — one component at a time.

- **Minimal by design.** Keep the interface intentional and uncluttered.
- **Keyboard first.** Launch applications, run commands, and switch between projects without reaching for the mouse.
- **Personal by default.** Make themes, wallpapers, and desktop behavior configurable.
- **Modular, not complicated.** Build focused components without unnecessary layers of abstraction.
- **Native Rust.** Learn the language and the Wayland ecosystem by building real functionality.

## What's ahead

The following is a development wishlist, not a list of implemented features or a fixed release schedule.

- A compact status bar with glyph-inspired widgets and workspace navigation
- A unified launcher for applications, commands, and custom actions
- A dmenu-style interface for scripts and external tools
- A development-project launcher with tmux and devenv integration
- Shared themes, wallpaper selection, and desktop-wide color integration
- Notifications, quick controls, and graphical configuration

## Development

Sightline is in its earliest development stage. It is not yet a usable desktop shell, and there are no releases or supported installation instructions.

The development environment uses [devenv](https://devenv.sh/) on Arch Linux, with Rust tooling and Crabshell's native dependencies declared in `devenv.nix`. NixOS is not required.

Once the Rust application is present, enter the development environment and check the build:

```sh
devenv shell
cargo check
```

Hyprland is the initial desktop target. Compatibility with other Wayland compositors has not been established.

## Standing on the shoulders of others

Sightline is an independent project. Its direction owes a great deal to the people building thoughtful desktop tools and sharing their work.

- [Crabshell](https://github.com/w0x7y/crabshell) — the Rust/Wayland framework that makes this project possible.
- [Glyph Dots](https://github.com/w0x7y/crabshell/tree/v1.4.0/desktops/glyph-dots) — inspiration for compact bars, dot-matrix glyphs, and a flexible launcher.
- [Rime](https://github.com/w0x7y/crabshell/tree/v1.4.0/desktops/rime) — inspiration for practical desktop controls, wallpaper management, and everyday quality-of-life features.
- [Rofi](https://github.com/davatorium/rofi) and dmenu — inspiration for fast, composable, keyboard-driven menus.
- [Omarchy](https://github.com/basecamp/omarchy) — inspiration for coordinated desktop-wide theming.
- Tony Banter's project-launcher workflow — inspiration for connecting project selection with development environments and tmux sessions.

The intention is to write Sightline's own components rather than copy a complete desktop preset. Upstream projects retain their own copyright and license terms; any third-party code or assets incorporated later will carry the appropriate attribution and notices.

## License

Sightline's original source code is dual-licensed, at your option, under either:

- [MIT](LICENSE-MIT)
- [Apache License 2.0](LICENSE-APACHE)

SPDX: `MIT OR Apache-2.0`.

---

Built by [Heath Babb](https://github.com/hbabb), for the joy of making a desktop that feels like home.
