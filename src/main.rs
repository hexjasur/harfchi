// Konsol oynasi ochilmasin.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod app;

#[cfg(windows)]
fn main() {
    app::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Harfchi hozircha faqat Windows'da ishlaydi.");
}
