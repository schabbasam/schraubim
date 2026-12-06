
// handles everything about time and stuff

use chrono::{ Datelike, Duration, Local, Timelike };
use slint::{ ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel };
use crate::MainWindow;
use crate::app::store::Store;
use crate::app::recurrence;

pub const DAY_NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const FIRST_MONDAY_FROM_CE: i32 = 1; // 01.01.0001 was a monday
const SECONDS_PER_MINUTE: u32 = 60;
const CURRENT_WEEK_OFFSET: i32 = 0;

pub fn current_week_index() -> i64 {
    let today = Local::now().date_naive();
    let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    ((monday.num_days_from_ce() - FIRST_MONDAY_FROM_CE) / recurrence::WEEK_DAYS) as i64
}

fn update_clock(app: &MainWindow) {
    let now = Local::now();
    app.set_date_text(now.format("%d.%m.%Y").to_string().into());
    app.set_time_text(now.format("%H:%M:%S").to_string().into());
    app.set_now_minute((now.num_seconds_from_midnight() / SECONDS_PER_MINUTE) as i32);
}

pub fn update_week(app: &MainWindow) {
    // NaiveDate is Date without timezone information
    let today = Local::now().date_naive();
    let offset = app.get_week_offset();
    let monday = today
        - Duration::days(today.weekday().num_days_from_monday() as i64)
        + Duration::days(offset as i64 * 7);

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

pub fn wire_week_nav(app: &MainWindow, store: Store) {
    let weak = app.as_weak();
    let s = store.clone();
    app.on_prev_week(move || {
        if let Some(a) = weak.upgrade() {
            a.set_week_offset(a.get_week_offset() - 1);
            update_week(&a);
            recurrence::materialize_week(&s, a.get_week_offset());
        }
    });
    
    // new weak since the previous one got consumed
    let weak = app.as_weak();
    app.on_next_week(move || {
        if let Some(a) = weak.upgrade() {
            a.set_week_offset(a.get_week_offset() + 1);
            update_week(&a);
            recurrence::materialize_week(&store, a.get_week_offset());
        }
    });
}

// jump back to the current week (click on the clock text)
fn wire_go_to_today(app: &MainWindow, store: Store) {
    let weak = app.as_weak();
    app.on_go_to_today(move || {
        if let Some(a) = weak.upgrade() {
            a.set_week_offset(CURRENT_WEEK_OFFSET);
            update_week(&a);
            recurrence::materialize_week(&store, a.get_week_offset());
        }
    });
}

// the returned timer must be kept alive for this to work
pub fn start(app: &MainWindow, store: Store) -> Timer {
    update_clock(app);
    update_week(app);
    wire_week_nav(app, store.clone());
    wire_go_to_today(app, store);

    let weak = app.as_weak();
    let mut last_day = Local::now().date_naive();
    let timer = Timer::default();

    // start a repeated timer that updates every 1 second
    timer.start(TimerMode::Repeated, std::time::Duration::from_secs(1), move || {
        let Some(app) = weak.upgrade() else { return };
        update_clock(&app);
        let today = Local::now().date_naive();

        // last day is used to set to update the week after midnight
        if today != last_day {
            last_day = today;
            update_week(&app);
        }
    });
    timer
}
