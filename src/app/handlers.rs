
// handles all the wiring
// to keep the main loop clean

use std::rc::Rc;
use slint::{ Color as SlintColor, Model, SharedString, ComponentHandle, Weak };
use crate::{ Api, CategoryItem, DragColors, MainWindow, TaskForm, TaskDraft };

use crate::app::form::build_task;
use crate::app::layout::*;
use crate::app::store::Store;
use crate::app::visuals::calculate_drag_colors;
use crate::app::recurrence;
use crate::app::persist;

use crate::core::task::{ allocate_task_id, Task, Category };
use crate::core::color::Color;

// ---- entry point ----
pub fn wire_all(app: &MainWindow, store: Store) {
    let m = UiMetrics::from_app(app);

    wire_save_task      (app, store.clone(), m.clone());
    wire_api            (app, store.clone(), m.clone());
    wire_task_placed    (app, store.clone());
    wire_task_resized   (app, store.clone());
    wire_task_to_panel  (app, store.clone());
    wire_add_category   (app, store.clone());
    wire_edit_task      (app, store.clone());
    wire_cancel_edit    (app, store.clone());
    wire_balance_panel  (app, store.clone(), m.clone());
    wire_task_untimed   (app, store.clone());
    wire_duplicate_task (app, store.clone(), m.clone());
    wire_delete_task    (app, store.clone());
    wire_save_settings  (app, store.clone());
}


// ---- shared helper ----

// these fallbacks are actually unreachable in praxis
// because if the slint getter returns None, the app is already dead
// but because there is no way around having to use a fallback, and even
// let else blocks with return 0 would return a valid lied value,
// lets just write these fallbacks
const FALLBACK_HOUR_HEIGHT: f32 = 50.0;
const FALLBACK_PANEL_GAP:   f32 = 8.0;
const FALLBACK_TASK_COLOR: SlintColor = SlintColor::from_rgb_u8(255, 0, 0);

// contains the layout constants that are needed by everything
// you may think that we could skip this entirely and use the getters for everything
// but that would clone the Weak in each callback and burden the boilerplate
// this makes it slightly more complex but it is cleaner
// and I'm all in for performance optimizations, even if they are just tiny things
#[derive(Clone)]
struct UiMetrics {
    // reminder: need to use a Weak to prevent a cycle where everything points at each
    // other and never exits
    app: Weak<MainWindow>
}

impl UiMetrics {
    fn from_app(app: &MainWindow) -> Self {
        Self { app: app.as_weak() }
    }

    // generic get function
    // Fn would also work, but FnOnce also allows comsumables (if i use move |a|)
    // FnMut would be overkill since nothign is getting mutated
    fn get<T>(&self, f: impl FnOnce(&MainWindow) -> T, fallback: T) -> T {
        match self.app.upgrade() {
            Some(a) => f(&a), // a is an Rc<MainWindow>, it auto derefs
            None    => fallback
        }
    }

    fn hour_height(&self) -> f32 {
        self.get(|a| a.get_hour_height(), FALLBACK_HOUR_HEIGHT)
    }
    fn panel_gap(&self) -> f32 {
        self.get(|a| a.get_panel_gap(), FALLBACK_PANEL_GAP)
    }
    fn default_color(&self) -> SlintColor {
        self.get(|a| a.get_default_task_color(), FALLBACK_TASK_COLOR)
    }
    fn task_height(&self, duration: i32) -> f32 {
        task_height_px(duration, self.hour_height())
    }

}

// set message and error flag in one go
fn set_status(app: &MainWindow, message: impl Into<SharedString>, is_error: bool) {
    app.set_status_message(message.into());
    app.set_is_error(is_error);
}

// save everything, a failure shows up in the status
fn autosave(app: &MainWindow, store: &Store) {
    if let Err(e) = persist::save(app, store) {
        eprintln!("error while saving: {e}");
        set_status(app, "saving failed", true);
    }
}

// the ui representation of a category
pub fn category_item(cat: &Category) -> CategoryItem {
    let c = cat.color();
    CategoryItem {
        id: cat.id() as i32,
        name: cat.name().into(),
        color: c.to_hex().into(),
        color_brush: SlintColor::from_rgb_u8(c.red(), c.green(), c.blue()).into(),
    }
}

// convert form.color into SlintColor, fallback is default
pub fn resolved_color(hex: &str, default: SlintColor) -> SlintColor {
    Color::from_hex(hex)
        .map(|c| SlintColor::from_rgb_u8(c.red(), c.green(), c.blue()))
        .unwrap_or(default)
}


// ---- save task ----

