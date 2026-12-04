//! The beep and spoken message used to nag the user, done the right way for each OS.
//! Both run in the background, so the caller is never blocked.

pub fn nag(total_minutes: u32) {
    platform::beep();
    platform::speak(format!("You have been using all watched processes for {total_minutes} minutes."));
}

#[cfg(windows)]
mod platform {
    use std::thread;

    use windows::Win32::Media::Speech::{ISpVoice, SpVoice};
    use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize};
    use windows::Win32::System::Diagnostics::Debug::MessageBeep;
    use windows::Win32::UI::WindowsAndMessaging::MB_OK;
    use windows::core::HSTRING;

    /// The "Default Beep" system sound, like .NET's SystemSounds.Beep.
    pub fn beep() {
        // MessageBeep plays the sound asynchronously and returns at once.
        let _ = unsafe { MessageBeep(MB_OK) };
    }

    /// Speaks with the Windows speech engine (SAPI), the one System.Speech used.
    pub fn speak(text: String) {
        thread::spawn(move || unsafe {
            if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
                return;
            }
            // In its own scope, so the voice is released before COM is shut down.
            {
                if let Ok(voice) = CoCreateInstance::<_, ISpVoice>(&SpVoice, None, CLSCTX_ALL) {
                    // Without SPF_ASYNC this waits until the sentence has been spoken.
                    let _ = voice.Speak(&HSTRING::from(text), 0, None);
                }
            }
            CoUninitialize();
        });
    }
}

/// Uses common command line tools. If none is installed, the alert is silently skipped.
#[cfg(not(windows))]
mod platform {
    use std::path::Path;
    use std::process::{Command, Stdio};
    use std::thread;

    const BELL_SOUND: &str = "/usr/share/sounds/freedesktop/stereo/bell.oga";

    pub fn beep() {
        if Path::new(BELL_SOUND).exists() {
            start_first(&["paplay", "pw-play"], BELL_SOUND.to_string());
        }
    }

    /// speech-dispatcher first (the desktop's configured voice), then espeak-ng directly.
    pub fn speak(text: String) {
        start_first(&["spd-say", "espeak-ng"], text);
    }

    /// Starts the first of `programs` that is installed.
    fn start_first(programs: &[&str], argument: String) {
        for program in programs {
            let started = Command::new(program)
                .arg(&argument)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
            if let Ok(mut child) = started {
                // Wait in the background, so the finished process doesn't linger as a zombie.
                thread::spawn(move || child.wait());
                return;
            }
        }
    }
}
