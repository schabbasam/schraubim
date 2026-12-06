
slint::include_modules!();

pub mod core;
pub mod app;

use slint::{ ModelRc, ComponentHandle };
use crate::app::handlers;
use crate::app::persist;
use crate::app::palette;
use crate::app::store::Store;
use crate::app::layout::DEFAULT_DURATION;
use crate::app::recurrence::{ MIN_INTERVAL, MAX_INTERVAL };
use crate::core::task::{ MAX_TITLE, MAX_DESCRIPTION };
use crate::core::time::{ MIN_DURATION, MAX_DURATION };

pub fn run() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;
    
    // ---- set maximum values ----
    app.set_max_title(MAX_TITLE as i32);
    app.set_max_description(MAX_DESCRIPTION as i32);
    app.set_min_interval(MIN_INTERVAL);
    app.set_max_interval(MAX_INTERVAL);
    
    app.global::<Theme>().set_max_duration(MAX_DURATION as i32);
    app.global::<Theme>().set_min_duration(MIN_DURATION as i32);

    app.set_repeat_interval_input(MIN_INTERVAL);
    app.set_duration_input(DEFAULT_DURATION);
    app.set_edit_mode(false);
    
    // ---- set up the Store ----
    let store = Store::new();
    app.set_left_column_tasks(ModelRc::from(store.left.clone()));
    app.set_right_column_tasks(ModelRc::from(store.right.clone()));
    app.set_scheduled_tasks(ModelRc::from(store.scheduled.clone()));
    app.set_categories(ModelRc::from(store.category_items.clone()));

    // remember the default colors for the reset button
    palette::wire_reset(&app, palette::read(&app.global::<Theme>()));

    // ---- load saved data ----
    if let Err(e) = persist::load(&app, &store) {
        eprintln!("error when loading: {e}");
        app.set_status_message(e.into());
        app.set_is_error(true);
    }

    // ---- wiring ----
    handlers::wire_all(&app, store.clone());

    // ---- clock ----
    // if i understood it correctly, as long as this variable exists
    // the timer will run
    let _clock = crate::app::clock::start(&app, store.clone());

    app.run()?;

    // final save
    if let Err(e) = persist::save(&app, &store) {
        eprintln!("error when saving: {e}");
    }

    Ok(())
}


#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn wasm_main() {
    run().unwrap();
}

