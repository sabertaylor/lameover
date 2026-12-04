use chrono::NaiveDate;

/// The row that sums the time of every other watched process. It is always the last row.
pub const TOTAL: &str = "Total";

pub const DEFAULT_NAG_INTERVAL_MINUTES: u32 = 30;

/// One watched process and the time it has run today.
#[derive(Debug, Clone, PartialEq)]
pub struct Diversion {
    pub process: String,
    pub elapsed_seconds: u32,
}

impl Diversion {
    pub fn new(process: &str, elapsed_seconds: u32) -> Self {
        Diversion { process: process.to_string(), elapsed_seconds }
    }

    pub fn minutes_used(&self) -> String {
        format!("{}m", self.elapsed_seconds / 60)
    }
}

/// The progress bar color: it darkens as more nag intervals pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarningLevel {
    Green,
    Yellow,
    Red,
    Black,
}

#[derive(Debug, Clone)]
pub struct Diversions {
    /// Always ends with the "Total" row.
    pub processes: Vec<Diversion>,
    /// Never 0.
    nag_interval_in_minutes: u32,
    /// The day the clocks were last reset.
    pub today: NaiveDate,
}

impl Default for Diversions {
    fn default() -> Self {
        Diversions {
            processes: vec![Diversion::new(TOTAL, 0)],
            nag_interval_in_minutes: DEFAULT_NAG_INTERVAL_MINUTES,
            today: NaiveDate::MIN,
        }
    }
}

impl Diversions {
    /// Builds from saved settings, restoring the rules the rest of the code relies on:
    /// exactly one "Total", at the end, and a nag interval above 0.
    pub fn from_saved(processes: Vec<Diversion>, nag_interval_in_minutes: u32, today: NaiveDate) -> Self {
        let mut total = None;
        let mut others = Vec::with_capacity(processes.len());
        for diversion in processes {
            if diversion.process == TOTAL {
                total.get_or_insert(diversion);
            } else {
                others.push(diversion);
            }
        }
        others.push(total.unwrap_or_else(|| Diversion::new(TOTAL, 0)));

        let interval = if nag_interval_in_minutes == 0 { DEFAULT_NAG_INTERVAL_MINUTES } else { nag_interval_in_minutes };
        Diversions { processes: others, nag_interval_in_minutes: interval, today }
    }

    pub fn nag_interval_in_minutes(&self) -> u32 {
        self.nag_interval_in_minutes
    }

    /// Ignored if `minutes` is 0.
    pub fn set_nag_interval(&mut self, minutes: u32) {
        if minutes > 0 {
            self.nag_interval_in_minutes = minutes;
        }
    }

    fn completed_intervals(&self, diversion: &Diversion) -> u32 {
        diversion.elapsed_seconds / 60 / self.nag_interval_in_minutes
    }

    /// How far through the current interval the diversion is, from 0.0 to 0.99.
    pub fn completion(&self, diversion: &Diversion) -> f32 {
        let percent = (100.0 * f64::from(diversion.elapsed_seconds) / 60.0 / f64::from(self.nag_interval_in_minutes)) as u64;
        (percent % 100) as f32 / 100.0
    }

    pub fn warning_level(&self, diversion: &Diversion) -> WarningLevel {
        match self.completed_intervals(diversion) {
            0 => WarningLevel::Green,
            1 => WarningLevel::Yellow,
            2 => WarningLevel::Red,
            _ => WarningLevel::Black,
        }
    }

    fn total_index(&self) -> usize {
        self.processes.len() - 1
    }

    /// Adds a process to watch, just before "Total". Blank names and a second "Total" are ignored.
    pub fn add_diversion(&mut self, process: &str) {
        let process = process.trim();
        if process.is_empty() || process == TOTAL {
            return;
        }
        let index = self.total_index();
        self.processes.insert(index, Diversion::new(process, 0));
    }

    /// "Total" cannot be removed.
    pub fn remove_diversion(&mut self, index: usize) {
        if index < self.total_index() {
            self.processes.remove(index);
        }
    }

    pub fn watched_lowercase(&self) -> Vec<String> {
        self.processes.iter().map(|d| d.process.to_lowercase()).collect()
    }

