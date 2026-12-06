
// the user adjustable theme colors
// read, apply and reset them

use std::collections::BTreeMap;
use slint::{ Brush, Color as SlintColor, ComponentHandle };
use crate::{ MainWindow, Theme };
use crate::core::color::Color;

pub type Palette = BTreeMap<String, String>; // key -> hex


