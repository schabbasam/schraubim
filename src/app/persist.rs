
// save and loads all data in a single JSON file

// ---- imports ----
use std::collections::HashSet; // used to detect duplicate task ids
use std::fs; // file system, read and write things
use std::io::ErrorKind; // to distinguish "file not found" from real io errors
use std::path::PathBuf; // returned by data_path()

use crate::{ MainWindow, TaskForm, Theme };
use crate::app::handlers::{ category_item, resolved_color };
use crate::app::layout::{ normalize_duration, update_all_limits, DAY_MINUTES };
use crate::app::recurrence::{ self, Series, SeriesMap, ALL_DAYS_MASK, WEEK_DAYS };
use crate::app::store::Store;
use crate::core::color::Color;
use crate::core::task::{ reserve_task_ids, Category };

use serde::{ Deserialize, Serialize };
use slint::{ Color as SlintColor, ComponentHandle, Model, SharedString, VecModel };

// ---- constants ----
const APP_DIR: &str = "schraubim"; 
const FILE_NAME: &str = "data.json";
// temporary file to make saves atomic (write temp, then rename)
const TEMP_EXT: &str = "json.tmp";
// quarantines corrupt files instead of deleting them
const CORRUPT_EXT: &str = "json.corrupt";
// version written into every file and then checked on load
const FORMAT_VERSION: u32 = 1;

// ---- file format ----
#[derive(Serialize, Deserialize, Default)]
// Serialize and Deserialize convert struct <-> JSON, Default provides the baseline
#[serde(default)]
// this is a so called container-level attribute. it uses the default value as fallback
// instead of throwing a parse error and gives forward compatibilty
struct StoredTask {
    // basically the same stuff as TaskForm
    id: i32,
    title: String,
    column: i32,
    week: i32,
    start_minute: i32,
    description: String,
    duration: i32,
    category: i32,
    color: String,
    completed: bool,

    series: i32,
    repeat: bool,
    repeat_days: i32,
    repeat_interval: i32,
    untimed: bool,
}

impl From<&TaskForm> for StoredTask {
    
