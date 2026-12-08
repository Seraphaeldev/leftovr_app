# leftovr

A refined, **100% offline-first** desktop app for keeping track of what's inside
your fridge and what to cook next. No account, no network calls, no telemetry —
everything runs locally and works on a plane. Designed with a
philosophy: system greys, generous whitespace, hairline dividers, pill controls,
soft layered depth and subtle spring motion. The interface is strictly black and
white, with a matching monochrome tray logo on Linux and Windows. A short, quiet entrance
opens the app, and Bloc/Cubit state management keeps rebuilds fast and scoped.

## Run on Linux

Requires Flutter and a Rust toolchain (`cargo`) for the local core library.

Build (on first run or whenever the sources changed) and launch:

```bash
cd /path/to/leftovr
./run_linux.sh
```

`run_linux.sh` builds the Rust core, rebuilds the Flutter bundle automatically
when `lib/`, `assets/`, `linux/`, `rust_core/`, `pubspec.yaml` or `pubspec.lock`
is newer than the existing bundle, and copies `libleftovr_core.so` into the
bundle. This script only affects runs from the source checkout; if you installed
the app, see [Updating an installed build](#updating-an-installed-build).

To build manually:

```bash
(cd rust_core && cargo build --release)
flutter build linux --release
cp rust_core/target/release/libleftovr_core.so build/linux/x64/release/bundle/lib/
```

Then launch directly:

```bash
./build/linux/x64/release/bundle/leftovr
```

Development mode with hot reload:

```bash
flutter run -d linux
```

Optional — register the app (with its icon) in your desktop menu:

```bash
cmake --install build/linux/x64/release --prefix ~/.local
```

## Run on Windows

Flutter cannot cross-compile a Windows binary from Linux, so build the `.exe`
on a Windows machine with Flutter installed. Double-click `build_windows.bat`.
It builds the release and produces:

- `build\leftovr-windows\` — portable folder
- `build\leftovr-windows.zip` — ready to share

Extract the zip anywhere and run **Run leftovr.bat**. No admin rights needed.

Requirements: Flutter SDK, Visual Studio 2022 with the **Desktop development
with C++** workload, and Windows 10/11.

Optional: compile `windows\installer.iss` with
[Inno Setup](https://jrsoftware.org/isinfo.php) to produce a Start-menu
installer with an uninstaller.

## Logo

The source artwork is `artwork/icon.svg`. Derived assets:

- `linux/assets/leftovr.png` — window icon + desktop entry icon
- `windows/runner/resources/app_icon.ico` — embedded Windows executable icon
- `web/icons/*`, `web/favicon.png` — web preview icons

## Features

- **100% offline-first** — no network, account, cloud sync or telemetry; all
  data stays on your machine.
- **Quick entry** — type `2 milk 3d` and press Enter; quantity, unit, expiry and
  category are parsed locally with a live preview.
- **Three-pane workspace** — filters, inventory, and recipe planning on one screen.
- **Offline recipes** — ten built-in recipes scored against your stock; planned
  meals become a Markdown shopping list of only what's missing.
- **Expiry alerts** — a lightweight in-app timer plus a small CLI/systemd report.
- **Strict monochrome UI** — light/dark toggle saved between runs, keyboard
  shortcuts, and a responsive layout.
- **Local persistence** — `shared_preferences` with a JSON mirror for the CLI;
  `flutter_bloc`/`equatable` keep rebuilds scoped.

## Project architecture

leftovr is one Flutter desktop app with a deliberately small dependency surface:
no HTTP client, no database engine and no sync service. The Flutter/Dart UI is
shared by both platforms; a small Rust core (`rust_core/`) handles quick-entry
parsing, recipe matching, shopping-list computation, and expiry reporting, loaded
locally via Dart FFI. `linux/` and `windows/` are thin native runner shells that
only host the Flutter engine, provide the window, and embed the icon.

### Layout

```
lib/
├── main.dart                 app entry; injects SharedPreferences, theme, screens
├── theme.dart                strict monochrome light/dark palettes and text styles
├── cubit/
│   └── fridge_cubit.dart     single source of truth: state, actions, persistence
├── models/                   pure data classes (no Flutter dependency)
│   ├── fridge_item.dart      inventory item, category, expiry status, JSON codec
│   ├── meal_plan.dart        planned meal: recipe id, servings, slot
│   └── recipe.dart           built-in catalog of ten recipes + ingredients
├── services/                 local business logic (UI-facing Dart wrappers)
│   ├── quick_entry.dart      quick-entry wrapper over the Rust core
│   ├── recipe_matcher.dart   recipe matching wrapper over the Rust core
│   ├── markdown_export.dart  shopping-list/Markdown wrapper over the Rust core
│   ├── inventory_file.dart   JSON mirror at ~/.leftovr/inventory.json
│   ├── expiry.dart           expiry report wrapper shared by app and CLI
│   └── rust_bridge.dart      Dart FFI loader/bindings for the Rust core
├── screens/
│   ├── splash_screen.dart    dot-matrix boot animation (tap to skip)
│   └── home_screen.dart      three-pane workspace + global keyboard shortcuts
└── widgets/
    ├── navigation_pane.dart  search, filters and category rail
    ├── quick_entry.dart      quick-entry bar with live preview
    ├── add_item_sheet.dart   full add/edit item dialog
    ├── planning_pane.dart    Recipes / Plan / List tabs
    └── decorations.dart      monochrome cards, badges, TrayMark artwork

bin/expiry.dart               standalone CLI entry point (dart compile exe)
scripts/leftovr-expiry.*      systemd service and daily timer units
arch/PKGBUILD, rebuild.sh     Arch package, wrapper launcher, compiled CLI
linux/, windows/              native runners, desktop entry, embedded icons
rust_core/                    Rust core library (FFI) for parsing/matching/expiry
artwork/ → assets/            SVG sources → derived PNG/ICO assets
test/widget_test.dart         widget and logic regression tests
```

### Data flow

Widgets read from one `FridgeCubit` and call its methods; the cubit updates an
`Equatable` `FridgeState` and persists it. `BlocBuilder.buildWhen` keeps rebuilds
scoped to the slice of state each pane actually uses.

```
quick entry / add dialog ──► FridgeCubit ──► FridgeState ──► three panes
                                  │
                                  ├─► SharedPreferences   (canonical store)
                                  └─► ~/.leftovr/inventory.json  (mirror)
                                              │
                                              ▼
                                     bin/expiry.dart ──► CLI / systemd timer
```

Recipe matching and the shopping list are computed on demand from in-memory
state plus the built-in catalog via the local Rust core (FFI); they are never
cached to disk or fetched. The offline boundary is visible in `pubspec.yaml`:
runtime dependencies are `shared_preferences`, `flutter_bloc`, `equatable`,
`cupertino_icons`, and `ffi` for the local Rust core (no network).

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl`/`⌘` + `K` | Focus the quick-entry field |
| `/` | Focus search |
| `Ctrl`/`⌘` + `N` | Open the full Add item dialog |
| `Ctrl`/`⌘` + `D` | Toggle light / dark |
| `Ctrl`/`⌘` + `/` | Show the shortcuts help |

## Quick-entry syntax

- `2 milk 3d` — quantity 2, use within 3 days
- `eggs x6 tomorrow` — six eggs, use tomorrow
- `spinach exp 2026-12-01` — explicit use-by date
- `leftover pasta 1d` — category is inferred from the name
- `bananas` — defaults to one, use within a week

## Expiry CLI and system timer

The app mirrors the inventory to `~/.leftovr/inventory.json` (override with
`LEFTOVR_DATA_DIR`). A small CLI reads it (uses the same Rust core; build it
first with `cargo build --release` in `rust_core/`, or run `./run_linux.sh` once):

```bash
cd /path/to/leftovr
dart run bin/expiry.dart          # plain-text report
dart run bin/expiry.dart --json   # machine-readable
```

For a daily notification with systemd, install the two units from `scripts/`:

```bash
mkdir -p ~/.config/systemd/user
cp scripts/leftovr-expiry.* ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now leftovr-expiry.timer
```

The Arch package installs a standalone `leftovr-expiry` CLI and the Rust core
library at `/opt/leftovr`; the timer runs that local binary. From a source
checkout without the package, change `ExecStart` to `dart run <repo>/bin/expiry.dart`.
Nothing leaves your computer.

## Install on Arch 

A prebuilt package is produced by `arch/rebuild.sh`:

```bash
cd /path/to/leftovr/arch
./rebuild.sh
sudo pacman -U ./leftovr-1.0.0-1-x86_64.pkg.tar.zst
```

### Updating an installed build

The desktop launcher (`Exec=leftovr`) runs the packaged copy in `/opt/leftovr`,
**not** the source checkout. After pulling changes, rebuild and reinstall the
package, or the app will keep running the code it was installed with:

```bash
./arch/rebuild.sh
sudo pacman -U ./arch/leftovr-1.0.0-1-x86_64.pkg.tar.zst
```

Then quit any running window and relaunch `leftovr`. Running `./run_linux.sh`
or `flutter run` from the repo does not update the installed copy.

<img width="1920" height="1080" alt="Screenshot_20261120_145134" src="https://github.com/user-attachments/assets/75b1a537-495a-4c0c-bbe3-32e6c7a710e2" />
<img width="1920" height="1080" alt="Screenshot_20261121_014312" src="https://github.com/user-attachments/assets/76b05e18-24cc-440a-ba3d-3ee93a8f9a53" />
<img width="1920" height="1080" alt="leftovr" src="https://github.com/user-attachments/assets/5ec2199a-58d0-4d03-bdb4-f0e7e09faa46" />




## License

Apache License 2.0 — Copyright 2026 Seraphael. See `LICENSE`.
