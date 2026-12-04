using System;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Media;
using System.Runtime.Versioning;
using System.Speech.Synthesis;

namespace lameover
{
    /// <summary>
    /// The beep and spoken message used to nag the user, done the right way for each OS.
    /// </summary>
    public interface IUserAlert
    {
        void Beep();
        void Speak(string text);
    }

    public static class UserAlert
    {
        public static IUserAlert Current { get; } =
            OperatingSystem.IsWindows() ? new WindowsUserAlert() : new LinuxUserAlert();
    }

    [SupportedOSPlatform("windows")]
    internal sealed class WindowsUserAlert : IUserAlert
    {
        public void Beep()
        {
            SystemSounds.Beep.Play();
        }

        public void Speak(string text)
        {
            // Asynchronous, because this is called on the UI thread.
            var synth = new SpeechSynthesizer();
            synth.SpeakCompleted += (sender, e) => synth.Dispose();
            synth.SpeakAsync(text);
        }
    }

    /// <summary>
    /// Uses common command line tools. If none is installed, the alert is silently skipped.
    /// </summary>
    internal sealed class LinuxUserAlert : IUserAlert
    {
        private const string BellSound = "/usr/share/sounds/freedesktop/stereo/bell.oga";

        public void Beep()
        {
            if (File.Exists(BellSound))
            {
                _ = TryStart("paplay", BellSound) || TryStart("pw-play", BellSound);
            }
        }

        public void Speak(string text)
        {
            // speech-dispatcher first (the desktop's configured voice), then espeak-ng directly.
            _ = TryStart("spd-say", text) || TryStart("espeak-ng", text);
        }

        /// <returns>False if the program is not installed.</returns>
        private static bool TryStart(string program, string argument)
        {
            var startInfo = new ProcessStartInfo(program) { UseShellExecute = false };
            startInfo.ArgumentList.Add(argument);

            try
            {
                using (Process.Start(startInfo))
                {
                    return true;
                }
            }
            catch (Win32Exception)
            {
                return false;
            }
        }
    }
}
