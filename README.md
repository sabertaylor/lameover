# Game Nag

What is Game Nag? Game Nag is a nag for those who want to play video games less.

You give it the process names of your games. While any of them is running, Game Nag counts the minutes. Each time your total passes another interval (30 minutes unless you change it), it plays an alert sound and says out loud how long you have been playing. Each progress bar turns from green to yellow to red, then black, as more intervals pass. The times reset to 0 on a new day.

![Game Nag watching a game, with a progress bar for the game and one for the total](docs/images/gamenag-screenshot.png)

## Renamed from "Lame Over"

This app was previously called "Lame Over" (lameover). It has been renamed to "Game Nag" out of respect for people with disabilities and to avoid ableist language.

## Running a release

Download the file for your system from the GitHub release: `gamenag-1.2.0-win-x64.zip` or `gamenag-1.2.0-linux-x64.tar.bz2`. Each holds a single program and the license; there is no runtime to install.

### Windows (x64)

1. Extract `gamenag-1.2.0-win-x64.zip`.
2. Run `gamenag.exe` in the extracted `gamenag-1.2.0-win-x64` folder.

The program is not signed, so Windows SmartScreen may show "Windows protected your PC". Choose **More info**, then **Run anyway**.

### Linux (x64)

1. Extract the archive and start the program:

        tar -xjf gamenag-1.2.0-linux-x64.tar.bz2
        ./gamenag-1.2.0-linux-x64/gamenag

   The release is built on a recent distribution and needs glibc 2.43 or newer. On an older system, build it from source instead (see below).
2. Spoken nags use speech-dispatcher (`spd-say`) or `espeak-ng`, which most desktop installs already include. If you hear no speech, install one of them (for example `sudo apt install speech-dispatcher`). The alert sound uses `paplay` or `pw-play`, which most desktops already have. Without them Game Nag still runs, just silently.

Settings are saved in `%APPDATA%\gamenag` on Windows and `~/.config/gamenag` on Linux. Settings from the older .NET version and from "Lame Over" are picked up automatically.

## Building and running

Game Nag is written in Rust with the [Slint](https://slint.dev) UI toolkit, and runs on Windows and Linux. It needs a Rust toolchain from https://rustup.rs.

    cd gamenag
    cargo run

Run the tests with `cargo test`.

On Linux, building needs `pkg-config` and the fontconfig development files (for example `sudo apt install pkg-config libfontconfig-dev`).

### Making a release

On Linux:

    cd gamenag
    cargo build --release
    mkdir gamenag-1.2.0-linux-x64
    cp target/release/gamenag gpl-3.0.txt gamenag-1.2.0-linux-x64/
    strip gamenag-1.2.0-linux-x64/gamenag
    tar -cjf gamenag-1.2.0-linux-x64.tar.bz2 gamenag-1.2.0-linux-x64

On Windows, in PowerShell with the MSVC toolchain. Linking the C runtime statically means users do not need the Visual C++ Redistributable:

    cd gamenag
    $env:RUSTFLAGS = "-C target-feature=+crt-static"
    cargo build --release
    mkdir gamenag-1.2.0-win-x64
    copy target\release\gamenag.exe, gpl-3.0.txt gamenag-1.2.0-win-x64\
    Compress-Archive gamenag-1.2.0-win-x64 gamenag-1.2.0-win-x64.zip

The obsolete .NET version is archived in `gamenag-old-dotnet`.
