
// ---- imports ----
use std::collections::{ HashMap, HashSet };
use slint::Model;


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
    pub anchor_week: i32,
    pub mask: i32, // weekday bitmask, always contains the anchor's column
    pub interval: i32, // every n weeks
    pub start: i32,
    pub duration: i32,
    pub skipped: HashSet<(i32, i32)>, // (week, column) slots moved away from
}

