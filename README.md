# Game Nag

What is Game Nag? Game Nag is a nag for those who want to play video games less.

## Renamed from "Lame Over"

This app was previously called "Lame Over" (lameover). It has been renamed to "Game Nag" out of respect for people with disabilities and to avoid ableist language.

## Building and running

Game Nag runs on Windows and Linux. It needs the .NET 11 SDK.

    dotnet run --project gamenag/gamenag

On Linux, spoken nags use speech-dispatcher (`spd-say`) or `espeak-ng`, and the beep uses `paplay` or `pw-play`.
