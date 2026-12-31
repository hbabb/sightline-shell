{ pkgs, ... }:

{
  # Rust compiler, Cargo, language server, formatter, and linter.
  languages.rust = {
    enable = true;
    channel = "stable";

    components = [
      "rustc"
      "cargo"
      "clippy"
      "rustfmt"
      "rust-analyzer"
      "rust-src"
    ];
  };

  packages = with pkgs; [
    # Development tools
    pkg-config
    nixfmt

    # Crabshell native library dependencies
    dbus
    fontconfig
    libpulseaudio
    libxkbcommon
    pam

    # Desktop shell utilities
    grim
    slurp
  ];
}
