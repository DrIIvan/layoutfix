pub mod convert;
pub mod table;
#[cfg(windows)]
pub mod win;

pub mod config;
pub use table::LayoutTable;
pub use convert::{Direction, Side};

#[cfg(test)]
mod prop_tests;

// lib.rs — добавь:
#[cfg(windows)] pub mod ffi;
#[cfg(windows)] pub mod clip;
#[cfg(windows)] pub mod send;
#[cfg(windows)] pub mod app;
#[cfg(windows)] pub mod proc;
#[cfg(windows)] pub mod autostart;
#[cfg(windows)] pub mod icon;
#[cfg(windows)] pub mod ui;
pub mod log;