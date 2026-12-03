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

## Documentation

- [Shell](docs/SHELL.md)
- [Configuration](docs/CONFIG.md)
- [Shortcuts](docs/SHORTCUTS.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Packaging](docs/PACKAGING.md)
- [Contributing](CONTRIBUTING.md)
- [Security](SECURITY.md)

## License

Raster is [MIT licensed](LICENSE). See [third-party notices](THIRD_PARTY_NOTICES.md).
