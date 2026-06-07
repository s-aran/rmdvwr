#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod rendering;
mod state;
mod text;
mod ui;

fn main() {
    app::run();
}
