# Zellij About

[![Lint](https://github.com/fulldecent/zellij-about-ng/actions/workflows/lint.yml/badge.svg)](https://github.com/fulldecent/zellij-about-ng/actions/workflows/lint.yml) [![Build and test](https://github.com/fulldecent/zellij-about-ng/actions/workflows/build-test.yml/badge.svg)](https://github.com/fulldecent/zellij-about-ng/actions/workflows/build-test.yml)

A window for what is new in this Zellij version, a startup tip, and setup.

![About](screenshot.svg)

This is a [Zellij](https://zellij.dev/) plugin and supports Zellij 0.46 or newer.

## Upstream

This plugin compiles against `zellij-tile` 0.46.1. The stock about plugin it follows is Zellij 0.46.1, commit [`af1cb35679f933382fd846325babe1a080508c5c`](https://github.com/zellij-org/zellij/commit/af1cb35679f933382fd846325babe1a080508c5c), at [`default-plugins/about`](https://github.com/zellij-org/zellij/tree/v0.46.1/default-plugins/about). Current released Zellij is 0.46.1. Unreleased `main` is [`d4dbd0aa3d5de689b466cd35e05f78411162cee0`](https://github.com/zellij-org/zellij/commit/d4dbd0aa3d5de689b466cd35e05f78411162cee0).

## Try it out

1. Select the latest wasm release and install to your plugins folder:

   ```sh
   name="com.github.fulldecent.zellij-about-ng.wasm"
   base="https://github.com/fulldecent/zellij-about-ng/releases/latest/download"
   mkdir -p ~/.config/zellij/plugins
   curl -fL -o ~/.config/zellij/plugins/"$name" "$base/$name"
   curl -fL -o ~/.config/zellij/plugins/"${name}.sigstore.jsonl" "$base/${name}.sigstore.jsonl"
   ```

   If you have the `gh` command, verify the file build attestation:

   ```sh
   gh attestation verify ~/.config/zellij/plugins/"$name" \
     -R fulldecent/zellij-about-ng \
     --bundle ~/.config/zellij/plugins/"${name}.sigstore.jsonl"
   ```

2. Point the `about` alias at that file. Zellij loads this alias for release notes (`show_release_notes`) and for startup tips (`show_startup_tips`). The contract is the [about alias](https://zellij.dev/documentation/about-alias.html).

   ```kdl
   plugins {
       about location="file:~/.config/zellij/plugins/com.github.fulldecent.zellij-about-ng.wasm"
   }
   ```

3. The default session key `a` is `LaunchOrFocusPlugin "zellij:about"`. The `zellij:` prefix loads the built-in plugin and ignores the alias. Drop the prefix:

   ```kdl
   bind "a" {
       LaunchOrFocusPlugin "about" {
           floating true
           move_to_focused_tab true
       }
       SwitchToMode "normal"
   }
   ```

   That bind belongs under `keybinds { session { ... } }`. A running session keeps the wasm and the keybinds it loaded at startup. Open a new session after changing them.

4. To open the plugin once, without the alias:

   ```sh
   zellij --layout-string 'layout {
       pane size=1 borderless=true {
           plugin location="tab-bar"
       }
       pane
       pane size=1 borderless=true {
           plugin location="status-bar"
       }
       floating_panes {
           pane name="About" focus=true x="10%" y="8%" width="80%" height="75%" {
               plugin location="file:~/.config/zellij/plugins/com.github.fulldecent.zellij-about-ng.wasm"
           }
       }
   }'
   ```

   Grant Read Application State, Change Application State, Open Terminals Or Plugins, Run Actions As User, and Reconfigure when Zellij asks. The window paints before that grant. Setup, settings, the inbox, sessions, the desktop entry, repair, and hiding tips ask again if the grant is still missing.

## Usage

The floating pane border is the breadcrumb. The same words are not drawn again inside the window. Key names are `ENTER`, `ESC`, and `^C`. A key and its label are one control. Click either one. On a narrow row the bar drops labels longer than four letters, then drops the remaining labels and keeps the keys.

The host sizes the pane. This plugin does not move it.

### About

The list is Terminal, Inbox, Session Previews, Mouse, and Settings. `is_release_notes true` keeps that list and sets the title to `About > Release Notes`. The intro line names the running Zellij version. The changelog line links to the GitHub release for that version. The sponsor line links to <https://github.com/sponsors/imsnif>.

| Key   | Action                                      |
| ----- | ------------------------------------------- |
| ↑ ↓   | Move the selection. The list wraps.         |
| ENTER | Open the selected page                      |
| ?     | Open tips                                   |
| S     | Open setup                                  |
| ESC   | Close the window                            |

### Feature pages

ESC returns to the list. S opens setup from any of these pages. ENTER runs the selected row.

| Page             | Rows                                                          |
| ---------------- | ------------------------------------------------------------- |
| About > Terminal | Open In A Window, Desktop Entry, Setup, and Zellij Terminal   |
| About > Inbox    | Open Inbox and Attention                                      |
| About > Previews | Open Sessions                                                 |
| About > Mouse    | Right-Click Menu and Mouse Bindings                           |
| About > Settings | Open Settings                                                 |

Open In A Window is listed when this session has a name and Zellij is not the desktop app. `W` is that row. `I` is Desktop Entry. The letter is not drawn when the row is absent.

Open In A Window calls `open_session_terminal` for the current session. Desktop Entry and launcher repair open `zellij:about`, the built-in plugin. A plugin loaded from `file:` cannot change the desktop integration. Zellij 0.46.1 ignores that request from any other location. Open Inbox runs `ToggleSessionCard`. Open Sessions opens the `session-manager` alias. Setup and the settings rows open the `configuration` alias. Setup passes `rerun_setup true`. A settings row passes `page` when that page has a name: `zellij_terminal`, `attention`, `right_click_menu`, or `mouse_bindings`. Open Settings passes no page.

The aliases are `configuration` and `session-manager`, not `zellij:configuration` and `zellij:session-manager`. A later plugin registered under those names is the one that opens.

### About > Tip

| Key | Action                                                                     |
| --- | -------------------------------------------------------------------------- |
| ↑ ↓ | The previous or next tip. The index wraps through all 17.                  |
| ESC | Back to the list. Close, when this window was opened as a startup tip.     |
| ^C  | Save `show_startup_tips false` and close after the config file is written. |

`?` from the home list or a feature page opens tips at the current index. `?` does nothing when this window was opened as a startup tip.

A startup tip (`is_startup_tip true`) picks an index from the subsecond clock, modulo 17. `desktop_tip true` opens index 12, shown as tip 13 of 17. Tips name session and pane keys. In locked mode those chords start with `Ctrl g`.

If the config file cannot be saved, the window shows the path, the line `show_startup_tips false`, and the home-manager note: set that option through `programs.zellij.settings`.

### Welcome

Zellij opens this page with `page window_welcome`. `only_missing_services true` titles the pane Desktop. Otherwise the title is Welcome. The lines are the built-in welcome points, then `missing_services` one line each. ESC closes the window.

### Zellij launcher

Zellij opens this page with `page repair`, plus `missing` and `current`. The question is whether to point the launcher at this copy.

| Key   | Action                                                          |
| ----- | --------------------------------------------------------------- |
| ENTER | Open the built-in about plugin with this repair configuration   |
| ESC   | Close                                                           |

The built-in window is where Fix, Not Now, and Never run.

### Configuration

| Key                     | Effect                                                                    |
| ----------------------- | ------------------------------------------------------------------------- |
| `is_release_notes`      | `true` titles the home list About > Release Notes.                        |
| `is_startup_tip`        | `true` opens one tip. ESC closes that window.                             |
| `desktop_tip`           | With a startup tip, open tip 13.                                          |
| `in_desktop_terminal`   | `true` hides Open In A Window.                                            |
| `page` `window_welcome` | Welcome. `only_missing_services` and `missing_services` fill that page.   |
| `page` `repair`         | Launcher repair. `missing` and `current` are the two paths.               |

Any other `page` value is the home list. A value other than `true` is false.

Mode updates, including the session name, require Read Application State. Opening another plugin requires Open Terminals Or Plugins. The inbox requires Run Actions As User. Hiding tips requires Reconfigure. A failed write of the config file is ignored unless Hide Tips is waiting for that write. The host broadcasts that failure to every subscribed plugin.

## Development

Thank you for taking an interest in improving Zellij About.

You will need Git, your platform's native build tools and the Rust tooling described in [rust-toolchain.toml](rust-toolchain.toml). We recommend rustup to manage your rust tooling, but install it using your system package manager rather than the dangerous methods on the rustup website ([ref](#references)).

### Linux

On Ubuntu 22.04+ or Debian 12+:

```sh
sudo apt update
sudo apt install git build-essential rustup
```

On Fedora:

```sh
sudo dnf install git gcc rustup
```

If your distribution has no `rustup` package, follow [other rustup installation methods](https://rust-lang.github.io/rustup/installation/other.html).

### macOS

```sh
xcode-select --install
brew install git rustup
```

Homebrew's `rust` formula is a standalone compiler. It does not honor `rust-toolchain.toml`. Use `rustup` instead.

### Windows

```powershell
winget install --exact --id Git.Git
winget install --exact --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install --exact --id Rustlang.Rustup
```

Clone the project and build. On Linux and macOS:

> [!NOTE]
> If you do not require cross compilation, remove the `DYLD_LIBRARY_PATH="..."` part of all commands in this README.

```sh
git clone https://github.com/fulldecent/zellij-about-ng.git
cd zellij-about-ng
rustup show
cargo_bin=$(rustup which cargo)
export PATH="$(dirname "$cargo_bin"):$PATH"
export DYLD_LIBRARY_PATH="$(cd "$(dirname "$cargo_bin")/../lib" && pwd)" # macOS only; omit on Linux
cargo check --locked
cargo build --locked
```

In PowerShell:

```powershell
git clone https://github.com/fulldecent/zellij-about-ng.git
Set-Location zellij-about-ng
rustup show
$cargo = rustup which cargo
if (-not $cargo) { exit 1 }
$bin = Split-Path $cargo
$env:PATH = "$bin;$env:PATH"
cargo check --locked
cargo build --locked
```

Run this directly with:

```sh
zellij --layout layout/dev.kdl
```

[layout/dev.kdl](layout/dev.kdl) opens a focused floating pane named About. The plugin path is relative to the directory where you start Zellij.

### Testing

```sh
rustup show
cargo_bin=$(rustup which cargo)
export PATH="$(dirname "$cargo_bin"):$PATH"
export DYLD_LIBRARY_PATH="$(cd "$(dirname "$cargo_bin")/../lib" && pwd)" # macOS only; omit on Linux
cargo test --locked --target "$(rustc -vV | sed -n 's/^host: //p')"
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

`cargo test` runs the Rust tests in `src/`. [tests/snapshot.sh](tests/snapshot.sh) builds the release wasm, runs every script in [shots/](shots/), and exits non-zero unless those bytes match the committed `shots/*.ansi.txt` files. SVG is traced. `diff` does not compare it. The picture is committed as [screenshot.svg](screenshot.svg) at the repository root.

```sh
rustup show
cargo_bin=$(rustup which cargo)
export PATH="$(dirname "$cargo_bin"):$PATH"
export DYLD_LIBRARY_PATH="$(cd "$(dirname "$cargo_bin")/../lib" && pwd)" # macOS only; omit on Linux
cargo install zellij-plugin-snapshot --version 0.2.2 --locked
sh tests/snapshot.sh
```

The host is [Zellij Plugin Snapshot](https://github.com/fulldecent/zellij-plugin-snapshot) 0.2.2. Install that published crate once. `cargo install` compiles it and puts `zellij-plugin-snapshot` on `PATH`. `[dependencies]` would compile it into the plugin wasm. This host is a command, so that field leaves it uninstalled.

`tests/snapshot.sh` passes `--target wasm32-wasip1`. [.cargo/config.toml](.cargo/config.toml) selects that target for a plain `cargo build`. The flag keeps the snapshot build on the plugin wasm if that default is removed.

```sh
npx prettier@latest --check . --write
npx markdownlint-cli@latest "**/*.md" --fix
```

### Releases

Use `fix:`, `feat:` or `BREAKING CHANGE:` in your commit messages. When you push commits to `main`, the release workflow will create a pull request which bumps the version and kicks off a release when you merge.

The [release workflow](.github/workflows/release.yml) uses Release Please's `rust` release type. That pull request bumps the version in [Cargo.toml](Cargo.toml) and [Cargo.lock](Cargo.lock). The package name is `plugin`. `include-component-in-tag: false` keeps the tag `vMAJOR.MINOR.PATCH`. A tag shaped `plugin-v1.2.3` does not pass the publish step.

The first release is 1.0.0. Put `Release-As: 1.0.0` in the footer of the feature commit. Release Please uses the newest footer of that form and does not bump past it for older commits in the same release. With no prior release, the rust strategy would otherwise open 0.1.0.

The released binary is named `com.github.fulldecent.zellij-about-ng.wasm`. [Build and test](.github/workflows/build-test.yml) builds and tests that wasm, then attests and uploads it. The release also includes `com.github.fulldecent.zellij-about-ng.wasm.sigstore.jsonl`. The sidecar records the release version, the versioned download URL for that wasm, and a link to the current attestation file. The wasm file name is stable across versions.

In GitHub repository settings, under Actions, General, Workflow permissions, select read and write permissions and check "Allow GitHub Actions to create and approve pull requests". Under General, Releases, enable release immutability. Attestations are available for public repositories. Private repositories require GitHub Enterprise Cloud.

Publishing requires a merge commit of an `autorelease: pending` pull request, not a squash. Merge that pull request only after the feature it releases is on `main`.

Set the starting tag on the commit that should stay out of the next release. `v0.0.0` is the version Release Please counts forward from. A tag on the only feature commit makes Release Please see zero commits and skip the pull request. Run these commands from a clone of this repository. `gh` fills in `{owner}/{repo}` from that clone.

```sh
gh api --method POST repos/{owner}/{repo}/git/refs \
  -f ref="refs/tags/v0.0.0" \
  -f sha="$(gh api repos/{owner}/{repo}/commits/main --jq .sha)"
```

That example tags current `main`. Tag the template commit instead when `main` already contains the feature.

### Maintenance

The project administrator completes these maintenance tasks each month.

1. Identify external Actions in [.github/workflows](./.github/workflows) and update them when it is safe.
1. Review the Rust toolchain in `rust-toolchain.toml`.
1. Review [zellij-plugin-snapshot](https://github.com/fulldecent/zellij-plugin-snapshot) releases. Update every `cargo install zellij-plugin-snapshot --version` line. Regenerate each `shots/*.ansi.txt` and its SVG when the host output changes. Commit [screenshot.svg](screenshot.svg) at the repository root. Commit the other SVG files beside their YAML scripts.

## Project scope

This window is the about alias: what changed in this version, a tip at startup, and a way into setup.

In scope:

- The home list, including when Zellij opens it as release notes
- Tips 1 through 17, a startup tip, and the desktop tip
- Hiding later startup tips by saving `show_startup_tips false`
- Setup, and the settings pages linked from the feature list
- The window welcome, including the page that lists only missing desktop services
- Opening the built-in about plugin for launcher repair and for the desktop entry
- Opening this session in a desktop window
- Changelog, sponsor, and documentation links

Out of scope:

- Detecting missing keybindings and writing them into the config file. The built-in about plugin does that with Update Keybindings. The settings screen already edits keybindings.
- Replacing `zellij:share`, `zellij:link`, or the welcome screen

## References

1. A popup plugin puts its breadcrumb in the window title. Key names are `ENTER`, `ESC`, and `^C`. Button labels are title case. These rules are in Zellij Style Guide Next Generation, taken from [zellij-status-bar-ng 1.1.1](https://github.com/fulldecent/zellij-status-bar-ng), [zellij-compact-bar-ng 0.2.1](https://github.com/fulldecent/zellij-compact-bar-ng), and [zellij-tab-bar-ng 0.2.1](https://github.com/fulldecent/zellij-tab-bar-ng).
1. This project is built based on [best practices documented in zellij-plugin-template](https://github.com/fulldecent/zellij-plugin-template), commit [6a1d5df](https://github.com/fulldecent/zellij-plugin-template/commit/6a1d5df22e60ee122dcb98982b791361e12a5164), which is past release 0.5.0.
1. Pages, tips, and the welcome and repair launches follow the built-in about plugin in Zellij 0.46.1. The source is [`default-plugins/about` at v0.46.1](https://github.com/zellij-org/zellij/tree/v0.46.1/default-plugins/about). The alias contract is [About](https://zellij.dev/documentation/about-alias.html).
1. We use a workaround so that rustup works without replacing your system Rust programs ([issue](https://github.com/rust-lang/rustup/issues/5025#issuecomment-6869331794)).
1. Render snapshots follow [Zellij Plugin Snapshot](https://github.com/fulldecent/zellij-plugin-snapshot) 0.2.2. That host's `GetZellijVersion` answer is the string `0.45.1`, so [screenshot.svg](screenshot.svg) shows that version.
1. This project is released under the [MIT license](./LICENSE.md).