    /// Adds `seconds` to every diversion named in `active` (lowercase), and to "Total" for each of them.
    /// On a new day the clocks are reset instead.
    ///
    /// Returns the total minutes to nag the user about, if "Total" just passed another interval.
    pub fn add_time(&mut self, active: &[String], seconds: u32, today: NaiveDate) -> Option<u32> {
        if self.reset_if_new_day(today) {
            return None;
        }

        let total_index = self.total_index();
        let intervals_before = self.completed_intervals(&self.processes[total_index]);

        for index in 0..self.processes.len() {
            let name = self.processes[index].process.to_lowercase();
            for _ in active.iter().filter(|a| **a == name) {
                self.add_seconds(index, seconds);
                if index != total_index {
                    self.add_seconds(total_index, seconds);
                }
            }
        }

        let total = &self.processes[total_index];
        (self.completed_intervals(total) != intervals_before).then_some(total.elapsed_seconds / 60)
    }

    fn add_seconds(&mut self, index: usize, seconds: u32) {
        let diversion = &mut self.processes[index];
        diversion.elapsed_seconds = diversion.elapsed_seconds.saturating_add(seconds);
    }

    /// Returns true if `today` is a later day than the last reset, and the clocks were cleared.
    pub fn reset_if_new_day(&mut self, today: NaiveDate) -> bool {
        if today > self.today {
            for diversion in &mut self.processes {
                diversion.elapsed_seconds = 0;
            }
            self.today = today;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    fn started(day_number: u32) -> Diversions {
        let mut d = Diversions::default();
        d.reset_if_new_day(day(day_number));
        d
    }

    #[test]
    fn add_keeps_total_last_and_remove_spares_total() {
        let mut d = started(1);
        d.add_diversion("game");
        d.add_diversion("Total");
        d.add_diversion("  ");
        d.add_diversion("other");
        let names: Vec<_> = d.processes.iter().map(|p| p.process.as_str()).collect();
        assert_eq!(names, ["game", "other", "Total"]);

        d.remove_diversion(2);
        assert_eq!(d.processes.len(), 3);
        d.remove_diversion(0);
        assert_eq!(d.processes[0].process, "other");
    }

    #[test]
    fn time_goes_to_matching_process_and_total() {
        let mut d = started(1);
        d.add_diversion("Game");
        d.add_diversion("Other");
        assert_eq!(d.add_time(&["game".to_string()], 5, day(1)), None);
        assert_eq!(d.processes[0].elapsed_seconds, 5);
        assert_eq!(d.processes[1].elapsed_seconds, 0);
        assert_eq!(d.processes[2].elapsed_seconds, 5);
    }

    #[test]
    fn nags_when_total_passes_an_interval() {
        let mut d = started(1);
        d.set_nag_interval(1);
        d.add_diversion("game");
        let active = ["game".to_string()];
        for _ in 0..11 {
            assert_eq!(d.add_time(&active, 5, day(1)), None);
        }
        assert_eq!(d.add_time(&active, 5, day(1)), Some(1));
        assert_eq!(d.warning_level(&d.processes[1]), WarningLevel::Yellow);
    }

    #[test]
    fn new_day_resets_clocks() {
        let mut d = started(1);
        d.add_diversion("game");
        d.add_time(&["game".to_string()], 600, day(1));
        assert_eq!(d.add_time(&["game".to_string()], 5, day(2)), None);
        assert!(d.processes.iter().all(|p| p.elapsed_seconds == 0));
        assert_eq!(d.today, day(2));
    }

    #[test]
    fn completion_and_colors() {
        let mut d = started(1);
        d.set_nag_interval(10);
        let at = |s| Diversion::new("x", s);
        assert_eq!(d.completion(&at(300)), 0.5);
        assert_eq!(d.warning_level(&at(300)), WarningLevel::Green);
        assert_eq!(d.completion(&at(900)), 0.5);
        assert_eq!(d.warning_level(&at(1800)), WarningLevel::Black);
        assert_eq!(at(3599).minutes_used(), "59m");
    }

    #[test]
    fn from_saved_repairs_order_and_interval() {
        let d = Diversions::from_saved(
            vec![Diversion::new(TOTAL, 7), Diversion::new("game", 3), Diversion::new(TOTAL, 9)],
            0,
            day(1),
        );
        assert_eq!(d.processes, [Diversion::new("game", 3), Diversion::new(TOTAL, 7)]);
        assert_eq!(d.nag_interval_in_minutes(), DEFAULT_NAG_INTERVAL_MINUTES);
    }
}
