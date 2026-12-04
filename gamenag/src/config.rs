//! Saves and loads the settings as XML, in the same format as the .NET version of Game Nag,
//! so existing settings carry over.

use std::fs;
use std::io;
use std::path::PathBuf;

use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use serde::{Deserialize, Serialize};

use crate::diversions::{DEFAULT_NAG_INTERVAL_MINUTES, Diversion, Diversions};

const FILE_NAME: &str = "configuration.xml";

#[derive(Serialize, Deserialize)]
#[serde(rename = "Diversions")]
struct XmlDiversions {
    #[serde(rename = "Processes", default)]
    processes: XmlProcesses,
    #[serde(rename = "NagIntervalInMinutes", default = "default_interval")]
    nag_interval_in_minutes: u32,
    #[serde(rename = "Today", default)]
    today: String,
}

#[derive(Serialize, Deserialize, Default)]
struct XmlProcesses {
    #[serde(rename = "Process", default)]
    process: Vec<XmlProcess>,
}

#[derive(Serialize, Deserialize)]
struct XmlProcess {
    #[serde(rename = "Process", default)]
    process: String,
    #[serde(rename = "ElapsedSeconds", default)]
    elapsed_seconds: u32,
}

fn default_interval() -> u32 {
    DEFAULT_NAG_INTERVAL_MINUTES
}

/// %APPDATA%\<app> on Windows, ~/.config/<app> on Linux.
fn config_file(app: &str) -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join(app).join(FILE_NAME))
}

/// Loads the user's settings, or the ones saved before the app was renamed from "Lame Over",
/// or fresh settings if there are none.
pub fn load() -> Diversions {
    let candidates = [config_file("gamenag"), config_file("lameover")];
    let Some(path) = candidates.into_iter().flatten().find(|p| p.is_file()) else {
        return Diversions::default();
    };

    match fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|text| parse(&text)) {
        Ok(diversions) => diversions,
        Err(error) => {
            // Keep a copy, since saving on exit replaces the unreadable file.
            let backup = path.with_extension("xml.bak");
            eprintln!("Could not read {}: {error}. Starting fresh; a copy was kept at {}.", path.display(), backup.display());
            let _ = fs::copy(&path, &backup);
            Diversions::default()
        }
    }
}

pub fn save(diversions: &Diversions) -> io::Result<()> {
    let path = config_file("gamenag").ok_or_else(|| io::Error::other("no configuration directory on this system"))?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, to_xml(diversions).map_err(io::Error::other)?)
}

fn parse(text: &str) -> Result<Diversions, String> {
    let xml: XmlDiversions = quick_xml::de::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let processes = xml
        .processes
        .process
        .into_iter()
        .map(|p| Diversion { process: p.process, elapsed_seconds: p.elapsed_seconds })
        .collect();
    Ok(Diversions::from_saved(processes, xml.nag_interval_in_minutes, parse_today(&xml.today)))
}

fn to_xml(diversions: &Diversions) -> Result<String, String> {
    let xml = XmlDiversions {
        processes: XmlProcesses {
            process: diversions
                .processes
                .iter()
                .map(|d| XmlProcess { process: d.process.clone(), elapsed_seconds: d.elapsed_seconds })
                .collect(),
        },
        nag_interval_in_minutes: diversions.nag_interval_in_minutes(),
        today: format_today(diversions.today),
    };

    let mut text = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
    let mut serializer = quick_xml::se::Serializer::new(&mut text);
    serializer.indent(' ', 2);
    xml.serialize(serializer).map_err(|e| e.to_string())?;
    text.push('\n');
    Ok(text)
}

/// Reads a date such as "2015-03-09T00:00:00-07:00". The date is taken as written, without converting
/// time zones, so a daylight saving change cannot move it to the previous day.
fn parse_today(text: &str) -> NaiveDate {
    let text = text.trim();
    DateTime::parse_from_rfc3339(text)
        .map(|d| d.date_naive())
        .or_else(|_| NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M:%S%.f").map(|d| d.date()))
        .or_else(|_| NaiveDate::parse_from_str(text, "%Y-%m-%d"))
        .unwrap_or(NaiveDate::MIN)
}

/// Writes local midnight with its offset, as .NET did.
fn format_today(today: NaiveDate) -> String {
    let midnight = today.and_time(NaiveTime::MIN);
    match Local.from_local_datetime(&midnight).earliest() {
        Some(local) => local.format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
        None => midnight.format("%Y-%m-%dT%H:%M:%S").to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOTNET_FILE: &str = "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>
<Diversions xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\">
  <Processes>
    <Process>
      <Process>steam</Process>
      <WarningLevelColor>Black</WarningLevelColor>
      <ElapsedSeconds>125</ElapsedSeconds>
    </Process>
    <Process>
      <Process>Total</Process>
      <ElapsedSeconds>125</ElapsedSeconds>
    </Process>
  </Processes>
  <NagIntervalInMinutes>45</NagIntervalInMinutes>
  <Today>2015-03-09T00:00:00-07:00</Today>
</Diversions>";

    #[test]
    fn reads_dotnet_file() {
        let d = parse(DOTNET_FILE).unwrap();
        assert_eq!(d.processes, [Diversion { process: "steam".into(), elapsed_seconds: 125 }, Diversion { process: "Total".into(), elapsed_seconds: 125 }]);
        assert_eq!(d.nag_interval_in_minutes(), 45);
        assert_eq!(d.today, NaiveDate::from_ymd_opt(2015, 3, 9).unwrap());
    }

    #[test]
    fn round_trips() {
        let original = parse(DOTNET_FILE).unwrap();
        let text = to_xml(&original).unwrap();
        let again = parse(&text).unwrap();
        assert_eq!(again.processes, original.processes);
        assert_eq!(again.nag_interval_in_minutes(), 45);
        assert_eq!(again.today, original.today);
    }

    #[test]
    fn missing_parts_get_defaults() {
        let d = parse("<Diversions><Processes /></Diversions>").unwrap();
        assert_eq!(d.processes, [Diversion { process: "Total".into(), elapsed_seconds: 0 }]);
        assert_eq!(d.nag_interval_in_minutes(), DEFAULT_NAG_INTERVAL_MINUTES);
        assert_eq!(d.today, NaiveDate::MIN);
        // .NET's DateTime.MinValue, written when Today was never set.
        assert_eq!(parse_today("0001-01-01T00:00:00"), NaiveDate::from_ymd_opt(1, 1, 1).unwrap());
        assert_eq!(parse_today("garbage"), NaiveDate::MIN);
    }
}