    // the constructor
    fn from(t: &TaskForm) -> Self {
        Self {
            id: t.id,
            title: t.title.to_string(), // SharedString -> String
            column: t.column,
            week: t.week,
            start_minute: t.start_minute,
            description: t.description.to_string(),
            duration: t.duration,
            category: t.category,
            color: t.color.to_string(),
            completed: t.completed,

            series: t.series,
            repeat: t.repeat,
            repeat_days: t.repeat_days,
            repeat_interval: t.repeat_interval,
            untimed: t.untimed,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct StoredCategory {
    id: u64,
    name: String,
    color: String,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct StoredSeries {
    id: i32,
    anchor_week: i32,
    mask: i32,
    interval: i32,
    start: i32,
    duration: i32,
    skipped: Vec<(i32, i32)>, // <(week, column)>
    // apparently Vec is better suited than HashSet for stable JSON
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)] // supplies None when missing
struct StoredSettings {
    hour_height: Option<f32>,
    // ill add a lot more later when there is a proper UI settings popup
}

#[derive(Serialize, Deserialize)]
struct SaveData {
    version: u32,
    saved_week: i64, // week index at the time of saving
    
    // the serde default makes these optional
    // this way the file stays loadable without these properties
    #[serde(default)] settings: StoredSettings,
    #[serde(default)] categories: Vec<StoredCategory>,
    #[serde(default)] series: Vec<StoredSeries>,
    
    #[serde(default)] left: Vec<StoredTask>,
    #[serde(default)] right: Vec<StoredTask>,
    #[serde(default)] scheduled: Vec<StoredTask>,
}

// two platform specific versions of the same function
// if it is the normal native app, do this
#[cfg(not(target_arch = "wasm32"))]
fn data_path() -> Option<PathBuf> {
    // data_dir asks for the OS specific user data directory
    // e.g. ~/.local/share on Linux, %APPDATA% for Windows
    // and ~/Library/Application Support on macOS
    dirs::data_dir().map(|d| d.join(APP_DIR).join(FILE_NAME))
    // map returns None if OS has no data dir
}

// for the web preview (webassembly)
#[cfg(target_arch = "wasm32")]
fn data_path() -> Option<PathBuf> {
    // the entire storage thing won't work on the web demo anyway
    None
}

// ---- save ----
fn stored_tasks(m: &VecModel<TaskForm>) -> Vec<StoredTask> {
    m.iter() // iterate through every task and construct a StoredTask
        .map(|t| StoredTask::from(&t))
        .collect() // gather into a Vec
}

// builds an immutable snapshot of everything that should persist
fn snapshot(app: &MainWindow, store: &Store) -> SaveData {

    // store stuff are RefCells, so this is how we borrow it immutably
    let categories = store.categories.borrow().iter()
        .map(|c| StoredCategory {
            id: c.id(),
            name: c.name().to_string(),
            color: c.color().to_hex(),
        }).collect(); // make a Vec<StoredCategory> out of it
    
    // same stuff as above
    let mut series: Vec<StoredSeries> = store.series.borrow().iter()
        .map(|(id, s)| { // for every series
            let mut skipped: Vec<(i32, i32)> = s.skipped.iter().copied().collect();
            skipped.sort(); // so the JSON diffs are reasonable
            StoredSeries {
                id: *id, // deref the borrowed key
                anchor_week: s.anchor_week,
                mask: s.mask,
                interval: s.interval,
                start: s.start,
                duration: s.duration,
                skipped,
            }
        }).collect();
    series.sort_by_key(|s| s.id); // sort by id

    SaveData {
        version: FORMAT_VERSION,
        saved_week: store.base_week,
        settings: StoredSettings {
            hour_height: Some(app.global::<Theme>().get_hour_height()),
        },
        categories,
        series,
        left: stored_tasks(&store.left),
        right: stored_tasks(&store.right),
        scheduled: stored_tasks(&store.scheduled),
    }
}

pub fn save(app: &MainWindow, store: &Store) -> Result<(), String> {

    // on wasm, it returns None, so we silently do nothing
    let Some(path) = data_path() else { return Ok(()) };
    
    // serialize the snapshot to pretty-printed json
    let json = serde_json::to_string_pretty(&snapshot(app, store))
        .map_err(|e| e.to_string())?;
    // map_err makes a String out of the error, ? sends it
    
    // ensure then directory exists
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    
    // write to a sibling temp file first
    let temp = path.with_extension(TEMP_EXT);
    fs::write(&temp, json).map_err(|e| e.to_string())?;

    // atomically move it into place, if it crashes before,
    // only the temp file exists
    fs::rename(&temp, &path).map_err(|e| e.to_string())
}

// ---- load ----

// no save file is fine (first start), an unreadable is kept aside
pub fn load(app: &MainWindow, store: &Store) -> Result<(), String> {
    // no filesystem (wasm) = nothing to load
    let Some(path) = data_path() else { return Ok(()) };

    // read the file as a string, catch & distinguish the "not found" error
    let text = match fs::read_to_string(&path) {
        Ok(t) => t, // normal case
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()), // first start
        Err(e) => return Err(e.to_string()), // permissions or something else
    }

    let data: SaveData = match serde_json::from_str(&text) {
        Ok(d) if d.version <= FORMAT_VERSION => d, // accepted
        _ => {
            // either the json isn't formed correctly or the version is newer than this
            // lets just move the file aside and start a new one
            let _ = fs::rename(&path, path.with_extension(CORRUPT_EXT));
            return Err("save file unreadable, started empty".to_string());
        }
    };

    apply(app, store, data);
    Ok(())
}

fn apply(app: &MainWindow, store: &Store, data: SaveData) {

}

