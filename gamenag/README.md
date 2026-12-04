# Game Nag: developer notes

A guide to the Rust code. For running and releasing the app, see the [main README](../README.md).

## Files

    gamenag/
    ├── Cargo.toml          Dependencies and the app version
    ├── build.rs            Compiles ui/app.slint into Rust code at build time
    ├── help.txt            Help text, built into the program with include_str!
    ├── gpl-3.0.txt         License, shipped in releases
    ├── ui/
    │   └── app.slint       The windows: MainWindow and HelpWindow
    └── src/
        ├── main.rs         Startup, UI callbacks, saving on exit
        ├── diversions.rs   The rules: timing, intervals, colors, daily reset
        ├── config.rs       Loading and saving configuration.xml
        ├── process_timer.rs  Background thread that scans running processes
        └── user_alert.rs   The beep and spoken nag, per OS

### `src/main.rs`

Wires everything together:

1. Loads the settings (`config::load`) and resets the clocks if it is a new day.
2. Creates `MainWindow` and fills its `rows` model.
3. Connects the UI callbacks: Add, Remove, Set Interval and Help.
4. Starts the process timer.
5. Runs the event loop. When the main window closes, the loop quits (even if the help window is open) and the settings are saved.

Also here:
- `row_data` turns `Diversions` into a list of `DiversionRow`s for the UI.
- `show_rows` updates only the rows that changed, so the list keeps its scroll position.
- `warning_color` maps a `WarningLevel` to a color.

### `src/diversions.rs`

The app's rules, with no UI or I/O, so it is the easiest place to test changes.

- `Diversion`: one watched process name and the seconds it has run today.
- `Diversions`: the list of diversions, the nag interval in minutes, and the day the clocks were last reset (`today`).

Rules it keeps:
- The **"Total"** row is always present, always last, and cannot be removed. Time added to any other row is added to Total too.
- The nag interval is never 0, so the divisions are safe.
- `add_time` returns `Some(minutes)` when Total passes another interval. The caller then nags the user.
- `reset_if_new_day` zeroes every clock when the date moves forward.
- `completion` (0.0 to 0.99, how far through the current interval) and `warning_level` (green, yellow, red, then black, one step per completed interval) drive the progress bars.

`from_saved` rebuilds these rules from a loaded file: it moves Total to the end, drops duplicate Totals, and replaces an interval of 0.

### `src/config.rs`

Reads and writes `configuration.xml` in the same format as the old .NET version, so existing settings carry over.

- Location: `dirs::config_dir()/gamenag`, which is `%APPDATA%\gamenag` on Windows and `~/.config/gamenag` on Linux.
- Load order: `gamenag/configuration.xml`, then the pre-rename `lameover/configuration.xml`, then fresh defaults.
- The XML structs (`XmlDiversions` and friends) are mapped with serde and quick-xml. Unknown elements, such as the `WarningLevelColor` the .NET app wrote, are ignored.
- `Today` is written like .NET did (`2026-12-04T00:00:00-08:00`). When read, the date is taken as written, without converting time zones, so a daylight saving change can't move it to the previous day.
- If the file can't be read, it is copied to `configuration.xml.bak` before starting fresh, because saving on exit would overwrite it.

### `src/process_timer.rs`

A background thread that wakes every `INTERVAL_SECONDS` (5):

1. Lists running process names with `sysinfo`, before taking the lock, so the UI is never kept waiting on the scan.
2. Locks the shared `Diversions`, works out which watched processes are running, and calls `add_time`.
3. Nags the user if `add_time` asked for it.
4. Calls `on_tick`, which `main.rs` uses to send fresh rows to the UI thread.

Process name matching:
- Names are compared lowercase. On Windows the `.exe` is dropped.
- On Linux the kernel cuts process names to 15 bytes, so a 15-byte running name also matches a longer watched name that starts with it.

### `src/user_alert.rs`

`nag(minutes)` plays a beep and speaks "You have been using all watched processes for N minutes." Neither blocks the caller.

- **Windows:** `MessageBeep(MB_OK)` for the beep, and SAPI's `ISpVoice` through COM for speech, on its own thread. These use the `windows` crate, which is a dependency only on Windows.
- **Linux (and anything not Windows):** starts the first installed program: `paplay` or `pw-play` for the bell sound, and `spd-say` or `espeak-ng` for speech. If none is installed, the alert is skipped silently.

### `ui/app.slint`

- `DiversionRow`: the data for one list row (name, minutes, progress, bar color).
- `MainWindow`: the process list with custom progress bars, the add/remove row, and the interval row. The Rust code sets its properties and handles its callbacks (`add-clicked` and the rest).
- `HelpWindow`: shows `help.txt` as selectable, read-only text in a `ScrollView`.

Slint gotchas met so far:
- An element placed directly in a `Window` without a layout gets no size and doesn't show. Wrap it in a layout.
- `TextEdit` scrolls itself down a few lines when the window first opens, which is why the help window uses a `TextInput` in a `ScrollView` instead.

## Threads and shared state

The `Diversions` live in an `Arc<Mutex<_>>`, shared by the UI thread and the process timer thread.

The UI model (`VecModel`) can only be touched on the UI thread. So the timer thread builds a plain `Vec<DiversionRow>` snapshot and hands it over with `upgrade_in_event_loop`. The UI thread then applies it with `show_rows`.

## Dependencies

| Crate | Used for |
|---|---|
| `slint`, `slint-build` | The UI, and compiling `app.slint` at build time |
| `sysinfo` | Listing running processes |
| `quick-xml`, `serde` | Reading and writing `configuration.xml` |
| `chrono` | Dates for the daily reset and the `Today` value |
| `dirs` | Finding the settings folder |
| `windows` (Windows only) | The beep and speech through Win32 and COM |

## Testing

    cargo test

The tests cover the rules in `diversions.rs`, reading and writing the XML in `config.rs` (including a file written by the .NET app), and, on Linux, name matching and the process scan in `process_timer.rs`.

To check the Windows-only code from Linux without a Windows machine:

    rustup target add x86_64-pc-windows-msvc
    cargo check --target x86_64-pc-windows-msvc

To try the app without touching your real settings on Linux, point it at another settings folder:

    XDG_CONFIG_HOME=/tmp/gamenag-test cargo run
