use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use chrono::Local;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

use crate::diversions::Diversions;
use crate::user_alert;

pub const INTERVAL_SECONDS: u32 = 5;

/// On Linux the process name comes from /proc/<pid>/stat, which the kernel cuts to 15 bytes.
const LINUX_PROCESS_NAME_LIMIT: usize = 15;

/// Every few seconds, on a background thread, adds time to the watched processes that are running,
/// nags the user when needed, then calls `on_tick` so the UI can refresh.
pub fn start(diversions: Arc<Mutex<Diversions>>, on_tick: impl Fn() + Send + 'static) {
    thread::spawn(move || {
        let mut system = match System::new() {
            Ok(system) => system,
            Err(error) => {
                eprintln!("Cannot watch processes on this system: {error}");
                return;
            }
        };
        loop {
            thread::sleep(Duration::from_secs(INTERVAL_SECONDS.into()));

            // Scan before locking, so the UI is never kept waiting on it.
            let running = running_process_names(&mut system);

            let nag_minutes = {
                let mut diversions = diversions.lock().unwrap();
                let active: Vec<String> = diversions
                    .watched_lowercase()
                    .into_iter()
                    .filter(|watched| running.iter().any(|r| is_match(watched, r)))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                diversions.add_time(&active, INTERVAL_SECONDS, Local::now().date_naive())
            };

            if let Some(minutes) = nag_minutes {
                user_alert::nag(minutes);
            }
            on_tick();
        }
    });
}

/// Lowercase names, without ".exe" on Windows.
fn running_process_names(system: &mut System) -> Vec<String> {
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    system
        .processes()
        .values()
        .map(|process| {
            let name = process.name().to_string_lossy().to_lowercase();
            match name.strip_suffix(".exe") {
                Some(stem) if cfg!(windows) => stem.to_string(),
                _ => name,
            }
        })
        .collect()
}

fn is_match(watched: &str, running: &str) -> bool {
    // A truncated Linux name matches a longer watched name that starts with it.
    watched == running
        || (cfg!(target_os = "linux") && running.len() == LINUX_PROCESS_NAME_LIMIT && watched.starts_with(running))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn matches_truncated_linux_names() {
        assert!(is_match("steam", "steam"));
        assert!(is_match("averylongprocessname", "averylongproces"));
        assert!(!is_match("averylongprocessname", "averylong"));
        assert!(!is_match("steam", "steamwebhelper"));
    }

    #[test]
    fn sees_this_test_process() {
        let names = running_process_names(&mut System::new().unwrap());
        assert!(!names.is_empty());
        assert!(names.iter().any(|n| n.starts_with("gamenag")), "{names:?}");
    }
}
