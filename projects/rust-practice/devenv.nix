{ pkgs,lib, ... }:
{
  # https://devenv.sh/languages/rust/
  languages.rust = {
    enable = true;
    channel = "stable"; # or "nightly" / "beta" (via rust-overlay)
    components = [
      "rustc"
      "cargo"
      "clippy"
      "rustfmt"
      "rust-analyzer"
      "rust-src"
    ];

    # Faster linking: mold on Linux, lld on macOS.
    mold.enable = pkgs.stdenv.hostPlatform.isLinux;
    lld.enable = pkgs.stdenv.hostPlatform.isDarwin;
  };
  # Temporary workaround for the rust-overlay linker bug.
  # https://github.com/oxalica/rust-overlay/issues/264
  # Temporary workaround for the rust-overlay linker bug.
  env.NIX_LD_USE_RESPONSE_FILE = lib.mkForce "0";

  # Writes .devcontainer.json on `devenv shell`, so VS Code / `devcontainer up`
  # can open this project in a container running the same devenv shell.
  devcontainer.enable = true;
  devcontainer.settings.customizations.vscode.extensions = [ ];

  packages = with pkgs; [
    cargo-watch
  ];

  scripts = {
    build.exec = "cargo build";
    run.exec = "cargo run";
    lint.exec = "cargo clippy -- -D warnings";
  };

  # Print toolchain versions on shell startup.
  # https://devenv.sh/tasks/#entershell--entertest
  tasks."rust:versions" = {
    exec = ''
      rustc --version
      cargo --version
    '';
    before = [ "devenv:enterShell" ];
  };

  # fmt, clippy and tests run as tasks before `devenv:enterTest` (`devenv test`).
  tasks = {
    "rust:fmt-check" = {
      exec = "cargo fmt --check";
      before = [ "devenv:enterTest" ];
    };
    "rust:clippy" = {
      exec = "cargo clippy -- -D warnings";
      before = [ "devenv:enterTest" ];
    };
    "rust:test" = {
      exec = "cargo test";
      before = [ "devenv:enterTest" ];
    };
  };

  git-hooks.settings.rust.cargoManifestPath =
    "projects/rust-practice/Cargo.toml";

  git-hooks.hooks = {
    rustfmt.enable = true;
    clippy.enable = true;
  };
}
