# Game Nag

What is Game Nag? Game Nag is a nag for those who want to play video games less.

## Renamed from "Lame Over"

This app was previously called "Lame Over" (lameover). It has been renamed to "Game Nag" out of respect for people with disabilities and to avoid ableist language.

## Running a release

Download the zip for your system from the GitHub release, e.g. `gamenag-1.1.0-win-x64.zip` or `gamenag-1.1.0-linux-x64.zip`. Both need the .NET 11 Runtime (the plain runtime; the Desktop Runtime is not needed), available from https://dotnet.microsoft.com/download/dotnet/11.0. The help text and starting settings ship next to the program, so keep the extracted folder together.

### Windows (x64)

1. Install the .NET 11 Runtime for Windows x64. If it is missing, Game Nag shows a prompt with a download link when you start it.
2. Extract `gamenag-1.1.0-win-x64.zip`.
3. Run `gamenag.exe` in the extracted `gamenag-1.1.0-win-x64` folder.

The program is not signed, so Windows SmartScreen may show "Windows protected your PC". Choose **More info**, then **Run anyway**.

### Linux (x64)

1. Install the .NET 11 Runtime, from your distribution's packages where available (for example `sudo apt install dotnet-runtime-11.0` on Ubuntu) or from the link above.
2. Extract the zip and start the program:

        unzip gamenag-1.1.0-linux-x64.zip
        ./gamenag-1.1.0-linux-x64/gamenag

   If your archive tool did not keep the execute permission, run `chmod +x gamenag-1.1.0-linux-x64/gamenag` first.
3. Spoken nags use speech-dispatcher (`spd-say`) or `espeak-ng`, which most desktop installs already include. If you hear no speech, install one of them (for example `sudo apt install speech-dispatcher`). The alert sound uses `paplay` or `pw-play`, which most desktops already have. Without them Game Nag still runs, just silently.

Settings are saved in `%APPDATA%\gamenag` on Windows and `~/.config/gamenag` on Linux.

## Building and running

Game Nag runs on Windows and Linux. It needs the .NET 11 SDK.

    dotnet run --project gamenag/gamenag

On Linux, spoken nags use speech-dispatcher (`spd-say`) or `espeak-ng`, and the beep uses `paplay` or `pw-play`.