fn wire_save_task(app: &MainWindow, store: Store, m: UiMetrics) {
    let weak = app.as_weak();
    app.on_save_task(move |mut draft| {
        let Some(app) = weak.upgrade() else { return };
        if let Some(c) = category_color(&store, draft.category) {
            draft.color = c.to_hex().into();
        }
        match build_task(&draft) {
            Ok(task) => {
                if store.editing.get() != 0 {
                    apply_edit(&app, &store, &draft, m.default_color());
                } else {
                    on_task_created(&app, &store, draft, &task, m.clone());
                }
            }
            Err(e)   => set_status(&app, e, true),
        }
    });
}

fn category_color(store: &Store, id: i32) -> Option<Color> {
    if id <= 0 { return None; }
    store.categories.borrow().iter()
        .find(|c| c.id() == id as u64)
        .map(|c| c.color())
}

fn category_name(store: &Store, id: i32) -> SharedString {
    store.category_items.iter()
        .find(|c| c.id == id)
        .map(|c| c.name)
        .unwrap_or_default()
}

fn on_task_created(app: &MainWindow, store: &Store, draft: TaskDraft, task: &Task, m: UiMetrics) {

    let brush = resolved_color(&draft.color, m.default_color());
    let form = TaskForm {
        id:             task.id() as i32,
        title:          draft.title,
        column:         0,
        week:           0,
        start_minute:   0,
        min_start:      0,
        max_end:        DAY_MINUTES,
        description:    draft.description,
        duration:       normalize_duration(draft.duration),
        category:       draft.category,
        category_name:  category_name(store, draft.category),
        color:          draft.color,
        color_brush:    brush,
        completed:      draft.completed,
        untimed:        false,

        series:             0,
        repeat:             draft.repeat,
        repeat_days:        draft.repeat_days,
        repeat_interval:    recurrence::normalize_interval(draft.repeat_interval),
    };

    store
        .shorter_panel_column(m.hour_height())
        .push(form);

    set_status(app, "task created", false);
    autosave(app, store);
}

// ---- api ----

fn wire_api(app: &MainWindow, store: Store, m: UiMetrics) {
    let api = app.global::<Api>();

    wire_converters(&api);
    wire_preview_start(&api, store.clone());
    wire_panel_slot_index(&api, store, m);
    wire_drag_color_calculation(&api);
    wire_color_helpers(&api);
    wire_brush_helper(&api);
    wire_fit_text(&api);
    wire_weekday_helpers(&api);
}

fn wire_converters(api: &Api) {
    // the transfer data converter (int <-> transfer-data)
    api.on_int_to_transfer(|id| {
        SharedString::from(id.to_string()).into()
    });

    api.on_transfer_to_int(|data| {
        data.plain_text()
            .unwrap_or_default()
            .to_string()
            .parse::<i32>()
            .unwrap_or(0)
    });
}

fn wire_preview_start(api: &Api, store: Store) {
    api.on_preview_start(move |id, col, week, wish| {
        let Some((_, _, form)) = store.find_task(id) else { return -1 };
        let dur = normalize_duration(form.duration);
        let wish = wish.clamp(0, DAY_MINUTES - dur);
        find_free_start(&store.scheduled, id, col, week, dur, wish).unwrap_or(-1)
    });
}

fn wire_panel_slot_index(api: &Api, store: Store, m: UiMetrics) {
    api.on_panel_slot_index(move |col, y, current, extra, dragged, filter| {
        insertion_index_shifted(
            store.panel_column(col),
            y,
            m.hour_height(),
            m.panel_gap(),
            current,
            extra,
            dragged,
            filter,
        ) as i32
    });
}

fn wire_drag_color_calculation(api: &Api) {
    api.on_calculate_drag_colors(|original| {
        let (preview, border) = calculate_drag_colors(original);
        DragColors { preview, border }
    });
}

fn wire_color_helpers(api: &Api) {
    api.on_rgb_to_hex(|r, g, b| {
        Color::new(
            r.clamp(0, 255) as u8,
            g.clamp(0, 255) as u8,
            b.clamp(0, 255) as u8,
        ).to_hex().into() // convert into SharedString
    });

    api.on_hex_to_color(|hex| {
        match Color::from_hex(&hex) {
            Ok(c)   => SlintColor::from_rgb_u8(c.red(), c.green(), c.blue()),
            Err(_)  => SlintColor::from_rgb_u8(0, 0, 0), // use black as fallback
        }
    });

    api.on_is_valid_hex(|hex| {
        Color::from_hex(&hex).is_ok()
    });
}

fn wire_brush_helper(api: &Api) {
    api.on_brush_to_hex(|brush| {
        let c = brush.color();
        Color::new(c.red(), c.green(), c.blue()).to_hex().into()
    });
}

