
// save and loads all data in a single JSON file

// ---- imports ----
use std::collections::HashSet; // used to detect duplicate task ids
use std::fs; // file system, read and write things
use std::io::ErrorKind; // to distinguish "file not found" from real io errors
use std::path::PathBuf; // returned by data_path()

use crate::{ MainWindow, TaskForm, Theme };
use crate::app::handlers::{ category_item, resolved_color };
use crate::app::layout::{ normalize_duration, update_all_limits, DAY_MINUTES };
use crate::app::palette::{ self, Palette };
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
    colors: Palette,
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
            colors: palette::read(&app.global::<Theme>()),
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
    };

    let data: SaveData = match serde_json::from_str::<SaveData>(&text) {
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

fn restore_task(
    s: StoredTask, store: &Store, series: &SeriesMap,
    default: SlintColor, delta: i32, scheduled: bool,
) -> TaskForm {
    let duration = normalize_duration(s.duration);
    
    // find category whose id mathces stored category
    let known = store.category_items.iter()
        .find(|c| s.category > 0 && c.id == s.category);
    
    let (category, category_name, color) = match known {
        Some(c) => (c.id, c.name, c.color),
        None => (0, SharedString::default(), SharedString::from(s.color)),
    };

    let color_brush = resolved_color(&color, default);
    
    TaskForm {
        id:             s.id,
        title:          s.title.into(),
        column:         if scheduled { s.column.clamp(0, WEEK_DAYS - 1) } else { 0 },
        week:           if scheduled { s.week.saturating_add(delta) } else { 0 },
        start_minute:   if scheduled { s.start_minute.clamp(0, DAY_MINUTES - duration) } else { 0 },
        min_start:      0, // min and max will get recomputed later anyways
        max_end:        DAY_MINUTES, 
        description:    s.description.into(),
        duration,
        category,
        category_name,
        color,
        color_brush,
        completed:      s.completed,

        untimed:        scheduled && s.untimed,
        series:         if scheduled && series.contains_key(&s.series) { s.series } else { 0 },
        repeat:         s.repeat,
        repeat_days:    s.repeat_days,
        repeat_interval: recurrence::normalize_interval(s.repeat_interval),
    }
}

fn apply(app: &MainWindow, store: &Store, data: SaveData) {

    // 1. categories
    // they must be restored first so the tasks can refer to them
    for c in data.categories {
        // silently reject invalid hex colors
        let Ok(color) = Color::from_hex(&c.color) else { continue };

        // skip duplicates if the store has this id
        if store.category_items.iter().any(|i| i.id as u64 == c.id) { continue; }

        // convert StoredCategory into Category
        let Ok(cat) = Category::restore(c.id, c.name, color) else { continue };
        
        // category_items is the thing for Slint, categories is the stuff saved in Rust
        store.category_items.push(category_item(&cat));
        store.categories.borrow_mut().push(cat);
    }
    
    // week offsets were relative to the week of saving
    // they need to be converted to this week
    let delta = (data.saved_week - store.base_week) as i32;
    // saved_week is when the file was written
    // base_week is the week index now
    // this difference can be applied to every stored week index
    
    // 2. series
    // empty series store
    let mut series = SeriesMap::new();
    for s in data.series {
        let duration = normalize_duration(s.duration);
        
        // rebuild each series and insert them
        series.insert(s.id, Series {
            anchor_week: s.anchor_week.saturating_add(delta),
            mask: s.mask & ALL_DAYS_MASK, // drop invalid bits
            interval: recurrence::normalize_interval(s.interval),
            start: s.start.clamp(0, DAY_MINUTES - duration), // keep inside the day
            duration,
            skipped: s.skipped.into_iter()
                .map(|(week, col)| (week.saturating_add(delta), col))
                .collect(),
        });
    }

    // 3. task
    let default = app.get_default_task_color(); // fallback
    let mut seen = HashSet::new();
    let mut highest = 0; // highest id that has been loaded
    
    // the three task lists with destination and a flag
    let groups = [
        (data.left, &store.left, false),
        (data.right, &store.right, false),
        (data.scheduled, &store.scheduled, true),
    ];
    for (stored, target, scheduled) in groups {
        for s in stored {
            if s.id <= 0 // invalid id
                || s.title.trim().is_empty() // empty title
                || !seen.insert(s.id) // duplicate id
            { continue; } // get skipped
            
            highest = highest.max(s.id);
            target.push(restore_task(s, store, &series, default, delta, scheduled));
        }
    }
    
    reserve_task_ids(highest as u64);
    *store.series.borrow_mut() = series; // throw the rebaed series map to the live store
    
    // 4. settings
    palette::apply(&app.global::<Theme>(), &data.settings.colors);
    if let Some(h) = data.settings.hour_height {
        let theme = app.global::<Theme>();
        theme.set_hour_height(h.clamp(
                theme.get_min_hour_height(),
                theme.get_max_hour_height(),
        ));
    }
    
    // finally, update the ui
    update_all_limits(&store.scheduled);
    recurrence::materialize_week(store, app.get_week_offset());
}

