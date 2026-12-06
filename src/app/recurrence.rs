
// ---- imports ----
use std::collections::{ HashMap, HashSet };
use slint::Model;
use crate::core::time::{ Recurrence, Weekday };
use crate::core::task::allocate_task_id;
use crate::TaskForm;
use crate::app::clock::DAY_NAMES;
use crate::app::store::Store;
use crate::app::layout::{ range_is_free, update_all_limits };

// ---- constants ----
pub const WEEK_DAYS: i32 = 7;
pub const MIN_INTERVAL: i32 = 1;
pub const MAX_INTERVAL: i32 = 52;
pub const NO_DAYS: i32 = 0;

// this is a bitmap
// it basically saves multiple boolean values as bits
// the operator << moves the 1 to the left by WEEK_DAYS
// it means it is stored as an int: 0111111 (seven 1s)
pub const ALL_DAYS_MASK: i32 = (1 << WEEK_DAYS) - 1;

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
    
    // the indices of tasks in scheduled that need to be deleted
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

// called when user changes the recurrence setting on existing task
pub fn restart_series(store: &Store, form: &mut TaskForm) {

    // throw away the old thing
    dissolve(store, form.series, form.id);
    
    // 0 means not part of any series, but it'll be overwritten by start_series
    form.series = 0;
    if form.repeat { start_series(store, form); }
}

// called when user navigates to a new week
// the occurences are lazy loaded
pub fn materialize_week(store: &Store, week: i32) {
    
    // snapshot of the series ids so we can borrow store.series mutably inside the loop
    // we get the Ref, iterate over &keys, copy them and collect into a Vec with keys (= ids)
    let ids: Vec<i32> = store.series.borrow().keys().copied().collect();
    
    // for each series id
    for s_id in ids {
        
        // skip iteration if s_id isn't saved in series
        let Some(series) = store.series.borrow().get(&s_id).cloned() else { continue };

        // skip the week if this series isn't active in it
        if !series.occurs_in_week(week) { continue; }

        // find any existing task of this series to use as a template
        let Some(template) = store.scheduled.iter().find(|t| t.series == s_id) else {
            // borrow_mut gets the mutable access to series and then it gets removed
            store.series.borrow_mut().remove(&s_id);
            continue;
        };
        
        // try every weekday column
        for col in 0..WEEK_DAYS {
            if !day_set(series.mask, col) { continue; }

            if series.skipped.contains(&(week, col)) { continue; }
            if store.scheduled.iter()
                .any(|t| t.series == s_id && t.week == week && t.column == col) { continue; }
            
            if !range_is_free(&store.scheduled, 0, col, week, series.start, series.duration) {
                continue;
            }

            let mut form = template.clone();
            form.id = allocate_task_id() as i32; // brand new id
            form.column = col;
            form.week = week;
            form.start_minute = series.start;
            form.duration = series.duration;
            form.completed = false;
            store.scheduled.push(form);
        }
    }
    
    // since the row count changed, recompute limits
    update_all_limits(&store.scheduled);
}

// ---- propagation ----

// check used before resizing or moving an occurence:
// would the new (start, dur) collide with something else in the same series?
// source_id is excluded because that's the one being moved
pub fn can_apply_time(store: &Store, s_id: i32, source_id: i32, start: i32, dur: i32)
-> Result<(), String> {

    // for each task in the series except source_id
    for m in store.scheduled.iter().filter(|t| t.series == s_id && t.id != source_id) {
        // check if there is space
        if !range_is_free(&store.scheduled, s_id, m.column, m.week, start, dur) {
            // a nice error message
            let day = DAY_NAMES.get(m.column as usize).copied().unwrap_or("?");
            return Err(format!("repeat conflicts with other task on {day}"));
        }
    }
    Ok(())
}

// actually apply a new (start, dur) to every occurence in the series
// except source_id (it already gets updated by the caller)
pub fn apply_time(store: &Store, s_id: i32, source_id: i32, start: i32, dur: i32) {
    for i in 0..store.scheduled.row_count() {
        // copy of the current task
        let Some(mut t) = store.scheduled.row_data(i) else { continue };
        
        // skip different series, source_id and rows that already have the target time
        if t.series != s_id || t.id == source_id
            || (t.start_minute == start && t.duration == dur) { continue; }
        
        // update time values
        t.start_minute = start;
        t.duration = dur;
        store.scheduled.set_row_data(i, t);
    }
    
    // update cached time on the series so future functions check the new value
    if let Some(s) = store.series.borrow_mut().get_mut(&s_id) {
        s.start = start;
        s.duration = dur;
    }
}

// synchronise shared properties with sibling occurences
pub fn sync_shared_fields(store: &Store, src: &TaskForm) {
    for i in 0..store.scheduled.row_count() {
        let Some(mut t) = store.scheduled.row_data(i) else { continue };
        
        // only tasks from the same series, excluding the edited taskt itself
        if t.series != src.series || t.id == src.id { continue; }

        t.title = src.title.clone();
        t.description = src.description.clone();
        t.category = src.category; // no need for clone, this is an i32 id
        t.category_name = src.category_name.clone();
        t.color = src.color.clone();
        t.color_brush = src.color_brush.clone();

        store.scheduled.set_row_data(i, t);
    }
}

// record that a task of series was manually moved
pub fn note_moved(store: &Store, s_id: i32, from: (i32, i32), to: (i32, i32)) {
    // no movement -> nothing to do
    if from == to { return; }

    if let Some(s) = store.series.borrow_mut().get_mut(&s_id) {
        s.skipped.insert(from); // don't recreate the slot we left
        s.skipped.remove(&to);
    }
}

// record that a task of series was deleted by user
// its slot must not respawn and an empty series is dropped
pub fn note_deleted(store: &Store, s_id: i32, slot: (i32, i32)) {
    let empty = !store.scheduled.iter().any(|t| t.series == s_id);
    let mut series = store.series.borrow_mut();

    if empty {
        series.remove(&s_id);
    } else if let Some(s) = series.get_mut(&s_id) {
        s.skipped.insert(slot);
    }
}