fn wire_fit_text(api: &Api) {
    api.on_fit_text(|text, prefix, max| {
        // as_str returns a slice to a string (&str)
        let prefix = prefix.as_str();
        let mut body: String = if prefix.is_empty() {
            text.to_string()
        } else {
            text.trim_start_matches(|c: char| prefix.contains(c)).to_string()
        };

        if prefix == "#" {
            body = body.chars()
                .filter(|c| c.is_ascii_hexdigit())
                .map(|c| c.to_ascii_uppercase())
                .collect();
        }
        if max > 0 {
            body = body.chars().take(max as usize).collect();
        }
        format!("{prefix}{body}").into()
    });
}

fn wire_weekday_helpers(api: &Api) {
    api.on_weekday_toggled(|mask, day| recurrence::toggle_day(mask, day));
    api.on_weekday_active(|mask, day| recurrence::day_set(mask, day));
}

// ---- drag to calendar ----

fn wire_task_placed(app: &MainWindow, store: Store) {
    let weak = app.as_weak();
    app.on_task_placed(move |id, col, start| {
        let Some(app) = weak.upgrade() else { return };
        move_to_calendar(&app, &store, id, col, start);
    });
}

fn move_to_calendar(app: &MainWindow, store: &Store, id: i32, col: i32, start: i32) {
    let Some((src, index, mut form)) = store.find_task(id) else { return };

    let dur = normalize_duration(form.duration);
    let wish = start.clamp(0, DAY_MINUTES - dur);
    let week = app.get_week_offset();

    let Some(free) = find_free_start(&store.scheduled, id, col, week, dur, wish) else {
        set_status(app, "no free space on that day", true);
        return;
    };

    // a series member moves its siblings too, so they all have to fit
    // if they don't, abort and display error status message
    if form.series != 0 {
        if let Err(e) = recurrence::can_apply_time(store, form.series, id, free, dur) {
            set_status(app, e, true);
            return;
        }
    }
    
    // save old values
    let in_scheduled = Rc::ptr_eq(src, &store.scheduled);
    // untimed tasks live in scheduled too, but without a time slot
    let was_timed = in_scheduled && !form.untimed;
    let (old_week, old_col) = (form.week, form.column);

    form.column         = col;
    form.start_minute   = free;
    form.duration       = dur;
    form.week           = week;
    form.untimed        = false;

    // create the series on first placement
    if !was_timed && form.repeat && form.series == 0 {
        recurrence::start_series(store, &mut form);
    }
    let series = form.series;
    
    // it is fine that the form gets moved to scheduled
    if in_scheduled {
        // replace its form data
        store.scheduled.set_row_data(index, form);
    } else {
        // remove it from source (TaskPanel)
        // and move it to WeekView
        src.remove(index);
        store.scheduled.push(form);
    }
    
    // if a series task position got readjusted
    if series != 0 {
        if was_timed {
            recurrence::note_moved(store, series, (old_week, old_col), (week, col));
        }
        recurrence::apply_time(store, series, id, free, dur);
    }

    update_all_limits(&store.scheduled);
    // spawn the series if not already done
    recurrence::materialize_week(store, week);
    set_status(app, "", false);
    autosave(app, store);
}


// ---- resize ----   

fn wire_task_resized(app: &MainWindow, store: Store) {
    let weak = app.as_weak();
    app.on_task_resized(move |id, start, dur| {
        let Some(app) = weak.upgrade() else { return };
        match resize(&store, id, start, dur) {
            Ok(()) => autosave(&app, &store),
            Err(e) => set_status(&app, e, true),
        }
    });
}

fn resize(store: &Store, id: i32, start: i32, dur: i32) -> Result<(), String> {
    // search scheduled for the task with id and save its index
    let Some(index) = store.scheduled.iter()
        .position(|t| t.id == id) else { return Ok(()) };

    // mutable copy of the found task
    let Some(mut form) = store.scheduled.row_data(index) else { return Ok(()) };
    
    // recalculate the max-end and min-start values
    let start = start.max(form.min_start);
    let end = (start + dur).min(form.max_end);
    
    // abort if the gap is less than STEP (shouldn't be possible)
    if end - start < STEP { return Ok(()); }
    let new_dur = end - start;

    form.start_minute = start;
    form.duration = end - start;
    let series = form.series;
    store.scheduled.set_row_data(index, form);

    if series != 0 {
        recurrence::apply_time(store, series, id, start, new_dur);
    }

    update_all_limits(&store.scheduled);
    Ok(())
}


// ---- drag into task panel column ----

