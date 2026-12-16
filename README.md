<div align="center">
  <img src="assets/raster-logo.png" alt="Raster logo" width="480">
  <h1>Raster</h1>
  <p>A minimal command prompt and terminal text editor.</p>
  <p>
    <a href="https://github.com/TheronRadley/raster/actions/workflows/ci.yml"><img src="https://github.com/TheronRadley/raster/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT license"></a>
    <a href="https://github.com/TheronRadley/raster/releases/tag/windows-preview-brand-20261114"><img src="https://img.shields.io/badge/Windows%20x64-preview-555555" alt="Windows x64 preview"></a>
  </p>
</div>

Raster is a keyboard-first text editor and simple command prompt that run
inside your terminal. It’s for people who want to open a file, make an edit,
and get back to work without learning a modal editing system first.

## At a glance

- Modeless editing with familiar shortcuts, undo and multiple cursors.
- Incremental find, regex replace, a file picker and command palette.
- Optional splits, session recovery and configured language servers.
- A small prompt with built-in `cd`, `edit` and `help`.

Raster favors a familiar, keyboard-first workflow over requiring a modal
editing style. Its optional Vim-inspired profile is partial, not a full Vim
implementation.

> **Under development:** Arabic shaping and bidirectional rendering are not
> complete, and some platform behavior still needs device testing. See the
> [known limitations and roadmap](docs/LIMITATIONS.md).

## Quick start

### Install

**Windows:** [Download the Windows x64 installer (.exe)](https://github.com/TheronRadley/raster/releases/download/windows-preview-brand-20261114/Raster-Setup-0.1.0-x64.exe)
and run it. It installs per user on 64-bit Windows 10 and 11.

This is an **older, unsigned preview** that predates current safety fixes.
SmartScreen may warn, and interactive use on Windows 10 and 11 desktops still
needs testing. See [installation and build details](docs/PACKAGING.md).

**Build from source:** Install Rust and Cargo (minimum declared version:
1.88). On Windows, use the MSVC toolchain and Microsoft C++ Build Tools.

```sh
git clone https://github.com/TheronRadley/raster.git
cd raster
cargo build --release --locked --offline
```

The executable is `target/release/raster` on Unix and
`target\release\raster.exe` on Windows. Runtime Rust dependencies are vendored,
so this build does not need registry access. See [packaging](docs/PACKAGING.md)
for installer builds.

### Open and edit a file

On Windows, open **Raster** from the Start menu, then type:

```text
edit notes.txt
```

Make a change, press `Ctrl+S` to save, then `Ctrl+Q` to close the editor and
return to the prompt. Type `help` in the prompt to see its built-in commands.
The **Raster Editor** shortcut opens the editor directly.

From an existing terminal, run the executable by its path, or use these
commands if `raster` is on your PATH:

```sh
raster --shell        # command prompt; type help to list commands
raster notes.txt      # open a file in the editor
raster --help         # command-line options
```

The Windows installer does not add Raster to PATH automatically.

## Requirements and platform status

Source builds require Rust **1.88 or newer**, Cargo and a C linker. Windows
source builds also need the MSVC toolchain and Microsoft C++ Build Tools.
Raster requires an interactive terminal for editing; headless replay is
available for testing.

| Platform | Current evidence | Still needed |
| --- | --- | --- |
| Linux | Linux CI and PTY smoke tests | Broader terminal and device testing |
| macOS | Build and test jobs in CI | Interactive device validation |
| Windows | Build and installer tests in CI | Interactive Windows 10/11 validation |
| Android / Termux | Manual test plan | Device validation; no Termux CI |

See the [platform matrix](docs/PLATFORMS.md) for details and per-commit CI
results. These checks do not guarantee support on every terminal.

## Configuration

Raster works without a configuration file. For example, create a user config
at the path reported by `raster --health` with:

```toml
[editor]
tab_width = 4
soft_wrap = true
```

See the [configuration guide](docs/CONFIG.md) for the config location, all
settings and command-line overrides.

## Troubleshooting

- **Windows warns about the installer:** the linked preview is unsigned;
  SmartScreen may warn. It predates current safety fixes.
- **`raster` is not found:** the installer does not modify PATH. Use the Start
  menu shortcut or run the executable by its full path. Source builds produce
  `target/release/raster` (or `target\release\raster.exe` on Windows).
- **A shortcut does not reach Raster:** terminals and multiplexers can consume
  keys such as `Ctrl+S` and `Ctrl+Q`. See the
  [shortcut reference](docs/SHORTCUTS.md) for alternatives.

To check a source build without opening the interactive editor:

```sh
cargo run --offline --locked --bin raster -- --no-config --health
cargo run --offline --locked --bin raster -- --no-config --no-session --no-lsp \
  --replay examples/replay.txt --dump-screen screen.txt
```

## How the prompt works

Raster runs inside your terminal; it is not a terminal emulator. The prompt
passes other commands to the system shell. Its built-in `cd` persists between
commands, but environment changes made by external commands do not. See the
[shell guide](docs/SHELL.md).

## Editor shortcuts

| Action | Keys |
| --- | --- |
| Save / quit | `Ctrl+S` / `Ctrl+Q` |
| Open / new buffer | `Ctrl+O` / `Ctrl+N` |
| Undo / redo | `Ctrl+Z` / `Ctrl+Y` |
| Find / replace | `Ctrl+F` / `Ctrl+R` |
| Files / commands | `Ctrl+P` / `Ctrl+Shift+P` |
| Help / cancel | `F1` / `Esc` |

See the [full shortcut reference](docs/SHORTCUTS.md) and
[configuration guide](docs/CONFIG.md). Language servers and system clipboard
integration are opt-in.

## Project status

Raster is under development. Full Arabic shaping and bidirectional rendering,
real language-server testing, and interactive Windows, macOS, and Termux
validation remain open. See [known limitations](docs/LIMITATIONS.md) and the
[platform matrix](docs/PLATFORMS.md).

## Contributing

Start with the [contributing guide](CONTRIBUTING.md), then run these checks
from the repository root:

```sh
cargo fmt -p raster -- --check
cargo clippy --offline --locked -p raster --all-targets -- -D warnings
cargo test --offline --locked
```

## Documentation

The [documentation index](docs/README.md) lists every guide. Common starting
points:

- [Shell](docs/SHELL.md)
- [Configuration](docs/CONFIG.md)
- [Shortcuts](docs/SHORTCUTS.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Packaging](docs/PACKAGING.md)
- [Contributing](CONTRIBUTING.md)
- [Security](SECURITY.md)

## License

Raster is [MIT licensed](LICENSE). See [third-party notices](THIRD_PARTY_NOTICES.md).
