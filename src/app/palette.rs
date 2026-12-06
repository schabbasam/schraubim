
// the user adjustable theme colors
// read, apply and reset them

use std::collections::BTreeMap;
use slint::{ Brush, Color as SlintColor, ComponentHandle };
use crate::{ MainWindow, Theme };
use crate::core::color::Color;

pub type Palette = BTreeMap<String, String>; // key -> hex

fn brush_hex(brush: &Brush) -> String {
    let c = brush.color();
    Color::new(c.red(), c.green(), c.blue()).to_hex()
}

// generates read() and apply() from one table
// key in the json is the getter and setter of the property
macro_rules! palette_entries {
    ($($key:literal => $get:ident, $set:ident);* $(;)?) => {
        pub fn read(theme: &Theme) -> Palette {
            let mut palette = Palette::new();
            $( palette.insert($key.to_string(), brush_hex(&theme.$get())); )*
            palette
        }

        pub fn apply(theme: &Theme, palette: &Palette) {
            $(
                if let Some(c) = palette.get($key).and_then(|h| Color::from_hex(h).ok()) {
                    theme.$set(SlintColor::from_rgb_u8(c.red(), c.green(), c.blue()).into());
                }
            )*
        }
    };
}

palette_entries! {
    "background"        => get_background,          set_background;
    "surface"           => get_surface,             set_surface;
    "surface_raised"    => get_surface_raised,      set_surface_raised;
    "foreground"        => get_foreground,          set_foreground;
    "foreground_muted"  => get_foreground_muted,    set_foreground_muted;
    "accent"            => get_accent,              set_accent;
    "border"            => get_border,              set_border;
    "danger"            => get_danger,              set_danger;
    "success"           => get_success,             set_success;
}

// the palette at startup (before a save file is loaded) is the default
pub fn wire_reset(app: &MainWindow, defaults: Palette) {
    let weak = app.as_weak();
    app.on_reset_colors(move || {
        let Some(app) = weak.upgrade() else { return };
        apply(&app.global::<Theme>(), &defaults);
    });
}