fn wire_task_to_panel(app: &MainWindow, store: Store) {
    let weak = app.as_weak();
    app.on_task_to_panel(move |id, col, at| {
        let Some(app) = weak.upgrade() else { return };
        move_to_panel(&store, id, col, at.max(0) as usize);
        autosave(&app, &store);
    });
}

fn move_to_panel(store: &Store, id: i32, col: i32, mut at: usize) {
    let Some((_, _, form)) = store.find_task(id) else { return };
    
    // leaving WeekGrid removes the whole series (siblings just vanish)
    if form.series != 0 {
        recurrence::dissolve(store, form.series, id);
    }
    
    // some indices might have shifted
    let Some((src, index, mut form)) = store.find_task(id) else { return };
    form.series = 0;
    form.untimed = false;
    let target = store.panel_column(col);

    if Rc::ptr_eq(src, target) && index < at {
        at -= 1; // subtract currenctly dragged block
    }
    src.remove(index);
    target.insert(at.min(target.row_count()), form);
    update_all_limits(&store.scheduled);
}


// ---- add category ----

fn wire_add_category(app: &MainWindow, store: Store) {
    let weak = app.as_weak();
    app.on_add_category(move |name, color| {
        let Some(app) = weak.upgrade() else { return };

        let Ok(color) = Color::from_hex(&color) else {
            set_status(&app, "invalid color", true);
            return;
        };

        match Category::new(name.to_string(), color) {
            Ok(cat) => {
                store.category_items.push(category_item(&cat));
                store.categories.borrow_mut().push(cat);
                set_status(&app, "category created", false);
                autosave(&app, &store);
            }
            Err(e) => set_status(&app, e, true),
        }
    });
}


// ---- edit mode ----

fn category_index(store: &Store, id: i32) -> i32 {
    store.category_items.iter()
        .position(|c| c.id == id)
        .map(|i| i as i32)
        .unwrap_or(-1)
}

fn wire_edit_task(app: &MainWindow, store: Store) {
    let weak = app.as_weak();
    app.on_edit_task(move |id| {
        let Some(app) = weak.upgrade() else { return };
        let Some((_, _, form)) = store.find_task(id) else { return };

        store.editing.set(id);
        app.set_editing_id(id);

        app.set_title_input(form.title.clone());
        app.set_description_input(form.description.clone());
        app.set_duration_input(form.duration);
        app.set_color_input(form.color.clone());
        app.set_category_index(category_index(&store, form.category));
        app.set_completed_input(form.completed);

        app.set_repeat_input(form.repeat);
        app.set_repeat_days_input(form.repeat_days);
        app.set_repeat_interval_input(form.repeat_interval);

        app.set_attributes_collapsed(false);
        app.set_edit_mode(true);
        set_status(&app, "", true);
    });
}

fn wire_cancel_edit(app: &MainWindow, store: Store) {
    let weak = app.as_weak();
    app.on_cancel_edit(move || {
        let Some(app) = weak.upgrade() else { return };
        finish_edit(&app, &store);
        set_status(&app, "", false);
    });
}

fn finish_edit(app: &MainWindow, store: &Store) {
    store.editing.set(0);
    app.set_editing_id(0);
    app.set_edit_mode(false);
    
    // clear all inputs
    app.set_title_input("".into());
    app.set_description_input("".into());
    app.set_duration_input(DEFAULT_DURATION);
    app.set_color_input("".into());
    app.set_category_index(-1);
    app.set_completed_input(false);

    app.set_repeat_input(false);
    app.set_repeat_days_input(recurrence::NO_DAYS);
    app.set_repeat_interval_input(recurrence::MIN_INTERVAL);
}

