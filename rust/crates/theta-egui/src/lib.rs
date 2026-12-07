//! egui front end for Theta. `main.rs` holds the two entry points; everything
//! else is target-independent and free of threads, files and async runtimes.

pub mod app;
pub mod i18n;
pub mod screens;
mod widgets;

pub use app::ThetaApp;
