
// handles everything about time and stuff

use chrono::{ Datelike, Duration, Local };
use slint::{ ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel };
use crate::MainWindow;

const DAY_NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

fn update_clock(app: &MainWindow) {
    let now = Local::now();
    app.set_date_text(now.format("%d.%m.%Y").to_string.into());
    app.set_time_text(now.format("%H:%M:%S").to_string.into());
}

pub fn update_week(app: &MainWindow) {
    // NaiveDate is Date without timezone information
    let today = Local::now().date_naive();
    let offset = app.get_week_offset();
    let monday = today
        - Duration::days(today.weekday().num_days_from_monday() as i64)
        - Duration::days(offset as i64 * 7);

    let labels: Vec<SharedString> = (0..7)
        .map(|i| {
            let d = monday + Duration::days(i);
            format!("{} {}", DAY_NAMES[i as usize], d.format("%d.%m.")).into()
        })
        .collect();
    
    app.set_day_labels(ModelRc::new(VecModel::from(labels)));
    app.set_today_column(if offset == 0 {
        today.weekday().num_days_from_monday() as i32
    } else { -1 });
    app.set_week_text(format!("Week {}", monday.iso_week().week()).into());
}


