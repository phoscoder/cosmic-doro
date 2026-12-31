<p align="center"><img src="res/icons/io.github.phoscoder.CosmicDoro.svg" width="128"></p>
<h2 align="center">Cosmic Doro</h2>
<p align="center"><em>A cosmic pomodoro focus timer for the COSMIC™ desktop, written in Rust.</em></p>

Inspired by [Concentré](https://github.com/vjousse/concentre), rebuilt in Rust.

## Features

- **Theme styles**, switched live in Settings, each with its own colors, type, borders and shadows
  (see [Theme styles](#theme-styles)), plus a choice of font, text size and corners.
- **Panel applet**, native to COSMIC (it follows your accent color and light/dark mode): a progress ring (plus remaining time) sits in your panel or dock; click it for a
  popup with start/pause, restart, skip, today's progress and a shortcut to reports.
- **Tray icon** (via COSMIC's Status Area): a live progress ring in the phase color. Left-click opens the
  window, middle-click starts/pauses, and the menu has start/pause, skip, restart, reset, shortcuts to Reports and Settings. It keeps the timer and notifications running after you close the
  window, and can start at login.
- **COSMIC desktop notifications** when a phase ends, with a *Start break / Start focus* action button
  and optional sound.
- **Focus, short break and long break** with configurable durations, rounds and auto-start.
- **Reports**: today vs. daily goal, current and best streaks, last 7 days chart with goal line,
  18-week activity heatmap, focus-by-hour chart (find your peak hour), personal
  bests and recent sessions.
- Stopwatch-style ring whose color warms up as a focus session nears its end.

The window and the applet share one timer: either one can run alone, and whichever notices first that
a phase has ended completes it (atomic claim file, so you never get duplicate notifications or log entries).

## Theme styles

Choose a style in Settings: System (light or dark with your desktop), Soft Neubrutalism, Neubrutalism,
Editorial, Minimal / Swiss, Glassmorphism, Hand Drawn, Terminal or Linear Dark.

The fonts each style needs ship with the app. You can also pick any installed font, or drop `.ttf` / `.otf`
files into `~/.local/share/cosmic-doro/fonts/` and restart the app.

## Keyboard shortcuts

| Keys | Action |
| --- | --- |
| Ctrl+T, Ctrl+R, Ctrl+S | Timer, Reports, Settings |
| Ctrl+B | Collapse the sidebar |
| Ctrl++, Ctrl+-, Ctrl+0 | Larger, smaller, default text |
| Ctrl+Q | Quit |

## Install

Requires Rust (stable), `clang`, `cmake`, `pkg-config` and the development packages for Wayland, xkbcommon
(with X11), fontconfig and Vulkan.

```sh
./install.sh            # builds in release mode and installs into ~/.local
./install.sh uninstall
```

Then add the applet: **Settings → Desktop → Panel → Configure panel applets → Add applet → Cosmic Doro**.

You can also open the window on a specific page: `cosmic-doro --reports` or `cosmic-doro --settings`.

## Files

| What | Where |
| --- | --- |
| Settings | `~/.config/cosmic-doro/settings.json` |
| Theme style, fonts and text size | `~/.config/cosmic-doro/ui.json` |
| Live timer state | `~/.local/state/cosmic-doro/timer.json` |
| Session history | `~/.local/share/cosmic-doro/history.jsonl` |

## Development

```sh
cargo run --bin cosmic-doro
cargo run -p cosmic-doro-applet      # runs as a floating window outside the panel
cargo test --workspace
```

The UI tests run the real window headlessly, so they need no display.

| Crate | What |
| --- | --- |
| `cosmic-doro` (root) | The window, on [gpui-kit](https://gpui-kit.com/), and the tray icon |
| `applet/` | The panel applet, on libcosmic, which embedding in the COSMIC panel requires |
| `core/` | Timer engine, settings, history and notifications, shared by all three |

Bundled fonts are under the SIL Open Font License: Barlow, Fira Sans, IBM Plex Mono, IBM Plex Serif, Kalam,
Poppins and Space Mono.
