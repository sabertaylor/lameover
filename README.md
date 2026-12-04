# lameover

What is lameover? Lameover is a nag for those who want to play video games less.

Lameover is being distributed as source code only.

It should be feature complete. Ping me ( https://batleg.com/saber/ ) if there are any bugs or platform regressions.

## Building and running

Lameover runs on Windows and Linux. It needs the .NET 11 SDK.

    dotnet run --project lameover/lameover

On Linux, spoken nags use speech-dispatcher (`spd-say`) or `espeak-ng`, and the beep uses `paplay` or `pw-play`.