fn apply_edit(app: &MainWindow, store: &Store, draft: &TaskDraft, default: SlintColor) {
    let id = store.editing.get();
    let Some((model, _, mut form)) = store.find_task(id) else {
        finish_edit(app, store);
        return;
    };

    // untimed task are in scheduled but have to time slot to validate or repeat
    let scheduled = Rc::ptr_eq(model, &store.scheduled) && !form.untimed;
    let dur = normalize_duration(draft.duration);

    if scheduled {
        if form.start_minute + dur > form.max_end {
            set_status(app, "not enough free space below", true);
            return;
        }
        // if there is a series set 
        if form.series != 0 {
            // check for collisions
            if let Err(e) = recurrence::can_apply_time(
                store, form.series, form.id, form.start_minute, dur,
            ) {
                // and print the error status if there is a problem
                set_status(app, e, true);
                return;
            }
        }
    }
    
    // check if anything in the recurrence changed
    let interval = recurrence::normalize_interval(draft.repeat_interval);
    let pattern_changed = form.repeat != draft.repeat
        || (draft.repeat
            && (form.repeat_days != draft.repeat_days
                || form.repeat_interval != interval)
    );

    form.title          = draft.title.clone();
    form.description    = draft.description.clone();
    form.duration       = dur;
    form.category       = draft.category;
    form.category_name  = category_name(store, draft.category);
    form.color          = draft.color.clone();
    form.color_brush    = resolved_color(&draft.color, default);
    form.completed      = draft.completed;
    
    form.repeat             = draft.repeat;
    form.repeat_days        = draft.repeat_days;
    form.repeat_interval    = interval;

    if scheduled {
        if form.series != 0 {
            if pattern_changed {
                recurrence::restart_series(store, &mut form);
            } else {
                recurrence::sync_shared_fields(store, &form);
                recurrence::apply_time(store, form.series, form.id, form.start_minute, dur);
            }
        } else if form.repeat {
            recurrence::start_series(store, &mut form);
        }
    }
    
    // other rows may have been removed, so find the edited row again
    if let Some(i) = model.iter().position(|t| t.id == id) {
        model.set_row_data(i, form);
    }
    update_all_limits(&store.scheduled);
    recurrence::materialize_week(store, app.get_week_offset());
    finish_edit(app, store);
    set_status(app, "task saved", false);
    autosave(app, store);
}


// ---- duplicate ----

fn wire_duplicate_task(app: &MainWindow, store: Store, m: UiMetrics) {
    let weak = app.as_weak();
    app.on_duplicate_task(move || {
        let Some(app) = weak.upgrade() else { return };
        let Some((_, _, mut form)) = store.find_task(store.editing.get()) else { return };

        form.id             = allocate_task_id() as i32;
        form.series         = 0;
        form.untimed        = false;
        form.completed      = false;
        form.column         = 0;
        form.week           = 0;
        form.start_minute   = 0;
        form.min_start      = 0;
        form.max_end        = DAY_MINUTES;

        store.shorter_panel_column(m.hour_height()).push(form);
        set_status(&app, "task duplicated", false);
        autosave(&app, &store);
    });
}


// ---- delete ----

fn wire_delete_task(app: &MainWindow, store: Store) {
    let weak = app.as_weak();
    app.on_delete_task(move || {
        let Some(app) = weak.upgrade() else { return };
        let Some((model, index, form)) = store.find_task(store.editing.get()) else { return };

        model.remove(index);
        if form.series != 0 {
            recurrence::note_deleted(&store, form.series, (form.week, form.column));
        }

        update_all_limits(&store.scheduled);
        finish_edit(&app, &store);
        set_status(&app, "task deleted", false);
        autosave(&app, &store);
    });
}


// ---- settings ----

// called when the settings panel closes
fn wire_save_settings(app: &MainWindow, store: Store) {
    let weak = app.as_weak();
    app.on_save_settings(move || {
        let Some(app) = weak.upgrade() else { return };
        autosave(&app, &store);
    });
}


// ---- balance columns ----

fn wire_balance_panel(app: &MainWindow, store: Store, m: UiMetrics) {
    let weak = app.as_weak();
    app.on_balance_panel(move || {
        let Some(app) = weak.upgrade() else { return };
        store.balance_columns(m.hour_height());
        autosave(&app, &store);
    });
}


// ---- drag to the untimed strip ----

fn wire_task_untimed(app: &MainWindow, store: Store) {
    let weak = app.as_weak();
    app.on_task_untimed(move |id, col| {
        let Some(app) = weak.upgrade() else { return };
        move_to_untimed(&app, &store, id, col);
    });
}

fn move_to_untimed(app: &MainWindow, store: &Store, id: i32, col: i32) {
    let Some((_, _, form)) = store.find_task(id) else { return };
    
    // just like leaving for the panel: siblings vanish, repeat flag stays
    if form.series != 0 {
        recurrence::dissolve(store, form.series, id);
    }

    // rows may have shifted after the dissolve
    let Some((src, index, mut form)) = store.find_task(id) else { return };
    form.series         = 0;
    form.untimed        = true;
    form.column         = col.clamp(0, recurrence::WEEK_DAYS - 1);
    form.week           = app.get_week_offset();
    form.start_minute   = 0;
    form.duration       = normalize_duration(form.duration);

    if Rc::ptr_eq(src, &store.scheduled) {
        store.scheduled.set_row_data(index, form);
    } else {
        src.remove(index);
        store.scheduled.push(form);
    }

    update_all_limits(&store.scheduled);
    set_status(app, "", false);
    autosave(app, store);
}

