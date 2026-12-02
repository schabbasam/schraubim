
// ---- imports ----
use std::collections::{ HashMap, HashSet };
use slint::Model;
use crate::core::time::{ Recurrence, Weekday };
use crate::TaskForm;
use crate::app::store::Store;

// ---- constants ----
pub const WEEK_DAYS: i32 = 7;
pub const MIN_INTERVAL: i32 = 1;
pub const MAX_INTERVAL: i32 = 52;
pub const NO_DAYS: i32 = 0;

// this is a bitmap
// it basically saves multiple boolean values as bits
// the operator << moves the 1 to the left by WEEK_DAYS
// it means it is stored as an int: 0111111 (seven 1s)
const ALL_DAYS_MASK: i32 = (1 << WEEK_DAYS) - 1;

pub type SeriesMap = HashMap<i32, Series>;

#[derive(Clone, Debug)]
pub struct Series {
    pub anchor_week: i32, // the week the series was created in
    pub mask: i32, // weekday bitmask, always contains the anchor's column
    pub interval: i32, // every n weeks
    pub start: i32,
    pub duration: i32,
    // the tasks the user deliberatly moved away should not be respawned
    pub skipped: HashSet<(i32, i32)>, // (week, column) slots moved away from
}

impl Series {
    fn occurs_in_week(&self, week: i32) -> bool {
        // first checks if the week is after the anchor
        // then checks if the elapsed weeks fall on the interval schedule
        week >= self.anchor_week && (week - self.anchor_week) % self.interval == 0
    }
}

// ---- weekday mask helpers ----
// turns day index into into single set bit integers
fn day_bit(day: i32) -> i32 {
    1 << day
}

fn valid_day(day: i32) -> bool {
    (0..WEEK_DAYS).contains(&day)
}

// checks if the day bit is set
pub fn day_set(mask: i32, day: i32) -> bool {
    // in this case, & is a bitwise AND, checks if bits are on
    valid_day(day) && mask & day_bit(day) != 0
}

// ^ is an XOR and toggles a bit
pub fn toggle_day(mask: i32, day: i32) -> i32 {
    if valid_day(day) {
        // the & ALL_DAYS_MASK clears any stray high bits
        (mask ^ day_bit(day)) & ALL_DAYS_MASK
    } else {
        mask
    }
}

// clamp a user entered interval into allowed range
pub fn normalize_interval(interval: i32) -> i32 {
    interval.clamp(MIN_INTERVAL, MAX_INTERVAL)
}

// convert a mask into vector of Weekdays
fn mask_to_weekdays(mask: i32) -> Vec<Weekday> {
    (0..WEEK_DAYS) // iterate through all weekdays
        .filter(|&d| day_set(mask, d)) // only keep the set days
        .filter_map(|d| Weekday::from_number(d as u8).ok()) // convert into Weekday
        .collect()
}

// validate the ui repeat setting and turn them into the core Recurrence object
pub fn to_core(repeat: bool, mask: i32, interval: i32) -> Result<Option<Recurrence>, String> {
    // no repeat -> no recurrence
    if !repeat { return Ok(None); }
    
    // validate interval
    // ..= creates range literal but includes the upper limit too
    if !(MIN_INTERVAL..=MAX_INTERVAL).contains(&interval) {
        return Err("interval out of range".to_string());
    }
    let days = mask_to_weekdays(mask);
    if days.is_empty() { return Ok(None); }
    
    // build a normal weekly Recurrence (contructor already validates)
    Recurrence::weekly(interval as u32, days).map(Some)
}

// ---- lifecycle of series ----

// create a new series from a task form
pub fn start_series(store: &Store, form: &mut TaskForm) {
    form.series = form.id;

    store.series.borrow_mut().insert(form.series, Series {
        anchor_week: form.week,

        // build the day mask from chosen repeat_days and anchor column
        // the | part guarantees that the anchor day is included
        // & part stripts junk bits
        mask: (form.repeat_days & ALL_DAYS_MASK) | day_bit(form.column),
        interval: normalize_interval(form.repeat_interval),
        start: form.start_minute,
        duration: form.duration,

        // on creation, no slots have been skipped yet
        skipped: HashSet::new(),
    });
}

// delete the series with every task that belongs to it
// except those with keep_id (currently being modified)
pub fn dissolve(store: &Store, sid: i32, keep_id: i32) {

    let rows: Vec<usize> = store.scheduled.iter().enumerate()
        .filter(|(_, t)| t.series == sid && t.id != keep_id)
        .map(|(i, _)| i)
        .collect();
    
    // remove every task in rows, but in reverse
    // so that the indices don't change while deletion
    for i in rows.into_iter().rev() {
        store.scheduled.remove(i);
    }
    
    // delete the series itself
    store.series.borrow_mut().remove(&sid);
}
