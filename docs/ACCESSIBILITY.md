# Accessibility

Raster is keyboard-first. Press `F1` for help and `Ctrl+Shift+P` for the
command palette. The [shortcut reference](SHORTCUTS.md) lists commands and
alternatives when a terminal intercepts a key; [configuration](CONFIG.md)
describes keybinding overrides. Mouse reporting can be disabled.

`--no-color` and the `NO_COLOR` environment variable reduce styling. Terminal
font, magnification and contrast are controlled by the terminal application.
Selections and warnings use terminal attributes even without color so they
remain distinguishable where supported.

Raster does not yet provide dedicated screen-reader announcements, a
high-contrast theme system, or full right-to-left layout and Arabic shaping.
Terminal attributes and cursor movement may be interpreted differently by
assistive software; accessibility on real devices remains to be validated.
See [known limitations](LIMITATIONS.md) and [platform status](PLATFORMS.md).
