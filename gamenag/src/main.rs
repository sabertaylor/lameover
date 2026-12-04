// No console window behind the app in Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod diversions;
mod process_timer;
mod user_alert;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use chrono::Local;
use slint::{CloseRequestResponse, Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};

use diversions::{Diversions, WarningLevel};

slint::include_modules!();

const HELP_TEXT: &str = include_str!("../help.txt");

fn main() -> Result<(), slint::PlatformError> {
    let mut loaded = config::load();
    loaded.reset_if_new_day(Local::now().date_naive());
    let diversions = Arc::new(Mutex::new(loaded));

    let window = MainWindow::new()?;
    let rows = Rc::new(VecModel::<DiversionRow>::default());
    window.set_rows(ModelRc::from(rows.clone()));
    {
        let diversions = diversions.lock().unwrap();
        window.set_interval_text(diversions.nag_interval_in_minutes().to_string().into());
        show_rows(&rows, row_data(&diversions));
    }

    window.on_add_clicked({
        let (diversions, rows, weak) = (diversions.clone(), rows.clone(), window.as_weak());
        move || {
            let window = weak.unwrap();
            let mut diversions = diversions.lock().unwrap();
            diversions.add_diversion(&window.get_process_text());
            show_rows(&rows, row_data(&diversions));
        }
    });

    window.on_remove_clicked({
        let (diversions, rows, weak) = (diversions.clone(), rows.clone(), window.as_weak());
        move || {
            let window = weak.unwrap();
            let Ok(index) = usize::try_from(window.get_selected_index()) else {
                return;
            };
            let mut diversions = diversions.lock().unwrap();
            diversions.remove_diversion(index);
            window.set_selected_index(-1);
            show_rows(&rows, row_data(&diversions));
        }
    });

    window.on_set_interval_clicked({
        let (diversions, rows, weak) = (diversions.clone(), rows.clone(), window.as_weak());
        move || {
            let window = weak.unwrap();
            match window.get_interval_text().trim().parse::<u32>() {
                Ok(minutes) if minutes > 0 => {
                    let mut diversions = diversions.lock().unwrap();
                    diversions.set_nag_interval(minutes);
                    show_rows(&rows, row_data(&diversions));
                }
                _ => window.set_interval_text("NaN".into()),
            }
        }
    });

    let help_window: Rc<RefCell<Option<HelpWindow>>> = Rc::default();
    window.on_help_clicked(move || {
        let mut help_window = help_window.borrow_mut();
        if help_window.is_none() {
            match HelpWindow::new() {
                Ok(created) => {
                    created.set_text(HELP_TEXT.into());
                    *help_window = Some(created);
                }
                Err(error) => {
                    eprintln!("Could not open the help window: {error}");
                    return;
                }
            }
        }
        if let Some(help_window) = help_window.as_ref() {
            let _ = help_window.show();
        }
    });

    // Closing the main window quits, even if the help window is still open.
    window.window().on_close_requested(|| {
        let _ = slint::quit_event_loop();
        CloseRequestResponse::HideWindow
    });

    process_timer::start(diversions.clone(), {
        let (diversions, weak) = (diversions.clone(), window.as_weak());
        move || {
            let data = row_data(&diversions.lock().unwrap());
            // Hand the new rows to the UI thread; this fails only once the app is closing.
            let _ = weak.upgrade_in_event_loop(move |window| {
                let rows = window.get_rows();
                if let Some(rows) = rows.as_any().downcast_ref::<VecModel<DiversionRow>>() {
                    show_rows(rows, data);
                }
            });
        }
    });

    window.show()?;
    slint::run_event_loop()?;
    window.hide()?;

    if let Err(error) = config::save(&diversions.lock().unwrap()) {
        eprintln!("Could not save the settings: {error}");
    }
    Ok(())
}

/// A snapshot of the rows; it can be passed between threads, unlike the model.
fn row_data(diversions: &Diversions) -> Vec<DiversionRow> {
    diversions
        .processes
        .iter()
        .map(|d| DiversionRow {
            process: SharedString::from(d.process.as_str()),
            minutes: d.minutes_used().into(),
            progress: diversions.completion(d),
            color: warning_color(diversions.warning_level(d)),
        })
        .collect()
}

/// Updates only the rows that changed, so the list keeps its scroll position.
fn show_rows(rows: &VecModel<DiversionRow>, data: Vec<DiversionRow>) {
    if rows.row_count() != data.len() {
        rows.set_vec(data);
        return;
    }
    for (index, row) in data.into_iter().enumerate() {
        if rows.row_data(index).as_ref() != Some(&row) {
            rows.set_row_data(index, row);
        }
    }
}

fn warning_color(level: WarningLevel) -> Color {
    match level {
        WarningLevel::Green => Color::from_rgb_u8(0x00, 0x80, 0x00),
        WarningLevel::Yellow => Color::from_rgb_u8(0xFF, 0xFF, 0x00),
        WarningLevel::Red => Color::from_rgb_u8(0xFF, 0x00, 0x00),
        WarningLevel::Black => Color::from_rgb_u8(0x00, 0x00, 0x00),
    }
}
