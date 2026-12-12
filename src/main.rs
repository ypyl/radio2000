//! The app: a window on the stations it carries, and nothing else.
//!
//! A release build is a Windows GUI program: double-clicking it opens the board
//! and no console. A debug build keeps the console, which is where a panic or a
//! startup error can still be read.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

use radio2000::{app, stations};

fn main() -> ExitCode {
    app::open(stations::entries());
    ExitCode::SUCCESS
}
